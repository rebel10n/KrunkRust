//! Pure-`std` HTTP/1.1 + RFC 6455 WebSocket listener and Matchmaker REST server.
//!
//! Serves both:
//! 1. **Matchmaker REST contract** matching `/home/dev/src/krunker-frontend/traffic/CONTRACT.json`:
//!    - `GET /generate-token` -> `200 text/plain` `<unix_ts>:<16-char-nonce>:<44-char-base64-sig>`
//!    - `GET /ping-list?hostname=...` -> `200 application/json` `{"<region>":"<host>:<port>"}`
//!    - `GET /ping` -> `200 text/plain` `ok`
//!    - `GET /seek-game?...` -> `200 application/json` `{"changeReason":null,"gameId":"...","host":"...","port":...,"clientId":"...","data":{"t":"e"}}`
//!    - `GET /game-list?hostname=...` -> `200 application/json` `{"games":[...],"totalPlayerCount":N}`
//!    - `POST /v1/auth/login` -> `201 application/json` `{"accessToken":"...","refreshToken":"...","frvrId":"..."}`
//!    - `GET /health` -> `200 application/json` `{"ok":true,...}`
//! 2. **Game WebSocket** at `GET /ws?gameId=<id>&clientKey=<uuid>&at=<jwt>&luau=2`:
//!    - RFC 6455 `101 Switching Protocols` with SHA-1 `Sec-WebSocket-Accept`, no custom subprotocol
//!    - `TCP_NODELAY = 1` (`IDA 0xb228e0`)
//!    - Binary frames (`opcode 0x02`) carrying MessagePack `[wire_name, ...args]` + 2-byte trailer.
//!
//! TLS termination is abstracted behind [`TlsAcceptor`] (default [`NoTlsAcceptor`] for plaintext
//! loopback or reverse-proxy behind holyWisp edge TLS).

use crate::protocol::{
    parse_client_packet, parse_client_packet_adaptive, percent_decode, AdaptiveAhNumVerifier,
    AhCheckOutcome, AhNumState, ClientInputDeltaState, ClientPacket, WsHandshakeParams,
    DEFAULT_TICK_RATE_HZ,
};
use crate::room::{now_ms, RoomManager};
use crate::session::{frvr_id_from_token, now_unix, AccountSession, SessionStore};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
pub const DEFAULT_DATA_QUERY_VERSION: &str = "0QqL4WfzFekBNWPZM9Pkjy5yhF6y0ZOP";
const MAX_WS_FRAME_BYTES: usize = 4 * 1024 * 1024;

/// Pluggable bidirectional stream (plain TCP or TLS-wrapped TCP).
pub trait ServerStream: Read + Write + Send {
    fn set_read_timeout_opt(&self, dur: Option<Duration>) -> io::Result<()>;
}

impl ServerStream for TcpStream {
    fn set_read_timeout_opt(&self, dur: Option<Duration>) -> io::Result<()> {
        self.set_read_timeout(dur)
    }
}

/// Trait for accepting TLS connections natively when not behind a TLS-terminating proxy.
pub trait TlsAcceptor: Send + Sync {
    fn accept_tls(&self, stream: TcpStream) -> io::Result<Box<dyn ServerStream>>;
}

/// Default plaintext acceptor (used for loopback or behind holyWisp edge TLS).
#[derive(Debug, Default, Clone, Copy)]
pub struct NoTlsAcceptor;

impl TlsAcceptor for NoTlsAcceptor {
    fn accept_tls(&self, stream: TcpStream) -> io::Result<Box<dyn ServerStream>> {
        Ok(Box::new(stream))
    }
}

/// Server runtime configuration.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub bind_addr: String,
    pub public_host: String,
    pub public_port: u16,
    /// Optional host/port override returned by `/seek-game?sandbox=1` (and `SBX:*` seeks)
    /// when `public_host` fronts a WS bridge that does not handle C2S `"sbxh"`.
    pub sandbox_host: Option<String>,
    pub sandbox_port: Option<u16>,
    pub region: String,
    pub tick_rate: u32,
    pub data_query_v: String,
    pub strict_ah_num: bool,
    pub state_file: Option<String>,
    /// Persistent account session file. `None` keeps sessions in memory only.
    pub session_file: Option<String>,
    /// Number of simulated (server-driven) players kept alive in the default lobby room
    /// so a match never starts empty. `0` disables the bots.
    pub lobby_bots: usize,
    /// Simulated players rotate through spawn points and move, so the lobby reads as live.
    pub lobby_bots_active: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:0".to_string(),
            public_host: "127.0.0.1".to_string(),
            public_port: 3000,
            sandbox_host: None,
            sandbox_port: None,
            region: crate::room::DEFAULT_REGION.to_string(),
            tick_rate: DEFAULT_TICK_RATE_HZ,
            data_query_v: DEFAULT_DATA_QUERY_VERSION.to_string(),
            strict_ah_num: false,
            state_file: None,
            session_file: None,
            lobby_bots: 6,
            lobby_bots_active: true,
        }
    }
}

static GLOBAL_SIGNAL_SHUTDOWN: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_posix_signal(_sig: i32) {
    GLOBAL_SIGNAL_SHUTDOWN.store(true, Ordering::SeqCst);
}

#[cfg(unix)]
extern "C" {
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
}

