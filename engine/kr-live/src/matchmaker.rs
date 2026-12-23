//! Real Krunker matchmaker HTTP client (`/ping-list`, `/ping`, `/seek-game`, account lookup).
//!
//! Grounded in IDA bodies:
//! - `0x8407b0` (`crates/kr-net/src/client_manager.rs:228`): query encoding (`&` / `=`),
//!   `accept-language: en-US,en;q=0.6;`, `CaptchaRequired` error detection
//! - `0x61d710` (`crates/kr-net/src/match_service.rs:193`): host:port splitting, `conuid` storage
//! - `0x6c87d0` (`crates/kr-net/src/client_manager.rs:426`): `POST` `{"username": ...}`
//! - `0xb228e0` (`crates/kr-net/src/socket/native.rs:228`): WebSocket URL construction
//! - `/home/dev/src/krunker-rs/_meta/ENDPOINTS.md`

use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, Instant};

use crate::json::{parse_json, JsonValue};
use crate::session::{http_request, SessionError};

pub const DEFAULT_MATCHMAKER_URL: &str = "https://matchmaker.krunker.io";
pub const DEFAULT_BETA_MATCHMAKER_URL: &str = "https://matchmaker.beta.krunker.io";
/// Shipped matchmaker protocol version string (`krunker-linux` rodata `0x24bc296`).
pub const DEFAULT_MM_VERSION: &str = "4.0.6";

#[derive(Debug)]
pub enum MatchmakerError {
    Session(SessionError),
    CaptchaRequired,
    InvalidResponse(String),
}

impl fmt::Display for MatchmakerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MatchmakerError::Session(e) => write!(f, "matchmaker transport error: {e}"),
            MatchmakerError::CaptchaRequired => {
                write!(f, "matchmaker requires captcha (CaptchaRequired)")
            }
            MatchmakerError::InvalidResponse(msg) => {
                write!(f, "invalid matchmaker response: {msg}")
            }
        }
    }
}

impl std::error::Error for MatchmakerError {}

impl From<SessionError> for MatchmakerError {
    fn from(e: SessionError) -> Self {
        MatchmakerError::Session(e)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchmakerConfig {
    pub base_url: String,
    pub timeout: Duration,
    pub channel: String,
}

impl Default for MatchmakerConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_MATCHMAKER_URL.to_string(),
            timeout: Duration::from_secs(5),
            channel: "web".to_string(),
        }
    }
}

/// Query parameters for `GET /seek-game` (`0x8407b0` + `_meta/ENDPOINTS.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeekGameRequest {
    pub hostname: String,
    pub region: Option<String>,
    pub auto_change_game: bool,
    pub validation_token: Option<String>,
    pub exclude_game: Option<String>,
    pub data_query: Option<String>,
    pub captcha_token: Option<String>,
    pub client_key: Option<String>,
    pub client_uid: Option<String>,
    pub access_token: Option<String>,
    pub version: String,
    pub game_id: Option<String>,
}

impl Default for SeekGameRequest {
    fn default() -> Self {
        Self {
            hostname: "krunker.io".to_string(),
            region: None,
            auto_change_game: false,
            validation_token: None,
            exclude_game: None,
            data_query: None,
            captcha_token: None,
            client_key: None,
            client_uid: None,
            access_token: None,
            version: DEFAULT_MM_VERSION.to_string(),
            game_id: None,
        }
    }
}

impl SeekGameRequest {
    /// Encode query parameters matching `sub_8407B0` (`key=val&...` with percent-encoding).
    pub fn to_query_string(&self) -> String {
        let mut pairs: Vec<(&str, String)> = Vec::new();
        pairs.push(("hostname", self.hostname.clone()));
        if let Some(ref r) = self.region {
            pairs.push(("region", r.clone()));
        }
        pairs.push((
            "autoChangeGame",
            if self.auto_change_game { "true" } else { "false" }.to_string(),
        ));
        if let Some(ref v) = self.validation_token {
            pairs.push(("validationToken", v.clone()));
        }
        if let Some(ref e) = self.exclude_game {
            pairs.push(("excludeGame", e.clone()));
        }
        if let Some(ref dq) = self.data_query {
            pairs.push(("dataQuery", dq.clone()));
        }
        if let Some(ref ct) = self.captcha_token {
            pairs.push(("captchaToken", ct.clone()));
        }
        if let Some(ref ck) = self.client_key {
            pairs.push(("clientKey", ck.clone()));
        }
        if let Some(ref cu) = self.client_uid {
            pairs.push(("clientUID", cu.clone()));
        }
        if let Some(ref at) = self.access_token {
            pairs.push(("accessToken", at.clone()));
        }
        if !self.version.is_empty() {
            pairs.push(("version", self.version.clone()));
        }
        if let Some(ref gid) = self.game_id {
            pairs.push(("gameId", gid.clone()));
        }

        let mut out = String::new();
        for (i, (k, v)) in pairs.iter().enumerate() {
            if i > 0 {
                out.push('&');
            }
            out.push_str(&url_encode(k));
            out.push('=');
            out.push_str(&url_encode(v));
        }
        out
    }
}

