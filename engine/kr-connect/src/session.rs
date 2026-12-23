//! Matchmaker client, auth lookup helper, and in-match session state machine
//! ported from `kr-net` IDA bodies (`0x6c87d0`, `0x61d710`, `0x8407b0`, `0xb228e0`).

use crate::protocol::{decode_js_value, encode_js_value, JsValue};
use crate::transport::{
    NoTlsConnector, TlsConnector, TransportError, WsCloseCode, WsFrame, WsOpcode, WsStream,
};
use std::time::Duration;

/// Production matchmaker base URL from `krunker-linux` ELF offset `0x24bc224` / `0x28997d8`.
pub const DEFAULT_MATCHMAKER_URL: &str = "https://matchmaker.krunker.io";
/// Beta matchmaker base URL from `krunker-linux` ELF offset `0x24bc1e8` / `0x289990f`.
pub const BETA_MATCHMAKER_URL: &str = "https://matchmaker.beta.krunker.io";
/// Shipped matchmaker protocol version string from ELF offset `0x24bc296`.
pub const DEFAULT_CLIENT_VERSION: &str = "4.0.6";

/// Matchmaker `/seek-game` request parameters recovered from `0x8407b0`
/// (`crates/kr-net/src/client_manager.rs:228`) and `kr_net::client_manager` rodata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchmakerRequest {
    pub base_url: String,
    pub hostname: String,
    pub region: Option<String>,
    pub auto_change_game: bool,
    pub validation_token: Option<String>,
    pub exclude_game: Option<String>,
    pub data_query: Option<String>,
    pub captcha_token: Option<String>,
    pub client_key: Option<String>,
    pub client_uid: Option<String>,
    pub version: String,
}

impl Default for MatchmakerRequest {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_MATCHMAKER_URL.to_string(),
            hostname: "krunker.io".to_string(),
            region: None,
            auto_change_game: false,
            validation_token: None,
            exclude_game: None,
            data_query: None,
            captcha_token: None,
            client_key: None,
            client_uid: None,
            version: DEFAULT_CLIENT_VERSION.to_string(),
        }
    }
}

impl MatchmakerRequest {
    // IDA 0x8407b0
    // C: sub_8407B0 builds `key=val&...` query string via sub_B4C9F0 URL encoder
    pub fn build_seek_url(&self) -> String {
        let base = self.base_url.trim_end_matches('/');
        let mut pairs: Vec<(&str, String)> = Vec::new();
        pairs.push(("hostname", self.hostname.clone()));
        pairs.push(("version", self.version.clone()));
        if let Some(ref r) = self.region {
            pairs.push(("region", r.clone()));
        }
        if self.auto_change_game {
            pairs.push(("autoChangeGame", "true".to_string()));
        }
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

        let mut query = String::new();
        for (i, (k, v)) in pairs.iter().enumerate() {
            if i > 0 {
                query.push('&');
            }
            query.push_str(&percent_encode(k));
            query.push('=');
            query.push_str(&percent_encode(v));
        }
        format!("{base}/seek-game?{query}")
    }
}

/// Auth username lookup POST request recovered from `0x6c87d0`
/// (`crates/kr-net/src/client_manager.rs:426`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthLookupRequest {
    pub api_base: String,
    pub username: String,
}

impl AuthLookupRequest {
    // IDA 0x6c87d0
    // C: trims trailing '/' (byte 47), sets Content-Type: application/json, body {"username": ...}
    pub fn build_http_request(&self) -> (String, Vec<(&'static str, &'static str)>, String) {
        let base = self.api_base.trim_end_matches('/');
        let url = format!("{base}/auth/lookup");
        let headers = vec![("Content-Type", "application/json")];
        let escaped = self.username.replace('\\', "\\\\").replace('"', "\\\"");
        let body = format!("{{\"username\":\"{escaped}\"}}");
        (url, headers, body)
    }
}

/// 6-field `SeekResponse` returned by `/seek-game`
/// (`crates/kr-net/src/match_service.rs:193`, `IDA 0x61d710`, ELF `struct SeekResponse with 6 elements`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeekResponse {
    pub host: String,
    pub port: Option<u16>,
    pub game_id: String,
    pub region: String,
    pub client_id: Option<String>,
    pub auth_token: Option<String>,
}

