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
    pub fn to_mp_args(&self) -> Vec<MpValue> {
        vec![MpValue::Array(vec![
            MpValue::Uint(u64::from(self.seq)),
            MpValue::Uint(u64::from(self.delta_ms)),
            MpValue::F64(self.x_dire),
            MpValue::F64(self.y_dire),
            MpValue::Int(i64::from(self.move_dir)),
            MpValue::Uint(u64::from(self.shoot)),
            MpValue::Uint(u64::from(self.scope)),
            MpValue::Uint(u64::from(self.jump)),
            MpValue::Uint(u64::from(self.crouch)),
            MpValue::Uint(u64::from(self.reload)),
            MpValue::Int(i64::from(self.weapon_swap)),
        ])]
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
    InitGame { map: Option<String>, mode: Option<String> },
    PlayersAdded(Vec<u32>),
    PlayersUpdated { count: usize, server_time: Option<f64> },
    PlayerRemoved { sid: u32 },
    SelfSynced { input_sn: u32, ping: u32 },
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

/// Authoritative in-match state tracked by `MatchClient`.
#[derive(Debug, Clone, Default)]
pub struct MatchState {
    pub self_socket_id: Option<String>,
    pub self_sid: Option<u32>,
    pub map_name: Option<String>,
    pub mode_name: Option<String>,
    pub time_left_s: f64,
    pub last_input_sn: u32,
    pub ping_ms: u32,
    pub players: BTreeMap<u32, PlayerState>,
    pub kill_feed: Vec<KillEvent>,
    pub score_total: i64,
    pub console_logs: Vec<String>,
}

/// Live match client combining `WsClient`, `AhNumState`, and `MatchState`.
pub struct MatchClient {
    ws: WsClient,
    ah: AhNumState,
    state: MatchState,
}

impl MatchClient {
    pub fn connect(ws_url: &str, extra_headers: &[(&str, &str)]) -> Result<Self, MatchError> {
        let ws = WsClient::connect(ws_url, extra_headers)?;
        Ok(Self {
            ws,
            ah: AhNumState::new(),
            state: MatchState::default(),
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

    /// Send C2S `en` (`ENTER_GAME`) to join/spawn in the match.
    pub fn send_join(&mut self, params: &JoinParams) -> Result<(), MatchError> {
        let args = vec![
            MpValue::Uint(u64::from(params.class_index)),
            params
                .team
                .map(|t| MpValue::Uint(u64::from(t)))
                .unwrap_or(MpValue::Nil),
            MpValue::Bool(params.spectate),
            params
                .password
                .as_ref()
                .map(|p| MpValue::Str(p.clone()))
                .unwrap_or(MpValue::Nil),
        ];
        self.send_packet(&C2sPacketId::EnterGame, &args)
    }

    /// Send C2S `q` (`INPUT`) tick frame.
    pub fn send_input(&mut self, input: &InputFrame) -> Result<(), MatchError> {
        let args = input.to_mp_args();
        self.send_packet(&C2sPacketId::Input, &args)
    }

    /// Send C2S `po` (`PING`) heartbeat response.
    pub fn send_ping_reply(&mut self) -> Result<(), MatchError> {
        self.send_packet(&C2sPacketId::Ping, &[])
    }

    /// Send C2S `v` (`PONG`) acknowledgement for `l` (`SYNC_PLAYER`).
    pub fn send_sync_pong(&mut self, input_sn: u32) -> Result<(), MatchError> {
        self.send_packet(&C2sPacketId::Pong, &[MpValue::Uint(u64::from(input_sn))])
    }

    /// Send C2S `ct` (`CHAT_MESSAGE`) (also used for `/command` chat commands).
    pub fn send_chat(&mut self, message: &str) -> Result<(), MatchError> {
        self.send_packet(&C2sPacketId::ChatMessage, &[MpValue::Str(message.to_string())])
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
                Ok(MatchEvent::InitGame { map, mode })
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
                            x_dire: chunk[18].as_f32().unwrap_or(0.0),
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
                let server_time = args.get(2).and_then(MpValue::as_f64);
                Ok(MatchEvent::PlayersUpdated { count, server_time })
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
                            me.x_dire = state_arr.get(8).and_then(MpValue::as_f32).unwrap_or(me.x_dire);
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
                // KRUNKER_SCORE_ARG_DELTA=0, RELAY=1, ABSOLUTE=2, CLASS_INDEX=3
                let delta = args.first().and_then(MpValue::as_i64).unwrap_or(0);
                let relay = args.get(1).and_then(MpValue::as_bool).unwrap_or(false);
                let absolute = args.get(2).and_then(MpValue::as_i64);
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
            S2cPacketId::UpdateTimer => {
                let seconds_left = args.first().and_then(MpValue::as_f64).unwrap_or(0.0);
                self.state.time_left_s = seconds_left;
                Ok(MatchEvent::Timer { seconds_left })
            }
            S2cPacketId::SocketPing => {
                self.send_ping_reply()?;
                Ok(MatchEvent::SocketPing)
            }
            S2cPacketId::AddChat => {
                let sender = args.first().and_then(MpValue::as_str).unwrap_or("").to_string();
                let message = args.get(1).and_then(MpValue::as_str).unwrap_or("").to_string();
                Ok(MatchEvent::Chat { sender, message })
            }
            S2cPacketId::ConsoleLog | S2cPacketId::ScriptLog => {
                let text = args.first().and_then(MpValue::as_str).unwrap_or("").to_string();
                self.state.console_logs.push(text.clone());
                Ok(MatchEvent::ConsoleLog { text })
            }
            S2cPacketId::EndGame => Ok(MatchEvent::EndGame),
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