/// Parsed response from `GET /seek-game` (`SeekResponse` with 6 elements in ELF rodata).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeekGameResponse {
    pub host: String,
    pub port: Option<u16>,
    pub game_id: String,
    pub region: String,
    pub client_id: Option<String>,
    pub token: Option<String>,
}

impl SeekGameResponse {
    /// Build the WebSocket URL matching `sub_B228E0` and live capture `CONTRACT.json`
    /// (`wss://<host>/ws?gameId=<id>&clientKey=<clientId>&at=<jwt>&luau=2`).
    pub fn ws_url(&self, client_key: Option<&str>) -> String {
        self.ws_url_full(client_key, self.token.as_deref(), None)
    }

    pub fn ws_url_full(
        &self,
        client_key: Option<&str>,
        access_token: Option<&str>,
        luau_version: Option<u8>,
    ) -> String {
        let (scheme, authority) = if self.host.starts_with("ws://") || self.host.starts_with("wss://") {
            let (s, rest) = self.host.split_once("://").unwrap();
            (s, rest.trim_end_matches('/').to_string())
        } else {
            let is_local = self.host.starts_with("127.0.0.1")
                || self.host.starts_with("localhost")
                || self.host.starts_with("[::1]");
            let scheme = if is_local { "ws" } else { "wss" };
            let authority = if self.host.contains(':') {
                self.host.clone()
            } else if let Some(p) = self.port {
                let is_default = (scheme == "wss" && p == 443) || (scheme == "ws" && p == 80);
                if is_default {
                    self.host.clone()
                } else {
                    format!("{}:{p}", self.host)
                }
            } else {
                self.host.clone()
            };
            (scheme, authority)
        };

        let mut url = format!("{scheme}://{authority}/ws?gameId={}", url_encode(&self.game_id));
        let ck = client_key.or(self.client_id.as_deref());
        if let Some(key) = ck {
            url.push_str("&clientKey=");
            url.push_str(&url_encode(key));
        }
        if let Some(tok) = access_token {
            url.push_str("&at=");
            url.push_str(&url_encode(tok));
        }
        if let Some(lv) = luau_version {
            url.push_str(&format!("&luau={lv}"));
        }
        url
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PingEndpoint {
    pub region: String,
    pub host: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AccountLookupResponse {
    pub data: JsonValue,
}

pub struct MatchmakerClient {
    config: MatchmakerConfig,
}

impl MatchmakerClient {
    pub fn new(config: MatchmakerConfig) -> Self {
        Self { config }
    }

    /// `GET /generate-token` -> `<unix_ts>:<16-char-nonce>:<44-char-base64-sig>` (`CONTRACT.json`).
    pub fn generate_token(&self) -> Result<String, MatchmakerError> {
        let url = format!("{}/generate-token", self.config.base_url.trim_end_matches('/'));
        let resp = http_request("GET", &url, &[("Accept", "*/*")], None, self.config.timeout)?;
        if !(200..300).contains(&resp.status) {
            return Err(MatchmakerError::Session(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            }));
        }
        let tok = resp.body.trim().to_string();
        if tok.is_empty() {
            return Err(MatchmakerError::InvalidResponse(
                "empty validation token".to_string(),
            ));
        }
        Ok(tok)
    }

    /// `GET /ping-list`
    pub fn ping_list(&self) -> Result<Vec<PingEndpoint>, MatchmakerError> {
        let url = format!("{}/ping-list", self.config.base_url.trim_end_matches('/'));
        let resp = http_request(
            "GET",
            &url,
            &[
                ("Accept", "application/json"),
                ("accept-language", "en-US,en;q=0.6;"),
            ],
            None,
            self.config.timeout,
        )?;
        if !(200..300).contains(&resp.status) {
            return Err(MatchmakerError::Session(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            }));
        }
        let val = parse_json(&resp.body).map_err(SessionError::from)?;
        let mut out = Vec::new();
        if let Some(arr) = val.as_array() {
            for item in arr {
                if let Some(obj) = item.as_object() {
                    let region = obj
                        .get("region")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .to_string();
                    let host = obj
                        .get("host")
                        .or_else(|| obj.get("ip"))
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .to_string();
                    if !region.is_empty() && !host.is_empty() {
                        out.push(PingEndpoint { region, host });
                    }
                }
            }
        } else if let Some(obj) = val.as_object() {
            for (region, v) in obj {
                if let Some(host) = v.as_str() {
                    out.push(PingEndpoint {
                        region: region.clone(),
                        host: host.to_string(),
                    });
                }
            }
        }
        Ok(out)
    }

    /// `GET /ping` latency probe.
    pub fn ping_host(&self, base_url: &str) -> Result<Duration, MatchmakerError> {
        let url = format!("{}/ping", base_url.trim_end_matches('/'));
        let start = Instant::now();
        let resp = http_request("GET", &url, &[], None, self.config.timeout)?;
        let elapsed = start.elapsed();
        if !(200..300).contains(&resp.status) {
            return Err(MatchmakerError::Session(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            }));
        }
        Ok(elapsed)
    }

