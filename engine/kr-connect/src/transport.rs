//! RFC 6455 WebSocket client transport using only `std` (zero external crates).
//!
//! TCP + plaintext `ws://` is implemented in full. TLS (`wss://`) is abstracted
//! behind [`TlsConnector`] so a TLS backend (rustls, native-tls, or BoringSSL)
//! can be plugged in without changing the framing or session layers.
//!
//! Port defaults, `TCP_NODELAY`, and abnormal close code `1006` follow
//! `crates/kr-net/src/socket/native.rs:228` (`IDA 0xb228e0`).

use std::fmt;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/// Standard RFC 6455 WebSocket close status codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WsCloseCode(pub u16);

impl WsCloseCode {
    pub const NORMAL: Self = Self(1000);
    pub const GOING_AWAY: Self = Self(1001);
    pub const PROTOCOL_ERROR: Self = Self(1002);
    pub const UNSUPPORTED_DATA: Self = Self(1003);
    /// Emitted by `sub_B228E0` (`IDA 0xb228e0`) on transport/handshake failure.
    pub const ABNORMAL_CLOSURE: Self = Self(1006);
    pub const POLICY_VIOLATION: Self = Self(1008);
    pub const MESSAGE_TOO_BIG: Self = Self(1009);
    pub const INTERNAL_ERROR: Self = Self(1011);
}

/// RFC 6455 frame opcodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum WsOpcode {
    Continuation = 0x0,
    Text = 0x1,
    Binary = 0x2,
    Close = 0x8,
    Ping = 0x9,
    Pong = 0xA,
}

impl WsOpcode {
    pub fn from_byte(b: u8) -> Result<Self, TransportError> {
        match b & 0x0F {
            0x0 => Ok(Self::Continuation),
            0x1 => Ok(Self::Text),
            0x2 => Ok(Self::Binary),
            0x8 => Ok(Self::Close),
            0x9 => Ok(Self::Ping),
            0xA => Ok(Self::Pong),
            other => Err(TransportError::Protocol(format!(
                "invalid websocket opcode 0x{other:02x}"
            ))),
        }
    }
}

/// Decoded RFC 6455 WebSocket frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsFrame {
    pub fin: bool,
    pub opcode: WsOpcode,
    pub payload: Vec<u8>,
}

impl WsFrame {
    pub fn binary(payload: Vec<u8>) -> Self {
        Self {
            fin: true,
            opcode: WsOpcode::Binary,
            payload,
        }
    }

    pub fn text(text: impl Into<String>) -> Self {
        Self {
            fin: true,
            opcode: WsOpcode::Text,
            payload: text.into().into_bytes(),
        }
    }

    pub fn ping(payload: Vec<u8>) -> Self {
        Self {
            fin: true,
            opcode: WsOpcode::Ping,
            payload,
        }
    }

    pub fn pong(payload: Vec<u8>) -> Self {
        Self {
            fin: true,
            opcode: WsOpcode::Pong,
            payload,
        }
    }

    pub fn close(code: WsCloseCode, reason: &str) -> Self {
        let mut payload = Vec::with_capacity(2 + reason.len());
        payload.extend_from_slice(&code.0.to_be_bytes());
        payload.extend_from_slice(reason.as_bytes());
        Self {
            fin: true,
            opcode: WsOpcode::Close,
            payload,
        }
    }

    pub fn close_code(&self) -> Option<WsCloseCode> {
        if self.opcode == WsOpcode::Close && self.payload.len() >= 2 {
            Some(WsCloseCode(u16::from_be_bytes([
                self.payload[0],
                self.payload[1],
            ])))
        } else {
            None
        }
    }
}

