//! Real backend contract implementation for all 9 captured flows from
//! `/home/dev/src/krunker-frontend/traffic/CONTRACT.json` and IDA `kr-net` bodies.
//!
//! 1. Auth (`POST /v1/auth/login`)
//! 2. Matchmaker validation token (`GET /generate-token` -> `<unix_ts>:<16-char-nonce>:<44-char-base64>`)
//! 3. Ping list (`GET /ping-list?hostname=...` + `GET /ping`)
//! 4. Seek game (`GET /seek-game?...&validationToken=...&dataQuery=...&accessToken=...`)
//! 5. Game list (`GET /game-list?hostname=...`)
//! 6. GAPI (`/guest/profile`, `/maps`, `/titles`, `/data/skins`, `/data/spins`)
//! 7. Core API (`/streams/top?cb=2`)
//! 8. Game WebSocket (`wss://<host>/ws?gameId=<id>&clientKey=<clientId>&at=<jwt>&luau=2`)
//! 9. Exact Origin/Referer/Accept/Authorization header set + `frvrId` session state.

use crate::session::{percent_encode, SeekResponse};

pub const STAGING_AUTH_BASE: &str = "https://staging.crucible.frvr.com";
pub const PROD_AUTH_BASE: &str = "https://crucible.frvr.com";
pub const BETA_MATCHMAKER_BASE: &str = "https://matchmaker.beta.krunker.io";
pub const PROD_MATCHMAKER_BASE: &str = "https://matchmaker.krunker.io";
pub const BETA_GAPI_BASE: &str = "https://gapi.beta.krunker.io";
pub const PROD_GAPI_BASE: &str = "https://gapi.svc.krunker.io";
pub const BETA_API_BASE: &str = "https://api.beta.krunker.io";
pub const PROD_API_BASE: &str = "https://api.krunker.io";
pub const DEFAULT_DATA_QUERY_VERSION: &str = "0QqL4WfzFekBNWPZM9Pkjy5yhF6y0ZOP";
pub const DEFAULT_LUAU_VERSION: u8 = 2;

/// HTTP request descriptor produced by all contract builders (transport-agnostic so
/// `kr-live` or any TLS HTTP client can execute it verbatim).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequestSpec {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

/// Environment host configuration matching `CONTRACT.json` (`kr_gapi` + `requests`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendEndpoints {
    pub hostname: String,
    pub origin: String,
    pub referer: String,
    pub auth_base: String,
    pub matchmaker_base: String,
    pub gapi_base: String,
    pub api_base: String,
    pub data_query_v: String,
}

impl BackendEndpoints {
    pub fn beta() -> Self {
        Self {
            hostname: "beta.krunker.io".to_string(),
            origin: "https://beta.krunker.io".to_string(),
            referer: "https://beta.krunker.io/".to_string(),
            auth_base: STAGING_AUTH_BASE.to_string(),
            matchmaker_base: BETA_MATCHMAKER_BASE.to_string(),
            gapi_base: BETA_GAPI_BASE.to_string(),
            api_base: BETA_API_BASE.to_string(),
            data_query_v: DEFAULT_DATA_QUERY_VERSION.to_string(),
        }
    }

    pub fn prod() -> Self {
        Self {
            hostname: "krunker.io".to_string(),
            origin: "https://krunker.io".to_string(),
            referer: "https://krunker.io/".to_string(),
            auth_base: PROD_AUTH_BASE.to_string(),
            matchmaker_base: PROD_MATCHMAKER_BASE.to_string(),
            gapi_base: PROD_GAPI_BASE.to_string(),
            api_base: PROD_API_BASE.to_string(),
            data_query_v: DEFAULT_DATA_QUERY_VERSION.to_string(),
        }
    }

    fn base_headers(&self, accept: &str) -> Vec<(String, String)> {
        vec![
            ("origin".to_string(), self.origin.clone()),
            ("referer".to_string(), self.referer.clone()),
            ("accept".to_string(), accept.to_string()),
        ]
    }

