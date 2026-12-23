//! Real Krunker server connection crate: MessagePack wire protocol, RFC 6455
//! WebSocket transport, matchmaker client, and in-match session state machine.
//!
//! Every protocol primitive is ported directly from the IDA-decompiled shipped
//! binary (`_meta/ida-playable/`). See `INTEGRATION.md` for `kr-app` hook points.

pub mod protocol;
pub mod session;
pub mod transport;

pub use protocol::{
    decode_js_value, decode_token, encode_js_value, js_number_to_string, JsValue, MsgPackReader,
    MsgPackToken,
};
pub use session::{
    AuthLookupRequest, GameSession, MatchEvent, MatchmakerRequest, SeekResponse, SessionState,
    DEFAULT_CLIENT_VERSION, DEFAULT_MATCHMAKER_URL,
};
pub use transport::{
    NoTlsConnector, TlsConnector, TransportError, WsCloseCode, WsFrame, WsOpcode, WsStream,
};