/// Transport error returned by the WebSocket layer.
#[derive(Debug)]
pub enum TransportError {
    Io(io::Error),
    InvalidUrl(String),
    HandshakeFailed(String),
    Protocol(String),
    TlsUnsupported(String),
    Closed(WsCloseCode, String),
    /// Server-side IP reputation / anti-VPN disconnect (`Connection Banned 0x3`, `code 000009`).
    BannedDatacenterEgress { reason: String, code: String },
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::InvalidUrl(s) => write!(f, "invalid url: {s}"),
            Self::HandshakeFailed(s) => write!(f, "websocket handshake failed: {s}"),
            Self::Protocol(s) => write!(f, "websocket protocol error: {s}"),
            Self::TlsUnsupported(s) => write!(f, "tls backend not configured: {s}"),
            Self::Closed(code, reason) => write!(f, "websocket closed ({}): {reason}", code.0),
            Self::BannedDatacenterEgress { reason, code } => {
                write!(f, "banned datacenter egress ({code}): {reason}")
            }
        }
    }
}

impl std::error::Error for TransportError {}

impl From<io::Error> for TransportError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// Pluggable bidirectional byte stream (plain TCP or TLS-wrapped TCP).
pub trait ByteStream: Read + Write + Send {}
impl<T: Read + Write + Send> ByteStream for T {}

/// Trait for upgrading a connected [`TcpStream`] to TLS for `wss://` URLs.
pub trait TlsConnector {
    fn wrap_tls(
        &self,
        host: &str,
        stream: TcpStream,
    ) -> Result<Box<dyn ByteStream>, TransportError>;
}

/// Default TLS connector when no TLS backend crate is linked.
/// Rejects `wss://` with [`TransportError::TlsUnsupported`] rather than silently downgrading.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoTlsConnector;

impl TlsConnector for NoTlsConnector {
    fn wrap_tls(
        &self,
        host: &str,
        _stream: TcpStream,
    ) -> Result<Box<dyn ByteStream>, TransportError> {
        Err(TransportError::TlsUnsupported(format!(
            "cannot establish wss:// TLS to {host} without a TlsConnector implementation"
        )))
    }
}

/// Parsed WebSocket URL components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedWsUrl {
    pub is_tls: bool,
    pub host: String,
    pub port: u16,
    pub path_and_query: String,
}

impl ParsedWsUrl {
    // IDA 0xb228e0
    // C: scheme == "wss" -> default port 443, else 80 (lines 311-323)
    pub fn parse(url: &str) -> Result<Self, TransportError> {
        let (is_tls, rest) = if let Some(r) = url.strip_prefix("wss://") {
            (true, r)
        } else if let Some(r) = url.strip_prefix("ws://") {
            (false, r)
        } else {
            return Err(TransportError::InvalidUrl(format!(
                "expected ws:// or wss:// scheme in {url}"
            )));
        };

        let (authority, path_and_query) = match rest.find('/') {
            Some(idx) => (&rest[..idx], rest[idx..].to_string()),
            None => (rest, "/".to_string()),
        };

        if authority.is_empty() {
            return Err(TransportError::InvalidUrl("missing host".to_string()));
        }

        let default_port = if is_tls { 443 } else { 80 };
        let (host, port) = if let Some(stripped) = authority.strip_prefix('[') {
            let end = stripped
                .find(']')
                .ok_or_else(|| TransportError::InvalidUrl("unclosed ipv6 bracket".to_string()))?;
            let h = stripped[..end].to_string();
            let after = &stripped[end + 1..];
            let p = if let Some(port_str) = after.strip_prefix(':') {
                port_str
                    .parse::<u16>()
                    .map_err(|_| TransportError::InvalidUrl(format!("bad port: {port_str}")))?
            } else {
                default_port
            };
            (h, p)
        } else if let Some((h, p_str)) = authority.rsplit_once(':') {
            let p = p_str
                .parse::<u16>()
                .map_err(|_| TransportError::InvalidUrl(format!("bad port: {p_str}")))?;
            (h.to_string(), p)
        } else {
            (authority.to_string(), default_port)
        };

        Ok(Self {
            is_tls,
            host,
            port,
            path_and_query,
        })
    }
}

/// Live RFC 6455 WebSocket connection.
pub struct WsStream {
    inner: Box<dyn ByteStream>,
    mask_outgoing: bool,
    mask_state: u64,
    closed: bool,
}