    /// Flow 1: `POST /v1/auth/login` with `{"platform":"anonymous"}` -> 201 `{accessToken, refreshToken, frvrId}`.
    pub fn build_anonymous_login(&self) -> HttpRequestSpec {
        let mut headers = self.base_headers("*/*");
        headers.push(("content-type".to_string(), "application/json".to_string()));
        HttpRequestSpec {
            method: "POST",
            url: format!("{}/v1/auth/login", self.auth_base.trim_end_matches('/')),
            headers,
            body: Some(r#"{"platform":"anonymous"}"#.to_string()),
        }
    }

    /// Flow 2: `GET /generate-token` -> 200 `text/plain` `<unix_ts>:<16-char-nonce>:<44-char-base64>`.
    pub fn build_generate_token(&self) -> HttpRequestSpec {
        HttpRequestSpec {
            method: "GET",
            url: format!(
                "{}/generate-token",
                self.matchmaker_base.trim_end_matches('/')
            ),
            headers: self.base_headers("*/*"),
            body: None,
        }
    }

    /// Flow 3a: `GET /ping-list?hostname=<hostname>` -> 200 JSON `{ "<region>": "<host>:<port>" }`.
    pub fn build_ping_list(&self) -> HttpRequestSpec {
        let mut headers = self.base_headers("*/*");
        headers.push((
            "accept-language".to_string(),
            "en-US,en;q=0.6;".to_string(),
        ));
        HttpRequestSpec {
            method: "GET",
            url: format!(
                "{}/ping-list?hostname={}",
                self.matchmaker_base.trim_end_matches('/'),
                percent_encode(&self.hostname)
            ),
            headers,
            body: None,
        }
    }

    /// Flow 3b: `GET https://<region_host>/ping` -> 200 `"ok"`.
    pub fn build_region_ping(&self, host_or_host_port: &str) -> HttpRequestSpec {
        let host_only = host_or_host_port
            .split(':')
            .next()
            .unwrap_or(host_or_host_port);
        HttpRequestSpec {
            method: "GET",
            url: format!("https://{host_only}/ping"),
            headers: self.base_headers("*/*"),
            body: None,
        }
    }

    /// Flow 4: `GET /seek-game?hostname=...&region=...&autoChangeGame=...&validationToken=...&dataQuery=...&accessToken=...`.
    // IDA 0x8407b0 + CONTRACT.json
    pub fn build_seek_game(
        &self,
        region: &str,
        auto_change_game: bool,
        validation_token: &ValidationToken,
        access_token: &str,
    ) -> HttpRequestSpec {
        let mut headers = self.base_headers("*/*");
        headers.push((
            "accept-language".to_string(),
            "en-US,en;q=0.6;".to_string(),
        ));
        let data_query = format!(r#"{{"v":"{}"}}"#, self.data_query_v);
        let url = format!(
            "{}/seek-game?hostname={}&region={}&autoChangeGame={}&validationToken={}&dataQuery={}&accessToken={}",
            self.matchmaker_base.trim_end_matches('/'),
            percent_encode(&self.hostname),
            percent_encode(region),
            if auto_change_game { "true" } else { "false" },
            percent_encode(&validation_token.raw),
            percent_encode(&data_query),
            percent_encode(access_token),
        );
        HttpRequestSpec {
            method: "GET",
            url,
            headers,
            body: None,
        }
    }

    /// Flow 5: `GET /game-list?hostname=<hostname>`.
    pub fn build_game_list(&self) -> HttpRequestSpec {
        HttpRequestSpec {
            method: "GET",
            url: format!(
                "{}/game-list?hostname={}",
                self.matchmaker_base.trim_end_matches('/'),
                percent_encode(&self.hostname)
            ),
            headers: self.base_headers("*/*"),
            body: None,
        }
    }

    /// Flow 6a: `GET /guest/profile` (with `Authorization: Bearer <access_token>`).
    pub fn build_gapi_guest_profile(&self, access_token: &str) -> HttpRequestSpec {
        let mut headers = self.base_headers("application/json");
        headers.push((
            "authorization".to_string(),
            format!("Bearer {access_token}"),
        ));
        HttpRequestSpec {
            method: "GET",
            url: format!("{}/guest/profile", self.gapi_base.trim_end_matches('/')),
            headers,
            body: None,
        }
    }

    /// Flow 6b: `GET /maps`.
    pub fn build_gapi_maps(&self) -> HttpRequestSpec {
        HttpRequestSpec {
            method: "GET",
            url: format!("{}/maps", self.gapi_base.trim_end_matches('/')),
            headers: self.base_headers("application/json"),
            body: None,
        }
    }

    /// Flow 6c: `GET /titles` (with `Authorization: Bearer <access_token>`).
    pub fn build_gapi_titles(&self, access_token: &str) -> HttpRequestSpec {
        let mut headers = self.base_headers("application/json");
        headers.push((
            "authorization".to_string(),
            format!("Bearer {access_token}"),
        ));
        HttpRequestSpec {
            method: "GET",
            url: format!("{}/titles", self.gapi_base.trim_end_matches('/')),
            headers,
            body: None,
        }
    }

    /// Flow 6d: `GET /data/skins` (`text/plain`, `jsonpack` pipe-delimited dictionary).
    pub fn build_gapi_skins(&self) -> HttpRequestSpec {
        HttpRequestSpec {
            method: "GET",
            url: format!("{}/data/skins", self.gapi_base.trim_end_matches('/')),
            headers: self.base_headers("application/json"),
            body: None,
        }
    }

    /// Flow 6e: `GET /data/spins` (`text/plain`, `jsonpack` pipe-delimited dictionary).
    pub fn build_gapi_spins(&self) -> HttpRequestSpec {
        HttpRequestSpec {
            method: "GET",
            url: format!("{}/data/spins", self.gapi_base.trim_end_matches('/')),
            headers: self.base_headers("application/json"),
            body: None,
        }
    }

    /// Flow 7: `GET /streams/top?cb=2`.
    pub fn build_api_streams_top(&self, cb: u32) -> HttpRequestSpec {
        HttpRequestSpec {
            method: "GET",
            url: format!("{}/streams/top?cb={cb}", self.api_base.trim_end_matches('/')),
            headers: self.base_headers("application/json"),
            body: None,
        }
    }

    /// Flow 8: Exact Game WebSocket URL from `CONTRACT.json`:
    /// `wss://<host>/ws?gameId=<gameId>&clientKey=<clientId>&at=<jwt>&luau=2`
    pub fn build_game_ws_url(
        seek: &SeekResponse,
        access_token: &str,
        luau_version: u8,
    ) -> Result<String, String> {
        let client_key = seek
            .client_id
            .as_deref()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "SeekResponse missing clientId for clientKey query param".to_string())?;
        let scheme = if seek.host.starts_with("127.0.0.1") || seek.host.starts_with("localhost") {
            "ws"
        } else {
            "wss"
        };
        let host = seek
            .host
            .trim_start_matches("wss://")
            .trim_start_matches("ws://")
            .trim_end_matches('/');
        let authority = if scheme == "ws" {
            match seek.port {
                Some(p) if !host.contains(':') => format!("{host}:{p}"),
                _ => host.to_string(),
            }
        } else {
            host.to_string()
        };
        Ok(format!(
            "{scheme}://{authority}/ws?gameId={}&clientKey={}&at={}&luau={luau_version}",
            percent_encode(&seek.game_id),
            percent_encode(client_key),
            percent_encode(access_token)
        ))
    }
}

/// Flow 1 response: `{accessToken, refreshToken, frvrId}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: String,
    pub frvr_id: String,
}