impl SeekResponse {
    /// Build the real WebSocket URL (`wss://<host>[:<port>]/ws?gameId=<id>[&at=<token>]`).
    // IDA 0x61d710 + IDA 0xb228e0
    pub fn ws_url(&self) -> String {
        let (scheme, authority) = if let Some(rest) = self.host.strip_prefix("ws://") {
            ("ws", rest.trim_end_matches('/'))
        } else if let Some(rest) = self.host.strip_prefix("wss://") {
            ("wss", rest.trim_end_matches('/'))
        } else if self.host.starts_with("127.0.0.1") || self.host.starts_with("localhost") {
            ("ws", self.host.trim_end_matches('/'))
        } else {
            ("wss", self.host.trim_end_matches('/'))
        };

        let host_port = match self.port {
            Some(p) if !authority.contains(':') => format!("{authority}:{p}"),
            _ => authority.to_string(),
        };

        let mut url = format!(
            "{scheme}://{host_port}/ws?gameId={}",
            percent_encode(&self.game_id)
        );
        if let Some(ref at) = self.auth_token {
            url.push_str("&at=");
            url.push_str(&percent_encode(at));
        }
        url
    }

    /// Minimal std-only parser for flat JSON `/seek-game` responses.
    pub fn parse_json(json: &str) -> Result<Self, String> {
        let host = extract_json_str(json, "host")
            .ok_or_else(|| "missing host in SeekResponse".to_string())?;
        let game_id = extract_json_str(json, "gameId")
            .or_else(|| extract_json_str(json, "game_id"))
            .ok_or_else(|| "missing gameId in SeekResponse".to_string())?;
        let region = extract_json_str(json, "region").unwrap_or_default();
        let port = extract_json_u16(json, "port");
        let client_id = extract_json_str(json, "clientId");
        let auth_token = extract_json_str(json, "at").or_else(|| extract_json_str(json, "token"));
        Ok(Self {
            host,
            port,
            game_id,
            region,
            client_id,
            auth_token,
        })
    }
}

/// High-level match session lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Disconnected,
    Connected,
    InMatch,
}

/// Decoded Krunker wire packet event.
#[derive(Debug, Clone, PartialEq)]
pub enum MatchEvent {
    /// Server ping (`["pi"]`); client must reply with `["po"]`.
    Ping,
    /// Server pong (`["po"]`).
    Pong,
    /// Server load / init (`["load", ...]` or `["init", ...]`).
    Init(Vec<JsValue>),
    /// World state sync (`["0", ...]`).
    StateSync(Vec<JsValue>),
    /// Shot / weapon fire (`["s", ...]` or `["sh", ...]`).
    Shot(Vec<JsValue>),
    /// Kill event (`["k", ...]`).
    Kill(Vec<JsValue>),
    /// Chat message (`["ch", ...]`).
    Chat(Vec<JsValue>),
    /// Server closed the WebSocket.
    Closed(WsCloseCode),
    /// Any other MessagePack array or value.
    Raw(JsValue),
}

/// Live game session speaking MessagePack-over-WebSocket.
pub struct GameSession {
    stream: WsStream,
    state: SessionState,
    pub game_id: String,
    pub input_seq: u32,
}

impl GameSession {
    /// Connect to a game server described by [`SeekResponse`] using a custom [`TlsConnector`].
    pub fn connect_with_tls(
        seek: &SeekResponse,
        tls: &dyn TlsConnector,
        timeout: Option<Duration>,
    ) -> Result<Self, TransportError> {
        let url = seek.ws_url();
        let stream = WsStream::connect_with_tls(&url, "KrunkerNative/10.0.11", tls, timeout)?;
        Ok(Self {
            stream,
            state: SessionState::Connected,
            game_id: seek.game_id.clone(),
            input_seq: 0,
        })
    }

    /// Connect to a plaintext `ws://` game server (local dev or loopback test).
    pub fn connect_plain(
        seek: &SeekResponse,
        timeout: Option<Duration>,
    ) -> Result<Self, TransportError> {
        Self::connect_with_tls(seek, &NoTlsConnector, timeout)
    }

    pub fn state(&self) -> SessionState {
        self.state
    }

    /// Send a MessagePack-encoded [`JsValue`] as a binary WebSocket frame.
    pub fn send_packet(&mut self, value: &JsValue) -> Result<(), TransportError> {
        let mut payload = Vec::new();
        encode_js_value(value, &mut payload);
        self.stream.write_frame(&WsFrame::binary(payload))
    }

    /// Send the initial match-join (`["etr", game_id, class_idx, player_name]`) packet.
    pub fn send_join(
        &mut self,
        class_idx: i64,
        player_name: &str,
    ) -> Result<(), TransportError> {
        let pkt = JsValue::Array(vec![
            JsValue::Str("etr".to_string()),
            JsValue::Str(self.game_id.clone()),
            JsValue::Int(class_idx as i128),
            JsValue::Str(player_name.to_string()),
        ]);
        self.send_packet(&pkt)?;
        self.state = SessionState::InMatch;
        Ok(())
    }