/// Install `SIGTERM`/`SIGINT` handlers and a process-wide panic hook that logs a full backtrace,
/// broadcasts `["error", "Server Restarting", "000001"]` to connected clients, and persists room state.
pub fn install_crash_and_signal_handlers(
    rooms: Arc<Mutex<RoomManager>>,
    shutdown: Arc<AtomicBool>,
    state_file: Option<String>,
) {
    #[cfg(unix)]
    unsafe {
        const SIGINT: i32 = 2;
        const SIGTERM: i32 = 15;
        signal(SIGINT, handle_posix_signal);
        signal(SIGTERM, handle_posix_signal);
    }

    let panic_rooms = Arc::clone(&rooms);
    let panic_shutdown = Arc::clone(&shutdown);
    let panic_state = state_file.clone();
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        eprintln!("kr-server PANIC: {info}\nBacktrace:\n{bt}");
        // NEVER use blocking `.lock()` inside panic hook: if the panicking thread already holds
        // `rooms`, `.lock()` would permanently deadlock before unwinding.
        if let Ok(mut mgr) = panic_rooms.try_lock() {
            mgr.broadcast_shutdown_notice("Server Restarting", "000001");
            if let Some(ref path) = panic_state {
                mgr.save_state_file(path);
            }
            drop(mgr);
            // Sleep BEFORE setting shutdown=true so WS threads flush error+dc frames first.
            thread::sleep(Duration::from_millis(120));
        } else {
            eprintln!("kr-server PANIC: rooms lock held by panicking thread, skipping broadcast");
        }
        panic_shutdown.store(true, Ordering::SeqCst);
    }));

    // Watcher thread that converts SIGTERM/SIGINT into graceful shutdown + client error notice
    thread::spawn(move || {
        while !shutdown.load(Ordering::Relaxed) {
            if GLOBAL_SIGNAL_SHUTDOWN.load(Ordering::SeqCst) {
                eprintln!("kr-server received SIGTERM/SIGINT: notifying clients and saving state");
                if let Ok(mut mgr) = rooms.lock() {
                    mgr.broadcast_shutdown_notice("Server Restarting", "000002");
                    if let Some(ref path) = state_file {
                        mgr.save_state_file(path);
                    }
                }
                thread::sleep(Duration::from_millis(120));
                shutdown.store(true, Ordering::SeqCst);
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
    });
}

/// Running game + matchmaker server handle.
pub struct KrServer {
    pub local_addr: SocketAddr,
    pub rooms: Arc<Mutex<RoomManager>>,
    /// Persistent FRVR account sessions, shared by every connection thread.
    pub sessions: Arc<Mutex<SessionStore>>,
    shutdown: Arc<AtomicBool>,
    accept_thread: Option<JoinHandle<()>>,
    tick_thread: Option<JoinHandle<()>>,
}

static CLIENT_ID_SEQ: AtomicU64 = AtomicU64::new(1);

impl KrServer {
    /// Bind and spawn the HTTP/WS listener + authoritative simulation tick thread.
    pub fn spawn(mut config: ServerConfig) -> io::Result<Self> {
        let listener = TcpListener::bind(&config.bind_addr)?;
        let local_addr = listener.local_addr()?;
        if config.public_port == 0 || config.bind_addr.ends_with(":0") {
            config.public_port = local_addr.port();
        }
        config.region = crate::room::resolve_backend_region(&config.region);
        listener.set_nonblocking(true)?;

        let mut mgr = RoomManager::new(config.region.clone(), config.tick_rate);
        if let Some(ref path) = config.state_file {
            mgr.load_state_file(path);
        }
        // Prewarm the lobby with server-driven simulated players so the map has traffic
        // before the first human connects.
        if config.lobby_bots > 0 {
            mgr.prewarm_lobby(&crate::simbots::SimConfig {
                count: config.lobby_bots,
                active: config.lobby_bots_active,
                ..Default::default()
            });
        }
        let rooms = Arc::new(Mutex::new(mgr));
        let sessions = Arc::new(Mutex::new(SessionStore::open(
            config.session_file.as_deref().map(crate::session::expand_home),
        )));
        let shutdown = Arc::new(AtomicBool::new(false));
        let cfg = Arc::new(config);
        let acceptor: Arc<dyn TlsAcceptor> = Arc::new(NoTlsAcceptor);

        // Background simulation tick thread (also checkpoints state every 5 s)
        let tick_rooms = Arc::clone(&rooms);
        let tick_shutdown = Arc::clone(&shutdown);
        let tick_state_file = cfg.state_file.clone();
        let tick_rate = cfg.tick_rate.max(1);
        let tick_thread = thread::spawn(move || {
            let dt = 1.0 / f64::from(tick_rate);
            let period = Duration::from_secs_f64(dt);
            let mut next_tick = Instant::now() + period;
            let mut ticks_since_save = 0u32;
            while !tick_shutdown.load(Ordering::Relaxed) {
                let now = Instant::now();
                if let Some(wait) = next_tick.checked_duration_since(now) {
                    thread::sleep(wait);
                }
                next_tick += period;
                let after = Instant::now();
                if after.saturating_duration_since(next_tick) > period * 2 {
                    next_tick = after + period;
                }
                if let Ok(mut mgr) = tick_rooms.lock() {
                    mgr.tick_all(dt);
                    ticks_since_save += 1;
                    if ticks_since_save >= tick_rate * 5 {
                        ticks_since_save = 0;
                        if let Some(ref path) = tick_state_file {
                            mgr.save_state_file(path);
                        }
                    }
                }
            }
        });

        // Background TCP accept loop
        let accept_rooms = Arc::clone(&rooms);
        let accept_shutdown = Arc::clone(&shutdown);
        let accept_cfg = Arc::clone(&cfg);
        let accept_sessions = Arc::clone(&sessions);
        let acceptor = Arc::clone(&acceptor);
        let accept_thread = thread::spawn(move || {
            while !accept_shutdown.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((tcp, _peer)) => {
                        let _ = tcp.set_nodelay(true);
                        let rooms_c = Arc::clone(&accept_rooms);
                        let cfg_c = Arc::clone(&accept_cfg);
                        let shutdown_c = Arc::clone(&accept_shutdown);
                        let acc_c = Arc::clone(&acceptor);
                        let sessions_c = Arc::clone(&accept_sessions);
                        thread::spawn(move || {
                            if let Ok(stream) = acc_c.accept_tls(tcp) {
                                let _ = handle_connection(
                                    stream,
                                    rooms_c,
                                    sessions_c,
                                    cfg_c,
                                    shutdown_c,
                                );
                            }
                        });
                    }
                    Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => {
                        thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        });

        Ok(Self {
            local_addr,
            rooms,
            sessions,
            shutdown,
            accept_thread: Some(accept_thread),
            tick_thread: Some(tick_thread),
        })
    }

    /// Clone the shared shutdown flag (for signal/panic handlers).
    pub fn shutdown_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.shutdown)
    }

    /// Block until shutdown (used by `main.rs`).
    pub fn wait(mut self) {
        if let Some(h) = self.accept_thread.take() {
            let _ = h.join();
        }
        if let Some(h) = self.tick_thread.take() {
            let _ = h.join();
        }
    }

    pub fn stop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        if let Some(h) = self.accept_thread.take() {
            let _ = h.join();
        }
        if let Some(h) = self.tick_thread.take() {
            let _ = h.join();
        }
    }
}

