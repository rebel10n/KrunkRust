//! LOCAL OFFLINE / DEMO HARNESS PACKET SCHEMA (NOT THE SHIPPED KRUNKER WIRE).
//!
//! This module encodes internal offline/demo harness packets (`"i"`, `"s"`, `"c"`,
//! `"p"`, `"w"`, `"kf"`, `"po"`, without a 2-byte `ahNum` trailer) used solely by
//! the local `DemoRecorder` / `DemoPlayback` and offline `kr-sim` harness.
//!
//! **Do NOT use this module for live Krunker WebSocket traffic.**
//! The canonical shipped Krunker wire protocol (tag-first MessagePack frames such as
//! `["en", enter[35], ...]`, `["q", resync, firstIsn, dts, dtLen, angles, changes]`,
//! `["ct", channel, text]` with the 2-nibble `ahNum` trailer) lives in:
//! - `crates/kr-connect/src/wire.rs` (`encode_wire_frame`, `encode_c2s_enter`, `encode_c2s_input`)
//! - `crates/kr-live/src/protocol.rs` (`encode_c2s_frame`, `decode_s2c_frame`, `AhNumState`)

use std::cell::RefCell;
use std::fmt;
use std::io::Cursor;
use std::mem::ManuallyDrop;

use kr_platform::abi::RustVec;
use rmpv::Value;
use serde::{Deserialize, Serialize};

use crate::demo::{sub_b7e0e0, DemoEvent, DemoFrame, DemoOutputPacket, DemoPlayer};

/// Errors produced when encoding or decoding wire packets or demo recordings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    Encode(String),
    Decode(String),
    InvalidPacket(String),
    UnexpectedType { expected: &'static str, got: String },
    MissingField(&'static str),
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WireError::Encode(msg) => write!(f, "wire encode error: {msg}"),
            WireError::Decode(msg) => write!(f, "wire decode error: {msg}"),
            WireError::InvalidPacket(msg) => write!(f, "invalid packet: {msg}"),
            WireError::UnexpectedType { expected, got } => {
                write!(f, "unexpected msgpack type: expected {expected}, got {got}")
            }
            WireError::MissingField(field) => write!(f, "missing packet field: {field}"),
        }
    }
}

impl std::error::Error for WireError {}

/// Local offline/demo harness client packet (NOT the shipped Krunker C2S wire).
/// For live Krunker C2S wire frames with the 2-nibble `ahNum` trailer, use
/// `kr_connect::wire` or `kr_live::protocol`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientPacket {
    Input {
        seq: u32,
        forward: f32,
        right: f32,
        yaw: f32,
        pitch: f32,
        jump: bool,
        crouch: bool,
        shoot: bool,
        aim: bool,
        reload: bool,
        weapon_slot: u8,
    },
    Spawn {
        class_index: u8,
        name: String,
    },
    Chat {
        message: String,
    },
    Ping {
        timestamp_ms: u64,
    },
}

/// Network-replicated player state included in `ServerPacket::WorldState`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetPlayerState {
    pub id: u32,
    pub name: String,
    pub team: u8,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub health: i32,
    pub max_health: i32,
    pub weapon: u8,
    pub crouch: bool,
    pub alive: bool,
    pub score: i32,
    pub kills: u32,
    pub deaths: u32,
}

/// Server-to-client MessagePack packet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServerPacket {
    Init {
        player_id: u32,
        map: String,
        mode: String,
        tick_rate: u32,
    },
    WorldState {
        tick: u32,
        time_left_s: f32,
        players: Vec<NetPlayerState>,
    },
    KillFeed {
        killer: String,
        victim: String,
        weapon: String,
        headshot: bool,
    },
    Chat {
        sender: String,
        message: String,
    },
    Pong {
        timestamp_ms: u64,
    },
}

fn value_kind(v: &Value) -> String {
    match v {
        Value::Nil => "nil".to_string(),
        Value::Boolean(_) => "bool".to_string(),
        Value::Integer(_) => "int".to_string(),
        Value::F32(_) => "f32".to_string(),
        Value::F64(_) => "f64".to_string(),
        Value::String(_) => "string".to_string(),
        Value::Binary(_) => "binary".to_string(),
        Value::Array(_) => "array".to_string(),
        Value::Map(_) => "map".to_string(),
        Value::Ext(t, _) => format!("ext({t})"),
    }
}

fn get_slot<'a>(arr: &'a [Value], idx: usize, field: &'static str) -> Result<&'a Value, WireError> {
    arr.get(idx).ok_or(WireError::MissingField(field))
}

