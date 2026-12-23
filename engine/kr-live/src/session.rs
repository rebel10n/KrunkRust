//! Real HTTP/1.1 client and Krunker auth/session bootstrap.
//!
//! Grounded in:
//! - `/home/dev/src/krunker-beta/PROTOCOL-SPEC.md` (Section 1 `/auth`, `/v1/players/me`, Section 2 headers)
//! - `/home/dev/src/krunker-beta/frontend/frvr-config-8fe39700f44b.js:2` (`__FRVR_auth_access_token`, `__FRVR_auth_refresh_token`)
//! - `/home/dev/src/krunker-rs/_meta/ENDPOINTS.md`
//! - `/home/dev/src/KrunkNative/client/src/net/krunker_account.c` (v10 `/auth/*` request shapes)

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::json::{parse_json, JsonError, JsonValue};
use crate::ws::{ByteStream, RustlsConnector, TlsConnector};

pub const DEFAULT_API_BASE: &str = "https://api.krunker.io";
pub const DEFAULT_BETA_API_BASE: &str = "https://api.beta.krunker.io";
pub const DEFAULT_GAPI_BASE: &str = "https://gapi.svc.krunker.io";
pub const DEFAULT_BETA_GAPI_BASE: &str = "https://gapi.beta.krunker.io";
pub const DEFAULT_CRUCIBLE_BASE: &str = "https://crucible.frvr.com";
pub const DEFAULT_STAGING_CRUCIBLE_BASE: &str = "https://staging.crucible.frvr.com";

pub const COOKIE_ACCESS_TOKEN: &str = "__FRVR_auth_access_token";
pub const COOKIE_REFRESH_TOKEN: &str = "__FRVR_auth_refresh_token";