impl Drop for KrServer {
    fn drop(&mut self) {
        self.stop();
    }
}

struct HttpRequest {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
    /// Request body, captured up to `MAX_BODY` bytes so `POST /v1/auth/login` can read the
    /// `frvrId` the client already holds.
    body: String,
}

impl HttpRequest {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Largest request body the server buffers. Login and refresh payloads are far smaller.
const MAX_BODY: usize = 65_536;

/// Pull a `"key":"value"` string out of a JSON body without a full parser. Returns `None`
/// when the key is absent or the value is not a plain string.
fn json_string_field(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = body.find(&needle)? + needle.len();
    let rest = &body[start..];
    let rest = rest.trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn read_http_request(stream: &mut dyn ServerStream) -> io::Result<Option<HttpRequest>> {
    stream.set_read_timeout_opt(Some(Duration::from_secs(5)))?;
    let mut buf = Vec::with_capacity(1024);
    let mut tmp = [0u8; 1024];
    let header_end = loop {
        let n = match stream.read(&mut tmp) {
            Ok(0) => return Ok(None),
            Ok(n) => n,
            Err(e) => return Err(e),
        };
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
            break pos;
        }
        if buf.len() > 16384 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "HTTP headers too large",
            ));
        }
    };

    let head = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = head.split("\r\n");
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("/").to_string();

    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }

    // Drain any Content-Length request body (e.g. POST /v1/auth/login JSON) so the peer
    // never sees TCP RST on close.
    let content_len: usize = headers
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(65_536);
    let body_already = buf.len().saturating_sub(header_end + 4);
    let mut body_bytes = buf[header_end + 4..].to_vec();
    let mut remaining = content_len.saturating_sub(body_already);
    while remaining > 0 {
        let to_read = remaining.min(tmp.len());
        match stream.read(&mut tmp[..to_read]) {
            Ok(0) => break,
            Ok(n) => {
                body_bytes.extend_from_slice(&tmp[..n]);
                remaining -= n;
            }
            Err(_) => break,
        }
    }
    body_bytes.truncate(MAX_BODY);
    let body = String::from_utf8_lossy(&body_bytes).to_string();

    Ok(Some(HttpRequest {
        method,
        target,
        headers,
        body,
    }))
}