    /// `GET /seek-game?...` matching `sub_8407B0`.
    pub fn seek_game(
        &self,
        req: &SeekGameRequest,
        bearer_token: Option<&str>,
    ) -> Result<SeekGameResponse, MatchmakerError> {
        let query = req.to_query_string();
        let url = format!(
            "{}/seek-game?{query}",
            self.config.base_url.trim_end_matches('/')
        );
        let auth_val = bearer_token.map(|t| format!("Bearer {t}"));
        let mut headers: Vec<(&str, &str)> = vec![
            ("Accept", "application/json"),
            // IDA 0x8407b0 lines 253-260: "accept-language": "en-US,en;q=0.6;"
            ("accept-language", "en-US,en;q=0.6;"),
            ("x-channel", &self.config.channel),
        ];
        if let Some(ref a) = auth_val {
            headers.push(("Authorization", a.as_str()));
        }

        let resp = http_request("GET", &url, &headers, None, self.config.timeout)?;
        if !(200..300).contains(&resp.status) {
            // IDA 0x8407b0 lines 499-550: check JSON object for error == "CaptchaRequired"
            if let Ok(err_val) = parse_json(&resp.body) {
                if err_val.get("error").and_then(JsonValue::as_str) == Some("CaptchaRequired") {
                    return Err(MatchmakerError::CaptchaRequired);
                }
            }
            return Err(MatchmakerError::Session(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            }));
        }
        parse_seek_response(&resp.body)
    }

    /// `POST` `{"username": "<name>"}` matching `sub_6C87D0` (`crates/kr-net/src/client_manager.rs:426`).
    pub fn lookup_username(
        &self,
        endpoint_url: &str,
        username: &str,
    ) -> Result<AccountLookupResponse, MatchmakerError> {
        let mut obj = BTreeMap::new();
        // IDA 0x6c87d0 line 213: *v23 = 0x656D616E72657375LL ("username")
        obj.insert(
            "username".to_string(),
            JsonValue::String(username.to_string()),
        );
        let body = JsonValue::Object(obj).to_json_string();
        let resp = http_request(
            "POST",
            endpoint_url,
            &[("Content-Type", "application/json")],
            Some(&body),
            self.config.timeout,
        )?;
        if !(200..300).contains(&resp.status) {
            return Err(MatchmakerError::Session(SessionError::HttpStatus {
                status: resp.status,
                body: resp.body,
            }));
        }
        let val = parse_json(&resp.body).map_err(SessionError::from)?;
        // IDA 0x6c87d0 line 378: extracts "data" field from JSON object
        let data = val.get("data").cloned().unwrap_or(val);
        Ok(AccountLookupResponse { data })
    }
}

pub fn parse_seek_response(json_str: &str) -> Result<SeekGameResponse, MatchmakerError> {
    let val = parse_json(json_str).map_err(SessionError::from)?;
    let obj = val
        .as_object()
        .ok_or_else(|| MatchmakerError::InvalidResponse("expected JSON object".to_string()))?;

    if obj.get("error").and_then(JsonValue::as_str) == Some("CaptchaRequired") {
        return Err(MatchmakerError::CaptchaRequired);
    }

    let host = obj
        .get("host")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| MatchmakerError::InvalidResponse("missing host".to_string()))?
        .to_string();

    let game_id = obj
        .get("gameId")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| MatchmakerError::InvalidResponse("missing gameId".to_string()))?
        .to_string();

    let port = obj.get("port").and_then(|v| {
        v.as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .or_else(|| v.as_str().and_then(|s| s.parse::<u16>().ok()))
    });

    let region = obj
        .get("region")
        .and_then(JsonValue::as_str)
        .map(str::to_string)
        .or_else(|| game_id.split(':').next().map(str::to_string))
        .unwrap_or_default();

    let client_id = obj
        .get("clientId")
        .and_then(JsonValue::as_str)
        .map(str::to_string);

    let token = obj
        .get("token")
        .or_else(|| obj.get("at"))
        .and_then(JsonValue::as_str)
        .map(str::to_string);

    Ok(SeekGameResponse {
        host,
        port,
        game_id,
        region,
        client_id,
        token,
    })
}

pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}