#[derive(Debug)]
pub enum SessionError {
    InvalidUrl(String),
    TlsNotAvailable(String),
    HttpStatus { status: u16, body: String },
    Json(JsonError),
    InvalidResponse(String),
    Io(io::Error),
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionError::InvalidUrl(u) => write!(f, "invalid url: {u}"),
            SessionError::TlsNotAvailable(u) => {
                write!(f, "https:// requires TLS transport or local TLS terminator: {u}")
            }
            SessionError::HttpStatus { status, body } => {
                write!(f, "http status {status}: {body}")
            }
            SessionError::Json(e) => write!(f, "json error: {e}"),
            SessionError::InvalidResponse(msg) => write!(f, "invalid session response: {msg}"),
            SessionError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for SessionError {}

impl From<io::Error> for SessionError {
    fn from(e: io::Error) -> Self {
        SessionError::Io(e)
    }
}

impl From<JsonError> for SessionError {
    fn from(e: JsonError) -> Self {
        SessionError::Json(e)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionConfig {
    pub api_base: String,
    pub gapi_base: String,
    pub crucible_base: String,
    pub channel: String,
    pub timeout: Duration,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            api_base: DEFAULT_API_BASE.to_string(),
            gapi_base: DEFAULT_GAPI_BASE.to_string(),
            crucible_base: DEFAULT_CRUCIBLE_BASE.to_string(),
            channel: "web".to_string(),
            timeout: Duration::from_secs(10),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub frvr_id: Option<String>,
    pub username: Option<String>,
    pub account_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthChallenge {
    pub kind: String,
    pub challenge_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoginOutcome {
    Authenticated(AuthSession),
    ChallengeRequired(AuthChallenge),
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl HttpResponse {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// Extract a cookie value from `Set-Cookie` headers (e.g. `__FRVR_auth_access_token`).
    pub fn cookie(&self, cookie_name: &str) -> Option<String> {
        let prefix = format!("{cookie_name}=");
        for (k, v) in &self.headers {
            if k.eq_ignore_ascii_case("set-cookie") {
                if let Some(rest) = v.trim().strip_prefix(&prefix) {
                    let val = rest.split(';').next().unwrap_or("").trim();
                    if !val.is_empty() {
                        return Some(val.to_string());
                    }
                }
            }
        }
        None
    }
}

/// Real HTTP/1.1 request over `std::net::TcpStream` (`http://` and `https://` via [`RustlsConnector`]).
pub fn http_request(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<HttpResponse, SessionError> {
    let tls = RustlsConnector::new();
    http_request_with_tls(method, url, headers, body, timeout, &tls)
}

/// Real HTTP/1.1 request using an explicit [`TlsConnector`] for `https://` endpoints.
pub fn http_request_with_tls(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
    timeout: Duration,
    tls: &dyn TlsConnector,
) -> Result<HttpResponse, SessionError> {
    let (is_tls, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(SessionError::InvalidUrl(url.to_string()));
    };

    let (authority, path_and_query) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if authority.is_empty() {
        return Err(SessionError::InvalidUrl("missing host".to_string()));
    }
    let default_port = if is_tls { 443 } else { 80 };
    let (host, port) = if let Some((h, p)) = authority.rsplit_once(':') {
        let port = p
            .parse::<u16>()
            .map_err(|_| SessionError::InvalidUrl(url.to_string()))?;
        (h, port)
    } else {
        (authority, default_port)
    };
    let addr = format!("{host}:{port}");

    let tcp = TcpStream::connect(&addr)?;
    tcp.set_nodelay(true)?;
    tcp.set_read_timeout(Some(timeout))?;
    tcp.set_write_timeout(Some(timeout))?;

    let mut stream: Box<dyn ByteStream> = if is_tls {
        tls.wrap_tls(host, tcp)
            .map_err(|e| SessionError::TlsNotAvailable(e.to_string()))?
    } else {
        Box::new(tcp)
    };

    let mut req = format!(
        "{method} {path_and_query} HTTP/1.1\r\n\
         Host: {authority}\r\n\
         Connection: close\r\n"
    );
    let mut has_content_len = false;
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("content-length") {
            has_content_len = true;
        }
        req.push_str(k);
        req.push_str(": ");
        req.push_str(v);
        req.push_str("\r\n");
    }
    if let Some(b) = body {
        if !has_content_len {
            req.push_str(&format!("Content-Length: {}\r\n", b.len()));
        }
    }
    req.push_str("\r\n");
    if let Some(b) = body {
        req.push_str(b);
    }

    stream.write_all(req.as_bytes())?;
    stream.flush()?;

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;

    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| SessionError::InvalidResponse("malformed HTTP response".to_string()))?;

    let head_str = String::from_utf8_lossy(&raw[..split]);
    let mut lines = head_str.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| {
            SessionError::InvalidResponse(format!("invalid HTTP status line: {status_line}"))
        })?;

    let mut resp_headers = Vec::new();
    let mut is_chunked = false;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let k_trim = k.trim().to_string();
            let v_trim = v.trim().to_string();
            if k_trim.eq_ignore_ascii_case("transfer-encoding")
                && v_trim.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            }
            resp_headers.push((k_trim, v_trim));
        }
    }

    let body_bytes = &raw[split + 4..];
    let body_str = if is_chunked {
        decode_chunked(body_bytes)?
    } else {
        String::from_utf8_lossy(body_bytes).into_owned()
    };