fn handle_connection(
    mut stream: Box<dyn ServerStream>,
    rooms: Arc<Mutex<RoomManager>>,
    sessions: Arc<Mutex<SessionStore>>,
    cfg: Arc<ServerConfig>,
    shutdown: Arc<AtomicBool>,
) -> io::Result<()> {
    let Some(req) = read_http_request(stream.as_mut())? else {
        return Ok(());
    };

    let origin = req.header("origin").unwrap_or("*").to_string();

    // CORS preflight
    if req.method.eq_ignore_ascii_case("OPTIONS") {
        let resp = format!(
            "HTTP/1.1 204 No Content\r\n\
             Access-Control-Allow-Origin: {origin}\r\n\
             Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
             Access-Control-Allow-Headers: Content-Type, Authorization, X-Channel, X-Idempotency-Key\r\n\
             Content-Length: 0\r\n\
             Connection: close\r\n\r\n"
        );
        stream.write_all(resp.as_bytes())?;
        return Ok(());
    }

    // RFC 6455 WebSocket upgrade on /ws
    let path = req.target.split_once('?').map(|(p, _)| p).unwrap_or(&req.target);
    let is_ws = req
        .header("upgrade")
        .is_some_and(|u| u.eq_ignore_ascii_case("websocket"));

    if is_ws && (path == "/ws" || path == "/" || path == "/knet" || path == "/knet/") {
        let Some(ws_key) = req.header("sec-websocket-key") else {
            write_http_response(
                stream.as_mut(),
                400,
                "Bad Request",
                "text/plain; charset=utf-8",
                &origin,
                "missing Sec-WebSocket-Key",
            )?;
            return Ok(());
        };
        let accept = compute_ws_accept(ws_key);
        let handshake = format!(
            "HTTP/1.1 101 Switching Protocols\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Accept: {accept}\r\n\r\n"
        );
        stream.write_all(handshake.as_bytes())?;
        stream.flush()?;

        let params = WsHandshakeParams::from_request_target(&req.target);
        return run_ws_session(stream, params, rooms, cfg, shutdown);
    }

    // Matchmaker + Health + Auth REST contract (accept optional /mm prefix on matchmaker routes)
    let mm_path = path.strip_prefix("/mm").unwrap_or(path);
    match (req.method.as_str(), mm_path) {
        ("GET", "/ping") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "text/plain; charset=utf-8",
                "*",
                "ok",
            )?;
        }
        ("GET", "/health") => {
            let (room_count, player_count) = rooms
                .lock()
                .map(|m| (m.rooms.len(), m.total_players()))
                .unwrap_or((0, 0));
            let body = format!(
                r#"{{"ok":true,"service":"kr-server","rooms":{room_count},"players":{player_count}}}"#
            );
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json",
                &origin,
                &body,
            )?;
        }
        ("GET", "/generate-token") => {
            // Exact CONTRACT.json format: `<unix_ts>:<16-char-nonce>:<44-char-base64-sig>`
            let token = generate_validation_token();
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "text/plain; charset=utf-8",
                &origin,
                &token,
            )?;
        }
        ("GET", "/ping-list") => {
            // Emit the client-recognized region key ("us-nj" for "VA") so the
            // shipped v10.0.11 kr_app.wasm accepts it and displays "New York"
            // instead of "> undefined" / "Region: 0".
            let display_region = crate::room::client_region(&cfg.region);
            let body = format!(
                r#"{{"{}":"{}:{}"}}"#,
                display_region, cfg.public_host, cfg.public_port
            );
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json",
                &origin,
                &body,
            )?;
        }
        ("GET", "/seek-game") => {
            let query = req.target.split_once('?').map(|(_, q)| q).unwrap_or("");
            let is_sandbox = query.split('&').any(|part| {
                matches!(
                    part,
                    "sandbox" | "sandbox=1" | "sandbox=true" | "offline" | "offline=1" | "offline=true"
                )
            });
            let client_id = next_uuid_v4();
            // This server only hosts rooms in its real backend region (cfg.region).
            // Never echo a bogus client filter (for example region=sss) back as a room prefix.
            let _requested_region = query_param(query, "region");
            let effective_region = cfg.region.clone();
            // Official v10.0.3 matchmakerSeek sends `game=`, not `gameId=`; accept both like /game-info.
            let requested_game = query_param(query, "game")
                .or_else(|| query_param(query, "gameId"));
            if let (Some(gid), Some(addr)) =
                (requested_game.as_deref(), matchmaker_brain_addr(&cfg))
            {
                if is_ashburn_room_id(gid) {
                    match forward_ashburn_seek(&addr, &req.target) {
                        Some(body) => {
                            write_http_response(
                                stream.as_mut(),
                                200,
                                "OK",
                                "application/json",
                                &origin,
                                &body,
                            )?;
                        }
                        None => {
                            write_http_response(
                                stream.as_mut(),
                                404,
                                "Not Found",
                                "application/json",
                                &origin,
                                r#"{"error":"not found"}"#,
                            )?;
                        }
                    }
                    return Ok(());
                }
            }
            let game_id = requested_game
                .map(|gid| crate::room::normalize_legacy_game_id(&gid, &effective_region))
                .unwrap_or_else(|| {
                    if is_sandbox {
                        let suffix = client_id.get(..5).unwrap_or("sbx01");
                        format!("SBX:{suffix}")
                    } else {
                        crate::room::default_lobby_game_id(&effective_region)
                    }
                });
            let map_hint = query_param(query, "map").or_else(|| query_param(query, "mapIndex"));
            let mut resolved_game_id = game_id.clone();
            if let Ok(mut mgr) = rooms.lock() {
                match mgr.try_get_or_create(&game_id, map_hint.as_deref()) {
                    Ok(room) => {
                        resolved_game_id = room.game_id.clone();
                        if is_sandbox {
                            room.is_sandbox = true;
                        }
                    }
                    Err(e) => {
                        eprintln!(
                            "kr-server: refusing seek-game gameId={game_id} map={map_hint:?}: {e}"
                        );
                        let body = format!(r#"{{"error":"map resolution failed: {e}"}}"#);
                        write_http_response(
                            stream.as_mut(),
                            400,
                            "Bad Request",
                            "application/json",
                            &origin,
                            &body,
                        )?;
                        return Ok(());
                    }
                }
            }
            let (resp_host, resp_port) =
                if is_sandbox || resolved_game_id.starts_with("SBX:") {
                    sandbox_endpoint(&cfg)
                } else {
                    (cfg.public_host.as_str(), cfg.public_port)
                };
            let body = format!(
                r#"{{"changeReason":null,"gameId":"{}","host":"{}","port":{},"clientId":"{}","data":{{"t":"e"}}}}"#,
                resolved_game_id, resp_host, resp_port, client_id
            );
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json",
                &origin,
                &body,
            )?;
        }
        ("GET", "/game-list") => {
            let brain_body = matchmaker_brain_addr(&cfg).and_then(|addr| {
                http_get_json(&addr, &req.target)
                    .filter(|b| b.contains("\"games\""))
            });
            let body = brain_body.unwrap_or_else(|| {
                rooms
                    .lock()
                    .map(|m| m.game_list_json(&cfg.data_query_v))
                    .unwrap_or_else(|_| r#"{"games":[],"totalPlayerCount":0}"#.to_string())
            });
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json",
                &origin,
                &body,
            )?;
        }
        ("GET", "/game-info") => {
            let query = req.target.split_once('?').map(|(_, q)| q).unwrap_or("");
            let requested_game = query_param(query, "game")
                .or_else(|| query_param(query, "gameId"));
            let mut info = requested_game.as_deref().and_then(|gid| {
                rooms
                    .lock()
                    .ok()
                    .and_then(|m| m.game_info_json(gid, &cfg.data_query_v))
            });
            // Reflect real ASHBURN gameserver lobbies from kn-brain-coord without
            // returning its bogus fallback for unknown/non-ASHBURN room IDs.
            if info.is_none() {
                if let (Some(gid), Some(addr)) =
                    (requested_game.as_deref(), matchmaker_brain_addr(&cfg))
                {
                    if is_ashburn_room_id(gid) {
                        let path = format!("/game-info?game={gid}");
                        if let Some(body) = http_get_json(&addr, &path) {
                            let expected = format!(r#"["{gid}""#);
                            if body.trim_start().starts_with(&expected) {
                                info = Some(body);
                            }
                        }
                    }
                }
            }
            match info {
                Some(body) => {
                    write_http_response(
                        stream.as_mut(),
                        200,
                        "OK",
                        "application/json",
                        &origin,
                        &body,
                    )?;
                }
                None => {
                    write_http_response(
                        stream.as_mut(),
                        404,
                        "Not Found",
                        "application/json",
                        &origin,
                        r#"{"error":"not found"}"#,
                    )?;
                }
            }
        }
        ("POST", "/v1/auth")
        | ("POST", "/v1/auth/login")
        | ("POST", "/v1/auth/register") => {
            // Fast login: a client that already holds an `frvrId` gets the same identity
            // and the same token pair back instead of registering a new anonymous
            // account on every launch. A client with no `frvrId` gets a fresh account.
            let requested_frvr = json_string_field(&req.body, "frvrId");
            let (frvr_id, token) = {
                let mut store = match sessions.lock() {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("kr-server: session store poisoned: {e}");
                        write_http_response(
                            stream.as_mut(),
                            500,
                            "Internal Server Error",
                            "application/json",
                            "*",
                            r#"{"error":"session_store_unavailable"}"#,
                        )?;
                        return Ok(());
                    }
                };
                let existing = requested_frvr
                    .as_deref()
                    .filter(|id| !id.is_empty())
                    .and_then(|id| store.get(id))
                    .cloned();
                match existing {
                    Some(session) => (session.frvr_id.clone(), session.access_token.clone()),
                    None => {
                        let frvr_id = next_uuid_v4();
                        let token = make_frvr_jwt(&frvr_id);
                        store.put(AccountSession::new(
                            frvr_id.clone(),
                            token.clone(),
                            token.clone(),
                            now_unix(),
                        ));
                        (frvr_id, token)
                    }
                }
            };
            let body = format!(
                r#"{{"accessToken":"{token}","refreshToken":"{token}","frvrId":"{frvr_id}"}}"#
            );
            write_http_response(
                stream.as_mut(),
                201,
                "Created",
                "application/json",
                "*",
                &body,
            )?;
        }
        ("POST", "/v1/auth/refresh") => {
            // Refresh keeps the same identity: the presented access token names the
            // account, and a new token pair is minted for it.
            let presented = json_string_field(&req.body, "refreshToken")
                .or_else(|| json_string_field(&req.body, "accessToken"));
            let frvr_id = presented
                .as_deref()
                .and_then(frvr_id_from_token)
                .unwrap_or_else(next_uuid_v4);
            let token = make_frvr_jwt(&frvr_id);
            if let Ok(mut store) = sessions.lock() {
                store.put(AccountSession::new(
                    frvr_id.clone(),
                    token.clone(),
                    token.clone(),
                    now_unix(),
                ));
            }
            let body = format!(r#"{{"accessToken":"{token}","refreshToken":"{token}"}}"#);
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                &body,
            )?;
        }
        ("POST", "/v1/auth/logout") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"ok":true}"#,
            )?;
        }
        ("GET", "/v1/auth") | ("GET", "/v1/auth/me") => {
            let frvr_id = next_uuid_v4();
            let body = format!(
                r#"{{"frvrId":"{frvr_id}","platform":"anonymous","verified":true}}"#
            );
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                &body,
            )?;
        }
        ("GET", p) if p.starts_with("/v1/leaderboards") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"entries":[]}"#,
            )?;
        }
        ("GET", p) if p.starts_with("/v1/players/") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"id":"guest","username":"Guest"}"#,
            )?;
        }
        ("GET", p) if p.starts_with("/v1/shop/products") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                "[]",
            )?;
        }
        ("GET", p) if p.starts_with("/v1/social") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"ok":true,"friends":[],"data":[]}"#,
            )?;
        }
        ("GET", p) if p.starts_with("/v1/tailor") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"config":{}}"#,
            )?;
        }
        ("POST", "/v1/tm5") => {
            write_http_response(
                stream.as_mut(),
                204,
                "No Content",
                "text/plain",
                "*",
                "",
            )?;
        }
        ("GET", p) if p.starts_with("/v1/iap/providers") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"providers":[]}"#,
            )?;
        }
        ("GET", p) if p.starts_with("/v1/iap/products") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                "[]",
            )?;
        }
        ("GET", p) if p.starts_with("/v1/iap") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"providers":[],"products":[]}"#,
            )?;
        }
        ("GET", p) if p.starts_with("/v1/storage") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"data":{}}"#,
            )?;
        }
        ("PUT", p) | ("POST", p) if p.starts_with("/v1/storage") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"ok":true}"#,
            )?;
        }
        ("GET", p) if p.starts_with("/v1/economy") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"balances":{},"currencies":[]}"#,
            )?;
        }
        ("GET", p) if p.starts_with("/v1/scheduler") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"events":[]}"#,
            )?;
        }
        ("GET", p) if p.starts_with("/social/") => {
            write_http_response(
                stream.as_mut(),
                200,
                "OK",
                "application/json; charset=utf-8",
                "*",
                r#"{"data":[],"posts":[],"news":[]}"#,
            )?;
        }
        _ => {
            write_http_response(
                stream.as_mut(),
                404,
                "Not Found",
                "application/json",
                &origin,
                r#"{"error":"not_found"}"#,
            )?;
        }
    }

    Ok(())
}