fn as_str(v: &Value) -> Result<&str, WireError> {
    v.as_str().ok_or_else(|| WireError::UnexpectedType {
        expected: "string",
        got: value_kind(v),
    })
}

fn as_bool(v: &Value) -> Result<bool, WireError> {
    v.as_bool().ok_or_else(|| WireError::UnexpectedType {
        expected: "bool",
        got: value_kind(v),
    })
}

fn as_u64(v: &Value) -> Result<u64, WireError> {
    v.as_u64().ok_or_else(|| WireError::UnexpectedType {
        expected: "u64",
        got: value_kind(v),
    })
}

fn as_u32(v: &Value) -> Result<u32, WireError> {
    let n = as_u64(v)?;
    u32::try_from(n).map_err(|_| WireError::InvalidPacket(format!("u32 out of range: {n}")))
}

fn as_u8(v: &Value) -> Result<u8, WireError> {
    let n = as_u64(v)?;
    u8::try_from(n).map_err(|_| WireError::InvalidPacket(format!("u8 out of range: {n}")))
}

fn as_i32(v: &Value) -> Result<i32, WireError> {
    let n = v.as_i64().ok_or_else(|| WireError::UnexpectedType {
        expected: "i32",
        got: value_kind(v),
    })?;
    i32::try_from(n).map_err(|_| WireError::InvalidPacket(format!("i32 out of range: {n}")))
}

fn as_f32(v: &Value) -> Result<f32, WireError> {
    match v {
        Value::F32(x) => Ok(*x),
        Value::F64(x) => Ok(*x as f32),
        Value::Integer(i) => {
            if let Some(n) = i.as_i64() {
                Ok(n as f32)
            } else if let Some(n) = i.as_u64() {
                Ok(n as f32)
            } else {
                Err(WireError::UnexpectedType {
                    expected: "f32",
                    got: value_kind(v),
                })
            }
        }
        _ => Err(WireError::UnexpectedType {
            expected: "f32",
            got: value_kind(v),
        }),
    }
}

fn as_f64(v: &Value) -> Result<f64, WireError> {
    match v {
        Value::F64(x) => Ok(*x),
        Value::F32(x) => Ok(f64::from(*x)),
        Value::Integer(i) => {
            if let Some(n) = i.as_i64() {
                Ok(n as f64)
            } else if let Some(n) = i.as_u64() {
                Ok(n as f64)
            } else {
                Err(WireError::UnexpectedType {
                    expected: "f64",
                    got: value_kind(v),
                })
            }
        }
        _ => Err(WireError::UnexpectedType {
            expected: "f64",
            got: value_kind(v),
        }),
    }
}

fn as_vec3(v: &Value) -> Result<[f32; 3], WireError> {
    let arr = v.as_array().ok_or_else(|| WireError::UnexpectedType {
        expected: "array[3]",
        got: value_kind(v),
    })?;
    if arr.len() != 3 {
        return Err(WireError::InvalidPacket(format!(
            "expected 3-element vector, got {}",
            arr.len()
        )));
    }
    Ok([as_f32(&arr[0])?, as_f32(&arr[1])?, as_f32(&arr[2])?])
}

fn encode_value(val: &Value) -> Result<Vec<u8>, WireError> {
    let mut buf = Vec::new();
    rmpv::encode::write_value(&mut buf, val).map_err(|e| WireError::Encode(e.to_string()))?;
    Ok(buf)
}

fn decode_value(bytes: &[u8]) -> Result<Value, WireError> {
    if bytes.is_empty() {
        return Err(WireError::Decode("empty buffer".to_string()));
    }
    let mut cursor = Cursor::new(bytes);
    let val =
        rmpv::decode::read_value(&mut cursor).map_err(|e| WireError::Decode(e.to_string()))?;
    if (cursor.position() as usize) != bytes.len() {
        return Err(WireError::Decode(format!(
            "trailing bytes: parsed {} of {}",
            cursor.position(),
            bytes.len()
        )));
    }
    Ok(val)
}

fn encode_player_state(p: &NetPlayerState) -> Value {
    Value::Array(vec![
        Value::from(p.id),
        Value::from(p.name.as_str()),
        Value::from(p.team),
        Value::Array(vec![
            Value::F32(p.pos[0]),
            Value::F32(p.pos[1]),
            Value::F32(p.pos[2]),
        ]),
        Value::Array(vec![
            Value::F32(p.vel[0]),
            Value::F32(p.vel[1]),
            Value::F32(p.vel[2]),
        ]),
        Value::F32(p.yaw),
        Value::F32(p.pitch),
        Value::from(p.health),
        Value::from(p.max_health),
        Value::from(p.weapon),
        Value::Boolean(p.crouch),
        Value::Boolean(p.alive),
        Value::from(p.score),
        Value::from(p.kills),
        Value::from(p.deaths),
    ])
}

