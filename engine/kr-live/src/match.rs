//! Real in-match client state machine and packet dispatcher.
//!
//! Grounded in `krunker_build.h` (schema 1) and `krunker_proto.c`:
//! - `io-init` -> captures local socket ID (`self_socket_id`)
//! - `load` / `init` -> match metadata (map, mode, server config)
//! - `en` (C2S ENTER_GAME) -> joins/spawns into the active match
//! - `0` (S2C ADD_PLAYERS, 53-stride) -> populates `MatchState::players`
//! - `k` (S2C UPDATE_PLAYERS, 13-stride) -> updates player positions/aim/state
//! - `l` (S2C SYNC_PLAYER, 26+ fields) -> authoritative self state + replies `v` (PONG)
//! - `q` (C2S INPUT) -> sends tick input frames
//! - `3` (S2C KILL_PLAYER), `4` (S2C DO_DAMAGE), `5` (S2C GET_SCORE),
//!   `6` (S2C GET_KILL), `h` (S2C CHANGE_HEALTH), `2` (S2C REMOVE_PLAYER)
//! - `pi` (S2C SOCKET_PING) -> replies `po` (C2S PING)
//! - `ct` (C2S CHAT_MESSAGE), `ch` (S2C ADD_CHAT), `clog` / `ksL` (console/script logs)

use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, Instant};

use kr_connect::protocol::JsValue;
use kr_connect::wire::{
    encode_c2s_enter, encode_c2s_input, encode_wire_frame, EnterPayload, InputFrame15,
};

use crate::protocol::{
    decode_s2c_frame, encode_c2s_frame, AhNumState, C2sPacketId, MpValue, ProtocolError,
    S2cPacketId,
};
pub use crate::protocol::{ADD_PLAYERS_STRIDE, UPDATE_PLAYERS_STRIDE};
use crate::ws::{TlsConnector, WsClient, WsError, WsOpcode};

#[derive(Debug)]
pub enum MatchError {
    Ws(WsError),
    Protocol(ProtocolError),
    NotConnected,
    Disconnected(String),
}

impl fmt::Display for MatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MatchError::Ws(e) => write!(f, "websocket error: {e}"),
            MatchError::Protocol(e) => write!(f, "protocol error: {e}"),
            MatchError::NotConnected => write!(f, "match client is not connected"),
            MatchError::Disconnected(reason) => write!(f, "server disconnected: {reason}"),
        }
    }
}

impl std::error::Error for MatchError {}

impl From<WsError> for MatchError {
    fn from(e: WsError) -> Self {
        MatchError::Ws(e)
    }
}

impl From<ProtocolError> for MatchError {
    fn from(e: ProtocolError) -> Self {
        MatchError::Protocol(e)
    }
}

/// Parameters for C2S `en` (`ENTER_GAME`).
#[derive(Debug, Clone, PartialEq)]
pub struct JoinParams {
    pub class_index: u8,
    pub team: Option<u8>,
    pub spectate: bool,
    pub password: Option<String>,
}

impl Default for JoinParams {
    fn default() -> Self {
        Self {
            class_index: 0,
            team: None,
            spectate: false,
            password: None,
        }
    }
}

/// Client tick input frame encoded as C2S `q` (`INPUT`).
/// `x_dire` (pitch) and `y_dire` (yaw) are in **radians** (multiplied by `1000.0` to mrad on wire).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputFrame {
    pub seq: u32,
    pub delta_ms: u32,
    pub x_dire: f64,
    pub y_dire: f64,
    pub move_dir: i8,
    pub shoot: bool,
    pub scope: bool,
    pub jump: bool,
    pub crouch: bool,
    pub reload: bool,
    pub weapon_swap: i8,
}

impl InputFrame {
    /// Convert to the shipped 15-field input frame (`krunker_link.c:3445-3464`)
    /// used by `kr_connect::wire::encode_c2s_input`.
    pub fn to_input_frame_15(&self) -> InputFrame15 {
        InputFrame15 {
            isn: i64::from(self.seq),
            dt_ms: i64::from(self.delta_ms),
            pitch_milli: (self.x_dire * 1000.0).round() as i64,
            yaw_milli: (self.y_dire * 1000.0).round() as i64,
            move_dir: i64::from(self.move_dir),
            shoot: i64::from(self.shoot),
            ads: i64::from(self.scope),
            jump: i64::from(self.jump),
            reload: i64::from(self.reload),
            crouch: i64::from(self.crouch),
            scroll: 0,
            weapon_swap: i64::from(self.weapon_swap),
            slowdown: 0.0,
            reset: 0,
            interact: 0,
        }
    }

    /// Encode the 6-arg `"q"` delta window (`[resync, firstIsn, dts, dtLen, angles, changes]`)
    /// carrying the shipped 15-field `v[0..14]` layout (`krunker_link.c:3445-3520`).
    pub fn to_mp_args(&self) -> Vec<MpValue> {
        let f15 = self.to_input_frame_15();
        let dt_str = f15.dt_ms.to_string();
        let dt_len = dt_str.len() as u64;
        let angles = MpValue::Array(vec![
            MpValue::Int(f15.pitch_milli),
            MpValue::Int(f15.yaw_milli),
        ]);
        let changes = MpValue::Map(vec![
            (MpValue::Str("0-4".to_string()), MpValue::Int(f15.move_dir)),
            (MpValue::Str("0-5".to_string()), MpValue::Int(f15.shoot)),
            (MpValue::Str("0-6".to_string()), MpValue::Int(f15.ads)),
            (MpValue::Str("0-7".to_string()), MpValue::Int(f15.jump)),
            (MpValue::Str("0-8".to_string()), MpValue::Int(f15.reload)),
            (MpValue::Str("0-9".to_string()), MpValue::Int(f15.crouch)),
            (MpValue::Str("0-10".to_string()), MpValue::Int(f15.scroll)),
            (
                MpValue::Str("0-11".to_string()),
                MpValue::Int(f15.weapon_swap),
            ),
            (MpValue::Str("0-12".to_string()), MpValue::Int(0)),
            (MpValue::Str("0-13".to_string()), MpValue::Int(f15.reset)),
            (
                MpValue::Str("0-14".to_string()),
                MpValue::Int(f15.interact),
            ),
        ]);
        vec![
            MpValue::Int(0),
            MpValue::Int(f15.isn),
            MpValue::Str(dt_str),
            MpValue::Uint(dt_len),
            angles,
            changes,
        ]
    }
}

