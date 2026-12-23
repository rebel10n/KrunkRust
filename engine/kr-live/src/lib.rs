//! Live Krunker match client, backend contract types, MessagePack wire codec,
//! RFC 6455 WebSocket transport, matchmaker client, session auth, and disk account store.

pub mod accounts;
pub mod json;
#[path = "match.rs"]
pub mod r#match;
pub mod matchmaker;
pub mod protocol;
pub mod session;
pub mod ws;

pub use accounts::{AccountRecord, AccountStore, StoreError};
pub use matchmaker::{
    AccountLookupResponse, MatchmakerClient, MatchmakerConfig, MatchmakerError, PingEndpoint,
    SeekGameRequest, SeekGameResponse,
};
pub use protocol::{
    AhNumState, C2sPacketId, JsVal, MpReader, MpTag, MpValue, ProtocolError, S2cPacketId,
    KRUNKER_AHKEY, KRUNKER_AHNUM_EXEMPT_WIRE, KRUNKER_AHNUM_STEP,
};
pub use r#match::{
    DamageEvent, HealthEvent, InputFrame, JoinParams, KillEvent, MatchClient, MatchError,
    MatchEvent, MatchState, PlayerState, ScoreEvent,
};
pub use session::{
    AuthChallenge, AuthSession, LoginOutcome, SessionClient, SessionConfig, SessionError,
    DEFAULT_API_BASE, DEFAULT_BETA_API_BASE, DEFAULT_BETA_GAPI_BASE, DEFAULT_GAPI_BASE,
};
pub use ws::{WsClient, WsCloseCode, WsError, WsFrame, WsOpcode};
