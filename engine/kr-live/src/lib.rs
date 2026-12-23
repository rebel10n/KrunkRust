//! Live Krunker match client, canonical MessagePack wire codec, RFC 6455 WebSocket + TLS
//! transport, matchmaker client, session auth, and disk account store.

pub mod accounts;
pub mod json;
#[path = "match.rs"]
pub mod r#match;
pub mod matchmaker;
pub mod protocol;
pub mod session;
pub mod session_cache;
pub mod ws;

pub use accounts::{AccountRecord, AccountStore, StoreError};
pub use matchmaker::{
    AccountLookupResponse, MatchmakerClient, MatchmakerConfig, MatchmakerError, PingEndpoint,
    SeekGameRequest, SeekGameResponse,
};
pub use protocol::{
    decode_c2s_frame, decode_s2c_frame, encode_c2s_frame, encode_s2c_frame, encode_value,
    js_number_to_string, AhNumState, C2sPacketId, JsVal, MpReader, MpTag, MpValue, ProtocolError,
    S2cPacketId, ADD_PLAYERS_STRIDE, FLOW_TIMEOUT_MS, HEARTBEAT_INTERVAL_MS, HEARTBEAT_RETRY_MS,
    HEARTBEAT_WATCHDOG_MS, INPUT_TICK_MS, KRUNKER_AHKEY, KRUNKER_AHNUM_EXEMPT_WIRE,
    KRUNKER_AHNUM_STEP, S2C_DEFAULT_TRAILER, S2C_NUMERIC_OPCODE_MAX, S2C_NUMERIC_OPCODE_MIN,
    SYNC_PLAYER_MIN_FIELDS, UPDATE_PLAYERS_STRIDE,
};
pub use r#match::{
    parse_timer_seconds, DamageEvent, EndGameRow, EndGameSummary, HealthEvent, InputFrame,
    JoinParams, KillEvent, MatchClient, MatchError, MatchEvent, MatchState, PlayerState,
    ScoreEvent,
};
pub use session::{
    http_request, http_request_with_tls, AuthChallenge, AuthSession, HttpResponse, LoginOutcome,
    SessionClient, SessionConfig, SessionError, COOKIE_ACCESS_TOKEN, COOKIE_REFRESH_TOKEN,
    DEFAULT_API_BASE, DEFAULT_BETA_API_BASE, DEFAULT_BETA_GAPI_BASE, DEFAULT_CRUCIBLE_BASE,
    DEFAULT_GAPI_BASE, DEFAULT_STAGING_CRUCIBLE_BASE,
};
pub use session_cache::{
    login_body, SessionCache, SessionCacheError, StoredCredential, DEFAULT_SESSION_FILE,
};
pub use ws::{
    ByteStream, NoTlsConnector, ParsedWsUrl, RustlsConnector, TlsConnector, WsClient, WsCloseCode,
    WsError, WsFrame, WsOpcode,
};