fn decode_player_state(v: &Value) -> Result<NetPlayerState, WireError> {
    let arr = v.as_array().ok_or_else(|| WireError::UnexpectedType {
        expected: "player array",
        got: value_kind(v),
    })?;
    Ok(NetPlayerState {
        id: as_u32(get_slot(arr, 0, "player.id")?)?,
        name: as_str(get_slot(arr, 1, "player.name")?)?.to_string(),
        team: as_u8(get_slot(arr, 2, "player.team")?)?,
        pos: as_vec3(get_slot(arr, 3, "player.pos")?)?,
        vel: as_vec3(get_slot(arr, 4, "player.vel")?)?,
        yaw: as_f32(get_slot(arr, 5, "player.yaw")?)?,
        pitch: as_f32(get_slot(arr, 6, "player.pitch")?)?,
        health: as_i32(get_slot(arr, 7, "player.health")?)?,
        max_health: as_i32(get_slot(arr, 8, "player.max_health")?)?,
        weapon: as_u8(get_slot(arr, 9, "player.weapon")?)?,
        crouch: as_bool(get_slot(arr, 10, "player.crouch")?)?,
        alive: as_bool(get_slot(arr, 11, "player.alive")?)?,
        score: as_i32(get_slot(arr, 12, "player.score")?)?,
        kills: as_u32(get_slot(arr, 13, "player.kills")?)?,
        deaths: as_u32(get_slot(arr, 14, "player.deaths")?)?,
    })
}

/// Encode a local offline/demo harness `ClientPacket` into a MessagePack frame
/// (NOT the shipped Krunker C2S wire; no 2-byte `ahNum` trailer).
pub fn encode_client_packet(packet: &ClientPacket) -> Result<Vec<u8>, WireError> {
    let val = match packet {
        ClientPacket::Input {
            seq,
            forward,
            right,
            yaw,
            pitch,
            jump,
            crouch,
            shoot,
            aim,
            reload,
            weapon_slot,
        } => Value::Array(vec![
            Value::from("i"),
            Value::from(*seq),
            Value::F32(*forward),
            Value::F32(*right),
            Value::F32(*yaw),
            Value::F32(*pitch),
            Value::Boolean(*jump),
            Value::Boolean(*crouch),
            Value::Boolean(*shoot),
            Value::Boolean(*aim),
            Value::Boolean(*reload),
            Value::from(*weapon_slot),
        ]),
        ClientPacket::Spawn { class_index, name } => Value::Array(vec![
            Value::from("s"),
            Value::from(*class_index),
            Value::from(name.as_str()),
        ]),
        ClientPacket::Chat { message } => {
            Value::Array(vec![Value::from("c"), Value::from(message.as_str())])
        }
        ClientPacket::Ping { timestamp_ms } => {
            Value::Array(vec![Value::from("p"), Value::from(*timestamp_ms)])
        }
    };
    encode_value(&val)
}

/// Decode a MessagePack frame into a `ClientPacket`.
pub fn decode_client_packet(bytes: &[u8]) -> Result<ClientPacket, WireError> {
    let val = decode_value(bytes)?;
    let arr = val.as_array().ok_or_else(|| WireError::UnexpectedType {
        expected: "array",
        got: value_kind(&val),
    })?;
    let tag = as_str(get_slot(arr, 0, "tag")?)?;
    match tag {
        "i" => Ok(ClientPacket::Input {
            seq: as_u32(get_slot(arr, 1, "seq")?)?,
            forward: as_f32(get_slot(arr, 2, "forward")?)?,
            right: as_f32(get_slot(arr, 3, "right")?)?,
            yaw: as_f32(get_slot(arr, 4, "yaw")?)?,
            pitch: as_f32(get_slot(arr, 5, "pitch")?)?,
            jump: as_bool(get_slot(arr, 6, "jump")?)?,
            crouch: as_bool(get_slot(arr, 7, "crouch")?)?,
            shoot: as_bool(get_slot(arr, 8, "shoot")?)?,
            aim: as_bool(get_slot(arr, 9, "aim")?)?,
            reload: as_bool(get_slot(arr, 10, "reload")?)?,
            weapon_slot: as_u8(get_slot(arr, 11, "weapon_slot")?)?,
        }),
        "s" => Ok(ClientPacket::Spawn {
            class_index: as_u8(get_slot(arr, 1, "class_index")?)?,
            name: as_str(get_slot(arr, 2, "name")?)?.to_string(),
        }),
        "c" => Ok(ClientPacket::Chat {
            message: as_str(get_slot(arr, 1, "message")?)?.to_string(),
        }),
        "p" => Ok(ClientPacket::Ping {
            timestamp_ms: as_u64(get_slot(arr, 1, "timestamp_ms")?)?,
        }),
        other => Err(WireError::InvalidPacket(format!(
            "unknown client packet tag: {other}"
        ))),
    }
}

