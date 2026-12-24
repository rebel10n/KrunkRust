// Clean-room matchmaker HTTP client and non-blocking WebSocket transport for kr-net.

use std::fmt;
#[cfg(not(target_arch = "wasm32"))]
use std::io::ErrorKind;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::thread::{self, JoinHandle};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use kr_protocol::wire::{decode_server_packet, encode_client_packet};
use kr_protocol::wire::{ClientPacket, ServerPacket, WireError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(not(target_arch = "wasm32"))]
use tungstenite::stream::MaybeTlsStream;
#[cfg(not(target_arch = "wasm32"))]
use tungstenite::Message;

/// Errors returned by matchmaker HTTP calls and WebSocket transport operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetError {
    Http(String),
    Json(String),
    InvalidResponse(String),
    WebSocket(String),
    Protocol(WireError),
    Disconnected,
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetError::Http(msg) => write!(f, "http error: {msg}"),
            NetError::Json(msg) => write!(f, "json error: {msg}"),
            NetError::InvalidResponse(msg) => write!(f, "invalid matchmaker response: {msg}"),
            NetError::WebSocket(msg) => write!(f, "websocket error: {msg}"),
            NetError::Protocol(err) => write!(f, "protocol error: {err}"),
            NetError::Disconnected => write!(f, "network client is disconnected"),
        }
    }
}

impl std::error::Error for NetError {}

impl From<WireError> for NetError {
    fn from(value: WireError) -> Self {
        NetError::Protocol(value)
    }
}

/// Configuration for querying the Krunker matchmaker `/seek-game` endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchmakerConfig {
    pub base_url: String,
    pub region: Option<String>,
    pub game_id: Option<String>,
    /// Optional official map index or slug hint sent as `map=` on `/seek-game`.
    /// `None` (or `"burg"` / `"0"`) lets the server use its default (Burg).
    pub map: Option<String>,
}

impl Default for MatchmakerConfig {
    fn default() -> Self {
        Self {
            base_url: "https://matchmaker.krunker.io".to_string(),
            region: None,
            game_id: None,
            map: None,
        }
    }
}

/// Parsed matchmaker game assignment returned by `/seek-game`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeekGameResponse {
    pub host: String,
    pub port: u16,
    pub game_id: String,
    pub region: String,
    pub map: Option<String>,
    pub mode: Option<String>,
}

impl SeekGameResponse {
    /// Build a WebSocket URL for connecting to the assigned game server.
    pub fn ws_url(&self) -> String {
        self.ws_url_with_token(None)
    }

    /// Build a WebSocket URL that carries the account access token as `at=`.
    ///
    /// The server reads the account identity out of that token, so a client that
    /// reconnects with the same token resumes the player slot it left instead of
    /// spawning a fresh player.
    pub fn ws_url_with_token(&self, access_token: Option<&str>) -> String {
        let base = self.ws_url_base();
        match access_token {
            Some(tok) if !tok.is_empty() => {
                let sep = if base.contains('?') { '&' } else { '?' };
                format!("{base}{sep}at={tok}")
            }
            _ => base,
        }
    }

    fn is_non_burg_hint(map: &str) -> bool {
        let m = map.trim().to_ascii_lowercase();
        !m.is_empty() && m != "burg" && m != "0"
    }

    fn ws_url_base(&self) -> String {
        let mut url = if self.host.starts_with("ws://") || self.host.starts_with("wss://") {
            if self.game_id.is_empty() || self.host.contains("gameId=") {
                self.host.clone()
            } else {
                let sep = if self.host.contains('?') { '&' } else { '?' };
                format!("{}{sep}gameId={}", self.host, self.game_id)
            }
        } else {
            let is_local = self.host == "localhost"
                || self.host == "127.0.0.1"
                || self.host == "::1"
                || self.host == "[::1]";
            let scheme = if is_local { "ws" } else { "wss" };

            let omit_port = self.port == 0
                || (scheme == "wss" && self.port == 443)
                || (scheme == "ws" && self.port == 80);

            let authority = if omit_port {
                self.host.clone()
            } else {
                format!("{}:{}", self.host, self.port)
            };

            if self.game_id.is_empty() {
                format!("{scheme}://{authority}/ws")
            } else {
                format!("{scheme}://{authority}/ws?gameId={}", self.game_id)
            }
        };

        if let Some(ref map) = self.map {
            if Self::is_non_burg_hint(map) && !url.contains("map=") && !url.contains("mapIndex=") {
                let sep = if url.contains('?') { '&' } else { '?' };
                url.push_str(&format!("{sep}map={}", map.trim()));
            }
        }
        url
    }
}