    Ok(HttpResponse {
        status,
        headers: resp_headers,
        body: body_str,
    })
}

fn decode_chunked(raw: &[u8]) -> Result<String, SessionError> {
    let mut pos = 0;
    let mut out = Vec::new();
    while pos < raw.len() {
        let Some(rel_end) = raw[pos..].windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_line = String::from_utf8_lossy(&raw[pos..pos + rel_end]);
        let size_hex = size_line.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_hex, 16).map_err(|_| {
            SessionError::InvalidResponse(format!("invalid chunk size: {size_hex}"))
        })?;
        pos += rel_end + 2;
        if size == 0 {
            break;
        }
        if pos + size > raw.len() {
            return Err(SessionError::InvalidResponse(
                "truncated chunked body".to_string(),
            ));
        }
        out.extend_from_slice(&raw[pos..pos + size]);
        pos += size;
        if raw[pos..].starts_with(b"\r\n") {
            pos += 2;
        }
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

pub struct SessionClient {
    config: SessionConfig,
}

impl SessionClient {
    pub fn new(config: SessionConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &SessionConfig {
        &self.config
    }

    /// `POST /v1/auth/login` against FRVR Crucible with `{"platform":"anonymous"}`
    /// (observed in `/home/dev/src/krunker-frontend/traffic/CONTRACT.json`: returns HTTP 201
    /// `{accessToken, refreshToken, frvrId}`).
    pub fn login_anonymous(&self) -> Result<AuthSession, SessionError> {
        let url = format!(
            "{}/v1/auth/login",
            self.config.crucible_base.trim_end_matches('/')
        );
        let body = r#"{"platform":"anonymous"}"#;
        let resp = http_request(
            "POST",
            &url,
            &[
                ("Accept", "*/*"),
                ("Content-Type", "application/json"),
            ],
            Some(body),
            self.config.timeout,
        )?;
        if !(200..300).contains(&resp.status) {
            return Err(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            });
        }
        match parse_login_outcome(&resp)? {
            LoginOutcome::Authenticated(s) => Ok(s),
            LoginOutcome::ChallengeRequired(_) => Err(SessionError::InvalidResponse(
                "unexpected challenge for anonymous login".to_string(),
            )),
        }
    }

    /// `GET /guest/profile` against `gapi_base` with `Authorization: Bearer <token>`
    /// (observed in `CONTRACT.json`).
    pub fn fetch_guest_profile(&self, session: &AuthSession) -> Result<JsonValue, SessionError> {
        let url = format!(
            "{}/guest/profile",
            self.config.gapi_base.trim_end_matches('/')
        );
        let auth = format!("Bearer {}", session.access_token);
        let resp = http_request(
            "GET",
            &url,
            &[
                ("Accept", "application/json"),
                ("Authorization", &auth),
            ],
            None,
            self.config.timeout,
        )?;
        if !(200..300).contains(&resp.status) {
            return Err(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            });
        }
        Ok(parse_json(&resp.body)?)
    }

    /// `POST /auth/login/email` with `{"email": ..., "password": ...}`
    pub fn login_email(&self, email: &str, password: &str) -> Result<LoginOutcome, SessionError> {
        let mut obj = BTreeMap::new();
        obj.insert("email".to_string(), JsonValue::String(email.to_string()));
        obj.insert(
            "password".to_string(),
            JsonValue::String(password.to_string()),
        );
        self.post_auth("/auth/login/email", &JsonValue::Object(obj))
    }

    /// `POST /auth/login/username` with `{"username": ..., "password": ..., "captchaToken": ...}`
    pub fn login_username(
        &self,
        username: &str,
        password: &str,
        captcha_token: Option<&str>,
    ) -> Result<LoginOutcome, SessionError> {
        let mut obj = BTreeMap::new();
        obj.insert(
            "username".to_string(),
            JsonValue::String(username.to_string()),
        );
        obj.insert(
            "password".to_string(),
            JsonValue::String(password.to_string()),
        );
        if let Some(tok) = captcha_token {
            obj.insert(
                "captchaToken".to_string(),
                JsonValue::String(tok.to_string()),
            );
        }
        self.post_auth("/auth/login/username", &JsonValue::Object(obj))
    }

    /// `POST /auth/login/email-code` with `{"email": ...}`
    pub fn request_email_code(&self, email: &str) -> Result<LoginOutcome, SessionError> {
        let mut obj = BTreeMap::new();
        obj.insert("email".to_string(), JsonValue::String(email.to_string()));
        self.post_auth("/auth/login/email-code", &JsonValue::Object(obj))
    }

    /// `POST /auth/code-challenge/<id>` or `/auth/2fa/challenge/<id>` with `{"code": ...}`
    pub fn submit_code_challenge(
        &self,
        challenge: &AuthChallenge,
        code: &str,
    ) -> Result<LoginOutcome, SessionError> {
        let path = if challenge.kind == "2fa" {
            format!("/auth/2fa/challenge/{}", challenge.challenge_id)
        } else {
            format!("/auth/code-challenge/{}", challenge.challenge_id)
        };
        let mut obj = BTreeMap::new();
        obj.insert("code".to_string(), JsonValue::String(code.to_string()));
        self.post_auth(&path, &JsonValue::Object(obj))
    }

    /// `POST /auth/recover-account` with `{"email": ...}`
    pub fn recover_account(&self, email: &str) -> Result<JsonValue, SessionError> {
        let mut obj = BTreeMap::new();
        obj.insert("email".to_string(), JsonValue::String(email.to_string()));
        let url = format!("{}/auth/recover-account", self.config.api_base.trim_end_matches('/'));
        let body = JsonValue::Object(obj).to_json_string();
        let resp = http_request(
            "POST",
            &url,
            &[
                ("Accept", "application/json"),
                ("Content-Type", "application/json"),
                ("x-channel", &self.config.channel),
            ],
            Some(&body),
            self.config.timeout,
        )?;
        if !(200..300).contains(&resp.status) {
            return Err(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            });
        }
        Ok(parse_json(&resp.body)?)
    }

