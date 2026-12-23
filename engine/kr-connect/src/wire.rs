//! Byte-exact Krunker C2S and S2C wire framing ported from
//! `/home/dev/src/KrunkNative/client/src/net/krunker_link.c`,
//! `/home/dev/src/KrunkNative/shared/include/krunker_build.h`,
//! and `_meta/ida-playable/0xb77720` / `0xb77c00`.
//!
//! Tag-first rule: every frame is a MessagePack array `[Str(opcode_tag), ...args]`
//! followed by a 2-byte big-endian Krunker frame trailer (`00 00`, `00 02`, ...).

use crate::protocol::{decode_token, encode_js_value, token_to_js_value, JsValue, MsgPackReader};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    NotAnArray,
    MissingTag,
    NilInNumericSlot { packet: &'static str, slot: usize },
    BadStride { packet: &'static str, len: usize, stride: usize },
    Truncated { packet: &'static str, expected: usize, got: usize },
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnArray => write!(f, "wire frame root is not a MessagePack array"),
            Self::MissingTag => write!(f, "wire frame missing leading opcode string tag"),
            Self::NilInNumericSlot { packet, slot } => {
                write!(f, "nil in required numeric slot {slot} of packet '{packet}'")
            }
            Self::BadStride { packet, len, stride } => {
                write!(f, "packet '{packet}' list len {len} not divisible by stride {stride}")
            }
            Self::Truncated { packet, expected, got } => {
                write!(f, "packet '{packet}' expected at least {expected} args, got {got}")
            }
        }
    }
}

impl std::error::Error for WireError {}

/// Encode a tag-first Krunker wire frame: `[Str(tag), ...args]` + 2-byte `ahNum` nibble trailer
/// `[(ah_num >> 4) & 0x0f, ah_num & 0x0f]` (`krunker_build.h:16`, `krunker_proto.h:138-166`).
pub fn encode_wire_frame(tag: &str, args: Vec<JsValue>, ah_num: u8) -> Vec<u8> {
    let mut elems = Vec::with_capacity(1 + args.len());
    elems.push(JsValue::Str(tag.to_string()));
    elems.extend(args);
    let mut out = Vec::new();
    encode_js_value(&JsValue::Array(elems), &mut out);
    out.push((ah_num >> 4) & 0x0f);
    out.push(ah_num & 0x0f);
    out
}

/// C2S `["load"]` -> `91 a4 6c 6f 61 64 00 00` (`ah_num = 0x00`).
pub fn encode_c2s_load(ah_num: u8) -> Vec<u8> {
    encode_wire_frame("load", Vec::new(), ah_num)
}

/// C2S `["po"]` -> `91 a2 70 6f 00 02` (`ah_num = 0x02`, `KRUNKER_C2S_PING` reply to S2C `["pi"]`).
pub fn encode_c2s_pong(ah_num: u8) -> Vec<u8> {
    encode_wire_frame("po", Vec::new(), ah_num)
}

/// C2S `["v"]` (`KRUNKER_C2S_PONG`, `krunker_build.h:350`, reply to S2C `["l"]` at `krunker_link.c:628`).
pub fn encode_c2s_sync_pong(ah_num: u8) -> Vec<u8> {
    encode_wire_frame("v", Vec::new(), ah_num)
}

/// C2S `["sb", "welc", username_or_null]` sent upon receiving truthy S2C `["ready", 1]`
/// (`krunker_link_test.c:2704-2716`).
pub fn encode_c2s_welcome(username: Option<&str>, ah_num: u8) -> Vec<u8> {
    let user_val = match username {
        Some(name) if !name.is_empty() => JsValue::Str(name.to_string()),
        _ => JsValue::Null,
    };
    encode_wire_frame("sb", vec![JsValue::Str("welc".to_string()), user_val], ah_num)
}