fn json_str<'a>(obj: &'a serde_json::Map<String, Value>, keys: &[&str]) -> Option<&'a str> {
    for key in keys {
        if let Some(s) = obj.get(*key).and_then(Value::as_str) {
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

fn json_port(obj: &serde_json::Map<String, Value>) -> Option<u16> {
    let val = obj.get("port")?;
    if let Some(n) = val.as_u64() {
        return u16::try_from(n).ok();
    }
    if let Some(s) = val.as_str() {
        return s.parse::<u16>().ok();
    }
    None
}

fn parse_game_object(
    obj: &serde_json::Map<String, Value>,
    fallback_game_id: Option<&str>,
) -> Result<SeekGameResponse, NetError> {
    let host = json_str(obj, &["host", "ip", "server", "address"])
        .ok_or_else(|| NetError::InvalidResponse("missing host field".to_string()))?
        .to_string();

    let game_id = json_str(obj, &["gameId", "game_id", "id"])
        .or(fallback_game_id)
        .ok_or_else(|| NetError::InvalidResponse("missing gameId field".to_string()))?
        .to_string();

    let region = json_str(obj, &["region", "reg"])
        .map(str::to_string)
        .or_else(|| game_id.split(':').next().map(str::to_string))
        .unwrap_or_default();

    let port = json_port(obj).unwrap_or(443);

    let map = json_str(obj, &["map", "mapName", "m"]).map(str::to_string);
    let mode = json_str(obj, &["mode", "gameMode", "g"]).map(str::to_string);

    Ok(SeekGameResponse {
        host,
        port,
        game_id,
        region,
        map,
        mode,
    })
}

/// Parse a matchmaker `/seek-game` JSON payload.
///
/// Accepts flat `{ host, port, gameId, region, ... }` payloads as well as nested
/// `{ games: [ { ... } ] }`, `{ games: { "<gameId>": { ... } } }`, or `{ game: { ... } }` shapes.
pub fn parse_seek_game_response(json: &str) -> Result<SeekGameResponse, NetError> {
    let root: Value =
        serde_json::from_str(json).map_err(|e| NetError::Json(e.to_string()))?;

    let obj = root
        .as_object()
        .ok_or_else(|| NetError::InvalidResponse("expected JSON object".to_string()))?;

    if json_str(obj, &["host", "ip", "server", "address"]).is_some() {
        return parse_game_object(obj, None);
    }

    if let Some(game_obj) = obj.get("game").and_then(Value::as_object) {
        return parse_game_object(game_obj, None);
    }

    if let Some(games) = obj.get("games") {
        if let Some(arr) = games.as_array() {
            for item in arr {
                if let Some(item_obj) = item.as_object() {
                    if let Ok(resp) = parse_game_object(item_obj, None) {
                        return Ok(resp);
                    }
                }
            }
            return Err(NetError::InvalidResponse(
                "games array contained no valid game entry".to_string(),
            ));
        }
        if let Some(map) = games.as_object() {
            for (key, val) in map {
                if let Some(item_obj) = val.as_object() {
                    if let Ok(resp) = parse_game_object(item_obj, Some(key.as_str())) {
                        return Ok(resp);
                    }
                }
            }
            return Err(NetError::InvalidResponse(
                "games object contained no valid game entry".to_string(),
            ));
        }
    }

    Err(NetError::InvalidResponse(
        "response missing host or games payload".to_string(),
    ))
}

/// Query the matchmaker `/seek-game` HTTP endpoint with a short timeout.
#[cfg(not(target_arch = "wasm32"))]
pub fn seek_game(cfg: &MatchmakerConfig) -> Result<SeekGameResponse, NetError> {
    let base = cfg.base_url.trim_end_matches('/');
    let url = format!("{base}/seek-game");

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(3))
        .timeout_read(Duration::from_secs(5))
        .timeout_write(Duration::from_secs(5))
        .build();

    let mut req = agent.get(&url);
    if let Some(region) = &cfg.region {
        req = req.query("region", region);
    }
    if let Some(game_id) = &cfg.game_id {
        req = req.query("gameId", game_id);
    }
    if let Some(map) = &cfg.map {
        if SeekGameResponse::is_non_burg_hint(map) {
            req = req.query("map", map.trim());
        }
    }

    let resp = req.call().map_err(|e| NetError::Http(e.to_string()))?;
    let body = resp
        .into_string()
        .map_err(|e| NetError::Http(e.to_string()))?;
    parse_seek_game_response(&body)
}

/// Query the matchmaker `/seek-game` HTTP endpoint (unavailable on `wasm32` without JS fetch bridge).
#[cfg(target_arch = "wasm32")]
pub fn seek_game(_cfg: &MatchmakerConfig) -> Result<SeekGameResponse, NetError> {
    Err(NetError::Http(
        "native HTTP client is unavailable on wasm32".to_string(),
    ))
}

/// The credentials returned by a login round trip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginCredentials {
    pub frvr_id: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
}