/// Encode a `ServerPacket` into a MessagePack frame.
pub fn encode_server_packet(packet: &ServerPacket) -> Result<Vec<u8>, WireError> {
    let val = match packet {
        ServerPacket::Init {
            player_id,
            map,
            mode,
            tick_rate,
        } => Value::Array(vec![
            Value::from("init"),
            Value::from(*player_id),
            Value::from(map.as_str()),
            Value::from(mode.as_str()),
            Value::from(*tick_rate),
        ]),
        ServerPacket::WorldState {
            tick,
            time_left_s,
            players,
        } => Value::Array(vec![
            Value::from("w"),
            Value::from(*tick),
            Value::F32(*time_left_s),
            Value::Array(players.iter().map(encode_player_state).collect()),
        ]),
        ServerPacket::KillFeed {
            killer,
            victim,
            weapon,
            headshot,
        } => Value::Array(vec![
            Value::from("kf"),
            Value::from(killer.as_str()),
            Value::from(victim.as_str()),
            Value::from(weapon.as_str()),
            Value::Boolean(*headshot),
        ]),
        ServerPacket::Chat { sender, message } => Value::Array(vec![
            Value::from("c"),
            Value::from(sender.as_str()),
            Value::from(message.as_str()),
        ]),
        ServerPacket::Pong { timestamp_ms } => {
            Value::Array(vec![Value::from("po"), Value::from(*timestamp_ms)])
        }
    };
    encode_value(&val)
}

/// Decode a MessagePack frame into a `ServerPacket`.
pub fn decode_server_packet(bytes: &[u8]) -> Result<ServerPacket, WireError> {
    let val = decode_value(bytes)?;
    let arr = val.as_array().ok_or_else(|| WireError::UnexpectedType {
        expected: "array",
        got: value_kind(&val),
    })?;
    let tag = as_str(get_slot(arr, 0, "tag")?)?;
    match tag {
        "init" => Ok(ServerPacket::Init {
            player_id: as_u32(get_slot(arr, 1, "player_id")?)?,
            map: as_str(get_slot(arr, 2, "map")?)?.to_string(),
            mode: as_str(get_slot(arr, 3, "mode")?)?.to_string(),
            tick_rate: as_u32(get_slot(arr, 4, "tick_rate")?)?,
        }),
        "w" => {
            let tick = as_u32(get_slot(arr, 1, "tick")?)?;
            let time_left_s = as_f32(get_slot(arr, 2, "time_left_s")?)?;
            let players_val = get_slot(arr, 3, "players")?;
            let players_arr = players_val
                .as_array()
                .ok_or_else(|| WireError::UnexpectedType {
                    expected: "players array",
                    got: value_kind(players_val),
                })?;
            let mut players = Vec::with_capacity(players_arr.len());
            for item in players_arr {
                players.push(decode_player_state(item)?);
            }
            Ok(ServerPacket::WorldState {
                tick,
                time_left_s,
                players,
            })
        }
        "kf" => Ok(ServerPacket::KillFeed {
            killer: as_str(get_slot(arr, 1, "killer")?)?.to_string(),
            victim: as_str(get_slot(arr, 2, "victim")?)?.to_string(),
            weapon: as_str(get_slot(arr, 3, "weapon")?)?.to_string(),
            headshot: as_bool(get_slot(arr, 4, "headshot")?)?,
        }),
        "c" => Ok(ServerPacket::Chat {
            sender: as_str(get_slot(arr, 1, "sender")?)?.to_string(),
            message: as_str(get_slot(arr, 2, "message")?)?.to_string(),
        }),
        "po" => Ok(ServerPacket::Pong {
            timestamp_ms: as_u64(get_slot(arr, 1, "timestamp_ms")?)?,
        }),
        other => Err(WireError::InvalidPacket(format!(
            "unknown server packet tag: {other}"
        ))),
    }
}

/// Safe owning wrapper around the ELF-pinned `DemoOutputPacket` struct.
#[derive(Debug)]
pub struct OwnedDemoOutputPacket {
    raw: DemoOutputPacket,
}