    /// Send a heartbeat reply (`["po"]`).
    pub fn send_pong(&mut self) -> Result<(), TransportError> {
        self.send_packet(&JsValue::Array(vec![JsValue::Str("po".to_string())]))
    }

    /// Send a client input / state-sync tick (`["i", seq, move_dir, yaw, pitch, buttons]`).
    pub fn send_input_tick(
        &mut self,
        move_dir: i64,
        yaw: f32,
        pitch: f32,
        buttons: i64,
    ) -> Result<(), TransportError> {
        self.input_seq = self.input_seq.wrapping_add(1);
        let pkt = JsValue::Array(vec![
            JsValue::Str("i".to_string()),
            JsValue::Int(self.input_seq as i128),
            JsValue::Int(move_dir as i128),
            JsValue::F32(yaw),
            JsValue::F32(pitch),
            JsValue::Int(buttons as i128),
        ]);
        self.send_packet(&pkt)
    }

    /// Send a weapon shot packet (`["s", seq, weapon_idx, yaw, pitch]`).
    pub fn send_shot(
        &mut self,
        weapon_idx: i64,
        yaw: f32,
        pitch: f32,
    ) -> Result<(), TransportError> {
        let pkt = JsValue::Array(vec![
            JsValue::Str("s".to_string()),
            JsValue::Int(self.input_seq as i128),
            JsValue::Int(weapon_idx as i128),
            JsValue::F32(yaw),
            JsValue::F32(pitch),
        ]);
        self.send_packet(&pkt)
    }

    /// Send a chat message packet (`["ch", text]`).
    pub fn send_chat(&mut self, text: &str) -> Result<(), TransportError> {
        let pkt = JsValue::Array(vec![
            JsValue::Str("ch".to_string()),
            JsValue::Str(text.to_string()),
        ]);
        self.send_packet(&pkt)
    }

    /// Poll one incoming frame and decode it into a [`MatchEvent`].
    /// Automatically replies with `["po"]` when `["pi"]` is received.
    pub fn recv_event(&mut self) -> Result<MatchEvent, TransportError> {
        let frame = self.stream.read_frame()?;
        match frame.opcode {
            WsOpcode::Close => {
                self.state = SessionState::Disconnected;
                let code = frame.close_code().unwrap_or(WsCloseCode::ABNORMAL_CLOSURE);
                Ok(MatchEvent::Closed(code))
            }
            WsOpcode::Ping => Ok(MatchEvent::Ping),
            WsOpcode::Pong => Ok(MatchEvent::Pong),
            WsOpcode::Binary | WsOpcode::Text | WsOpcode::Continuation => {
                if let Ok(text) = std::str::from_utf8(&frame.payload) {
                    if text.contains("Connection Banned 0x3") || text.contains("000009") {
                        self.state = SessionState::Disconnected;
                        return Err(TransportError::BannedDatacenterEgress {
                            reason: text.to_string(),
                            code: "000009".to_string(),
                        });
                    }
                }
                let val = decode_js_value(&frame.payload);
                if let JsValue::Array(ref elems) = val {
                    if elems.iter().any(|e| {
                        e.as_str().is_some_and(|s| {
                            s.contains("Connection Banned 0x3") || s.contains("000009")
                        })
                    }) {
                        self.state = SessionState::Disconnected;
                        return Err(TransportError::BannedDatacenterEgress {
                            reason: "Connection Banned 0x3".to_string(),
                            code: "000009".to_string(),
                        });
                    }
                    if let Some(JsValue::Str(tag)) = elems.first() {
                        match tag.as_str() {
                            "pi" => {
                                let _ = self.send_pong();
                                return Ok(MatchEvent::Ping);
                            }
                            "po" => return Ok(MatchEvent::Pong),
                            "load" | "init" => {
                                self.state = SessionState::InMatch;
                                return Ok(MatchEvent::Init(elems[1..].to_vec()));
                            }
                            "0" => return Ok(MatchEvent::StateSync(elems[1..].to_vec())),
                            "s" | "sh" => return Ok(MatchEvent::Shot(elems[1..].to_vec())),
                            "k" => return Ok(MatchEvent::Kill(elems[1..].to_vec())),
                            "ch" => return Ok(MatchEvent::Chat(elems[1..].to_vec())),
                            _ => {}
                        }
                    }
                }
                Ok(MatchEvent::Raw(val))
            }
        }
    }

    pub fn disconnect(&mut self) -> Result<(), TransportError> {
        self.state = SessionState::Disconnected;
        self.stream.close(WsCloseCode::NORMAL, "client disconnect")
    }
}

pub(crate) fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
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

fn extract_json_u16(json: &str, key: &str) -> Option<u16> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u16>().ok()
}
