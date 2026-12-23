//! Real Krunker server connection crate: MessagePack wire protocol, RFC 6455
//! WebSocket transport, full 9-flow backend contract (`matchmaker.rs`), and
//! in-match session state machine (`session.rs`).
//!
//! Every protocol primitive is ported directly from the IDA-decompiled shipped
//! binary (`_meta/ida-playable/`), and every HTTP/WS flow matches the live
//! capture in `/home/dev/src/krunker-frontend/traffic/CONTRACT.json`.

pub mod cache;
pub mod jsonpack;
pub mod matchmaker;
pub mod protocol;
pub mod session;
pub mod snapshot;
pub mod transport;
pub mod wire;

pub use wire::{
    decode_s2c_frame, encode_c2s_enter, encode_c2s_input, encode_c2s_input_window,
    encode_c2s_load, encode_c2s_pong, encode_c2s_sync_pong, encode_c2s_welcome, encode_wire_frame,
    EnterPayload, InputFrame15, PlayerStride13, S2cPacket, SyncTimeEntry, WireError,
};

pub use cache::{
    now_unix_seconds, parse_cache_control, sha256_bytes, sha256_hex, CacheHitKind, CacheMeta,
    CachedFetchResult, DiskCache, DEFAULT_DATA_MAX_AGE_S, IMMUTABLE_MAX_AGE_S,
};
pub use jsonpack::{
    decode_jsonpack, parse_skins_catalog, JsonPackError, JsonPackStats, JsonPackValue, SkinEntry,
    SkinId,
};
pub use snapshot::{
    boot_hydrate_from_snapshot_http, hydrate_cache_from_snapshot, maybe_gunzip_snapshot,
    HydrationReport, SnapEntry, SnapHeader, SnapReadError, SnapReader, KRSNAP_MAGIC,
};

pub use matchmaker::{
    AuthSession, BackendEndpoints, HttpRequestSpec, PingList, ValidationToken, BETA_API_BASE,
    BETA_GAPI_BASE, BETA_MATCHMAKER_BASE, DEFAULT_DATA_QUERY_VERSION, DEFAULT_LUAU_VERSION,
    PROD_API_BASE, PROD_GAPI_BASE, PROD_MATCHMAKER_BASE, STAGING_AUTH_BASE,
};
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