impl OwnedDemoOutputPacket {
    /// Construct an owning `DemoOutputPacket` from byte payload and event list.
    pub fn new(payload: Vec<u8>, events: Vec<DemoEvent>) -> Self {
        let mut payload = ManuallyDrop::new(payload);
        let mut events = ManuallyDrop::new(events);
        let raw = DemoOutputPacket {
            data: RustVec {
                cap: payload.capacity(),
                ptr: payload.as_mut_ptr(),
                len: payload.len(),
            },
            events: RustVec {
                cap: events.capacity(),
                ptr: events.as_mut_ptr() as *mut u8,
                len: events.len(),
            },
        };
        Self { raw }
    }

    /// Borrow the underlying pinned `DemoOutputPacket`.
    pub fn as_raw(&self) -> &DemoOutputPacket {
        &self.raw
    }

    /// Access the packet payload bytes.
    pub fn data(&self) -> &[u8] {
        if self.raw.data.len == 0 || self.raw.data.ptr.is_null() {
            &[]
        } else {
            // SAFETY: `self.raw.data` was built from a valid `Vec<u8>` owned by `self`.
            unsafe { std::slice::from_raw_parts(self.raw.data.ptr, self.raw.data.len) }
        }
    }

    /// Access the decoded demo events.
    pub fn events(&self) -> &[DemoEvent] {
        if self.raw.events.len == 0 || self.raw.events.ptr.is_null() {
            &[]
        } else {
            // SAFETY: `self.raw.events` was built from a valid `Vec<DemoEvent>` owned by `self`.
            unsafe {
                std::slice::from_raw_parts(
                    self.raw.events.ptr as *const DemoEvent,
                    self.raw.events.len,
                )
            }
        }
    }

    /// Attempt to decode the payload bytes as a `ServerPacket`.
    pub fn decode_server_packet(&self) -> Result<ServerPacket, WireError> {
        decode_server_packet(self.data())
    }
}

impl Drop for OwnedDemoOutputPacket {
    fn drop(&mut self) {
        // SAFETY: Both `RustVec` fields were created via `ManuallyDrop<Vec<_>>` in `new()`.
        unsafe {
            let _ = Vec::from_raw_parts(self.raw.data.ptr, self.raw.data.len, self.raw.data.cap);
            let _ = Vec::from_raw_parts(
                self.raw.events.ptr as *mut DemoEvent,
                self.raw.events.len,
                self.raw.events.cap,
            );
        }
    }
}

#[derive(Debug, Clone)]
struct RecordedEntry {
    kind: u64,
    timestamp: f64,
    delta_time: f64,
    payload: Vec<u8>,
    events: Vec<DemoEvent>,
}

/// Records Krunker demo frames (`kind`: 0 = raw, 1 = delta, 2 = keyframe) and serializes them.
#[derive(Debug, Clone, Default)]
pub struct DemoRecorder {
    roster: Vec<u8>,
    entries: Vec<RecordedEntry>,
}

impl DemoRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_roster(&mut self, roster: Vec<u8>) {
        self.roster = roster;
    }

    pub fn record_raw(&mut self, timestamp: f64, payload: Vec<u8>, events: Vec<DemoEvent>) {
        self.entries.push(RecordedEntry {
            kind: 0,
            timestamp,
            delta_time: 0.0,
            payload,
            events,
        });
    }

    pub fn record_delta(
        &mut self,
        timestamp: f64,
        delta_time: f64,
        payload: Vec<u8>,
        events: Vec<DemoEvent>,
    ) {
        self.entries.push(RecordedEntry {
            kind: 1,
            timestamp,
            delta_time,
            payload,
            events,
        });
    }

    pub fn record_keyframe(&mut self, timestamp: f64, payload: Vec<u8>, events: Vec<DemoEvent>) {
        self.entries.push(RecordedEntry {
            kind: 2,
            timestamp,
            delta_time: 0.0,
            payload,
            events,
        });
    }

    /// Encode a `ServerPacket` and append it to the demo timeline.
    pub fn record_server_packet(
        &mut self,
        timestamp: f64,
        packet: &ServerPacket,
        is_keyframe: bool,
    ) -> Result<(), WireError> {
        let payload = encode_server_packet(packet)?;
        if is_keyframe {
            self.record_keyframe(timestamp, payload, Vec::new());
        } else {
            self.record_raw(timestamp, payload, Vec::new());
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Serialize the recorded demo into a MessagePack byte buffer.
    pub fn encode_bytes(&self) -> Result<Vec<u8>, WireError> {
        let mut frame_vals = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            let events_val: Vec<Value> = entry
                .events
                .iter()
                .map(|ev| Value::Binary(ev.raw.to_vec()))
                .collect();
            frame_vals.push(Value::Array(vec![
                Value::from(entry.kind),
                Value::F64(entry.timestamp),
                Value::F64(entry.delta_time),
                Value::Binary(entry.payload.clone()),
                Value::Array(events_val),
            ]));
        }
        let root = Value::Array(vec![
            Value::from("krdemo1"),
            Value::Binary(self.roster.clone()),
            Value::Array(frame_vals),
        ]);
        encode_value(&root)
    }

    /// Convert the recorded timeline directly into a `DemoPlayback` instance.
    pub fn into_playback(self) -> DemoPlayback {
        DemoPlayback::from_entries(self.roster, self.entries)
    }
}