    /// `GET /v1/players/me` against `gapi_base` with `Authorization: Bearer <token>` and `x-channel`.
    pub fn fetch_me(&self, session: &AuthSession) -> Result<JsonValue, SessionError> {
        let url = format!(
            "{}/v1/players/me",
            self.config.gapi_base.trim_end_matches('/')
        );
        let auth = format!("Bearer {}", session.access_token);
        let resp = http_request(
            "GET",
            &url,
            &[
                ("Accept", "application/json"),
                ("Authorization", &auth),
                ("x-channel", &self.config.channel),
            ],
            None,
            self.config.timeout,
        )?;
        if !(200..300).contains(&resp.status) {
            return Err(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            });
        }
        Ok(parse_json(&resp.body)?)
    }

    fn post_auth(&self, path: &str, payload: &JsonValue) -> Result<LoginOutcome, SessionError> {
        let url = format!("{}{}", self.config.api_base.trim_end_matches('/'), path);
        let body = payload.to_json_string();
        let resp = http_request(
            "POST",
            &url,
            &[
                ("Accept", "application/json"),
                ("Content-Type", "application/json"),
                ("x-channel", &self.config.channel),
            ],
            Some(&body),
            self.config.timeout,
        )?;
        if !(200..300).contains(&resp.status) {
            return Err(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            });
        }
        parse_login_outcome(&resp)
    }
}

pub fn parse_login_outcome(resp: &HttpResponse) -> Result<LoginOutcome, SessionError> {
    let val = parse_json(&resp.body)?;
    let obj = val
        .as_object()
        .ok_or_else(|| SessionError::InvalidResponse("expected JSON object".to_string()))?;

    // Check for token in JSON body or Set-Cookie mirror (__FRVR_auth_access_token)
    let token = obj
        .get("token")
        .or_else(|| obj.get("accessToken"))
        .or_else(|| obj.get("access_token"))
        .and_then(JsonValue::as_str)
        .map(str::to_string)
        .or_else(|| resp.cookie(COOKIE_ACCESS_TOKEN));

    if let Some(access_token) = token {
        let refresh_token = obj
            .get("refreshToken")
            .or_else(|| obj.get("refresh_token"))
            .and_then(JsonValue::as_str)
            .map(str::to_string)
            .or_else(|| resp.cookie(COOKIE_REFRESH_TOKEN));
        let frvr_id = obj
            .get("frvrId")
            .and_then(JsonValue::as_str)
            .map(str::to_string);
        let username = obj
            .get("username")
            .or_else(|| obj.get("name"))
            .and_then(JsonValue::as_str)
            .map(str::to_string);
        let account_id = obj
            .get("accountId")
            .or_else(|| obj.get("id"))
            .and_then(|v| {
                v.as_str()
                    .map(str::to_string)
                    .or_else(|| v.as_i64().map(|n| n.to_string()))
            });
        return Ok(LoginOutcome::Authenticated(AuthSession {
            access_token,
            refresh_token,
            frvr_id,
            username,
            account_id,
        }));
    }

    // Check for challenge flow (enter_code / 2fa / challengeId)
    if let Some(challenge_id) = obj
        .get("challengeId")
        .or_else(|| obj.get("challenge"))
        .and_then(JsonValue::as_str)
    {
        let kind = obj
            .get("challengeType")
            .or_else(|| obj.get("nextStep"))
            .or_else(|| obj.get("type"))
            .and_then(JsonValue::as_str)
            .unwrap_or("code")
            .to_string();
        return Ok(LoginOutcome::ChallengeRequired(AuthChallenge {
            kind,
            challenge_id: challenge_id.to_string(),
        }));
    }

    Err(SessionError::InvalidResponse(
        "response contained neither auth token nor challengeId".to_string(),
    ))
}
