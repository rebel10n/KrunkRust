//! Real RFC 6455 WebSocket client with pluggable [`TlsConnector`] and a default
//! [`RustlsConnector`] backend (TLS 1.2 + TLS 1.3 via `rustls` + `ring` + `webpki-roots`).
//!
//! Transport rules match `sub_B228E0` (`crates/kr-net/src/socket/native.rs:228`):
//! - `wss://` defaults to port 443; `ws://` defaults to port 80
//! - `TCP_NODELAY = 1` on connected TCP sockets
//! - Standard RFC 6455 HTTP Upgrade (`Sec-WebSocket-Key`, `Sec-WebSocket-Version: 13`,
//!   `Sec-WebSocket-Accept` verification; no custom `Sec-WebSocket-Protocol` required)
//! - Close code `1006` emitted on transport / handshake failure
//! - Binary frames (`opcode = 0x02`) carry MessagePack payloads

use std::fmt;
use std::io::{self, Read, Write};
use std::net::TcpStream;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(not(target_arch = "wasm32"))]
use rustls::pki_types::ServerName;
#[cfg(not(target_arch = "wasm32"))]
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const MAX_FRAME_BYTES: usize = 4 * 1024 * 1024; // 4 MiB (krunker_ws.c)

/// Pluggable bidirectional byte stream (plain TCP or TLS-wrapped TCP),
/// mirroring `kr-connect::transport::ByteStream`.
pub trait ByteStream: Read + Write + Send {}
impl<T: Read + Write + Send> ByteStream for T {}

/// Trait for upgrading a connected [`TcpStream`] to TLS for `https://` and `wss://` URLs,
/// mirroring `kr-connect::transport::TlsConnector`.
pub trait TlsConnector {
    fn wrap_tls(&self, host: &str, stream: TcpStream) -> Result<Box<dyn ByteStream>, WsError>;
}