/// Owns a recorded demo timeline backed by the ELF-pinned `DemoFrame` layout and
/// drives seeking through `kr_protocol::demo::sub_b7e0e0`.
pub struct DemoPlayback {
    _roster: Box<[u8]>,
    _payloads: Vec<Box<[u8]>>,
    _events: Vec<Box<[DemoEvent]>>,
    frames: Vec<DemoFrame>,
    player: DemoPlayer,
}

impl DemoPlayback {
    fn from_entries(roster: Vec<u8>, entries: Vec<RecordedEntry>) -> Self {
        let roster_box = roster.into_boxed_slice();
        let mut payloads = Vec::with_capacity(entries.len());
        let mut events_list = Vec::with_capacity(entries.len());
        let mut frames = Vec::with_capacity(entries.len());

        for entry in entries {
            let payload_box = entry.payload.into_boxed_slice();
            let events_box = entry.events.into_boxed_slice();
            let frame = DemoFrame {
                kind: entry.kind,
                payload_cap: payload_box.len(),
                payload_ptr: payload_box.as_ptr(),
                payload_len: payload_box.len(),
                events_cap: events_box.len(),
                events_ptr: events_box.as_ptr(),
                events_len: events_box.len(),
                timestamp: entry.timestamp,
                delta_time: entry.delta_time,
            };
            payloads.push(payload_box);
            events_list.push(events_box);
            frames.push(frame);
        }

        let mut playback = Self {
            _roster: roster_box,
            _payloads: payloads,
            _events: events_list,
            frames,
            player: DemoPlayer {
                _pad_0: [0; 112],
                frames_cap: 0,
                frames_ptr: std::ptr::null_mut(),
                frames_len: 0,
                _pad_1: [0; 32],
                roster_ptr: std::ptr::null(),
                roster_len: 0,
                _pad_2: [0; 24],
                skip_keyframe: false,
                _pad_3: [0; 71],
                current_time: 0.0,
                _pad_4: [0; 8],
                current_frame_idx: 0,
            },
        };
        playback.sync_player_ptrs();
        playback
    }

    fn sync_player_ptrs(&mut self) {
        self.player.frames_cap = self.frames.capacity();
        self.player.frames_ptr = self.frames.as_mut_ptr();
        self.player.frames_len = self.frames.len();
        self.player.roster_ptr = self._roster.as_ptr();
        self.player.roster_len = self._roster.len();
    }

    /// Deserialize a `DemoPlayback` from bytes produced by `DemoRecorder::encode_bytes`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WireError> {
        let val = decode_value(bytes)?;
        let root = val.as_array().ok_or_else(|| WireError::UnexpectedType {
            expected: "demo root array",
            got: value_kind(&val),
        })?;
        let magic = as_str(get_slot(root, 0, "demo.magic")?)?;
        if magic != "krdemo1" {
            return Err(WireError::InvalidPacket(format!(
                "unsupported demo magic: {magic}"
            )));
        }
        let roster = get_slot(root, 1, "demo.roster")?
            .as_slice()
            .ok_or_else(|| WireError::UnexpectedType {
                expected: "binary",
                got: value_kind(&root[1]),
            })?
            .to_vec();
        let frames_arr = get_slot(root, 2, "demo.frames")?
            .as_array()
            .ok_or_else(|| WireError::UnexpectedType {
                expected: "frames array",
                got: value_kind(&root[2]),
            })?;