/// 35-element `"en"` enter array matching `krunker_link.c:3391-3427` verbatim.
#[derive(Debug, Clone, PartialEq)]
pub struct EnterPayload {
    /// `[0]` classIndex (1 = Hunter)
    pub class_index: i64,
    /// `[1]` sprayIndex (default 2482 = 0x9b2)
    pub spray_index: i64,
    /// `[2]` weapon skins `[primarySkin, secondarySkin]`
    pub weapon_skins: [i64; 2],
    /// `[3]` hatIndex
    pub hat_index: i64,
    /// `[4]` bodyIndex
    pub body_index: i64,
    /// `[5]` secondaryInd (default 2)
    pub secondary_ind: i64,
    /// `[6]` spectate (0 or 1)
    pub spectate: i64,
    /// `[7]` challengeMode (0 or 1)
    pub challenge_mode: i64,
    /// `[8]` team
    pub team: i64,
    /// `[9]` meleeIndex
    pub melee_index: i64,
    /// `[10]` skinColIndex (index or "#rrggbb")
    pub skin_col: JsValue,
    /// `[11]` lagComp (default 1.0)
    pub lag_comp: i64,
    /// `[12]` attachIndex (default 0)
    pub attach_index: i64,
    /// `[13]` pcStatIndex (-1 none)
    pub pc_stat_index: i64,
    /// `[14]` dyeIndex
    pub dye_index: i64,
    /// `[15]` shoeIndex
    pub shoe_index: i64,
    /// `[16]` waistIndex
    pub waist_index: i64,
    /// `[17]` hairCol (-1 or "#rrggbb")
    pub hair_col: JsValue,
    /// `[18]` chatCol (-1 or "#rrggbb")
    pub chat_col: JsValue,
    /// `[19]` anonMode (0 or 1)
    pub anon_mode: i64,
    /// `[20]` faceIndex
    pub face_index: i64,
    /// `[21]` petIndex
    pub pet_index: i64,
    /// `[22]` verifiedBadge (0 or 1)
    pub verified_badge: i64,
    /// `[23]` premiumBadge (0 or 1)
    pub premium_badge: i64,
    /// `[24]` customBadge (0 or 1)
    pub custom_badge: i64,
    /// `[25]` wristIndex
    pub wrist_index: i64,
    /// `[26..=28]` streakIndex1..3 (default `[-1, -1, 0]`)
    pub streaks: [i64; 3],
    /// `[29]` charms `[charm1 (nil if unset), charm2 (-1 if unset)]`
    pub charms: [JsValue; 2],
    /// `[30]` backIndex
    pub back_index: i64,
    /// `[31]` headIndex
    pub head_index: i64,
    /// `[32]` playerCardIndex
    pub player_card_index: i64,
    /// `[33]` rankBadge (0 or 1)
    pub rank_badge: i64,
    /// `[34]` titleIndex (-1 none)
    pub title_index: i64,
}

impl EnterPayload {
    /// Guest Hunter (`class_index = 1`) defaults matching `krunker_link.c:3360-3427`.
    pub fn hunter_guest() -> Self {
        Self {
            class_index: 1,
            spray_index: 2482,
            weapon_skins: [-1, -1],
            hat_index: -1,
            body_index: -1,
            secondary_ind: 2,
            spectate: 0,
            challenge_mode: 0,
            team: 0,
            melee_index: -1,
            skin_col: JsValue::Int(-1),
            lag_comp: 1,
            attach_index: 0,
            pc_stat_index: -1,
            dye_index: -1,
            shoe_index: -1,
            waist_index: -1,
            hair_col: JsValue::Int(-1),
            chat_col: JsValue::Int(-1),
            anon_mode: 0,
            face_index: -1,
            pet_index: -1,
            verified_badge: 1,
            premium_badge: 1,
            custom_badge: 1,
            wrist_index: -1,
            streaks: [-1, -1, 0],
            charms: [JsValue::Null, JsValue::Int(-1)],
            back_index: -1,
            head_index: -1,
            player_card_index: -1,
            rank_badge: 1,
            title_index: -1,
        }
    }