fn write_http_response(
    stream: &mut dyn ServerStream,
    status: u16,
    reason: &str,
    content_type: &str,
    cors_origin: &str,
    body: &str,
) -> io::Result<()> {
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: {content_type}\r\n\
         Access-Control-Allow-Origin: {cors_origin}\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n{}",
        body.len(),
        body
    );
    stream.write_all(resp.as_bytes())?;
    stream.flush()
}

fn run_ws_session(
    mut stream: Box<dyn ServerStream>,
    params: WsHandshakeParams,
    rooms: Arc<Mutex<RoomManager>>,
    cfg: Arc<ServerConfig>,
    shutdown: Arc<AtomicBool>,
) -> io::Result<()> {
    let requested_game_id =
        crate::room::normalize_legacy_game_id(&params.game_id, &cfg.region);
    // Account identity for resume: the `at=` access token names the FRVR account. A token
    // that names no account still connects, it just gets no resume.
    let account_id = params.access_token.as_deref().and_then(frvr_id_from_token);
    let (game_id, sid) = {
        let mut mgr = rooms
            .lock()
            .map_err(|_| io::Error::other("room lock poisoned"))?;
        match mgr.try_get_or_create(&requested_game_id, params.map.as_deref()) {
            Ok(room) => {
                let sid = room.add_client_with_account(params.client_key.as_deref(), account_id.as_deref());
                room.set_client_account(sid, account_id.as_deref());
                (room.game_id.clone(), sid)
            }
            Err(e) => {
                eprintln!(
                    "kr-server: refusing ws join gameId={requested_game_id} map={:?}: {e}",
                    params.map
                );
                return Err(io::Error::other(format!("map resolution failed: {e}")));
            }
        }
    };

    stream.set_read_timeout_opt(Some(Duration::from_millis(2)))?;
    let mut ah = AhNumState::new();
    let mut adaptive_ah = AdaptiveAhNumVerifier::default();
    let mut input_delta_state = ClientInputDeltaState::default();
    let mut last_f_sent_ms: u64 = 0;
    let mut seen_ignored_c2s: std::collections::HashSet<String> = std::collections::HashSet::new();

    loop {
        // Flush all queued outbound S2C frames for this client (including shutdown error/dc notices)
        let pending = {
            if let Ok(mut mgr) = rooms.lock() {
                mgr.rooms
                    .get_mut(&game_id)
                    .map(|r| r.drain_outbound(sid))
                    .unwrap_or_default()
            } else {
                Vec::new()
            }
        };
        for payload in pending {
            if write_ws_frame(stream.as_mut(), 0x02, &payload).is_err() {
                cleanup_client(&rooms, &game_id, sid);
                return Ok(());
            }
        }

        if shutdown.load(Ordering::Relaxed) {
            let _ = write_ws_frame(stream.as_mut(), 0x08, &1001u16.to_be_bytes());
            break;
        }

        // Poll incoming RFC 6455 frame
        match read_ws_frame(stream.as_mut()) {
            Ok(Some((opcode, payload))) => match opcode {
                0x02 | 0x01 => {
                    let parsed = if cfg.strict_ah_num {
                        parse_client_packet(&payload, &mut ah, true)
                            .map(|p| (p, AhCheckOutcome::Exempt))
                    } else {
                        parse_client_packet_adaptive(
                            &payload,
                            &mut adaptive_ah,
                            &mut input_delta_state,
                        )
                    };
                    match parsed {
                        Ok((pkt, outcome)) => {
                            match outcome {
                                AhCheckOutcome::Learned(step) => {
                                    eprintln!(
                                        "kr-server ahNum learned sid={sid} step=0x{step:02x}"
                                    );
                                }
                                AhCheckOutcome::Mismatch { expected, got } => {
                                    // H4: NEVER execute mismatched frames! Drop + rate-limit "f" (H5) + disconnect after 3
                                    eprintln!(
                                        "kr-server ahNum MISMATCH DROP sid={sid} expected=0x{expected:02x} got=0x{got:02x} consecutive={}",
                                        adaptive_ah.consecutive_mismatches
                                    );
                                    let now = now_ms();
                                    if now.saturating_sub(last_f_sent_ms) >= 5_000 {
                                        last_f_sent_ms = now;
                                        let f_frame = crate::replication::encode_sync_failed(2);
                                        let _ = write_ws_frame(stream.as_mut(), 0x02, &f_frame);
                                    }
                                    if adaptive_ah.consecutive_mismatches >= 3 {
                                        let err = crate::replication::encode_error(
                                            "Invalid Protocol",
                                            "000003",
                                        );
                                        let _ = write_ws_frame(stream.as_mut(), 0x02, &err);
                                        let _ = write_ws_frame(
                                            stream.as_mut(),
                                            0x08,
                                            &1008u16.to_be_bytes(),
                                        );
                                        break;
                                    }
                                    continue;
                                }
                                AhCheckOutcome::Valid(_) | AhCheckOutcome::Exempt => {}
                            }
                            // Bug 5 fix: reset per-connection input delta state on EnterGame ("en") / respawn
                            if matches!(pkt, ClientPacket::EnterGame { .. }) {
                                input_delta_state = ClientInputDeltaState::default();
                            }
                            if let ClientPacket::Other { ref wire, ref args } = pkt {
                                if seen_ignored_c2s.insert(wire.clone()) {
                                    eprintln!(
                                        "kr-server ignored C2S sid={sid} wire={wire} argc={}",
                                        args.len()
                                    );
                                }
                            }
                            if let Ok(mut mgr) = rooms.lock() {
                                if let Some(room) = mgr.rooms.get_mut(&game_id) {
                                    room.handle_packet(sid, pkt);
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!(
                                "kr-server malformed C2S frame sid={sid} len={}: {e}",
                                payload.len()
                            );
                            if matches!(e, crate::protocol::ProtocolError::InvalidPacket(_)) {
                                let err = crate::replication::encode_error(
                                    "Invalid Protocol",
                                    "000003",
                                );
                                let _ = write_ws_frame(stream.as_mut(), 0x02, &err);
                                let _ = write_ws_frame(
                                    stream.as_mut(),
                                    0x08,
                                    &1008u16.to_be_bytes(),
                                );
                                break;
                            }
                            let now = now_ms();
                            if now.saturating_sub(last_f_sent_ms) >= 5_000 {
                                last_f_sent_ms = now;
                                let f_frame = crate::replication::encode_sync_failed(1);
                                let _ = write_ws_frame(stream.as_mut(), 0x02, &f_frame);
                            }
                        }
                    }
                }
                0x08 => {
                    // Echo close frame and exit
                    let code = if payload.len() >= 2 {
                        &payload[..2]
                    } else {
                        &1000u16.to_be_bytes()[..]
                    };
                    let _ = write_ws_frame(stream.as_mut(), 0x08, code);
                    break;
                }
                0x09 => {
                    // RFC 6455 Ping -> Pong
                    let _ = write_ws_frame(stream.as_mut(), 0x0A, &payload);
                }
                0x0A => {}
                _ => {}
            },
            Ok(None) => break,
            Err(ref e)
                if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(_) => break,
        }
    }

    cleanup_client(&rooms, &game_id, sid);
    Ok(())
}

fn cleanup_client(rooms: &Arc<Mutex<RoomManager>>, game_id: &str, sid: u32) {
    if let Ok(mut mgr) = rooms.lock() {
        if let Some(room) = mgr.rooms.get_mut(game_id) {
            room.remove_client(sid);
        }
    }
}

/// Read one RFC 6455 WebSocket frame from a client (handles masked client frames).
fn read_ws_frame(stream: &mut dyn ServerStream) -> io::Result<Option<(u8, Vec<u8>)>> {
    let mut hdr = [0u8; 2];
    match stream.read(&mut hdr[..1]) {
        Ok(0) => return Ok(None),
        Ok(1) => {}
        Ok(_) => unreachable!(),
        Err(e) => return Err(e),
    }
    stream.read_exact(&mut hdr[1..2])?;

    let opcode = hdr[0] & 0x0F;
    let masked = (hdr[1] & 0x80) != 0;
    let len_byte = hdr[1] & 0x7F;
    let payload_len: usize = if len_byte < 126 {
        len_byte as usize
    } else if len_byte == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext)?;
        u16::from_be_bytes(ext) as usize
    } else {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext)?;
        u64::from_be_bytes(ext) as usize
    };

    if payload_len > MAX_WS_FRAME_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "websocket frame exceeds 4 MiB limit",
        ));
    }

    let mut mask = [0u8; 4];
    if masked {
        stream.read_exact(&mut mask)?;
    }

    let mut payload = vec![0u8; payload_len];
    if payload_len > 0 {
        stream.read_exact(&mut payload)?;
    }
    if masked {
        for (i, b) in payload.iter_mut().enumerate() {
            *b ^= mask[i & 3];
        }
    }
    Ok(Some((opcode, payload)))
}