        let mut entries = Vec::with_capacity(frames_arr.len());
        for frame_val in frames_arr {
            let f = frame_val
                .as_array()
                .ok_or_else(|| WireError::UnexpectedType {
                    expected: "frame array",
                    got: value_kind(frame_val),
                })?;
            let kind = as_u64(get_slot(f, 0, "frame.kind")?)?;
            let timestamp = as_f64(get_slot(f, 1, "frame.timestamp")?)?;
            let delta_time = as_f64(get_slot(f, 2, "frame.delta_time")?)?;
            let payload = get_slot(f, 3, "frame.payload")?
                .as_slice()
                .ok_or_else(|| WireError::UnexpectedType {
                    expected: "binary",
                    got: value_kind(&f[3]),
                })?
                .to_vec();
            let ev_arr = get_slot(f, 4, "frame.events")?
                .as_array()
                .ok_or_else(|| WireError::UnexpectedType {
                    expected: "events array",
                    got: value_kind(&f[4]),
                })?;
            let mut events = Vec::with_capacity(ev_arr.len());
            for ev_val in ev_arr {
                let raw_slice = ev_val
                    .as_slice()
                    .ok_or_else(|| WireError::UnexpectedType {
                        expected: "event binary(40)",
                        got: value_kind(ev_val),
                    })?;
                if raw_slice.len() != 40 {
                    return Err(WireError::InvalidPacket(format!(
                        "expected 40-byte DemoEvent, got {}",
                        raw_slice.len()
                    )));
                }
                let mut raw = [0u8; 40];
                raw.copy_from_slice(raw_slice);
                events.push(DemoEvent { raw });
            }
            entries.push(RecordedEntry {
                kind,
                timestamp,
                delta_time,
                payload,
                events,
            });
        }