    pub fn to_js_array(&self) -> Vec<JsValue> {
        vec![
            JsValue::Int(self.class_index as i128),
            JsValue::Int(self.spray_index as i128),
            JsValue::Array(vec![
                JsValue::Int(self.weapon_skins[0] as i128),
                JsValue::Int(self.weapon_skins[1] as i128),
            ]),
            JsValue::Int(self.hat_index as i128),
            JsValue::Int(self.body_index as i128),
            JsValue::Int(self.secondary_ind as i128),
            JsValue::Int(self.spectate as i128),
            JsValue::Int(self.challenge_mode as i128),
            JsValue::Int(self.team as i128),
            JsValue::Int(self.melee_index as i128),
            self.skin_col.clone(),
            JsValue::Int(self.lag_comp as i128),
            JsValue::Int(self.attach_index as i128),
            JsValue::Int(self.pc_stat_index as i128),
            JsValue::Int(self.dye_index as i128),
            JsValue::Int(self.shoe_index as i128),
            JsValue::Int(self.waist_index as i128),
            self.hair_col.clone(),
            self.chat_col.clone(),
            JsValue::Int(self.anon_mode as i128),
            JsValue::Int(self.face_index as i128),
            JsValue::Int(self.pet_index as i128),
            JsValue::Int(self.verified_badge as i128),
            JsValue::Int(self.premium_badge as i128),
            JsValue::Int(self.custom_badge as i128),
            JsValue::Int(self.wrist_index as i128),
            JsValue::Int(self.streaks[0] as i128),
            JsValue::Int(self.streaks[1] as i128),
            JsValue::Int(self.streaks[2] as i128),
            JsValue::Array(vec![self.charms[0].clone(), self.charms[1].clone()]),
            JsValue::Int(self.back_index as i128),
            JsValue::Int(self.head_index as i128),
            JsValue::Int(self.player_card_index as i128),
            JsValue::Int(self.rank_badge as i128),
            JsValue::Int(self.title_index as i128),
        ]
    }
}

/// C2S `["en", enter[35], 16, 18, false, false, false, false, false, false, null, false, false]`
/// (`krunker_link.c:3430-3441`).
pub fn encode_c2s_enter(enter: &EnterPayload, ah_num: u8) -> Vec<u8> {
    let args = vec![
        JsValue::Array(enter.to_js_array()),
        JsValue::Int(16),
        JsValue::Int(18),
        JsValue::Bool(false),
        JsValue::Bool(false),
        JsValue::Bool(false),
        JsValue::Bool(false),
        JsValue::Bool(false),
        JsValue::Bool(false),
        JsValue::Null,
        JsValue::Bool(false),
        JsValue::Bool(false),
    ];
    encode_wire_frame("en", args, ah_num)
}

/// 15-field input frame (`krunker_link.c:3445-3464`) sent at 20 Hz inside `"q"`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputFrame15 {
    pub isn: i64,
    pub dt_ms: i64,
    pub pitch_milli: i64,
    pub yaw_milli: i64,
    pub move_dir: i64,
    pub shoot: i64,
    pub ads: i64,
    pub jump: i64,
    pub reload: i64,
    pub crouch: i64,
    pub scroll: i64,
    pub weapon_swap: i64,
    pub slowdown: f64,
    pub reset: i64,
    pub interact: i64,
}

impl InputFrame15 {
    pub fn idle(isn: i64) -> Self {
        Self {
            isn,
            dt_ms: 50, // 20 Hz
            pitch_milli: 0,
            yaw_milli: 0,
            move_dir: -1,
            shoot: 0,
            ads: 0,
            jump: 0,
            reload: 0,
            crouch: 0,
            scroll: 0,
            weapon_swap: 0,
            slowdown: 0.0,
            reset: 0,
            interact: 0,
        }
    }

    pub fn to_js_fields(&self) -> Vec<JsValue> {
        vec![
            JsValue::Int(self.isn as i128),
            JsValue::Int(self.dt_ms as i128),
            JsValue::Int(self.pitch_milli as i128),
            JsValue::Int(self.yaw_milli as i128),
            JsValue::Int(self.move_dir as i128),
            JsValue::Int(self.shoot as i128),
            JsValue::Int(self.ads as i128),
            JsValue::Int(self.jump as i128),
            JsValue::Int(self.reload as i128),
            JsValue::Int(self.crouch as i128),
            JsValue::Int(self.scroll as i128),
            JsValue::Int(self.weapon_swap as i128),
            if self.slowdown == 0.0 {
                JsValue::Int(0)
            } else {
                JsValue::F64(self.slowdown)
            },
            JsValue::Int(self.reset as i128),
            JsValue::Int(self.interact as i128),
        ]
    }
}

/// Lag-compensation timestamp attached to `"q"`'s optional 7th arg `syncTimes`
/// ONLY for frames where a weapon fired (`krunker_link.c:3565-3590`):
/// `{"<frame>": serv_tim, "<frame>p": progress}` (the `p` key is omitted when `progress == 0.0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SyncTimeEntry {
    pub serv_tim: i64,
    pub progress: f64,
}