/// Log in and return the account credentials.
///
/// `known_frvr_id` is the identity the client already holds. When it is `Some`, the
/// request carries it and the server reuses the same account, so the login costs one
/// round trip instead of a fresh registration.
#[cfg(not(target_arch = "wasm32"))]
pub fn login(base_url: &str, known_frvr_id: Option<&str>) -> Result<LoginCredentials, NetError> {
    let base = base_url.trim_end_matches('/');
    let url = format!("{base}/v1/auth/login");

    let body = match known_frvr_id {
        Some(id) if !id.is_empty() => format!(r#"{{"platform":"anonymous","frvrId":"{id}"}}"#),
        _ => r#"{"platform":"anonymous"}"#.to_string(),
    };

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(3))
        .timeout_read(Duration::from_secs(5))
        .timeout_write(Duration::from_secs(5))
        .build();

    let resp = agent
        .post(&url)
        .set("Content-Type", "application/json")
        .send_string(&body)
        .map_err(|e| NetError::Http(e.to_string()))?;
    let text = resp
        .into_string()
        .map_err(|e| NetError::Http(e.to_string()))?;
    parse_login_response(&text)
}

/// Log in and return the account credentials (unavailable on `wasm32` without JS fetch bridge).
#[cfg(target_arch = "wasm32")]
pub fn login(_base_url: &str, _known_frvr_id: Option<&str>) -> Result<LoginCredentials, NetError> {
    Err(NetError::Http(
        "native HTTP client is unavailable on wasm32".to_string(),
    ))
}