        Ok(Self::from_entries(roster, entries))
    }

    pub fn frames(&self) -> &[DemoFrame] {
        &self.frames
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn current_time(&self) -> f64 {
        self.player.current_time
    }

    pub fn current_frame_idx(&self) -> usize {
        self.player.current_frame_idx
    }

    /// Seek from `keyframe_idx` to `target_time` using the reconstructed `sub_b7e0e0`
    /// timeline seeker, returning owning `DemoOutputPacket` records.
    pub fn seek(&mut self, keyframe_idx: usize, target_time: f64) -> Vec<OwnedDemoOutputPacket> {
        if keyframe_idx >= self.frames.len() {
            return Vec::new();
        }
        self.sync_player_ptrs();

        let collected: RefCell<Vec<OwnedDemoOutputPacket>> = RefCell::new(Vec::new());
        let mut out_header = RustVec {
            cap: 0,
            ptr: std::ptr::null_mut(),
            len: 0,
        };

        sub_b7e0e0(
            &mut self.player,
            keyframe_idx,
            &mut out_header,
            target_time,
            |payload| !(payload.len() == 1 && payload[0] == b'k'),
            |_payload, _dt| Vec::new(),
            |_roster, keyframe, out_vec| {
                let data = if !keyframe.payload_ptr.is_null() && keyframe.payload_len > 0 {
                    // SAFETY: `keyframe` points into `self._payloads`.
                    unsafe { std::slice::from_raw_parts(keyframe.payload_ptr, keyframe.payload_len) }
                        .to_vec()
                } else {
                    Vec::new()
                };
                let events = if !keyframe.events_ptr.is_null() && keyframe.events_len > 0 {
                    // SAFETY: `keyframe` points into `self._events`.
                    unsafe { std::slice::from_raw_parts(keyframe.events_ptr, keyframe.events_len) }
                        .to_vec()
                } else {
                    Vec::new()
                };
                let mut vec = collected.borrow_mut();
                vec.push(OwnedDemoOutputPacket::new(data, events));
                out_vec.len = vec.len();
            },
            |out_vec, payload, events| {
                let mut vec = collected.borrow_mut();
                vec.push(OwnedDemoOutputPacket::new(
                    payload.to_vec(),
                    events.to_vec(),
                ));
                out_vec.len = vec.len();
            },
        );

        collected.into_inner()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_client_packets() {
        let cases = vec![
            ClientPacket::Input {
                seq: 42,
                forward: 1.0,
                right: -0.5,
                yaw: 1.57,
                pitch: -0.25,
                jump: true,
                crouch: false,
                shoot: true,
                aim: true,
                reload: false,
                weapon_slot: 1,
            },
            ClientPacket::Spawn {
                class_index: 2,
                name: "vida".to_string(),
            },
            ClientPacket::Chat {
                message: "gg wp".to_string(),
            },
            ClientPacket::Ping {
                timestamp_ms: 1_735_000_000_123,
            },
        ];

        for pkt in cases {
            let bytes = encode_client_packet(&pkt).expect("encode client packet");
            let decoded = decode_client_packet(&bytes).expect("decode client packet");
            assert_eq!(decoded, pkt);
        }
    }

    #[test]
    fn roundtrip_all_server_packets() {
        let player = NetPlayerState {
            id: 7,
            name: "Guest_7".to_string(),
            team: 1,
            pos: [10.5, 2.0, -34.25],
            vel: [0.5, 0.0, -1.25],
            yaw: 3.14,
            pitch: 0.125,
            health: 85,
            max_health: 100,
            weapon: 0,
            crouch: true,
            alive: true,
            score: 1250,
            kills: 12,
            deaths: 3,
        };

        let cases = vec![
            ServerPacket::Init {
                player_id: 7,
                map: "Burg".to_string(),
                mode: "FFA".to_string(),
                tick_rate: 60,
            },
            ServerPacket::WorldState {
                tick: 999,
                time_left_s: 142.5,
                players: vec![player],
            },
            ServerPacket::KillFeed {
                killer: "vida".to_string(),
                victim: "Guest_7".to_string(),
                weapon: "Sniper Rifle".to_string(),
                headshot: true,
            },
            ServerPacket::Chat {
                sender: "vida".to_string(),
                message: "nice shot".to_string(),
            },
            ServerPacket::Pong {
                timestamp_ms: 1_735_000_000_456,
            },
        ];

        for pkt in cases {
            let bytes = encode_server_packet(&pkt).expect("encode server packet");
            let decoded = decode_server_packet(&bytes).expect("decode server packet");
            assert_eq!(decoded, pkt);
        }
    }

    #[test]
    fn decode_invalid_data_returns_error() {
        assert!(decode_client_packet(&[]).is_err());
        assert!(decode_server_packet(&[]).is_err());

        // Truncated MessagePack string header.
        assert!(decode_client_packet(&[0xa5, b'a', b'b']).is_err());
        assert!(decode_server_packet(&[0xa5, b'a', b'b']).is_err());

        // Unknown tag.
        let unknown = encode_value(&Value::Array(vec![Value::from("unknown_tag")])).unwrap();
        assert!(matches!(
            decode_client_packet(&unknown),
            Err(WireError::InvalidPacket(_))
        ));
        assert!(matches!(
            decode_server_packet(&unknown),
            Err(WireError::InvalidPacket(_))
        ));

        // Wrong root type (integer instead of array).
        let not_array = encode_value(&Value::from(123u32)).unwrap();
        assert!(matches!(
            decode_client_packet(&not_array),
            Err(WireError::UnexpectedType { .. })
        ));
        assert!(matches!(
            decode_server_packet(&not_array),
            Err(WireError::UnexpectedType { .. })
        ));
    }

    #[test]
    fn demo_recorder_and_playback_roundtrip() {
        let mut recorder = DemoRecorder::new();
        recorder.set_roster(b"roster-v1".to_vec());

        let init_pkt = ServerPacket::Init {
            player_id: 1,
            map: "Sandstorm".to_string(),
            mode: "TDM".to_string(),
            tick_rate: 60,
        };
        let chat_pkt = ServerPacket::Chat {
            sender: "vida".to_string(),
            message: "glhf".to_string(),
        };
        let later_pkt = ServerPacket::Pong { timestamp_ms: 9999 };

        recorder
            .record_server_packet(0.0, &init_pkt, true)
            .expect("record keyframe");
        recorder
            .record_server_packet(1.0, &chat_pkt, false)
            .expect("record chat");
        recorder.record_raw(1.5, vec![b'k'], vec![DemoEvent { raw: [7u8; 40] }]);
        recorder
            .record_server_packet(5.0, &later_pkt, false)
            .expect("record later packet");

        let encoded = recorder.encode_bytes().expect("encode demo");
        let mut playback = DemoPlayback::from_bytes(&encoded).expect("decode demo");
        assert_eq!(playback.len(), 4);
        assert_eq!(playback.frames()[0].kind, 2);

        // Seek to t = 2.0: should include keyframe (0.0), chat (1.0), and 'k' (1.5), but not t = 5.0.
        let packets = playback.seek(0, 2.0);
        assert_eq!(packets.len(), 3);
        assert_eq!(packets[0].decode_server_packet().unwrap(), init_pkt);
        assert_eq!(packets[1].decode_server_packet().unwrap(), chat_pkt);
        assert_eq!(packets[2].data(), b"k");
        assert_eq!(packets[2].events().len(), 1);
        assert_eq!(packets[2].events()[0].raw, [7u8; 40]);
        assert_eq!(playback.current_time(), 2.0);
        assert_eq!(playback.current_frame_idx(), 3);
    }
}