/// C2S `["q", ...]` 20 Hz multi-frame input window (`krunker_link.c:3484-3590`).
/// Encodes `[tag="q", resync, firstIsn, dts, dtLen, angles, changes, syncTimes?]`:
/// - `dts`: concatenated equal-width string (e.g. `"161616161616"` with `dtLen = 2` for 6x 16ms)
///   or array of ints with `dtLen = 0` when widths differ.
/// - `angles`: `[pitch_0, yaw_0, d_pitch_1, d_yaw_1, ...]` (collapsed to `[pitch_0, yaw_0]` if all deltas are 0).
/// - `changes`: sparse map keyed `"<frame>-<field>"` (`k in 4..15`); frame 0 emits all 11 fields,
///   subsequent frames emit only fields that changed from frame `j - 1`.
/// - `syncTimes` (optional 7th arg): emitted ONLY when at least one frame has `shoot != 0` and
///   a `Some(SyncTimeEntry)` at `sync_times[j]`.
pub fn encode_c2s_input_window(
    resync: i64,
    frames: &[InputFrame15],
    sync_times: &[Option<SyncTimeEntry>],
    ah_num: u8,
) -> Vec<u8> {
    assert!(!frames.is_empty(), "encode_c2s_input_window requires at least 1 frame");
    let first_isn = frames[0].isn;

    // dts: equal-width concatenated string or fallback int array (krunker_link.c:3529-3545)
    let dt_strs: Vec<String> = frames.iter().map(|f| f.dt_ms.to_string()).collect();
    let first_w = dt_strs[0].len();
    let same_width = dt_strs.iter().all(|s| s.len() == first_w);
    let (dts_val, dt_len_val) = if same_width {
        (JsValue::Str(dt_strs.concat()), JsValue::Int(first_w as i128))
    } else {
        (
            JsValue::Array(frames.iter().map(|f| JsValue::Int(f.dt_ms as i128)).collect()),
            JsValue::Int(0),
        )
    };

    // angles: [pitch_0, yaw_0, d_pitch_1, d_yaw_1, ...] collapsed if all deltas == 0 (krunker_link.c:3547-3556)
    let mut angle_ints: Vec<i64> = Vec::with_capacity(frames.len() * 2);
    angle_ints.push(frames[0].pitch_milli);
    angle_ints.push(frames[0].yaw_milli);
    for j in 1..frames.len() {
        angle_ints.push(frames[j].pitch_milli - frames[j - 1].pitch_milli);
        angle_ints.push(frames[j].yaw_milli - frames[j - 1].yaw_milli);
    }
    if angle_ints.len() > 2 && angle_ints[2..].iter().all(|&d| d == 0) {
        angle_ints.truncate(2);
    }
    let angles = JsValue::Array(angle_ints.into_iter().map(|v| JsValue::Int(v as i128)).collect());

    // changes: sparse "<frame>-<field>" map for k in 4..15 (krunker_link.c:3514-3524)
    let mut changes: Vec<(JsValue, JsValue)> = Vec::new();
    let mut prev_fields: Option<Vec<JsValue>> = None;
    for (j, frame) in frames.iter().enumerate() {
        let fields = frame.to_js_fields();
        for (k, val) in fields.iter().enumerate().skip(4) {
            let changed = match &prev_fields {
                None => true,
                Some(prev) => &prev[k] != val,
            };
            if changed {
                changes.push((JsValue::Str(format!("{j}-{k}")), val.clone()));
            }
        }
        prev_fields = Some(fields);
    }

    // syncTimes (optional 7th arg): ONLY for weapon-fire frames (krunker_link.c:3565-3590)
    let mut sync_kv: Vec<(JsValue, JsValue)> = Vec::new();
    for (j, frame) in frames.iter().enumerate() {
        if frame.shoot != 0 {
            if let Some(Some(st)) = sync_times.get(j) {
                sync_kv.push((JsValue::Str(j.to_string()), JsValue::Int(st.serv_tim as i128)));
                // Match shipped JS `Math.round(x * 100) / 100` (round half toward +Inf: `(x + 0.5).floor()`,
                // `krunker_link.c:3474`). Omit `"<j>p"` when rounded progress is 0.0 (`krunker_link.c:3578`).
                let prg_q = (st.progress * 100.0 + 0.5).floor() / 100.0;
                if prg_q != 0.0 {
                    sync_kv.push((JsValue::Str(format!("{j}p")), JsValue::F64(prg_q)));
                }
            }
        }
    }

    let mut args = vec![
        JsValue::Int(resync as i128),
        JsValue::Int(first_isn as i128),
        dts_val,
        dt_len_val,
        angles,
        JsValue::Map(changes),
    ];
    if !sync_kv.is_empty() {
        args.push(JsValue::Map(sync_kv));
    }
    encode_wire_frame("q", args, ah_num)
}