/// Write an unmasked RFC 6455 server frame.
fn write_ws_frame(stream: &mut dyn ServerStream, opcode: u8, payload: &[u8]) -> io::Result<()> {
    let mut hdr = Vec::with_capacity(10);
    hdr.push(0x80 | (opcode & 0x0F));
    let len = payload.len();
    if len < 126 {
        hdr.push(len as u8);
    } else if len <= u16::MAX as usize {
        hdr.push(126);
        hdr.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        hdr.push(127);
        hdr.extend_from_slice(&(len as u64).to_be_bytes());
    }
    stream.write_all(&hdr)?;
    if !payload.is_empty() {
        stream.write_all(payload)?;
    }
    stream.flush()
}

/// Generate a matchmaker validation token matching `CONTRACT.json` exactly:
/// `<unix_ts>:<16-char-nonce>:<44-char-base64-sig>`
pub fn generate_validation_token() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let seq = CLIENT_ID_SEQ.fetch_add(1, Ordering::Relaxed);
    let nonce_num = ts.wrapping_mul(6364136223846793005).wrapping_add(seq ^ now_ms());
    let nonce = format!("{nonce_num:016x}");
    let msg = format!("{ts}:{nonce}:kr-server-inhouse");
    let digest = sha256(msg.as_bytes());
    let sig_b64 = base64_encode(&digest); // 32 bytes -> exact 44 base64 chars
    format!("{ts}:{nonce}:{sig_b64}")
}