impl WsStream {
    /// Connect to a `ws://` or `wss://` URL using the supplied [`TlsConnector`].
    // IDA 0xb228e0
    // C: setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, 1) + RFC 6455 upgrade
    pub fn connect_with_tls(
        url: &str,
        user_agent: &str,
        tls: &dyn TlsConnector,
        timeout: Option<Duration>,
    ) -> Result<Self, TransportError> {
        Self::connect_via_egress(url, None, user_agent, tls, timeout)
    }

    /// Connect to a `ws://` or `wss://` URL, optionally dialing an explicit clean-egress
    /// or in-house server `(host, port)` while preserving the URL's `Host` header and path.
    // IDA 0xb228e0
    pub fn connect_via_egress(
        url: &str,
        egress_override: Option<(&str, u16)>,
        user_agent: &str,
        tls: &dyn TlsConnector,
        timeout: Option<Duration>,
    ) -> Result<Self, TransportError> {
        let parsed = ParsedWsUrl::parse(url)?;
        let (dial_host, dial_port) = egress_override.unwrap_or((parsed.host.as_str(), parsed.port));
        let tcp = TcpStream::connect((dial_host, dial_port))?;
        let _ = tcp.set_nodelay(true);
        if let Some(t) = timeout {
            let _ = tcp.set_read_timeout(Some(t));
            let _ = tcp.set_write_timeout(Some(t));
        }

        let mut inner: Box<dyn ByteStream> = if parsed.is_tls {
            tls.wrap_tls(&parsed.host, tcp)?
        } else {
            Box::new(tcp)
        };

        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let mut mask_state = seed ^ 0xA5A5_5A5A_F0F0_0F0F;

        let mut nonce = [0u8; 16];
        for chunk in nonce.chunks_exact_mut(4) {
            mask_state = xorshift64(mask_state);
            chunk.copy_from_slice(&(mask_state as u32).to_le_bytes());
        }
        let sec_key = base64_encode(&nonce);
        let expected_accept = compute_ws_accept(&sec_key);

        let host_header = if (parsed.is_tls && parsed.port == 443)
            || (!parsed.is_tls && parsed.port == 80)
        {
            parsed.host.clone()
        } else {
            format!("{}:{}", parsed.host, parsed.port)
        };

        let req = format!(
            "GET {} HTTP/1.1\r\n\
             Host: {}\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Key: {}\r\n\
             Sec-WebSocket-Version: 13\r\n\
             User-Agent: {}\r\n\
             \r\n",
            parsed.path_and_query, host_header, sec_key, user_agent
        );
        inner.write_all(req.as_bytes())?;
        inner.flush()?;

        let header_bytes = read_http_header_block(&mut *inner)?;
        let header_str = std::str::from_utf8(&header_bytes)
            .map_err(|_| TransportError::HandshakeFailed("non-utf8 handshake response".into()))?;

        let mut lines = header_str.split("\r\n");
        let status_line = lines.next().unwrap_or("");
        if !status_line.starts_with("HTTP/1.1 101") && !status_line.starts_with("HTTP/1.0 101") {
            return Err(TransportError::HandshakeFailed(format!(
                "expected HTTP 101 Switching Protocols, got: {status_line}"
            )));
        }

        let mut accept_ok = false;
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim().eq_ignore_ascii_case("sec-websocket-accept")
                    && v.trim() == expected_accept
                {
                    accept_ok = true;
                }
            }
        }
        if !accept_ok {
            return Err(TransportError::HandshakeFailed(
                "missing or mismatched Sec-WebSocket-Accept header".into(),
            ));
        }

        Ok(Self {
            inner,
            mask_outgoing: true,
            mask_state,
            closed: false,
        })
    }

    /// Connect to a plaintext `ws://` URL.
    pub fn connect_plain(url: &str, timeout: Option<Duration>) -> Result<Self, TransportError> {
        Self::connect_with_tls(url, "KrunkerNative/10.0.11", &NoTlsConnector, timeout)
    }

    /// Accept a server-side RFC 6455 handshake on an already-connected stream
    /// (used for loopback tests and local dev relays).
    pub fn accept_server(mut tcp: TcpStream) -> Result<(Self, String), TransportError> {
        let _ = tcp.set_nodelay(true);
        let header_bytes = read_http_header_block(&mut tcp)?;
        let header_str = std::str::from_utf8(&header_bytes)
            .map_err(|_| TransportError::HandshakeFailed("non-utf8 client request".into()))?;
        let mut lines = header_str.split("\r\n");
        let request_line = lines.next().unwrap_or("").to_string();
        let mut key = None;
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim().eq_ignore_ascii_case("sec-websocket-key") {
                    key = Some(v.trim().to_string());
                }
            }
        }
        let key = key.ok_or_else(|| {
            TransportError::HandshakeFailed("missing Sec-WebSocket-Key".to_string())
        })?;
        let accept = compute_ws_accept(&key);
        let resp = format!(
            "HTTP/1.1 101 Switching Protocols\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Accept: {accept}\r\n\
             \r\n"
        );
        tcp.write_all(resp.as_bytes())?;
        tcp.flush()?;
        Ok((
            Self {
                inner: Box::new(tcp),
                mask_outgoing: false,
                mask_state: 0x1234_5678_9ABC_DEF0,
                closed: false,
            },
            request_line,
        ))
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Encode and write one RFC 6455 frame.
    pub fn write_frame(&mut self, frame: &WsFrame) -> Result<(), TransportError> {
        if self.closed {
            return Err(TransportError::Closed(
                WsCloseCode::ABNORMAL_CLOSURE,
                "stream already closed".into(),
            ));
        }

        let mut header = Vec::with_capacity(14);
        let b0 = (if frame.fin { 0x80 } else { 0x00 }) | (frame.opcode as u8);
        header.push(b0);

        let mask_bit = if self.mask_outgoing { 0x80 } else { 0x00 };
        let len = frame.payload.len();
        if len <= 125 {
            header.push(mask_bit | (len as u8));
        } else if len <= 0xFFFF {
            header.push(mask_bit | 126);
            header.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            header.push(mask_bit | 127);
            header.extend_from_slice(&(len as u64).to_be_bytes());
        }

        if self.mask_outgoing {
            self.mask_state = xorshift64(self.mask_state);
            let mask_key = (self.mask_state as u32).to_be_bytes();
            header.extend_from_slice(&mask_key);
            self.inner.write_all(&header)?;

            let mut masked = frame.payload.clone();
            for (i, b) in masked.iter_mut().enumerate() {
                *b ^= mask_key[i & 3];
            }
            self.inner.write_all(&masked)?;
        } else {
            self.inner.write_all(&header)?;
            self.inner.write_all(&frame.payload)?;
        }
        self.inner.flush()?;

        if frame.opcode == WsOpcode::Close {
            self.closed = true;
        }
        Ok(())
    }

    /// Read one RFC 6455 frame. Automatically replies with Pong to incoming Ping frames.
    pub fn read_frame(&mut self) -> Result<WsFrame, TransportError> {
        loop {
            let frame = self.read_raw_frame()?;
            match frame.opcode {
                WsOpcode::Ping => {
                    let pong = WsFrame::pong(frame.payload.clone());
                    let _ = self.write_frame(&pong);
                    return Ok(frame);
                }
                WsOpcode::Close => {
                    self.closed = true;
                    return Ok(frame);
                }
                _ => return Ok(frame),
            }
        }
    }

    fn read_raw_frame(&mut self) -> Result<WsFrame, TransportError> {
        let mut head = [0u8; 2];
        if let Err(e) = self.inner.read_exact(&mut head) {
            self.closed = true;
            if e.kind() == io::ErrorKind::UnexpectedEof {
                return Err(TransportError::Closed(
                    WsCloseCode::ABNORMAL_CLOSURE,
                    "unexpected eof".into(),
                ));
            }
            return Err(TransportError::Io(e));
        }

        let fin = (head[0] & 0x80) != 0;
        let opcode = WsOpcode::from_byte(head[0])?;
        let masked = (head[1] & 0x80) != 0;
        let len_byte = head[1] & 0x7F;

        let payload_len: usize = match len_byte {
            0..=125 => len_byte as usize,
            126 => {
                let mut ext = [0u8; 2];
                self.inner.read_exact(&mut ext)?;
                u16::from_be_bytes(ext) as usize
            }
            127 => {
                let mut ext = [0u8; 8];
                self.inner.read_exact(&mut ext)?;
                let n = u64::from_be_bytes(ext);
                usize::try_from(n)
                    .map_err(|_| TransportError::Protocol("frame length overflow".into()))?
            }
            _ => unreachable!(),
        };

        let mask_key = if masked {
            let mut mk = [0u8; 4];
            self.inner.read_exact(&mut mk)?;
            Some(mk)
        } else {
            None
        };

        let mut payload = vec![0u8; payload_len];
        if payload_len > 0 {
            self.inner.read_exact(&mut payload)?;
        }
        if let Some(mk) = mask_key {
            for (i, b) in payload.iter_mut().enumerate() {
                *b ^= mk[i & 3];
            }
        }

        Ok(WsFrame {
            fin,
            opcode,
            payload,
        })
    }

    pub fn close(&mut self, code: WsCloseCode, reason: &str) -> Result<(), TransportError> {
        if !self.closed {
            self.write_frame(&WsFrame::close(code, reason))?;
        }
        Ok(())
    }
}