/// Single-frame convenience wrapper over `encode_c2s_input_window`.
pub fn encode_c2s_input(resync: i64, frame: &InputFrame15, ah_num: u8) -> Vec<u8> {
    encode_c2s_input_window(resync, &[*frame], &[], ah_num)
}

/// 13-element `"k"` player update stride (`krunker_build.h:180-198`, `krunker_link.c:564-615`).
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerStride13 {
    pub sid: i64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw_deg: f64,
    pub pitch_deg: f64,
    pub step_val: f64,
    pub on_ground: bool,
    pub crouch_val: f64,
    pub weapon: i64,
    pub aim_val: f64,
    pub grapple: Option<[f64; 3]>,
    pub ping: i64,
}

fn req_num(val: &JsValue, packet: &'static str, slot: usize) -> Result<f64, WireError> {
    match val {
        JsValue::Int(n) => Ok(*n as f64),
        JsValue::F32(f) => Ok(*f as f64),
        JsValue::F64(f) => Ok(*f),
        JsValue::Null => Err(WireError::NilInNumericSlot { packet, slot }),
        _ => Err(WireError::NilInNumericSlot { packet, slot }),
    }
}

fn req_int(val: &JsValue, packet: &'static str, slot: usize) -> Result<i64, WireError> {
    match val {
        JsValue::Int(n) => Ok(*n as i64),
        JsValue::F32(f) => Ok(*f as i64),
        JsValue::F64(f) => Ok(*f as i64),
        JsValue::Null => Err(WireError::NilInNumericSlot { packet, slot }),
        _ => Err(WireError::NilInNumericSlot { packet, slot }),
    }
}

/// Strictly decoded S2C wire packet (NEVER coerces `JsValue::Null` to `0`).
#[derive(Debug, Clone, PartialEq)]
pub enum S2cPacket {
    /// `["init", ...]` (22 slots; numeric slots verified non-nil).
    Init(Vec<JsValue>),
    /// `["0", <53-stride list>]`.
    AddPlayers(Vec<JsValue>),
    /// `["l", <26+ fields>]`.
    SyncPlayer(Vec<JsValue>),
    /// `["k", <13-stride>, sendRateA, serverTime]`.
    UpdatePlayers {
        players: Vec<PlayerStride13>,
        send_rate_a: Option<i64>,
        server_time: Option<i64>,
    },
    /// `["t", formatted, mode, ms]`.
    Timer {
        formatted: String,
        mode: i64,
        ms: i64,
    },
    /// `["pi"]`.
    Ping,
    /// `["end", ...]`.
    End(Vec<JsValue>),
    /// `["start", ...]`.
    Start(Vec<JsValue>),
    /// `["frs", ...]`.
    Frs(Vec<JsValue>),
    /// `["ready", 1|true]` (`true`) or `["ready", 0]` / `["ready"]` (`false` -> client closes socket).
    Ready(bool),
    /// `["sb", html, ms?, sigh?]` (`SHOW_SPEECH_BUBBLE`, `krunker_link_test.c:2720`).
    SpeechBubble {
        html: String,
        ms: Option<i64>,
        sigh: bool,
    },
    /// `["ch", ...]` chat message.
    Chat(Vec<JsValue>),
    /// `["h", ...]` health update.
    Health(Vec<JsValue>),
    /// `["5", ...]` score update.
    Score(Vec<JsValue>),
    /// `["fe", ...]` failed to enter.
    FailedEnter(Vec<JsValue>),
    /// `["sp", ...]` spray.
    Spray(Vec<JsValue>),
    /// `["noc", ...]` noclip toggle.
    Noclip(Vec<JsValue>),
    /// `["error", message, code?]`.
    Error {
        message: String,
        code: Option<String>,
    },
    /// Any other tag-first packet.
    Other(String, Vec<JsValue>),
}