fn make_frvr_jwt(frvr_id: &str) -> String {
    let now = now_ms() / 1000;
    let exp = now + 86_400;
    let payload = format!(
        r#"{{"sub":"{frvr_id}","iss":"FRVR","platform":"anonymous","verified":true,"iat":{now},"exp":{exp}}}"#
    );
    let b64url = base64_encode(payload.as_bytes())
        .replace('+', "-")
        .replace('/', "_")
        .trim_end_matches('=')
        .to_string();
    format!("eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9.{b64url}.sig")
}

fn next_uuid_v4() -> String {
    let n1 = CLIENT_ID_SEQ.fetch_add(1, Ordering::Relaxed);
    let t = now_ms();
    let hi = t.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(n1);
    let lo = hi.rotate_left(27) ^ 0xA076_1D64_78BD_642F;
    format!(
        "{:08x}-{:04x}-4{:03x}-8{:03x}-{:012x}",
        (hi >> 32) as u32,
        ((hi >> 16) & 0xFFFF) as u16,
        (hi & 0x0FFF) as u16,
        ((lo >> 48) & 0x0FFF) as u16,
        lo & 0xFFFF_FFFF_FFFF
    )
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key && !v.is_empty() {
                return Some(percent_decode(v));
            }
        }
    }
    None
}

fn is_ashburn_room_id(gid: &str) -> bool {
    gid.len() >= 7 && gid[..7].eq_ignore_ascii_case("ASHBURN")
}

fn strip_query_param(target: &str, key: &str) -> String {
    let Some((path, query)) = target.split_once('?') else {
        return target.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|part| {
            !part.is_empty()
                && part
                    .split_once('=')
                    .map(|(k, _)| k != key)
                    .unwrap_or(*part != key)
        })
        .collect();
    if kept.is_empty() {
        path.to_string()
    } else {
        format!("{path}?{}", kept.join("&"))
    }
}