/// Parse a login response body into credentials.
pub fn parse_login_response(body: &str) -> Result<LoginCredentials, NetError> {
    let value: Value = serde_json::from_str(body).map_err(|e| NetError::Json(e.to_string()))?;
    let obj = value
        .as_object()
        .ok_or_else(|| NetError::InvalidResponse("login response is not an object".to_string()))?;
    let access_token = json_str(obj, &["accessToken", "access_token"])
        .ok_or_else(|| NetError::InvalidResponse("login response missing accessToken".to_string()))?
        .to_string();
    let frvr_id = json_str(obj, &["frvrId", "frvr_id"]).unwrap_or_default().to_string();
    let refresh_token = json_str(obj, &["refreshToken", "refresh_token"]).map(str::to_string);
    Ok(LoginCredentials {
        frvr_id,
        access_token,
        refresh_token,
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn set_stream_nonblocking(stream: &mut MaybeTlsStream<std::net::TcpStream>) -> std::io::Result<()> {
    match stream {
        MaybeTlsStream::Plain(tcp) => tcp.set_nonblocking(true),
        MaybeTlsStream::Rustls(tls) => tls.get_mut().set_nonblocking(true),
        _ => Ok(()),
    }
}

/// Non-blocking WebSocket client backed by a dedicated background thread and `mpsc` channels.
pub struct NetClient {
    tx_out: Option<mpsc::Sender<ClientPacket>>,
    rx_in: mpsc::Receiver<ServerPacket>,
    connected: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    last_error: Arc<Mutex<Option<String>>>,
    #[cfg(not(target_arch = "wasm32"))]
    worker: Option<JoinHandle<()>>,
}

impl NetClient {
    /// Start connecting to `url` on a background thread.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn connect(url: impl Into<String>) -> Self {
        let url = url.into();
        let (tx_out, rx_out) = mpsc::channel::<ClientPacket>();
        let (tx_in, rx_in) = mpsc::channel::<ServerPacket>();
        let connected = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let last_error = Arc::new(Mutex::new(None));

        let connected_bg = Arc::clone(&connected);
        let stop_bg = Arc::clone(&stop);
        let last_error_bg = Arc::clone(&last_error);

        let worker = thread::spawn(move || {
            run_ws_worker(url, rx_out, tx_in, connected_bg, stop_bg, last_error_bg);
        });

        Self {
            tx_out: Some(tx_out),
            rx_in,
            connected,
            stop,
            last_error,
            worker: Some(worker),
        }
    }

    /// On `wasm32`, the native `tungstenite` background-thread client is unavailable.
    #[cfg(target_arch = "wasm32")]
    pub fn connect(_url: impl Into<String>) -> Self {
        let (_tx_in, rx_in) = mpsc::channel::<ServerPacket>();
        Self {
            tx_out: None,
            rx_in,
            connected: Arc::new(AtomicBool::new(false)),
            stop: Arc::new(AtomicBool::new(true)),
            last_error: Arc::new(Mutex::new(Some(
                "native WebSocket client is unavailable on wasm32".to_string(),
            ))),
        }
    }

    /// Connect using a parsed `SeekGameResponse`.
    pub fn connect_seek_response(resp: &SeekGameResponse) -> Self {
        Self::connect(resp.ws_url())
    }

    /// Connect using a parsed `SeekGameResponse` and an account access token.
    ///
    /// The token rides in the `at=` query parameter, which is how the server learns the
    /// account identity and can resume a previous player slot for this client.
    pub fn connect_seek_response_with_token(resp: &SeekGameResponse, access_token: Option<&str>) -> Self {
        Self::connect(resp.ws_url_with_token(access_token))
    }

    /// Queue a `ClientPacket` for transmission on the background thread.
    pub fn send(&self, packet: ClientPacket) -> Result<(), NetError> {
        let tx = self.tx_out.as_ref().ok_or(NetError::Disconnected)?;
        tx.send(packet).map_err(|_| NetError::Disconnected)
    }

    /// Drain all `ServerPacket`s received so far without blocking.
    pub fn poll_packets(&self) -> Vec<ServerPacket> {
        let mut out = Vec::new();
        while let Ok(pkt) = self.rx_in.try_recv() {
            out.push(pkt);
        }
        out
    }

    /// Returns true while the WebSocket connection is established and active.
    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Acquire)
    }

    /// Returns the most recent transport or protocol error, if any.
    pub fn last_error(&self) -> Option<String> {
        self.last_error
            .lock()
            .ok()
            .and_then(|guard| guard.clone())
    }

    /// Signal the background thread to close the connection and wait for it to finish.
    pub fn disconnect(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.tx_out.take();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        self.connected.store(false, Ordering::Release);
    }
}