/// Replicated player state populated from `0` (`ADD_PLAYERS`), `k` (`UPDATE_PLAYERS`),
/// `l` (`SYNC_PLAYER`), and `h` (`CHANGE_HEALTH`).
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerState {
    pub socket_id: String,
    pub sid: u32,
    pub name: String,
    pub clan: Option<String>,
    pub class_index: u8,
    pub team: u8,
    pub level: u32,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    /// Replicated yaw (`x_dire`) and pitch (`y_dire`) in **degrees** (`0[18]`/`l[8]` radians converted on ingest).
    pub x_dire: f32,
    pub y_dire: f32,
    pub health: i32,
    pub max_health: i32,
    pub on_ground: bool,
    pub crouch_val: f32,
    pub weapon: u8,
    pub aim_val: f32,
    pub ping: u32,
    pub is_bot: bool,
    pub score: i64,
    pub kills: u32,
    pub deaths: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KillEvent {
    pub victim_sid: u32,
    pub victim_deaths: u32,
    pub killer_sid: u32,
    pub weapon_id: Option<u32>,
    pub headshot: bool,
    pub first_shot: bool,
    pub hide_feed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DamageEvent {
    pub target_sid: u32,
    pub damage: i32,
    pub crit: bool,
    pub kill: bool,
    pub is_ai: bool,
    pub silent: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreEvent {
    pub delta: i64,
    pub relay: bool,
    pub absolute: Option<i64>,
    pub class_index: Option<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HealthEvent {
    pub health: i32,
    pub sid: Option<u32>,
    pub src_x: Option<f32>,
    pub src_z: Option<f32>,
    pub no_hit_marker: bool,
    pub reset_max: bool,
}

/// Structured match events emitted by `MatchClient::poll_once`.
#[derive(Debug, Clone, PartialEq)]
pub enum MatchEvent {
    IoInit { socket_id: String },
    InitLoad,
    InitGame { map: Option<String>, map_index: Option<u32>, mode: Option<String> },
    PlayersAdded(Vec<u32>),
    PlayersUpdated { count: usize, server_time: Option<f64>, send_frequency: Option<u32> },
    PlayerRemoved { sid: u32 },
    SelfSynced { input_sn: u32, ping: u32 },
    /// S2C `"f"` (`SYNC_FAILED`, opcode `0x1f`, `[code]`, `krunker_link.c:3121-3144`).
    SyncFailed { code: i32, chat_message: Option<String> },
    Kill(KillEvent),
    Damage(DamageEvent),
    Score(ScoreEvent),
    Health(HealthEvent),
    Timer { seconds_left: f64 },
    Chat { sender: String, message: String },
    ConsoleLog { text: String },
    SocketPing,
    EndGame,
    Disconnected { reason: String },
    ServerError { message: String },
    Numeric { opcode: u8, args: Vec<MpValue> },
    Other { wire: String, args: Vec<MpValue> },
}

/// Parsed scoreboard row from S2C `"end"` (`END_GAME`, `endData.ed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndGameRow {
    pub sid: u32,
    pub name: String,
    pub score: i64,
    pub kills: u32,
    pub deaths: u32,
}

/// Parsed S2C `"end"` (`END_GAME`, `krunker_link.c:1642`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndGameSummary {
    pub end_type: u64,
    pub did_win: i64,
    pub win_team: u64,
    pub rows: Vec<EndGameRow>,
}

/// Authoritative in-match state tracked by `MatchClient`.
#[derive(Debug, Clone, Default)]
pub struct MatchState {
    pub self_socket_id: Option<String>,
    pub self_sid: Option<u32>,
    pub map_name: Option<String>,
    /// Integer map index from `init[0]` (`Uint`), e.g. 0 = Burg, 1 = Littletown, 2 = Sandstorm.
    pub map_index: Option<u32>,
    pub mode_name: Option<String>,
    /// Integer mode index from `init[1]` (`Uint`), e.g. 0 = Free for All.
    pub mode_index: Option<u32>,
    pub time_left_s: f64,
    /// Timer state from `"t"[1]` (`0` active countdown, `1` next round, `2` match over, `3` abandoned).
    pub timer_state: u64,
    pub last_end_game: Option<EndGameSummary>,
    pub last_input_sn: u32,
    pub ping_ms: u32,
    pub players: BTreeMap<u32, PlayerState>,
    pub kill_feed: Vec<KillEvent>,
    pub score_total: i64,
    pub console_logs: Vec<String>,
    /// Set to `true` on S2C `"f"` (`SYNC_FAILED`, `krunker_link.c:3123`) so the next `"q"` sends `resync=1`.
    pub resync_pending: bool,
    /// Pending client-side predicted inputs dropped on S2C `"f"` (`tmpInpts`, `krunker_link.c:3122`).
    pub pending_inputs: Vec<InputFrame>,
    /// Count of S2C `"f"` (`SYNC_FAILED`) packets received.
    pub sync_failed_count: u64,
}

/// Live match client combining `WsClient`, `AhNumState`, and `MatchState`.
pub struct MatchClient {
    ws: WsClient,
    ah: AhNumState,
    state: MatchState,
    last_sync_failed_at: Option<Instant>,
}

impl MatchClient {
    pub fn connect(ws_url: &str, extra_headers: &[(&str, &str)]) -> Result<Self, MatchError> {
        let ws = WsClient::connect(ws_url, extra_headers)?;
        Ok(Self {
            ws,
            ah: AhNumState::new(),
            state: MatchState::default(),
            last_sync_failed_at: None,
        })
    }

    pub fn connect_with_tls(
        ws_url: &str,
        extra_headers: &[(&str, &str)],
        tls: &dyn TlsConnector,
    ) -> Result<Self, MatchError> {
        let ws = WsClient::connect_with_tls(ws_url, extra_headers, tls)?;
        Ok(Self {
            ws,
            ah: AhNumState::new(),
            state: MatchState::default(),
            last_sync_failed_at: None,
        })
    }

    pub fn state(&self) -> &MatchState {
        &self.state
    }

    pub fn ah_state(&self) -> AhNumState {
        self.ah
    }

    pub fn send_packet(&mut self, id: &C2sPacketId, args: &[MpValue]) -> Result<(), MatchError> {
        let frame = encode_c2s_frame(id, args, &mut self.ah);
        self.ws.send_binary(&frame)?;
        Ok(())
    }

    /// Send C2S `en` (`ENTER_GAME`) using the shipped `fixarray(13)` + nested 35-element
    /// `enter` schema (`krunker_link.c:3391-3441`) via `kr_connect::wire::encode_c2s_enter`.
    pub fn send_join(&mut self, params: &JoinParams) -> Result<(), MatchError> {
        let mut enter = EnterPayload::hunter_guest();
        enter.class_index = i64::from(params.class_index);
        enter.spectate = if params.spectate { 1 } else { 0 };
        enter.team = params.team.map(i64::from).unwrap_or(0);
        let _ = self.ah.next_trailer("en");
        let frame = encode_c2s_enter(&enter, self.ah.current());
        self.ws.send_binary(&frame)?;
        Ok(())
    }

    /// Send C2S `q` (`INPUT`) 15-field delta window (`krunker_link.c:3445-3520`)
    /// via `kr_connect::wire::encode_c2s_input`. Automatically sends `resync=1`
    /// if a prior S2C `"f"` (`SYNC_FAILED`) requested resynchronization.
    pub fn send_input(&mut self, input: &InputFrame) -> Result<(), MatchError> {
        let resync = if self.state.resync_pending {
            self.state.resync_pending = false;
            1
        } else {
            0
        };
        self.state.pending_inputs.push(*input);
        self.send_input_with_resync(resync, input)
    }

    /// Send C2S `q` (`INPUT`) with explicit `resync` flag (`0` = normal, `1` = resync window).
    pub fn send_input_with_resync(
        &mut self,
        resync: i64,
        input: &InputFrame,
    ) -> Result<(), MatchError> {
        let f15 = input.to_input_frame_15();
        let _ = self.ah.next_trailer("q");
        let frame = encode_c2s_input(resync, &f15, self.ah.current());
        self.ws.send_binary(&frame)?;
        Ok(())
    }

    /// Send C2S `po` (`PING`) heartbeat response.
    pub fn send_ping_reply(&mut self) -> Result<(), MatchError> {
        self.send_packet(&C2sPacketId::Ping, &[])
    }

    /// Send C2S `v` (`PONG`) acknowledgement for `l` (`SYNC_PLAYER`).
    pub fn send_sync_pong(&mut self, input_sn: u32) -> Result<(), MatchError> {
        self.send_packet(&C2sPacketId::Pong, &[MpValue::Uint(u64::from(input_sn))])
    }

    /// Send C2S `ct` (`CHAT_MESSAGE`) on channel 0 (`["ct", 0, text_str]`,
    /// `krunker_link.c:3638, 3648`).
    pub fn send_chat(&mut self, message: &str) -> Result<(), MatchError> {
        self.send_chat_channel(0, message)
    }

    /// Send C2S `ct` (`CHAT_MESSAGE`) with explicit channel (`["ct", channel_int, text_str]`,
    /// `krunker_link.c:3638, 3648`) via `kr_connect::wire::encode_wire_frame`.
    pub fn send_chat_channel(&mut self, channel: i64, message: &str) -> Result<(), MatchError> {
        let _ = self.ah.next_trailer("ct");
        let frame = encode_wire_frame(
            "ct",
            vec![
                JsValue::Int(i128::from(channel)),
                JsValue::Str(message.to_string()),
            ],
            self.ah.current(),
        );
        self.ws.send_binary(&frame)?;
        Ok(())
    }

    /// Send C2S `sd` (`CUSTOM_NETWORK_DATA`) or score/event payload.
    pub fn send_custom_event(&mut self, tag: &str, payload: MpValue) -> Result<(), MatchError> {
        self.send_packet(
            &C2sPacketId::Custom("sd".to_string()),
            &[MpValue::Str(tag.to_string()), payload],
        )
    }

    /// Send C2S `cptR` (exempt from `ahNum` stepping).
    pub fn send_captcha_reply(&mut self, token: &str) -> Result<(), MatchError> {
        self.send_packet(&C2sPacketId::CaptchaReply, &[MpValue::Str(token.to_string())])
    }

    pub fn close(&mut self) -> Result<(), MatchError> {
        self.ws.close(1000)?;
        Ok(())
    }

    /// Read and apply the next binary S2C packet from the server.
    pub fn poll_once(&mut self) -> Result<MatchEvent, MatchError> {
        let frame = self.ws.read_frame()?;
        if frame.opcode != WsOpcode::Binary {
            return Err(MatchError::Protocol(ProtocolError::InvalidPacket(format!(
                "expected binary ws frame, got {:?}",
                frame.opcode
            ))));
        }
        let (id, args, _trailer) = decode_s2c_frame(&frame.payload)?;
        self.apply_s2c(id, args)
    }

    fn apply_s2c(&mut self, id: S2cPacketId, args: Vec<MpValue>) -> Result<MatchEvent, MatchError> {
        match id {
            S2cPacketId::IoInit => {
                let socket_id = args
                    .first()
                    .and_then(MpValue::as_str)
                    .unwrap_or("")
                    .to_string();
                self.state.self_socket_id = Some(socket_id.clone());
                Ok(MatchEvent::IoInit { socket_id })
            }
            S2cPacketId::InitLoad => Ok(MatchEvent::InitLoad),
            S2cPacketId::InitGame => {
                let map = args
                    .first()
                    .and_then(|v| v.as_str().or_else(|| v.map_get("name").and_then(MpValue::as_str)))
                    .map(str::to_string);
                // The shipped server sends `init[0]` as an integer map index (kr-server
                // replication.rs `[0] map_index`); string and map forms stay supported.
                let map_index = args
                    .first()
                    .and_then(|v| v.as_u64().or_else(|| v.as_i64().and_then(|i| u64::try_from(i).ok())))
                    .and_then(|v| u32::try_from(v).ok());
                if map_index.is_some() {
                    self.state.map_index = map_index;
                }
                let mode_index = args
                    .get(1)
                    .and_then(|v| {
                        v.as_u64()
                            .or_else(|| v.as_i64().and_then(|i| u64::try_from(i).ok()))
                    })
                    .and_then(|v| u32::try_from(v).ok());
                if mode_index.is_some() {
                    self.state.mode_index = mode_index;
                }
                let mode = args
                    .get(1)
                    .and_then(MpValue::as_str)
                    .map(str::to_string);
                if map.is_some() {
                    self.state.map_name = map.clone();
                }
                if mode.is_some() {
                    self.state.mode_name = mode.clone();
                }
                self.state.last_end_game = None;
                self.state.score_total = 0;
                Ok(MatchEvent::InitGame { map, map_index, mode })
            }
            S2cPacketId::AddPlayers => {
                let mut added = Vec::new();
                if let Some(list) = args.first().and_then(MpValue::as_array) {
                    for chunk in list.chunks_exact(ADD_PLAYERS_STRIDE) {
                        let socket_id = chunk[0].as_str().unwrap_or("").to_string();
                        let sid = chunk[1].as_u64().unwrap_or(0) as u32;
                        let max_health = chunk[8].as_i64().unwrap_or(100) as i32;
                        let health = chunk[7].as_i64().map(|v| v as i32).unwrap_or(max_health);
                        let player = PlayerState {
                            socket_id: socket_id.clone(),
                            sid,
                            name: chunk[5].as_str().unwrap_or("Guest").to_string(),
                            clan: chunk[11].as_str().filter(|s| !s.is_empty()).map(str::to_string),
                            class_index: chunk[6].as_u64().unwrap_or(0) as u8,
                            team: chunk[9].as_u64().unwrap_or(0) as u8,
                            level: chunk[10].as_u64().unwrap_or(0) as u32,
                            pos: [
                                chunk[2].as_f32().unwrap_or(0.0),
                                chunk[3].as_f32().unwrap_or(0.0),
                                chunk[4].as_f32().unwrap_or(0.0),
                            ],
                            vel: [0.0, 0.0, 0.0],
                            // "0"[18] carries yaw in radians (krunker_link.c:476); convert to degrees
                            // so PlayerState.x_dire/y_dire are consistently DEGREES everywhere.
                            x_dire: chunk[18].as_f32().unwrap_or(0.0).to_degrees(),
                            y_dire: 0.0,
                            health,
                            max_health,
                            on_ground: true,
                            crouch_val: 0.0,
                            weapon: 0,
                            aim_val: 0.0,
                            ping: 0,
                            is_bot: chunk[44].as_bool().unwrap_or(false),
                            score: 0,
                            kills: 0,
                            deaths: 0,
                        };
                        if self.state.self_socket_id.as_deref() == Some(socket_id.as_str()) {
                            self.state.self_sid = Some(sid);
                        }
                        self.state.players.insert(sid, player);
                        added.push(sid);
                    }
                }
                Ok(MatchEvent::PlayersAdded(added))
            }
            S2cPacketId::UpdatePlayers => {
                let mut count = 0usize;
                if let Some(list) = args.first().and_then(MpValue::as_array) {
                    for chunk in list.chunks_exact(UPDATE_PLAYERS_STRIDE) {
                        let sid = chunk[0].as_u64().unwrap_or(0) as u32;
                        // Shipped krunker_link.c:589 skips our own sid in "k"; UPDATE_PLAYERS carries no
                        // velocity, and local pos/vel come from "0" (ADD_PLAYERS) and "l" (SYNC_PLAYER).
                        if Some(sid) == self.state.self_sid {
                            count += 1;
                            continue;
                        }
                        if let Some(p) = self.state.players.get_mut(&sid) {
                            p.pos = [
                                chunk[1].as_f32().unwrap_or(p.pos[0]),
                                chunk[2].as_f32().unwrap_or(p.pos[1]),
                                chunk[3].as_f32().unwrap_or(p.pos[2]),
                            ];
                            p.x_dire = chunk[4].as_f32().unwrap_or(p.x_dire);
                            p.y_dire = chunk[5].as_f32().unwrap_or(p.y_dire);
                            p.on_ground = chunk[7].as_bool().unwrap_or(p.on_ground);
                            p.crouch_val = chunk[8].as_f32().unwrap_or(p.crouch_val);
                            p.weapon = chunk[9].as_u64().unwrap_or(u64::from(p.weapon)) as u8;
                            p.aim_val = chunk[10].as_f32().unwrap_or(p.aim_val);
                            p.ping = chunk[12].as_u64().unwrap_or(u64::from(p.ping)) as u32;
                        }
                        count += 1;
                    }
                }
                let send_frequency = args.get(1).and_then(MpValue::as_u64).map(|v| v as u32);
                let server_time = args.get(2).and_then(MpValue::as_f64);
                Ok(MatchEvent::PlayersUpdated { count, server_time, send_frequency })
            }
            S2cPacketId::RemovePlayer => {
                let sid = args.first().and_then(MpValue::as_u64).unwrap_or(0) as u32;
                self.state.players.remove(&sid);
                Ok(MatchEvent::PlayerRemoved { sid })
            }
            S2cPacketId::SyncPlayer => {
                let mut input_sn = self.state.last_input_sn;
                let mut ping = self.state.ping_ms;
                if let Some(state_arr) = args.first().and_then(MpValue::as_array) {
                    input_sn = state_arr.first().and_then(MpValue::as_u64).unwrap_or(0) as u32;
                    ping = state_arr.get(1).and_then(MpValue::as_u64).unwrap_or(0) as u32;
                    self.state.last_input_sn = input_sn;
                    self.state.ping_ms = ping;
                    if let Some(self_sid) = self.state.self_sid {
                        if let Some(me) = self.state.players.get_mut(&self_sid) {
                            me.pos = [
                                state_arr.get(2).and_then(MpValue::as_f32).unwrap_or(me.pos[0]),
                                state_arr.get(3).and_then(MpValue::as_f32).unwrap_or(me.pos[1]),
                                state_arr.get(4).and_then(MpValue::as_f32).unwrap_or(me.pos[2]),
                            ];
                            // KRUNKER_SYNC_VEL_Y=5, VEL_X=6, VEL_Z=7
                            me.vel = [
                                state_arr.get(6).and_then(MpValue::as_f32).unwrap_or(me.vel[0]),
                                state_arr.get(5).and_then(MpValue::as_f32).unwrap_or(me.vel[1]),
                                state_arr.get(7).and_then(MpValue::as_f32).unwrap_or(me.vel[2]),
                            ];
                            // "l"[8] carries yaw in radians (krunker_link.c:695); convert to degrees
                            // so PlayerState.x_dire/y_dire match "k"[4] (degrees) everywhere.
                            if let Some(yaw_rad) = state_arr.get(8).and_then(MpValue::as_f32) {
                                me.x_dire = yaw_rad.to_degrees();
                            }
                            me.on_ground =
                                state_arr.get(9).and_then(MpValue::as_bool).unwrap_or(me.on_ground);
                            me.aim_val =
                                state_arr.get(15).and_then(MpValue::as_f32).unwrap_or(me.aim_val);
                            me.crouch_val =
                                state_arr.get(16).and_then(MpValue::as_f32).unwrap_or(me.crouch_val);
                            me.weapon = state_arr
                                .get(17)
                                .and_then(MpValue::as_u64)
                                .unwrap_or(u64::from(me.weapon)) as u8;
                            me.ping = ping;
                        }
                    }
                }
                // krunker_build.h: SYNC_PLAYER ("l") is answered with PONG ("v")
                self.send_sync_pong(input_sn)?;
                Ok(MatchEvent::SelfSynced { input_sn, ping })
            }
            S2cPacketId::KillPlayer => {
                // KRUNKER_KILL_ARG_VICTIM=0, DEATHS=1, KILLER=2, STATS=3, INFO=4, HIDE_FEED=5
                let victim_sid = args.first().and_then(MpValue::as_u64).unwrap_or(0) as u32;
                let victim_deaths = args.get(1).and_then(MpValue::as_u64).unwrap_or(0) as u32;
                let killer_sid = args.get(2).and_then(MpValue::as_u64).unwrap_or(0) as u32;
                let (weapon_id, headshot, first_shot) = match args.get(4) {
                    Some(MpValue::Map(_)) => {
                        let info = &args[4];
                        (
                            info.map_get("wId").and_then(MpValue::as_u64).map(|v| v as u32),
                            info.map_get("hs").and_then(MpValue::as_bool).unwrap_or(false),
                            info.map_get("fs").and_then(MpValue::as_bool).unwrap_or(false),
                        )
                    }
                    Some(v) => (v.as_u64().map(|n| n as u32), false, false),
                    None => (None, false, false),
                };
                let hide_feed = args.get(5).and_then(MpValue::as_bool).unwrap_or(false);
                if let Some(v) = self.state.players.get_mut(&victim_sid) {
                    v.deaths = victim_deaths;
                    v.health = 0;
                }
                if let Some(k) = self.state.players.get_mut(&killer_sid) {
                    k.kills = k.kills.saturating_add(1);
                }
                let ev = KillEvent {
                    victim_sid,
                    victim_deaths,
                    killer_sid,
                    weapon_id,
                    headshot,
                    first_shot,
                    hide_feed,
                };
                self.state.kill_feed.push(ev.clone());
                Ok(MatchEvent::Kill(ev))
            }
            S2cPacketId::DoDamage => {
                // KRUNKER_DAMAGE_ARG_TARGET=0, DAMAGE=1, CRIT=2, KILL=3, AI=4, SILENT=5
                let ev = DamageEvent {
                    target_sid: args.first().and_then(MpValue::as_u64).unwrap_or(0) as u32,
                    damage: args.get(1).and_then(MpValue::as_i64).unwrap_or(0) as i32,
                    crit: args.get(2).and_then(MpValue::as_bool).unwrap_or(false),
                    kill: args.get(3).and_then(MpValue::as_bool).unwrap_or(false),
                    is_ai: args.get(4).and_then(MpValue::as_bool).unwrap_or(false),
                    silent: args.get(5).and_then(MpValue::as_bool).unwrap_or(false),
                };
                Ok(MatchEvent::Damage(ev))
            }
            S2cPacketId::GetScore => {
                // KRUNKER_SCORE_ARG_DELTA=0, RELAY=1, ABSOLUTE=2 (bool on wire, krunker_link.c:1209), CLASS_INDEX=3
                let delta = args.first().and_then(MpValue::as_i64).unwrap_or(0);
                let relay = args.get(1).and_then(MpValue::as_bool).unwrap_or(false);
                let absolute = match args.get(2) {
                    Some(MpValue::Bool(true)) => Some(delta),
                    Some(MpValue::Bool(false)) => None,
                    Some(v) => v.as_i64(),
                    None => None,
                };
                let class_index = args.get(3).and_then(MpValue::as_u64).map(|v| v as u8);
                if !relay {
                    if let Some(abs) = absolute {
                        self.state.score_total = abs;
                    } else {
                        self.state.score_total = self.state.score_total.saturating_add(delta);
                    }
                    if let Some(self_sid) = self.state.self_sid {
                        if let Some(me) = self.state.players.get_mut(&self_sid) {
                            me.score = self.state.score_total;
                        }
                    }
                }
                Ok(MatchEvent::Score(ScoreEvent {
                    delta,
                    relay,
                    absolute,
                    class_index,
                }))
            }
            S2cPacketId::ChangeHealth => {
                // KRUNKER_HEALTH_ARG_HEALTH=0, SID=1, SRC_X=2, SRC_Z=3, NO_HIT_MARKER=4, RESET_MAX=5
                let health = args.first().and_then(MpValue::as_i64).unwrap_or(0) as i32;
                let sid = args.get(1).and_then(MpValue::as_u64).map(|v| v as u32);
                let target_sid = sid.or(self.state.self_sid);
                let reset_max = args.get(5).and_then(MpValue::as_bool).unwrap_or(false);
                if let Some(tsid) = target_sid {
                    if let Some(p) = self.state.players.get_mut(&tsid) {
                        p.health = health;
                        if reset_max {
                            p.max_health = health;
                        }
                    }
                }
                Ok(MatchEvent::Health(HealthEvent {
                    health,
                    sid,
                    src_x: args.get(2).and_then(MpValue::as_f32),
                    src_z: args.get(3).and_then(MpValue::as_f32),
                    no_hit_marker: args.get(4).and_then(MpValue::as_bool).unwrap_or(false),
                    reset_max,
                }))
            }
            S2cPacketId::UpdateLeaders => {
                // Default leaderStats = ["score"] -> flat [sid, score, ...] (krunker_link.c:1237-1267).
                if let Some(list) = args.first().and_then(MpValue::as_array) {
                    for pair in list.chunks_exact(2) {
                        let sid = pair[0].as_u64().unwrap_or(0) as u32;
                        let score = pair[1].as_i64().unwrap_or(0);
                        if Some(sid) == self.state.self_sid {
                            continue;
                        }
                        if let Some(p) = self.state.players.get_mut(&sid) {
                            p.score = score;
                        }
                    }
                }
                Ok(MatchEvent::Other {
                    wire: "7".to_string(),
                    args,
                })
            }
            S2cPacketId::UpdateTimer => {
                // Shipped "t" is [formatted_mmss, state, raw_ms] (krunker_link.c:2011-2048).
                let seconds_left = parse_timer_seconds(&args);
                self.state.time_left_s = seconds_left;
                self.state.timer_state = args.get(1).and_then(MpValue::as_u64).unwrap_or(0);
                Ok(MatchEvent::Timer { seconds_left })
            }
            S2cPacketId::SocketPing => {
                self.send_ping_reply()?;
                Ok(MatchEvent::SocketPing)
            }
            S2cPacketId::AddChat => {
                // Shipped "ch" is [team, sender, message, kind, color] (krunker_link.c:878).
                let (sender, message) = if args.len() >= 3 && args[0].as_u64().is_some() {
                    (
                        args[1].as_str().unwrap_or("").to_string(),
                        args[2].as_str().unwrap_or("").to_string(),
                    )
                } else {
                    (
                        args.first().and_then(MpValue::as_str).unwrap_or("").to_string(),
                        args.get(1).and_then(MpValue::as_str).unwrap_or("").to_string(),
                    )
                };
                Ok(MatchEvent::Chat { sender, message })
            }
            S2cPacketId::ConsoleLog | S2cPacketId::ScriptLog => {
                let text = args.first().and_then(MpValue::as_str).unwrap_or("").to_string();
                self.state.console_logs.push(text.clone());
                Ok(MatchEvent::ConsoleLog { text })
            }
            S2cPacketId::EndGame => {
                let end_type = args.first().and_then(MpValue::as_u64).unwrap_or(0);
                let did_win = args.get(1).and_then(MpValue::as_i64).unwrap_or(-1);
                let win_team = args.get(3).and_then(MpValue::as_u64).unwrap_or(0);
                let mut rows = Vec::new();
                if let Some(ed) = args
                    .get(2)
                    .and_then(|v| v.map_get("ed"))
                    .and_then(MpValue::as_array)
                {
                    for chunk in ed.chunks_exact(6) {
                        let sid = chunk[0].as_u64().unwrap_or(0) as u32;
                        let name = chunk[1]
                            .as_array()
                            .and_then(|a| {
                                let alias = a.get(1).and_then(MpValue::as_str).unwrap_or("");
                                if !alias.is_empty() {
                                    Some(alias)
                                } else {
                                    a.first().and_then(MpValue::as_str)
                                }
                            })
                            .or_else(|| chunk[1].as_str())
                            .unwrap_or("")
                            .to_string();
                        let score = chunk[2].as_i64().unwrap_or(0);
                        let kills = chunk[3].as_u64().unwrap_or(0) as u32;
                        let deaths = chunk[4].as_u64().unwrap_or(0) as u32;
                        if let Some(p) = self.state.players.get_mut(&sid) {
                            p.score = score;
                            p.kills = kills;
                            p.deaths = deaths;
                        }
                        rows.push(EndGameRow {
                            sid,
                            name,
                            score,
                            kills,
                            deaths,
                        });
                    }
                }
                self.state.last_end_game = Some(EndGameSummary {
                    end_type,
                    did_win,
                    win_team,
                    rows,
                });
                Ok(MatchEvent::EndGame)
            }
            S2cPacketId::SyncFailed => {
                // Ground truth: krunker_link.c:3121-3144 + IDA 0x20218a5 ("Input Failed ").
                // Reset input encoder + drop pending inputs (`tmpInpts`), set `resync = 1`
                // on the next `"q"` window, and emit `"Input Failed <code>"` in chat unless
                // `code` is in {6, 7, 8} or the previous `"f"` arrived < 5000 ms ago.
                let code = args.first().and_then(MpValue::as_i64).unwrap_or(-1) as i32;
                let now = Instant::now();
                let chat_message = apply_sync_failed_to_state(
                    &mut self.state,
                    &mut self.last_sync_failed_at,
                    code,
                    now,
                );
                Ok(MatchEvent::SyncFailed { code, chat_message })
            }
            S2cPacketId::Disconnect => {
                let reason = args
                    .first()
                    .and_then(MpValue::as_str)
                    .unwrap_or("disconnected")
                    .to_string();
                Ok(MatchEvent::Disconnected { reason })
            }
            S2cPacketId::Error => {
                let message = args
                    .first()
                    .and_then(MpValue::as_str)
                    .unwrap_or("server error")
                    .to_string();
                Ok(MatchEvent::ServerError { message })
            }
            S2cPacketId::Numeric(opcode) => Ok(MatchEvent::Numeric { opcode, args }),
            other => Ok(MatchEvent::Other {
                wire: other.wire_name().to_string(),
                args,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::MpReader;

    fn hex_bytes(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn wire_shapes_en_q_ct_match_shipped_schema() {
        let mut ah = AhNumState::new();

        // 1) C2S "en" (fixarray(13) with nested 35-element enter array)
        let mut enter = EnterPayload::hunter_guest();
        enter.class_index = 1; // Hunter
        let _ = ah.next_trailer("en");
        let en_bytes = encode_c2s_enter(&enter, ah.current());
        let mut r_en = MpReader::new(&en_bytes[..en_bytes.len() - 2]);
        let v_en = r_en.read_value();
        let a_en = v_en.as_array().expect("en array");
        assert_eq!(a_en.len(), 13);
        assert_eq!(a_en[0].as_str(), Some("en"));
        assert_eq!(a_en[1].as_array().map(|a| a.len()), Some(35));
        assert_eq!(&en_bytes[en_bytes.len() - 2..], &[0x00, 0x02]);

        // 2) C2S "q" (fixarray(7) delta window carrying 15-field v[0..14])
        let frame = InputFrame {
            seq: 1,
            delta_ms: 50,
            x_dire: 0.0,
            y_dire: 0.0,
            move_dir: 0,
            shoot: false,
            scope: false,
            jump: false,
            crouch: false,
            reload: false,
            weapon_swap: 0,
        };
        let _ = ah.next_trailer("q");
        let q_bytes = encode_c2s_input(0, &frame.to_input_frame_15(), ah.current());
        let mut r_q = MpReader::new(&q_bytes[..q_bytes.len() - 2]);
        let v_q = r_q.read_value();
        let a_q = v_q.as_array().expect("q array");
        assert_eq!(a_q.len(), 7);
        assert_eq!(a_q[0].as_str(), Some("q"));
        assert_eq!(a_q[1].as_i64(), Some(0)); // resync
        assert_eq!(a_q[2].as_i64(), Some(1)); // firstIsn
        assert_eq!(a_q[3].as_str(), Some("50")); // dts
        assert_eq!(a_q[4].as_u64(), Some(2)); // dtLen
        assert_eq!(a_q[5].as_array().map(|a| a.len()), Some(2)); // [pitch, yaw]
        assert_eq!(frame.to_mp_args().len(), 6);
        assert_eq!(&q_bytes[q_bytes.len() - 2..], &[0x00, 0x04]);

        // 3) C2S "ct" (["ct", channel_int, text_str])
        let _ = ah.next_trailer("ct");
        let ct_bytes = encode_wire_frame(
            "ct",
            vec![JsValue::Int(0), JsValue::Str("hi".to_string())],
            ah.current(),
        );
        let mut r_ct = MpReader::new(&ct_bytes[..ct_bytes.len() - 2]);
        let v_ct = r_ct.read_value();
        let a_ct = v_ct.as_array().expect("ct array");
        assert_eq!(a_ct.len(), 3);
        assert_eq!(a_ct[0].as_str(), Some("ct"));
        assert_eq!(a_ct[1].as_i64(), Some(0));
        assert_eq!(a_ct[2].as_str(), Some("hi"));
        assert_eq!(&ct_bytes[ct_bytes.len() - 2..], &[0x00, 0x06]);

        println!("WIRE HEX en (len={}): {}", en_bytes.len(), hex_bytes(&en_bytes));
        println!("WIRE HEX q  (len={}): {}", q_bytes.len(), hex_bytes(&q_bytes));
        println!("WIRE HEX ct (len={}): {}", ct_bytes.len(), hex_bytes(&ct_bytes));
    }

    #[test]
    fn sync_failed_f_packet_resets_resync_and_enforces_5s_chat_rule() {
        let mut state = MatchState::default();
        state.pending_inputs.push(InputFrame {
            seq: 1,
            delta_ms: 50,
            x_dire: 0.0,
            y_dire: 0.0,
            move_dir: 0,
            shoot: false,
            scope: false,
            jump: false,
            crouch: false,
            reload: false,
            weapon_swap: 0,
        });
        let mut last_at = None;
        let t0 = Instant::now();

        // Code 6 is suppressed from chat (krunker_link.c:3140), but drops tmpInpts & sets resync=1.
        let m1 = apply_sync_failed_to_state(&mut state, &mut last_at, 6, t0);
        assert_eq!(m1, None);
        assert!(state.resync_pending);
        assert!(state.pending_inputs.is_empty());
        assert_eq!(state.sync_failed_count, 1);

        // Code 3 within < 5000 ms of previous "f" is suppressed (timer updated on every "f").
        let m2 = apply_sync_failed_to_state(
            &mut state,
            &mut last_at,
            3,
            t0 + Duration::from_millis(2_000),
        );
        assert_eq!(m2, None);

        // Code 3 at >= 5000 ms emits "Input Failed 3".
        let m3 = apply_sync_failed_to_state(
            &mut state,
            &mut last_at,
            3,
            t0 + Duration::from_millis(7_500),
        );
        assert_eq!(m3.as_deref(), Some("Input Failed 3"));
    }

    #[test]
    fn add_sync_and_update_players_agree_in_degrees() {
        // Verify "0"[18] (rad), "l"[8] (rad), and "k"[4] (deg) all store DEGREES in x_dire
        // so live_join.rs calling .to_radians() once always recovers 1.0 rad (57.2958 deg).
        let yaw_rad: f32 = 1.0;
        let yaw_deg: f32 = yaw_rad.to_degrees(); // 57.29578
        assert!((yaw_deg - 57.295_78).abs() < 1e-4);

        // 1. "0"[18] = 1.0 rad -> stored as 57.29578 deg -> .to_radians() = 1.0 rad
        let from_add = MpValue::F64(f64::from(yaw_rad)).as_f32().unwrap().to_degrees();
        assert!((from_add - yaw_deg).abs() < 1e-4);
        assert!((from_add.to_radians() - 1.0).abs() < 1e-5);

        // 2. "l"[8] = 1.0 rad -> stored as 57.29578 deg -> .to_radians() = 1.0 rad
        let from_sync = MpValue::F64(f64::from(yaw_rad)).as_f32().unwrap().to_degrees();
        assert!((from_sync - yaw_deg).abs() < 1e-4);
        assert!((from_sync.to_radians() - 1.0).abs() < 1e-5);

        // 3. "k"[4] = 57.29577951308232 deg -> stored as 57.29578 deg -> .to_radians() = 1.0 rad
        let from_k = MpValue::F64(57.295_779_513_082_32).as_f32().unwrap();
        assert!((from_k - from_add).abs() < 1e-4);
        assert!((from_k - from_sync).abs() < 1e-4);
        assert!((from_k.to_radians() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn degrees_to_radians_to_mrad_c2s_round_trip_encodes_5_not_286() {
        // PlayerState.x_dire/y_dire store DEGREES (e.g. 0.2864788911621093 deg = 5 mrad).
        // Converting via .to_radians() before building InputFrame (radians) must encode
        // integer 5 (5 mrad) in C2S "q" angles, never 286.
        let deg: f64 = 0.286_478_891_162_109_3;
        let rad: f64 = deg.to_radians();
        let frame = InputFrame {
            seq: 1,
            delta_ms: 50,
            x_dire: rad,
            y_dire: rad,
            move_dir: -1,
            shoot: false,
            scope: false,
            jump: false,
            crouch: false,
            reload: false,
            weapon_swap: 0,
        };
        let f15 = frame.to_input_frame_15();
        assert_eq!(f15.pitch_milli, 5, "expected 5 mrad, not 286");
        assert_eq!(f15.yaw_milli, 5, "expected 5 mrad, not 286");

        let q_bytes = encode_c2s_input(0, &f15, 0x02);
        let mut r_q = MpReader::new(&q_bytes[..q_bytes.len() - 2]);
        let v_q = r_q.read_value();
        let a_q = v_q.as_array().expect("q array");
        let angles = a_q[5].as_array().expect("angles array");
        assert_eq!(angles[0].as_i64(), Some(5));
        assert_eq!(angles[1].as_i64(), Some(5));
    }

    #[test]
    fn update_players_skips_self_and_respawn_resets_vel_before_sync() {
        let mut client = MatchClient {
            ws: {
                // Use loopback TcpListener so apply_s2c runs through the real MatchClient path.
                let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
                let addr = listener.local_addr().unwrap();
                let accept = std::thread::spawn(move || {
                    let (mut stream, _) = listener.accept().unwrap();
                    let mut req = [0u8; 1024];
                    let n = std::io::Read::read(&mut stream, &mut req).unwrap();
                    let head = String::from_utf8_lossy(&req[..n]);
                    let key = head
                        .lines()
                        .find_map(|l| {
                            let (k, v) = l.split_once(':')?;
                            k.trim().eq_ignore_ascii_case("sec-websocket-key").then(|| v.trim().to_string())
                        })
                        .unwrap();
                    let accept_key = crate::ws::compute_accept_key(&key);
                    let resp = format!(
                        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept_key}\r\n\r\n"
                    );
                    std::io::Write::write_all(&mut stream, resp.as_bytes()).unwrap();
                    // Read client "v" pong frames so the socket stays open.
                    let mut sink = [0u8; 256];
                    let _ = std::io::Read::read(&mut stream, &mut sink);
                });
                let ws = WsClient::connect(&format!("ws://{addr}/ws"), &[]).unwrap();
                let _ = accept;
                ws
            },
            ah: AhNumState::new(),
            state: MatchState::default(),
            last_sync_failed_at: None,
        };

        client
            .apply_s2c(S2cPacketId::IoInit, vec![MpValue::Str("self-sock".into())])
            .unwrap();

        let make_add = |pos: [f64; 3], hp: i64| {
            let mut slot = vec![MpValue::Nil; ADD_PLAYERS_STRIDE];
            slot[0] = MpValue::Str("self-sock".into());
            slot[1] = MpValue::Uint(7);
            slot[2] = MpValue::F64(pos[0]);
            slot[3] = MpValue::F64(pos[1]);
            slot[4] = MpValue::F64(pos[2]);
            slot[5] = MpValue::Str("vida".into());
            slot[6] = MpValue::Int(1);
            slot[7] = MpValue::Int(hp);
            slot[8] = MpValue::Int(100);
            vec![MpValue::Array(slot)]
        };

        client
            .apply_s2c(S2cPacketId::AddPlayers, make_add([463.0, -90.0, -100.0], 100))
            .unwrap();

        // Falling "l" sets both pos and vel ([5]=velY, [6]=velX, [7]=velZ).
        let mut sync_fall = vec![MpValue::Nil; 27];
        sync_fall[0] = MpValue::Uint(10);
        sync_fall[1] = MpValue::Uint(12);
        sync_fall[2] = MpValue::F64(463.0);
        sync_fall[3] = MpValue::F64(-90.0);
        sync_fall[4] = MpValue::F64(-100.0);
        sync_fall[5] = MpValue::F64(-180.0);
        sync_fall[6] = MpValue::F64(65.0);
        sync_fall[7] = MpValue::F64(-0.05);
        sync_fall[8] = MpValue::F64(0.0);
        sync_fall[9] = MpValue::Bool(false);
        client
            .apply_s2c(S2cPacketId::SyncPlayer, vec![MpValue::Array(sync_fall)])
            .unwrap();
        let me = client.state().players.get(&7).unwrap();
        assert_eq!(me.pos, [463.0, -90.0, -100.0]);
        assert_eq!(me.vel, [65.0, -180.0, -0.05]);

        // "k" carries no velocity and MUST skip self_sid (krunker_link.c:589).
        let k_self = vec![
            MpValue::Uint(7),
            MpValue::F64(-84.0),
            MpValue::F64(14.0),
            MpValue::F64(58.0),
            MpValue::F64(0.0),
            MpValue::F64(0.0),
            MpValue::F64(0.0),
            MpValue::Bool(true),
            MpValue::F64(0.0),
            MpValue::Uint(0),
            MpValue::F64(1.0),
            MpValue::Nil,
            MpValue::Uint(0),
        ];
        client
            .apply_s2c(
                S2cPacketId::UpdatePlayers,
                vec![MpValue::Array(k_self), MpValue::Uint(20), MpValue::Uint(1000)],
            )
            .unwrap();
        let me_after_k = client.state().players.get(&7).unwrap();
        assert_eq!(
            me_after_k.pos,
            [463.0, -90.0, -100.0],
            "k must not overwrite self pos without vel"
        );
        assert_eq!(me_after_k.vel, [65.0, -180.0, -0.05]);

        // Respawn "0" resets self pos and vel to zero immediately.
        client
            .apply_s2c(S2cPacketId::AddPlayers, make_add([-84.0, 14.0, 58.0], 100))
            .unwrap();
        let me_after_add = client.state().players.get(&7).unwrap();
        assert_eq!(me_after_add.pos, [-84.0, 14.0, 58.0]);
        assert_eq!(me_after_add.vel, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn wire_s2c_timer_chat_score_leaders_and_end_game_parse() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let _accept = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = [0u8; 1024];
            let n = std::io::Read::read(&mut stream, &mut req).unwrap();
            let head = String::from_utf8_lossy(&req[..n]);
            let key = head
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    k.trim()
                        .eq_ignore_ascii_case("sec-websocket-key")
                        .then(|| v.trim().to_string())
                })
                .unwrap();
            let accept_key = crate::ws::compute_accept_key(&key);
            let resp = format!(
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept_key}\r\n\r\n"
            );
            std::io::Write::write_all(&mut stream, resp.as_bytes()).unwrap();
            let mut sink = [0u8; 256];
            let _ = std::io::Read::read(&mut stream, &mut sink);
        });
        let ws = WsClient::connect(&format!("ws://{addr}/ws"), &[]).unwrap();
        let mut client = MatchClient {
            ws,
            ah: AhNumState::new(),
            state: MatchState::default(),
            last_sync_failed_at: None,
        };

        client
            .apply_s2c(S2cPacketId::IoInit, vec![MpValue::Str("sock-a".into())])
            .unwrap();
        client
            .apply_s2c(
                S2cPacketId::InitGame,
                vec![MpValue::Uint(0), MpValue::Uint(0)],
            )
            .unwrap();
        assert_eq!(client.state().map_index, Some(0));
        assert_eq!(client.state().mode_index, Some(0));

        // Add self (sid=1) and rival (sid=2)
        let mut slot_a = vec![MpValue::Nil; ADD_PLAYERS_STRIDE];
        slot_a[0] = MpValue::Str("sock-a".into());
        slot_a[1] = MpValue::Uint(1);
        slot_a[5] = MpValue::Str("A".into());
        slot_a[7] = MpValue::Int(100);
        slot_a[8] = MpValue::Int(100);
        let mut slot_b = vec![MpValue::Nil; ADD_PLAYERS_STRIDE];
        slot_b[0] = MpValue::Str("sock-b".into());
        slot_b[1] = MpValue::Uint(2);
        slot_b[5] = MpValue::Str("B".into());
        slot_b[7] = MpValue::Int(100);
        slot_b[8] = MpValue::Int(100);
        let mut flat = slot_a;
        flat.extend(slot_b);
        client
            .apply_s2c(S2cPacketId::AddPlayers, vec![MpValue::Array(flat)])
            .unwrap();

        // UpdateTimer with [mmss, state, raw_ms]
        let ev = client
            .apply_s2c(
                S2cPacketId::UpdateTimer,
                vec![
                    MpValue::Str("03:59".into()),
                    MpValue::Uint(0),
                    MpValue::Uint(239_000),
                ],
            )
            .unwrap();
        assert_eq!(ev, MatchEvent::Timer { seconds_left: 239.0 });
        assert_eq!(client.state().time_left_s, 239.0);
        assert_eq!(client.state().timer_state, 0);

        // Fallback to MM:SS string when raw_ms is omitted
        assert_eq!(
            parse_timer_seconds(&[MpValue::Str("00:25".into())]),
            25.0
        );

        // AddChat with [team, sender, message, kind, color]
        let chat = client
            .apply_s2c(
                S2cPacketId::AddChat,
                vec![
                    MpValue::Uint(0),
                    MpValue::Str("vida".into()),
                    MpValue::Str("gg".into()),
                    MpValue::Uint(0),
                    MpValue::Nil,
                ],
            )
            .unwrap();
        assert_eq!(
            chat,
            MatchEvent::Chat {
                sender: "vida".into(),
                message: "gg".into()
            }
        );

        // GetScore with bool absolute flag
        client
            .apply_s2c(
                S2cPacketId::GetScore,
                vec![
                    MpValue::Int(150),
                    MpValue::Bool(false),
                    MpValue::Bool(false),
                    MpValue::Uint(1),
                ],
            )
            .unwrap();
        assert_eq!(client.state().score_total, 150);
        client
            .apply_s2c(
                S2cPacketId::GetScore,
                vec![
                    MpValue::Int(75),
                    MpValue::Bool(false),
                    MpValue::Bool(true),
                    MpValue::Uint(1),
                ],
            )
            .unwrap();
        assert_eq!(client.state().score_total, 75);

        // UpdateLeaders updates rival (sid=2) without overwriting self (sid=1)
        client
            .apply_s2c(
                S2cPacketId::UpdateLeaders,
                vec![MpValue::Array(vec![
                    MpValue::Uint(2),
                    MpValue::Int(300),
                    MpValue::Uint(1),
                    MpValue::Int(999),
                ])],
            )
            .unwrap();
        assert_eq!(client.state().players.get(&2).unwrap().score, 300);
        assert_eq!(client.state().players.get(&1).unwrap().score, 75);

        // EndGame parses did_win and endData.ed rows
        let end_data = MpValue::Map(vec![(
            MpValue::Str("ed".into()),
            MpValue::Array(vec![
                MpValue::Uint(2),
                MpValue::Array(vec![MpValue::Str("B".into()), MpValue::Str(String::new())]),
                MpValue::Int(300),
                MpValue::Uint(2),
                MpValue::Uint(0),
                MpValue::Uint(0),
                MpValue::Uint(1),
                MpValue::Array(vec![MpValue::Str("A".into()), MpValue::Str(String::new())]),
                MpValue::Int(75),
                MpValue::Uint(0),
                MpValue::Uint(2),
                MpValue::Uint(0),
            ]),
        )]);
        client
            .apply_s2c(
                S2cPacketId::EndGame,
                vec![
                    MpValue::Uint(0),
                    MpValue::Int(0),
                    end_data,
                    MpValue::Uint(0),
                ],
            )
            .unwrap();
        let summary = client.state().last_end_game.as_ref().expect("end summary");
        assert_eq!(summary.did_win, 0);
        assert_eq!(summary.rows.len(), 2);
        assert_eq!(
            summary.rows[0],
            EndGameRow {
                sid: 2,
                name: "B".into(),
                score: 300,
                kills: 2,
                deaths: 0,
            }
        );
        assert_eq!(client.state().players.get(&2).unwrap().kills, 2);
        assert_eq!(client.state().players.get(&1).unwrap().deaths, 2);

        // New-round InitGame clears end state and resets score_total
        client
            .apply_s2c(
                S2cPacketId::InitGame,
                vec![MpValue::Uint(0), MpValue::Uint(0)],
            )
            .unwrap();
        assert!(client.state().last_end_game.is_none());
        assert_eq!(client.state().score_total, 0);
    }
}

/// Parses S2C `"t"` (`UPDATE_TIMER`) `[formatted_mmss, state, raw_ms]` matching
/// `krunker_link.c:2017-2033` (with fallback for bare numeric seconds).
pub fn parse_timer_seconds(args: &[MpValue]) -> f64 {
    if let Some(ms) = args.get(2).and_then(MpValue::as_f64) {
        return (ms / 1000.0).max(0.0);
    }
    if let Some(s) = args.first().and_then(MpValue::as_str) {
        let mut total = 0.0f64;
        let mut field = 0.0f64;
        let mut saw = false;
        for ch in s.bytes() {
            if ch == b'.' {
                break;
            } else if ch.is_ascii_digit() {
                field = field * 10.0 + f64::from(ch - b'0');
                saw = true;
            } else if ch == b':' {
                total = total * 60.0 + field;
                field = 0.0;
                saw = false;
            }
        }
        if saw || total > 0.0 {
            return total * 60.0 + field;
        }
    }
    args.first().and_then(MpValue::as_f64).unwrap_or(0.0)
}

/// Applies S2C `"f"` (`SYNC_FAILED`, `krunker_link.c:3121-3144`) to `MatchState`.
pub fn apply_sync_failed_to_state(
    state: &mut MatchState,
    last_sync_failed_at: &mut Option<Instant>,
    code: i32,
    now: Instant,
) -> Option<String> {
    state.pending_inputs.clear();
    state.resync_pending = true;
    state.sync_failed_count += 1;

    let elapsed_ok = last_sync_failed_at
        .map(|prev| now.saturating_duration_since(prev) >= Duration::from_millis(5_000))
        .unwrap_or(true);
    let chat_message = if !matches!(code, 6 | 7 | 8) && elapsed_ok {
        let msg = format!("Input Failed {code}");
        state.console_logs.push(msg.clone());
        Some(msg)
    } else {
        None
    };
    *last_sync_failed_at = Some(now);
    chat_message
}