fn forward_ashburn_seek(addr: &str, target: &str) -> Option<String> {
    let forwarded = strip_query_param(target, "validationToken");
    http_get_json(addr, &forwarded)
        .filter(|b| b.trim_start().starts_with('{') && b.contains("\"host\"") && !b.contains("\"error\""))
}

fn sandbox_endpoint(cfg: &ServerConfig) -> (&str, u16) {
    if let Some(host) = cfg
        .sandbox_host
        .as_deref()
        .map(str::trim)
        .filter(|h| !h.is_empty())
    {
        return (host, cfg.sandbox_port.unwrap_or(cfg.public_port));
    }
    // On edge, coordinator.krunk.io/ws proxies to kn-v10-bridge (127.0.0.1:8085), which drops
    // C2S "sbxh". staging.krunk.io proxies WS directly to kr-server (127.0.0.1:8084).
    if cfg.public_host == "coordinator.krunk.io" {
        return ("staging.krunk.io", cfg.public_port);
    }
    (cfg.public_host.as_str(), cfg.public_port)
}

fn matchmaker_brain_addr(cfg: &ServerConfig) -> Option<String> {
    if let Ok(v) = std::env::var("KR_BRAIN_ADDR") {
        let trimmed = v.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
            return None;
        }
        return Some(trimmed.to_string());
    }
    if cfg.public_port == 443 {
        Some("127.0.0.1:8083".to_string())
    } else {
        None
    }
}

fn http_get_json(addr: &str, target: &str) -> Option<String> {
    let sock_addr: SocketAddr = addr.parse().ok()?;
    let timeout = Duration::from_millis(1500);
    let mut stream = TcpStream::connect_timeout(&sock_addr, timeout).ok()?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let req = format!(
        "GET {target} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAccept: application/json\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).ok()?;
    let sep = find_subslice(&raw, b"\r\n\r\n")?;
    let header = std::str::from_utf8(&raw[..sep]).ok()?;
    let status_line = header.lines().next()?;
    let status_ok = status_line.split_whitespace().nth(1) == Some("200");
    if !status_ok {
        return None;
    }
    let body = &raw[sep + 4..];
    let is_chunked = header
        .lines()
        .any(|l| l.to_ascii_lowercase().starts_with("transfer-encoding:") && l.to_ascii_lowercase().contains("chunked"));
    let decoded = if is_chunked {
        decode_chunked(body)?
    } else {
        body.to_vec()
    };
    String::from_utf8(decoded).ok()
}

fn decode_chunked(input: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < input.len() {
        let rel = find_subslice(&input[pos..], b"\r\n")?;
        let size_str = std::str::from_utf8(&input[pos..pos + rel]).ok()?.trim();
        let size_hex = size_str.split(';').next()?.trim();
        let size = usize::from_str_radix(size_hex, 16).ok()?;
        pos += rel + 2;
        if size == 0 {
            break;
        }
        if pos + size > input.len() {
            return None;
        }
        out.extend_from_slice(&input[pos..pos + size]);
        pos += size;
        if input.get(pos..pos + 2) == Some(b"\r\n") {
            pos += 2;
        }
    }
    Some(out)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn compute_ws_accept(client_key: &str) -> String {
    let mut input = Vec::with_capacity(client_key.len() + WS_GUID.len());
    input.extend_from_slice(client_key.trim().as_bytes());
    input.extend_from_slice(WS_GUID.as_bytes());
    base64_encode(&sha1(&input))
}

fn base64_encode(input: &[u8]) -> String {
    const LUT: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i] as u32;
        let b1 = if i + 1 < input.len() {
            input[i + 1] as u32
        } else {
            0
        };
        let b2 = if i + 2 < input.len() {
            input[i + 2] as u32
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(LUT[((triple >> 18) & 0x3F) as usize] as char);
        out.push(LUT[((triple >> 12) & 0x3F) as usize] as char);
        if i + 1 < input.len() {
            out.push(LUT[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < input.len() {
            out.push(LUT[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

/// Pure-std SHA-1 for RFC 6455 `Sec-WebSocket-Accept`.
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xEFCDAB89;
    let mut h2: u32 = 0x98BADCFE;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xC3D2E1F0;

    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

/// Pure-std SHA-256 for 32-byte (44-char base64) `/generate-token` signatures.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        let vals = [a, b, c, d, e, f, g, hh];
        for i in 0..8 {
            h[i] = h[i].wrapping_add(vals[i]);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_ashburn_seek_returns_remote_host_and_ignores_404() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock brain");
        let addr = listener.local_addr().unwrap().to_string();
        let handle = thread::spawn(move || {
            for _ in 0..2 {
                let (mut sock, _) = listener.accept().unwrap();
                let mut buf = [0u8; 1024];
                let n = sock.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let resp = if (req.contains("ASHBURN5%3A3ezc5") || req.contains("ASHBURN5:3ezc5"))
                    && !req.contains("validationToken=")
                {
                    let body = r#"{"changeReason":null,"gameId":"ASHBURN5:3ezc5","host":"ashburn-5.krunk.io","port":21019,"clientId":"cid-1"}"#;
                    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", body.len(), body)
                } else {
                    let body = r#"{"error":"not found"}"#;
                    format!("HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\n\r\n{}", body.len(), body)
                };
                sock.write_all(resp.as_bytes()).unwrap();
            }
        });

        let ok = forward_ashburn_seek(&addr, "/seek-game?gameId=ASHBURN5:3ezc5&validationToken=123:abc:sig");
        assert!(
            ok.as_deref().is_some_and(|b| b.contains(r#""host":"ashburn-5.krunk.io""#) && b.contains(r#""port":21019"#)),
            "expected remote ASHBURN5 seek response, got: {ok:?}"
        );

        let missing = forward_ashburn_seek(&addr, "/seek-game?gameId=ASHBURN99:nope");
        assert!(missing.is_none(), "expected None on 404, got: {missing:?}");
        handle.join().unwrap();
    }
}