impl AuthSession {
    pub fn parse_json(json: &str) -> Result<Self, String> {
        let access_token = extract_json_str(json, "accessToken")
            .ok_or_else(|| "missing accessToken in /v1/auth/login response".to_string())?;
        let refresh_token = extract_json_str(json, "refreshToken")
            .ok_or_else(|| "missing refreshToken in /v1/auth/login response".to_string())?;
        let frvr_id = extract_json_str(json, "frvrId")
            .ok_or_else(|| "missing frvrId in /v1/auth/login response".to_string())?;
        Ok(Self {
            access_token,
            refresh_token,
            frvr_id,
        })
    }
}

/// Flow 2 response: 3-part `<unix_ts>:<16-char-nonce>:<44-char-base64-sig>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationToken {
    pub raw: String,
    pub unix_ts: u64,
    pub nonce: String,
    pub signature_b64: String,
}

impl ValidationToken {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        let parts: Vec<&str> = trimmed.split(':').collect();
        if parts.len() != 3 {
            return Err(format!(
                "expected 3 colon-separated parts in validationToken, got {}",
                parts.len()
            ));
        }
        let unix_ts = parts[0]
            .parse::<u64>()
            .map_err(|_| format!("invalid unix timestamp in validationToken: {}", parts[0]))?;
        let nonce = parts[1].to_string();
        if nonce.len() != 16 {
            return Err(format!(
                "expected 16-char nonce in validationToken, got {} chars",
                nonce.len()
            ));
        }
        let signature_b64 = parts[2].to_string();
        if signature_b64.len() != 44 {
            return Err(format!(
                "expected 44-char base64 signature in validationToken, got {} chars",
                signature_b64.len()
            ));
        }
        Ok(Self {
            raw: trimmed.to_string(),
            unix_ts,
            nonce,
            signature_b64,
        })
    }
}

/// Flow 3 response: region -> `host:port` entries parsed from `/ping-list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PingList {
    pub regions: Vec<(String, String)>,
}

impl PingList {
    pub fn parse_json(json: &str) -> Result<Self, String> {
        let trimmed = json.trim();
        let inner = trimmed
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
            .ok_or_else(|| "expected JSON object in /ping-list response".to_string())?;
        let mut regions = Vec::new();
        for entry in inner.split(',') {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            if let Some((k, v)) = entry.split_once(':') {
                let key = unquote(k.trim())
                    .ok_or_else(|| format!("bad region key in /ping-list: {k}"))?;
                let val = unquote(v.trim())
                    .ok_or_else(|| format!("bad region host in /ping-list: {v}"))?;
                regions.push((key, val));
            }
        }
        if regions.is_empty() {
            return Err("empty /ping-list response".to_string());
        }
        Ok(Self { regions })
    }
}

fn unquote(s: &str) -> Option<String> {
    let s = s.strip_prefix('"')?.strip_suffix('"')?;
    Some(s.to_string())
}

fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => {
                if let Some(esc) = chars.next() {
                    out.push(esc);
                }
            }
            other => out.push(other),
        }
    }
    None
}