fn read_http_header_block<R: Read + ?Sized>(r: &mut R) -> Result<Vec<u8>, TransportError> {
    let mut buf = Vec::with_capacity(512);
    let mut byte = [0u8; 1];
    while buf.len() < 16_384 {
        r.read_exact(&mut byte)?;
        buf.push(byte[0]);
        if buf.ends_with(b"\r\n\r\n") {
            return Ok(buf);
        }
    }
    Err(TransportError::HandshakeFailed(
        "http header block exceeded 16 KiB".into(),
    ))
}

fn xorshift64(mut x: u64) -> u64 {
    if x == 0 {
        x = 0x9E37_79B9_7F4A_7C15;
    }
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

/// Compute RFC 6455 `Sec-WebSocket-Accept = Base64(SHA-1(key + GUID))`.
pub fn compute_ws_accept(sec_key: &str) -> String {
    let mut input = Vec::with_capacity(sec_key.len() + WS_GUID.len());
    input.extend_from_slice(sec_key.as_bytes());
    input.extend_from_slice(WS_GUID.as_bytes());
    let digest = sha1(&input);
    base64_encode(&digest)
}

/// Pure-Rust SHA-1 (FIPS 180-4) used exclusively for RFC 6455 Sec-WebSocket-Accept.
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

    let mut w = [0u32; 80];
    for chunk in msg.chunks_exact(64) {
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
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

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc6455_accept_vector() {
        // RFC 6455 Section 1.3 example key
        assert_eq!(
            compute_ws_accept("dGhlIHNhbXBsZSBub25jZQ=="),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
    }

    #[test]
    fn parses_ws_and_wss_urls() {
        let a = ParsedWsUrl::parse("wss://fra-01.krunker.io/ws?gameId=FRA:ab12c").unwrap();
        assert!(a.is_tls);
        assert_eq!(a.host, "fra-01.krunker.io");
        assert_eq!(a.port, 443);
        assert_eq!(a.path_and_query, "/ws?gameId=FRA:ab12c");

        let b = ParsedWsUrl::parse("ws://127.0.0.1:5082/ws?gameId=LOCAL:1").unwrap();
        assert!(!b.is_tls);
        assert_eq!(b.host, "127.0.0.1");
        assert_eq!(b.port, 5082);
        assert_eq!(b.path_and_query, "/ws?gameId=LOCAL:1");
    }
}