/// Real TLS 1.2 / TLS 1.3 connector backed by `rustls` (`ring` crypto provider + `webpki-roots`).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone)]
pub struct RustlsConnector {
    config: Arc<ClientConfig>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for RustlsConnector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl RustlsConnector {
    pub fn new() -> Self {
        static SHARED_CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();
        let config = SHARED_CONFIG
            .get_or_init(|| {
                let mut root_store = RootCertStore::empty();
                root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
                #[allow(deprecated)]
                let provider = Arc::new(rustls::crypto::ring::default_provider());
                let cfg = ClientConfig::builder_with_provider(provider)
                    .with_safe_default_protocol_versions()
                    .expect("rustls default TLS 1.2/1.3 versions")
                    .with_root_certificates(root_store)
                    .with_no_client_auth();
                Arc::new(cfg)
            })
            .clone();
        Self { config }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl TlsConnector for RustlsConnector {
    fn wrap_tls(&self, host: &str, stream: TcpStream) -> Result<Box<dyn ByteStream>, WsError> {
        let server_name = ServerName::try_from(host.to_string())
            .map_err(|_| WsError::InvalidUrl(format!("invalid TLS server name: {host}")))?;
        let conn = ClientConnection::new(self.config.clone(), server_name)
            .map_err(|e| WsError::TlsError(e.to_string()))?;
        let mut tls_stream = StreamOwned::new(conn, stream);
        // Complete the TLS handshake eagerly so handshake errors surface immediately.
        tls_stream
            .conn
            .complete_io(&mut tls_stream.sock)
            .map_err(WsError::Io)?;
        Ok(Box::new(tls_stream))
    }
}

/// Placeholder TLS connector on `wasm32` where raw TCP + `rustls` are unavailable.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default, Clone, Copy)]
pub struct RustlsConnector;

#[cfg(target_arch = "wasm32")]
impl RustlsConnector {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(target_arch = "wasm32")]
impl TlsConnector for RustlsConnector {
    fn wrap_tls(&self, host: &str, _stream: TcpStream) -> Result<Box<dyn ByteStream>, WsError> {
        Err(WsError::TlsNotAvailable(format!(
            "cannot establish native rustls TLS to {host} on wasm32"
        )))
    }
}

/// Plaintext-only connector that rejects `wss://` / `https://` with [`WsError::TlsNotAvailable`].
#[derive(Debug, Default, Clone, Copy)]
pub struct NoTlsConnector;

impl TlsConnector for NoTlsConnector {
    fn wrap_tls(&self, host: &str, _stream: TcpStream) -> Result<Box<dyn ByteStream>, WsError> {
        Err(WsError::TlsNotAvailable(format!(
            "cannot establish TLS to {host} with NoTlsConnector"
        )))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WsCloseCode {
    Normal = 1000,
    GoingAway = 1001,
    ProtocolError = 1002,
    AbnormalClosure = 1006, // IDA 0xb228e0: *(_WORD *)&ptr[32] = 1006
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WsOpcode {
    Continuation = 0x0,
    Text = 0x1,
    Binary = 0x2,
    Close = 0x8,
    Ping = 0x9,
    Pong = 0xA,
}

impl WsOpcode {
    fn from_byte(b: u8) -> Option<Self> {
        match b & 0x0f {
            0x0 => Some(WsOpcode::Continuation),
            0x1 => Some(WsOpcode::Text),
            0x2 => Some(WsOpcode::Binary),
            0x8 => Some(WsOpcode::Close),
            0x9 => Some(WsOpcode::Ping),
            0xA => Some(WsOpcode::Pong),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsFrame {
    pub fin: bool,
    pub opcode: WsOpcode,
    pub payload: Vec<u8>,
}

#[derive(Debug)]
pub enum WsError {
    InvalidUrl(String),
    TlsNotAvailable(String),
    TlsError(String),
    HandshakeFailed { status_line: String, close_code: u16 },
    InvalidAcceptKey { expected: String, got: String },
    Protocol(String),
    FrameTooLarge(usize),
    Closed(u16),
    Io(io::Error),
}

impl fmt::Display for WsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WsError::InvalidUrl(u) => write!(f, "invalid websocket url: {u}"),
            WsError::TlsNotAvailable(u) => write!(f, "tls not available: {u}"),
            WsError::TlsError(msg) => write!(f, "tls error: {msg}"),
            WsError::HandshakeFailed {
                status_line,
                close_code,
            } => write!(
                f,
                "websocket handshake failed (close {close_code}): {status_line}"
            ),
            WsError::InvalidAcceptKey { expected, got } => write!(
                f,
                "Sec-WebSocket-Accept mismatch: expected {expected}, got {got}"
            ),
            WsError::Protocol(msg) => write!(f, "websocket protocol error: {msg}"),
            WsError::FrameTooLarge(n) => write!(f, "websocket frame exceeds 4 MiB limit: {n}"),
            WsError::Closed(code) => write!(f, "websocket closed with code {code}"),
            WsError::Io(e) => write!(f, "websocket io error: {e}"),
        }
    }
}

impl std::error::Error for WsError {}

impl From<io::Error> for WsError {
    fn from(e: io::Error) -> Self {
        WsError::Io(e)
    }
}

/// Parsed WebSocket URL components matching `sub_B228E0` port defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedWsUrl {
    pub tls: bool,
    pub host: String,
    pub port: u16,
    pub path_and_query: String,
}

pub fn parse_ws_url(url: &str) -> Result<ParsedWsUrl, WsError> {
    // IDA 0xb228e0 lines 311-323: scheme "wss" -> default port 443, else 80
    let (tls, rest) = if let Some(r) = url.strip_prefix("wss://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("ws://") {
        (false, r)
    } else {
        return Err(WsError::InvalidUrl(url.to_string()));
    };

    let (authority, path_and_query) = match rest.find('/') {
        Some(idx) => (&rest[..idx], rest[idx..].to_string()),
        None => (rest, "/".to_string()),
    };

    if authority.is_empty() {
        return Err(WsError::InvalidUrl("missing host".to_string()));
    }

    let default_port = if tls { 443 } else { 80 };
    let (host, port) = if let Some(bracket_end) = authority.find(']') {
        let h = authority
            .strip_prefix('[')
            .ok_or_else(|| WsError::InvalidUrl(url.to_string()))?;
        let host = h[..bracket_end - 1].to_string();
        let after = &authority[bracket_end + 1..];
        let port = if let Some(p) = after.strip_prefix(':') {
            p.parse::<u16>()
                .map_err(|_| WsError::InvalidUrl(url.to_string()))?
        } else {
            default_port
        };
        (host, port)
    } else if let Some((h, p)) = authority.rsplit_once(':') {
        let port = p
            .parse::<u16>()
            .map_err(|_| WsError::InvalidUrl(url.to_string()))?;
        (h.to_string(), port)
    } else {
        (authority.to_string(), default_port)
    };

    if host.is_empty() {
        return Err(WsError::InvalidUrl("missing host".to_string()));
    }

    Ok(ParsedWsUrl {
        tls,
        host,
        port,
        path_and_query,
    })
}

/// Real RFC 6455 WebSocket client over plain TCP (`ws://`) or TLS (`wss://`).
pub struct WsClient {
    stream: Box<dyn ByteStream>,
    mask_state: u64,
    closed: bool,
}

impl WsClient {
    /// Connect to a `ws://` or `wss://` endpoint using the default [`RustlsConnector`].
    pub fn connect(url: &str, extra_headers: &[(&str, &str)]) -> Result<Self, WsError> {
        let tls = RustlsConnector::new();
        Self::connect_with_tls(url, extra_headers, &tls)
    }

    /// Connect using an explicit [`TlsConnector`] implementation.
    pub fn connect_with_tls(
        url: &str,
        extra_headers: &[(&str, &str)],
        tls: &dyn TlsConnector,
    ) -> Result<Self, WsError> {
        let parsed = parse_ws_url(url)?;

        let addr = format!("{}:{}", parsed.host, parsed.port);
        let tcp = TcpStream::connect(&addr)?;
        // IDA 0xb228e0 line 480: setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, &1, 4)
        tcp.set_nodelay(true)?;
        tcp.set_read_timeout(Some(Duration::from_secs(10)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(10)))?;

        let mut stream: Box<dyn ByteStream> = if parsed.tls {
            tls.wrap_tls(&parsed.host, tcp)?
        } else {
            Box::new(tcp)
        };

        let mut seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        if seed == 0 {
            seed = 0x9e37_79b9_7f4a_7c15;
        }
        let mut nonce = [0u8; 16];
        for chunk in nonce.chunks_exact_mut(8) {
            seed = xorshift64(seed);
            chunk.copy_from_slice(&seed.to_le_bytes());
        }
        let ws_key = base64_encode(&nonce);
        let expected_accept = compute_accept_key(&ws_key);

        let default_port = if parsed.tls { 443 } else { 80 };
        let host_header = if parsed.port == default_port {
            parsed.host.clone()
        } else {
            format!("{}:{}", parsed.host, parsed.port)
        };

        let mut req = format!(
            "GET {} HTTP/1.1\r\n\
             Host: {}\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Key: {}\r\n\
             Sec-WebSocket-Version: 13\r\n\
             User-Agent: kr-live/0.1.0\r\n",
            parsed.path_and_query, host_header, ws_key
        );
        for (k, v) in extra_headers {
            req.push_str(k);
            req.push_str(": ");
            req.push_str(v);
            req.push_str("\r\n");
        }
        req.push_str("\r\n");

        stream.write_all(req.as_bytes())?;
        stream.flush()?;

        let mut header_buf = Vec::with_capacity(512);
        let mut byte = [0u8; 1];
        while header_buf.len() < 16384 {
            stream.read_exact(&mut byte)?;
            header_buf.push(byte[0]);
            if header_buf.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        if !header_buf.ends_with(b"\r\n\r\n") {
            return Err(WsError::HandshakeFailed {
                status_line: "incomplete HTTP response headers".to_string(),
                close_code: WsCloseCode::AbnormalClosure as u16,
            });
        }

        let header_str = String::from_utf8_lossy(&header_buf);
        let mut lines = header_str.split("\r\n");
        let status_line = lines.next().unwrap_or("").to_string();
        if !status_line.contains(" 101 ") {
            return Err(WsError::HandshakeFailed {
                status_line,
                close_code: WsCloseCode::AbnormalClosure as u16,
            });
        }

        let mut accept_header = None;
        for line in lines {
            if let Some((name, val)) = line.split_once(':') {
                if name.trim().eq_ignore_ascii_case("sec-websocket-accept") {
                    accept_header = Some(val.trim().to_string());
                }
            }
        }

        match accept_header {
            Some(got) if got == expected_accept => {}
            Some(got) => {
                return Err(WsError::InvalidAcceptKey {
                    expected: expected_accept,
                    got,
                });
            }
            None => {
                return Err(WsError::InvalidAcceptKey {
                    expected: expected_accept,
                    got: String::new(),
                });
            }
        }

        Ok(Self {
            stream,
            mask_state: seed ^ 0xd6e8_feb8_6659_fd93,
            closed: false,
        })
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Send a client->server masked WebSocket frame.
    pub fn send_frame(&mut self, opcode: WsOpcode, payload: &[u8]) -> Result<(), WsError> {
        if self.closed {
            return Err(WsError::Closed(WsCloseCode::Normal as u16));
        }
        if payload.len() > MAX_FRAME_BYTES {
            return Err(WsError::FrameTooLarge(payload.len()));
        }

        let mut out = Vec::with_capacity(14 + payload.len());
        out.push(0x80 | (opcode as u8));

        let len = payload.len();
        if len < 126 {
            out.push(0x80 | (len as u8));
        } else if len <= u16::MAX as usize {
            out.push(0x80 | 126);
            out.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            out.push(0x80 | 127);
            out.extend_from_slice(&(len as u64).to_be_bytes());
        }

        self.mask_state = xorshift64(self.mask_state);
        let mask = (self.mask_state as u32).to_be_bytes();
        out.extend_from_slice(&mask);

        for (i, &b) in payload.iter().enumerate() {
            out.push(b ^ mask[i & 3]);
        }

        self.stream.write_all(&out)?;
        self.stream.flush()?;
        Ok(())
    }

    pub fn send_binary(&mut self, payload: &[u8]) -> Result<(), WsError> {
        self.send_frame(WsOpcode::Binary, payload)
    }

    pub fn send_pong(&mut self, payload: &[u8]) -> Result<(), WsError> {
        self.send_frame(WsOpcode::Pong, payload)
    }

    pub fn close(&mut self, code: u16) -> Result<(), WsError> {
        if !self.closed {
            let _ = self.send_frame(WsOpcode::Close, &code.to_be_bytes());
            self.closed = true;
        }
        Ok(())
    }

    /// Read the next WebSocket frame from the server (handles automatic Pong on Ping).
    pub fn read_frame(&mut self) -> Result<WsFrame, WsError> {
        loop {
            let mut hdr = [0u8; 2];
            self.stream.read_exact(&mut hdr)?;
            let fin = (hdr[0] & 0x80) != 0;
            let opcode = WsOpcode::from_byte(hdr[0])
                .ok_or_else(|| WsError::Protocol(format!("unknown opcode: 0x{:02x}", hdr[0])))?;
            let masked = (hdr[1] & 0x80) != 0;
            let len_byte = hdr[1] & 0x7f;

            let payload_len: usize = if len_byte < 126 {
                usize::from(len_byte)
            } else if len_byte == 126 {
                let mut ext = [0u8; 2];
                self.stream.read_exact(&mut ext)?;
                usize::from(u16::from_be_bytes(ext))
            } else {
                let mut ext = [0u8; 8];
                self.stream.read_exact(&mut ext)?;
                u64::from_be_bytes(ext) as usize
            };

            if payload_len > MAX_FRAME_BYTES {
                return Err(WsError::FrameTooLarge(payload_len));
            }

            let mut mask = [0u8; 4];
            if masked {
                self.stream.read_exact(&mut mask)?;
            }

            let mut payload = vec![0u8; payload_len];
            if payload_len > 0 {
                self.stream.read_exact(&mut payload)?;
                if masked {
                    for (i, b) in payload.iter_mut().enumerate() {
                        *b ^= mask[i & 3];
                    }
                }
            }

            match opcode {
                WsOpcode::Ping => {
                    self.send_pong(&payload)?;
                    continue;
                }
                WsOpcode::Pong => continue,
                WsOpcode::Close => {
                    let code = if payload.len() >= 2 {
                        u16::from_be_bytes([payload[0], payload[1]])
                    } else {
                        WsCloseCode::Normal as u16
                    };
                    self.closed = true;
                    return Err(WsError::Closed(code));
                }
                _ => {
                    return Ok(WsFrame {
                        fin,
                        opcode,
                        payload,
                    });
                }
            }
        }
    }
}

/// Compute `Sec-WebSocket-Accept = base64(SHA-1(key + GUID))` per RFC 6455 Section 4.2.2.
pub fn compute_accept_key(sec_websocket_key: &str) -> String {
    let mut input = Vec::with_capacity(sec_websocket_key.len() + WS_GUID.len());
    input.extend_from_slice(sec_websocket_key.as_bytes());
    input.extend_from_slice(WS_GUID.as_bytes());
    let digest = sha1(&input);
    base64_encode(&digest)
}

fn xorshift64(mut x: u64) -> u64 {
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

/// Standard FIPS 180-4 SHA-1 used exclusively for RFC 6455 WebSocket handshake verification.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 80];
    for chunk in padded.chunks_exact(64) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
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

pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 { u32::from(chunk[1]) } else { 0 };
        let b2 = if chunk.len() > 2 { u32::from(chunk[2]) } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}