impl Drop for NetClient {
    fn drop(&mut self) {
        self.disconnect();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn record_error(slot: &Arc<Mutex<Option<String>>>, msg: String) {
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(msg);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn run_ws_worker(
    url: String,
    rx_out: mpsc::Receiver<ClientPacket>,
    tx_in: mpsc::Sender<ServerPacket>,
    connected: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    last_error: Arc<Mutex<Option<String>>>,
) {
    let mut socket = match tungstenite::connect(url.as_str()) {
        Ok((ws, _resp)) => ws,
        Err(err) => {
            record_error(&last_error, err.to_string());
            connected.store(false, Ordering::Release);
            return;
        }
    };

    if let Err(err) = set_stream_nonblocking(socket.get_mut()) {
        record_error(&last_error, err.to_string());
    }
    connected.store(true, Ordering::Release);

    while !stop.load(Ordering::Acquire) {
        let mut did_work = false;

        loop {
            match rx_out.try_recv() {
                Ok(pkt) => {
                    did_work = true;
                    match encode_client_packet(&pkt) {
                        Ok(bytes) => {
                            if let Err(err) = socket.send(Message::Binary(bytes)) {
                                record_error(&last_error, err.to_string());
                                connected.store(false, Ordering::Release);
                                return;
                            }
                        }
                        Err(err) => {
                            record_error(&last_error, err.to_string());
                        }
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    stop.store(true, Ordering::Release);
                    break;
                }
            }
        }

        if stop.load(Ordering::Acquire) {
            break;
        }

        match socket.read() {
            Ok(Message::Binary(data)) => {
                did_work = true;
                match decode_server_packet(&data) {
                    Ok(pkt) => {
                        if tx_in.send(pkt).is_err() {
                            break;
                        }
                    }
                    Err(err) => {
                        record_error(&last_error, err.to_string());
                    }
                }
            }
            Ok(Message::Ping(payload)) => {
                did_work = true;
                let _ = socket.send(Message::Pong(payload));
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {
                did_work = true;
            }
            Err(tungstenite::Error::Io(ref io_err))
                if io_err.kind() == ErrorKind::WouldBlock
                    || io_err.kind() == ErrorKind::TimedOut => {}
            Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed) => {
                break;
            }
            Err(err) => {
                record_error(&last_error, err.to_string());
                break;
            }
        }

        if !did_work {
            thread::sleep(Duration::from_millis(5));
        }
    }

    let _ = socket.close(None);
    connected.store(false, Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn parse_flat_seek_game_response() {
        let raw = r#"{
            "host": "fra-01.krunker.io",
            "port": 443,
            "gameId": "FRA:ab12c",
            "region": "FRA",
            "map": "Burg",
            "mode": "FFA"
        }"#;
        let parsed = parse_seek_game_response(raw).expect("parse flat response");
        assert_eq!(parsed.host, "fra-01.krunker.io");
        assert_eq!(parsed.port, 443);
        assert_eq!(parsed.game_id, "FRA:ab12c");
        assert_eq!(parsed.region, "FRA");
        assert_eq!(parsed.map.as_deref(), Some("Burg"));
        assert_eq!(parsed.mode.as_deref(), Some("FFA"));
        assert_eq!(parsed.ws_url(), "wss://fra-01.krunker.io/ws?gameId=FRA:ab12c");
    }

    #[test]
    fn parse_nested_games_array_response() {
        let raw = r#"{
            "games": [
                {
                    "host": "127.0.0.1",
                    "port": 5082,
                    "game_id": "LOCAL:test1",
                    "region": "LOCAL",
                    "mapName": "Littletown",
                    "gameMode": "TDM"
                }
            ]
        }"#;
        let parsed = parse_seek_game_response(raw).expect("parse games array");
        assert_eq!(parsed.host, "127.0.0.1");
        assert_eq!(parsed.port, 5082);
        assert_eq!(parsed.game_id, "LOCAL:test1");
        assert_eq!(parsed.map.as_deref(), Some("Littletown"));
        assert_eq!(parsed.mode.as_deref(), Some("TDM"));
        assert_eq!(
            parsed.ws_url(),
            "ws://127.0.0.1:5082/ws?gameId=LOCAL:test1&map=Littletown"
        );
    }

    #[test]
    fn parse_nested_games_object_response() {
        let raw = r#"{
            "games": {
                "MIA:xyz99": {
                    "ip": "mia-02.krunker.io",
                    "port": "8443"
                }
            }
        }"#;
        let parsed = parse_seek_game_response(raw).expect("parse games object");
        assert_eq!(parsed.host, "mia-02.krunker.io");
        assert_eq!(parsed.port, 8443);
        assert_eq!(parsed.game_id, "MIA:xyz99");
        assert_eq!(parsed.region, "MIA");
        assert_eq!(
            parsed.ws_url(),
            "wss://mia-02.krunker.io:8443/ws?gameId=MIA:xyz99"
        );
    }

    #[test]
    fn parse_seek_game_response_errors() {
        assert!(matches!(
            parse_seek_game_response("not json"),
            Err(NetError::Json(_))
        ));
        assert!(matches!(
            parse_seek_game_response(r#"{"games": []}"#),
            Err(NetError::InvalidResponse(_))
        ));
        assert!(matches!(
            parse_seek_game_response(r#"{"region": "FRA"}"#),
            Err(NetError::InvalidResponse(_))
        ));
    }

    #[test]
    fn net_client_unreachable_fails_gracefully() {
        // Bind an ephemeral loopback port and drop the listener immediately so nothing listens.
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
        let port = listener.local_addr().expect("local addr").port();
        drop(listener);

        let mut client = NetClient::connect(format!("ws://127.0.0.1:{port}/ws"));

        // Wait up to 2 seconds for the background connect attempt to record an error.
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while client.last_error().is_none() && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }

        assert!(!client.is_connected());
        assert!(client.last_error().is_some());
        assert!(client.poll_packets().is_empty());
        client.disconnect();
    }

    #[test]
    fn seek_game_sends_map_hint_and_ws_url_honors_non_burg_map() {
        use std::io::{Read, Write};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock matchmaker");
        let port = listener.local_addr().expect("mock addr").port();

        let server = thread::spawn(move || {
            let mut req_lines = Vec::new();
            for _ in 0..3 {
                let (mut stream, _) = listener.accept().expect("accept");
                let mut buf = [0u8; 1024];
                let n = stream.read(&mut buf).expect("read request");
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("").to_string();
                let body = if first_line.contains("map=2") {
                    r#"{"host":"127.0.0.1","port":5082,"gameId":"T:sand","region":"T","map":"2"}"#
                } else {
                    r#"{"host":"127.0.0.1","port":5082,"gameId":"T:burg","region":"T","map":"0"}"#
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(resp.as_bytes()).expect("write response");
                req_lines.push(first_line);
            }
            req_lines
        });

        let base = format!("http://127.0.0.1:{port}");
        let sand = seek_game(&MatchmakerConfig {
            base_url: base.clone(),
            region: Some("sss".to_string()),
            game_id: Some("T:sand".to_string()),
            map: Some("2".to_string()),
        })
        .expect("seek sandstorm");
        assert_eq!(sand.map.as_deref(), Some("2"));
        assert_eq!(sand.ws_url(), "ws://127.0.0.1:5082/ws?gameId=T:sand&map=2");
        assert_eq!(
            sand.ws_url_with_token(Some("tok")),
            "ws://127.0.0.1:5082/ws?gameId=T:sand&map=2&at=tok"
        );

        let burg_name = seek_game(&MatchmakerConfig {
            base_url: base.clone(),
            region: None,
            game_id: None,
            map: Some("burg".to_string()),
        })
        .expect("seek burg name");
        assert_eq!(burg_name.ws_url(), "ws://127.0.0.1:5082/ws?gameId=T:burg");

        let burg_zero = seek_game(&MatchmakerConfig {
            base_url: base,
            region: None,
            game_id: None,
            map: Some("0".to_string()),
        })
        .expect("seek burg zero");
        assert_eq!(burg_zero.ws_url(), "ws://127.0.0.1:5082/ws?gameId=T:burg");

        let req_lines = server.join().expect("server thread");
        assert!(
            req_lines[0].contains("map=2"),
            "expected map=2 in request line, got: {}",
            req_lines[0]
        );
        assert!(
            !req_lines[1].contains("map="),
            "expected no map= for burg, got: {}",
            req_lines[1]
        );
        assert!(
            !req_lines[2].contains("map="),
            "expected no map= for 0, got: {}",
            req_lines[2]
        );
    }
}