/// Decode a raw S2C binary WebSocket frame (tag-first MessagePack array + optional 2-byte trailer).
/// Preserves `JsValue::Null` everywhere and rejects nil in required numeric slots.
pub fn decode_s2c_frame(raw: &[u8]) -> Result<(S2cPacket, Vec<u8>), WireError> {
    let mut reader = MsgPackReader::new(raw);
    let tok = decode_token(&mut reader);
    let root = token_to_js_value(&mut reader, tok);
    let trailer = raw[reader.pos()..].to_vec();

    let JsValue::Array(elems) = root else {
        return Err(WireError::NotAnArray);
    };
    let Some(JsValue::Str(tag)) = elems.first() else {
        return Err(WireError::MissingTag);
    };
    let args = elems[1..].to_vec();

    let pkt = match tag.as_str() {
        "pi" => S2cPacket::Ping,
        "init" => {
            // Numeric slots in "init" must not be nil (guards against Lua `compare number < nil`)
            for &slot in &[0usize, 1, 2, 3] {
                if let Some(JsValue::Null) = args.get(slot) {
                    return Err(WireError::NilInNumericSlot {
                        packet: "init",
                        slot,
                    });
                }
            }
            S2cPacket::Init(args)
        }
        "0" => {
            let list = match args.first() {
                Some(JsValue::Array(v)) => v.clone(),
                _ => Vec::new(),
            };
            if list.len() % 53 != 0 {
                return Err(WireError::BadStride {
                    packet: "0",
                    len: list.len(),
                    stride: 53,
                });
            }
            S2cPacket::AddPlayers(list)
        }
        "l" => S2cPacket::SyncPlayer(args),
        "k" => {
            let list = match args.first() {
                Some(JsValue::Array(v)) => v.as_slice(),
                _ => &[],
            };
            if list.len() % 13 != 0 {
                return Err(WireError::BadStride {
                    packet: "k",
                    len: list.len(),
                    stride: 13,
                });
            }
            let mut players = Vec::with_capacity(list.len() / 13);
            for chunk in list.chunks_exact(13) {
                let on_ground = match &chunk[7] {
                    JsValue::Bool(b) => *b,
                    JsValue::Int(n) => *n != 0,
                    JsValue::Null => {
                        return Err(WireError::NilInNumericSlot {
                            packet: "k",
                            slot: 7,
                        })
                    }
                    _ => false,
                };
                let grapple = match &chunk[11] {
                    JsValue::Null => None,
                    JsValue::Array(g) if g.len() >= 3 => Some([
                        req_num(&g[0], "k.grapple", 0)?,
                        req_num(&g[1], "k.grapple", 1)?,
                        req_num(&g[2], "k.grapple", 2)?,
                    ]),
                    _ => None,
                };
                players.push(PlayerStride13 {
                    sid: req_int(&chunk[0], "k", 0)?,
                    x: req_num(&chunk[1], "k", 1)?,
                    y: req_num(&chunk[2], "k", 2)?,
                    z: req_num(&chunk[3], "k", 3)?,
                    yaw_deg: req_num(&chunk[4], "k", 4)?,
                    pitch_deg: req_num(&chunk[5], "k", 5)?,
                    step_val: req_num(&chunk[6], "k", 6)?,
                    on_ground,
                    crouch_val: req_num(&chunk[8], "k", 8)?,
                    weapon: req_int(&chunk[9], "k", 9)?,
                    aim_val: req_num(&chunk[10], "k", 10)?,
                    grapple,
                    ping: req_int(&chunk[12], "k", 12)?,
                });
            }
            let send_rate_a = args.get(1).and_then(|v| v.as_i64());
            let server_time = args.get(2).and_then(|v| v.as_i64());
            S2cPacket::UpdatePlayers {
                players,
                send_rate_a,
                server_time,
            }
        }
        "t" => {
            if args.len() < 3 {
                return Err(WireError::Truncated {
                    packet: "t",
                    expected: 3,
                    got: args.len(),
                });
            }
            let formatted = args[0].as_str().unwrap_or("").to_string();
            let mode = req_int(&args[1], "t", 1)?;
            let ms = req_int(&args[2], "t", 2)?;
            S2cPacket::Timer {
                formatted,
                mode,
                ms,
            }
        }
        "end" => S2cPacket::End(args),
        "start" => S2cPacket::Start(args),
        "frs" => S2cPacket::Frs(args),
        "ready" => {
            let is_ready = match args.first() {
                Some(JsValue::Bool(b)) => *b,
                Some(JsValue::Int(n)) => *n != 0,
                Some(JsValue::F32(f)) => *f != 0.0,
                Some(JsValue::F64(f)) => *f != 0.0,
                Some(JsValue::Str(s)) => !s.is_empty(),
                _ => false, // missing or Null -> falsy -> client closes socket!
            };
            S2cPacket::Ready(is_ready)
        }
        "sb" => S2cPacket::SpeechBubble {
            html: args
                .first()
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            ms: args.get(1).and_then(|v| v.as_i64()),
            sigh: match args.get(2) {
                Some(JsValue::Bool(b)) => *b,
                Some(JsValue::Int(n)) => *n != 0,
                _ => false,
            },
        },
        "ch" => S2cPacket::Chat(args),
        "h" => S2cPacket::Health(args),
        "5" => S2cPacket::Score(args),
        "fe" => S2cPacket::FailedEnter(args),
        "sp" => S2cPacket::Spray(args),
        "noc" => S2cPacket::Noclip(args),
        "error" => S2cPacket::Error {
            message: args
                .first()
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            code: args.get(1).and_then(|v| v.as_str()).map(|s| s.to_string()),
        },
        other => S2cPacket::Other(other.to_string(), args),
    };

    Ok((pkt, trailer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::decode_js_value;

    fn hex_bytes(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn c2s_input_window_6_frame_batch_and_synctimes_only_on_fire() {
        // 6-frame batch with dt=16ms ("161616161616", dtLen=2) and one changed field per frame.
        let mut frames = Vec::with_capacity(6);
        for i in 0..6_i64 {
            let mut f = InputFrame15::idle(10 + i);
            f.dt_ms = 16;
            f.move_dir = i; // changes once per frame ("1-4", "2-4", "3-4", "4-4", "5-4")
            frames.push(f);
        }

        // Case A: NO weapon fired -> syncTimes (7th arg) MUST be omitted (even if sync_times passed).
        let unused_sync = vec![
            Some(SyncTimeEntry {
                serv_tim: 123_456,
                progress: 0.25,
            });
            6
        ];
        let raw_no_fire = encode_c2s_input_window(0, &frames, &unused_sync, 0x02);
        let decoded_no_fire = decode_js_value(&raw_no_fire[..raw_no_fire.len() - 2]);
        let arr_no_fire = decoded_no_fire.as_array().expect("q array");
        assert_eq!(arr_no_fire.len(), 7, "no 7th arg when no weapon fired");
        assert_eq!(arr_no_fire[0].as_str(), Some("q"));
        assert_eq!(arr_no_fire[1].as_i64(), Some(0)); // resync
        assert_eq!(arr_no_fire[2].as_i64(), Some(10)); // firstIsn
        assert_eq!(arr_no_fire[3].as_str(), Some("161616161616"));
        assert_eq!(arr_no_fire[4].as_i64(), Some(2)); // dtLen
        assert_eq!(&raw_no_fire[raw_no_fire.len() - 2..], &[0x00, 0x02]);

        // Case B: Weapon fired on frame 2 -> 7th arg syncTimes MUST be {"2": 123456, "2p": 0.25}.
        frames[2].shoot = 1;
        let sync_times = vec![
            None,
            None,
            Some(SyncTimeEntry {
                serv_tim: 123_456,
                progress: 0.25,
            }),
            None,
            None,
            None,
        ];
        let raw_fire = encode_c2s_input_window(0, &frames, &sync_times, 0x04);
        let decoded_fire = decode_js_value(&raw_fire[..raw_fire.len() - 2]);
        let arr_fire = decoded_fire.as_array().expect("q array with syncTimes");
        assert_eq!(arr_fire.len(), 8, "7th arg syncTimes present on fire frame");
        let sync_map = match &arr_fire[7] {
            JsValue::Map(m) => m,
            other => panic!("expected syncTimes map at index 7, got {other:?}"),
        };
        assert_eq!(
            sync_map.as_slice(),
            &[
                (JsValue::Str("2".to_string()), JsValue::Int(123_456)),
                (JsValue::Str("2p".to_string()), JsValue::F64(0.25)),
            ]
        );
        assert_eq!(&raw_fire[raw_fire.len() - 2..], &[0x00, 0x04]);

        println!(
            "Q 6-FRAME BATCH NO-FIRE (len={}): {}",
            raw_no_fire.len(),
            hex_bytes(&raw_no_fire)
        );
        println!(
            "Q 6-FRAME BATCH FIRE@2  (len={}): {}",
            raw_fire.len(),
            hex_bytes(&raw_fire)
        );
    }
}
