//! Real Krunker wire protocol layer built directly on `kr_live::protocol` (zero fork).
//!
//! Ground truth:
//! - MessagePack reader/decoder: `0xb77720`, `0xb77c00`, `0xb781b0`, `0xb78210`, `0xb78270`, `0xb76c10`
//! - S2C 2-byte trailer framing: `0xb7ff40` (`sub_B7FF40` strips trailing 2 bytes before decoding)
//! - S2C wire-name -> numeric opcode table (`0x00..=0x9A`, covering all 125 slots `0x08..=0x84` of
//!   `kr_services_ingame_sub_863ca0`): `0xb807d0` (`sub_B807D0`)
//! - Heartbeat interval: `5,000 ms` (`NET_PING_INTERVAL = 5.0f`, `io_po setTimeout 5e3`;
//!   stale threshold `10,000 ms`; also `0x801070:3541`)
//! - Field strides & argc: `KRUNKER_ADD_STRIDE = 53`, `KRUNKER_K_STRIDE = 13`,
//!   `KRUNKER_SYNC_SEND_VALS = 26`, `KRUNKER_KILL_ARGC = 6`, `KRUNKER_DAMAGE_ARGC = 6`,
//!   `KRUNKER_HEALTH_ARGC = 6`, `KRUNKER_SCORE_ARGC = 4` (`KrunkNative/shared/include/krunker_build.h`)

pub use kr_live::protocol::{
    decode_c2s_frame, decode_s2c_frame, encode_c2s_frame, encode_s2c_frame, encode_value,
    js_number_to_string, AhNumState, C2sPacketId, MpReader, MpTag, MpValue, ProtocolError,
    S2cPacketId, ADD_PLAYERS_STRIDE, KRUNKER_AHKEY, KRUNKER_AHNUM_EXEMPT_WIRE, KRUNKER_AHNUM_STEP,
    SYNC_PLAYER_MIN_FIELDS, UPDATE_PLAYERS_STRIDE,
};

/// Server-initiated `["pi"]` heartbeat interval in milliseconds (`NET_PING_INTERVAL = 5.0f`,
/// `io_po setTimeout 5e3`, `KrunkNative/shared/include/shared.h:2774`).
pub const HEARTBEAT_INTERVAL_MS: u64 = 5_000;
/// Stale ping re-probe threshold (`NET_PING_INTERVAL * 2.0f`).
pub const HEARTBEAT_STALE_MS: u64 = 10_000;
/// Idle disconnect timeout if no frames arrive.
pub const HEARTBEAT_TIMEOUT_MS: u64 = 30_000;
/// Authoritative simulation tick rate (Hz).
pub const DEFAULT_TICK_RATE_HZ: u32 = 20;
/// Default Luau query parameter from `CONTRACT.json`.
pub const DEFAULT_LUAU_VERSION: u8 = 2;

/// Complete S2C wire-string -> internal numeric opcode table (`0x00..=0x9A`) recovered from
/// `sub_B807D0` (`IDA 0xb807d0`, called by `sub_B7FF40`).
/// `kr_services_ingame_sub_863ca0` switches on `(opcode - 0x08)` across `0x08..=0x84` (125 slots).
pub const S2C_OPCODE_TABLE: &[(u8, &str, &str)] = &[
    (0x00, "io-init", "IO_INIT"),
    (0x01, "cpt", "CAPTCHA"),
    (0x02, "cptR", "CAPTCHA_RESULT"),
    (0x03, "_0", "RPC_SUCCESS"),
    (0x04, "_1", "RPC_ERROR"),
    (0x05, "n", "NUKE_UPDATE"),
    (0x06, "bbm", "BOMBARDMENT_UPDATE"),
    (0x07, "0", "ADD_PLAYERS"),
    // --- sub_863CA0 switch range begins at 0x08 (case 0LL) ---
    (0x08, "00", "UPDATE_NAMES"),
    (0x09, "k", "UPDATE_PLAYERS"),
    (0x0A, "code", "ENTER_CODE"),
    (0x0B, "codeT", "UPDATE_CODE_TIMER"),
    (0x0C, "codeP", "CODE_PASSED"),
    (0x0D, "init", "INIT_GAME"),
    (0x0E, "inst-id", "GAME_INSTANCE_ID"),
    (0x0F, "load", "INIT_LOAD"),
    (0x10, "cust", "CUSTOM_RESPONSE"),
    (0x11, "ready", "READY"),
    (0x12, "start", "START_GAME"),
    (0x13, "gmsg", "UPDATE_GAME_MESSAGE"),
    (0x14, "lkt", "UPDATE_LOCKOUT_TIM"),
    (0x15, "inat", "PLAYER_INTERACTIONS"),
    (0x16, "inatA", "ALL_PLAYER_INTERACTIONS"),
    (0x17, "lock", "LOCK_PLAYER"),
    (0x18, "ts", "TEAM_SCORE"),
    (0x19, "t", "UPDATE_TIMER"),
    (0x1A, "error", "ERROR"),
    (0x1B, "dc", "DISCONNECT"),
    (0x1C, "zn", "UPDATE_ZONE"),
    (0x1D, "uf", "UPDATE_FUNDS"),
    (0x1E, "l", "SYNC_PLAYER"),
    (0x1F, "f", "SYNC_FAILED"),
    (0x20, "ufi", "UPDATE_FLAG_INFO"),
    (0x21, "debug", "SET_DEBUG"),
    (0x22, "noc", "SET_NOCLIP"),
    (0x23, "frz", "SET_FROZEN"),
    (0x24, "spb", "SET_SPEED_BOOST"),
    (0x25, "unl", "SET_UNLIMITED"),
    (0x26, "s", "PLAYER_SOUND"),
    (0x27, "c", "PLAYER_ANIM"),
    (0x28, "7", "UPDATE_LEADERS"),
    (0x29, "sp", "ADD_SPRAY"),
    (0x2A, "ch", "ADD_CHAT"),
    (0x2B, "chi", "ADD_CHATI18N"),
    (0x2C, "9", "SHOW_TRACER"),
    (0x2D, "10", "GET_ASSIST"),
    (0x2E, "h", "CHANGE_HEALTH"),
    (0x2F, "so", "PLAY_SOUND"),
    (0x30, "sso", "STOP_SOUND"),
    (0x31, "6", "GET_KILL"),
    (0x32, "p", "INTER_PROG"),
    (0x33, "mp", "INTER_M_PROG"),
    (0x34, "lv", "UPDATE_LIVES"),
    (0x35, "ua", "UPDATE_ACCOUNT"),
    (0x36, "ex", "EXPLOSION"),
    (0x37, "ac", "ACTION_FEED"),
    (0x38, "vc", "VOICE_CHAT"),
    (0x39, "4", "DO_DAMAGE"),
    (0x3A, "5", "GET_SCORE"),
    (0x3B, "ufp", "UPDATE_FLAG_PING"),
    (0x3C, "fh", "SET_HIDDEN"),
    (0x3D, "mpos", "MARK_POSITION"),
    (0x3E, "bnk", "UPDATE_BANK"),
    (0x3F, "uamo", "UPDATE_AMMO"),
    (0x40, "ro", "RESPAWN_OBJ"),
    (0x41, "st", "KILL_STREAK"),
    (0x42, "pk", "EFFECT"),
    (0x43, "upk", "UPDATE_ZOMBIE_PERKS"),
    (0x44, "2", "REMOVE_PLAYER"),
    (0x45, "3", "KILL_PLAYER"),
    (0x46, "krp", "KR_PACKAGE"),
    (0x47, "ufl", "UPDATE_FLAG"),
    (0x48, "kst", "KILL_STREAK_M"),
    (0x49, "am", "ADD_MEDAL"),
    (0x4A, "gt", "LOG_TIME"),
    (0x4B, "gte", "UPDATE_GATE"),
    (0x4C, "mybx", "UPDATE_MYSTERY_BOX"),
    (0x4D, "smybx", "SWITCH_MYSTERY_BOX"),
    (0x4E, "pwup", "UPDATE_POWER_UP"),
    (0x4F, "lm", "LOCK_MOVE"),
    (0x50, "chp", "CHECK_POINT_SET"),
    (0x51, "chgp", "CHANGE_POSITION"),
    (0x52, "ulm", "UNLOCK_MOVE"),
    (0x53, "is", "TRIGGER_IMG_SOUND"),
    (0x54, "pi", "SOCKET_PING"),
    (0x55, "mv", "UPD_MATCH_VOTE"),
    (0x56, "frs", "ENTER_GAME"),
    (0x57, "pir", "SOCKET_PING_RESULT"),
    (0x58, "scr", "JUMP_SCARE"),
    (0x59, "up", "UPDATE_PROP"),
    (0x5A, "prpR", "UPDATE_PROP_ROT"),
    (0x5B, "pr", "SHOW_PROJECTILE"),
    (0x5C, "bmb", "SHOW_BOMBARDMENT"),
    (0x5D, "nbdgr", "BADGE_CLAIM_MULTI_RES"),
    (0x5E, "tm", "UPDATE_TEAM"),
    (0x5F, "pre", "END_PROJECTILE"),
    (0x60, "wep", "SET_WEAPON"),
    (0x61, "do", "DESTROY_GAMEOBJECT"),
    (0x62, "mo", "TELEPORT_TO_NODE"),
    (0x63, "mf", "TELEPORT_FROM_NODE"),
    (0x64, "obj", "SET_OBJECTIVE"),
    (0x65, "uobj", "UPDATE_OBJECTIVE"),
    (0x66, "crsp", "CREATE_SPAWNABLE"),
    (0x67, "dsp", "DISPOSE_SPAWNABLE"),
    (0x68, "aai", "C_SPAWN"),
    (0x69, "rai", "REMOVE_BY_SID"),
    (0x6A, "ai", "SYNC_ALL_AI"),
    (0x6B, "ad", "SYNC_AIRDROP"),
    (0x6C, "rad", "REMOVE_AIRDROP_BY_SID"),
    (0x6D, "ana", "SERV_ANIM"),
    (0x6E, "rfl", "REFILL_KNIFE"),
    (0x6F, "cv", "CUSTOM_VAL"),
    (0x70, "cnfm", "CONFIRM_INTERACTION"),
    (0x71, "rg", "REGEN_PLAYER"),
    (0x72, "ulb", "UPDATE_LEADER_BOARD"),
    (0x73, "rds", "UPDATE_ROUNDS_DIS"),
    (0x74, "gv", "UPDATE_GLOBAL_VALUE"),
    (0x75, "cd", "SYNC_P_CON_DATA"),
    (0x76, "cda", "SYNC_P_CON_OBJ"),
    (0x77, "fe", "FAILED_TO_ENDER"),
    (0x78, "end", "END_GAME"),
    (0x79, "tx", "TEXT_POPUP"),
    (0x7A, "upz", "UPDATE_ZOMBIE_ROUND"),
    (0x7B, "uid", "CON_UID"),
    (0x7C, "ksL", "SCRIPT_LOG"),
    (0x7D, "shk", "SHAKE"),
    (0x7E, "cct", "CAPTURE_CONTROL"),
    (0x7F, "uct", "UPDATE_DOM_ZONE"),
    (0x80, "", "RESERVED_0x80"),
    (0x81, "uai", "UPDATE_ASSET_ID"),
    (0x82, "uh", "UPDATE_HOST"),
    (0x83, "hlpr", "ADD_HELPER_C"),
    (0x84, "jnk", "FOUND_JUNK"),
    // --- sub_863CA0 switch range ends at 0x84 (case 124LL) ---
    (0x85, "krt", "UPDATE_KR_TAGS"),
    (0x86, "jg", "SET_JUGGERNAUT"),
    (0x87, "asnd", "ADD_PLAYER_SOUND"),
    (0x88, "rsnd", "REMOVE_PLAYER_SOUND"),
    (0x89, "cntry", "UPDATE_COUNTRY"),
    (0x8A, "bh", "UPDATE_HEAD_SIZE"),
    (0x8B, "pRes", "SHOW_POPUP"),
    (0x8C, "gsc", "GAME_STATE_CHANGED"),
    (0x8D, "prc", "PLAYER_RECONNECTED"),
    (0x8E, "wstk", "UPDATE_WEAPON_STREAK"),
    (0x8F, "busy", "SET_BUSY"),
    (0x90, "plk", "PLAYER_LOCKS"),
    (0x91, "lo", "SYNC_NEW_OBJECTS"),
    (0x92, "slo", "SYNC_LIVE_OBJECTS"),
    (0x93, "cc", "CHEAT_CHECK"),
    (0x94, "sd", "CUSTOM_NETWORK_MESSAGE"),
    (0x95, "a", "ACCOUNT_RESPONSE"),
    (0x96, "vm", "VOTE_MAP"),
    (0x97, "sb", "SHOW_SPEECH_BUBBLE"),
    (0x98, "objmv", "OBJECT_MOVED"),
    (0x99, "krm", "UPDATE_KRUM_MACHINE"),
    (0x9A, "*", "UNKNOWN_FALLBACK"),
];

/// Look up the wire name for a numeric S2C opcode (`IDA 0xb807d0`).
pub fn s2c_opcode_to_wire(opcode: u8) -> Option<&'static str> {
    S2C_OPCODE_TABLE
        .iter()
        .find(|(op, wire, _)| *op == opcode && !wire.is_empty())
        .map(|(_, wire, _)| *wire)
}

/// Encode an S2C packet `[wire_name, ...args]` with the mandatory 2-byte trailer
/// stripped by `sub_B7FF40` (`IDA 0xb7ff40`: `v46 = a3 - 2`).
/// Delegates directly to `kr_live::protocol::encode_s2c_frame`, which appends `S2C_DEFAULT_TRAILER = [0x00, 0x00]`.
// IDA 0xb7ff40
// C: v4 = buf[len-2]; v5 = buf[len-1]; decode_msgpack(buf, len - 2);
pub fn encode_s2c_with_trailer(id: &S2cPacketId, args: &[MpValue]) -> Vec<u8> {
    encode_s2c_frame(id, args)
}

/// Parsed WebSocket handshake query parameters from:
/// `GET /ws?gameId=<id>&clientKey=<uuid>&at=<jwt>&luau=2`
/// (`CONTRACT.json` websockets[0] + `IDA 0x61d710` / `0xf31f8e` / `0xb228e0`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsHandshakeParams {
    pub game_id: String,
    pub client_key: Option<String>,
    pub access_token: Option<String>,
    pub luau: u8,
}

impl WsHandshakeParams {
    // IDA 0xf31f8e + IDA 0xb08ed0 (percent-decode)
    pub fn from_request_target(target: &str) -> Self {
        let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
        let mut game_id = String::new();
        let mut client_key = None;
        let mut access_token = None;
        let mut luau = DEFAULT_LUAU_VERSION;

        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            let val = percent_decode(v);
            match k {
                "gameId" => game_id = val,
                "clientKey" => {
                    if !val.is_empty() {
                        client_key = Some(val);
                    }
                }
                "at" | "token" => {
                    if !val.is_empty() {
                        access_token = Some(val);
                    }
                }
                "luau" => {
                    if let Ok(n) = val.parse::<u8>() {
                        luau = n;
                    }
                }
                _ => {}
            }
        }

        if game_id.is_empty() {
            game_id = "SSS:fyz64".to_string();
        }
        Self {
            game_id,
            client_key,
            access_token,
            luau,
        }
    }
}

// IDA 0xb08ed0
// C: sub_B08ED0 (`crates/kr-net/src/config.rs:371`) URL percent-decoder ('+' -> ' ', '%XX' -> byte)
pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((hi << 4) | lo);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Real C2S packet decoded from `[wire_name, ...args]` + 2-byte `ahNum` trailer.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientPacket {
    /// `["en", class_index, team_or_nil, spectate_bool, password_or_nil]` (ENTER_GAME)
    EnterGame {
        class_index: i64,
        team: Option<u8>,
        spectate: bool,
        name: Option<String>,
    },
    /// `["q", [isn, dt_ms, pitch(*1000), yaw(*1000), moveDir, shoot, ads, jump, reload, crouch, scroll, wSwap, slowdown, reset, interact]]`
    /// Exact 15-field order from `KrunkNative/client/src/net/krunker_link.c:3443`.
    Input {
        seq: u32,
        delta_ms: f64,
        /// Pitch (vertical aim) in radians (`xDire`)
        x_dire: f64,
        /// Yaw (horizontal aim) in radians (`yDire`)
        y_dire: f64,
        /// 8-way move direction (`0..=7`, `-1` = idle)
        move_dir: i64,
        shoot: bool,
        scope: bool,
        jump: bool,
        reload: bool,
        crouch: bool,
        scroll: i64,
        weapon_swap: i64,
        slowdown: f64,
        reset: i64,
        interact: bool,
    },
    /// `["v", inputSN]` (PONG reply to `l` SYNC_PLAYER)
    SyncPong { input_sn: u32 },
    /// `["po"]` (PING reply to S2C `pi` SOCKET_PING)
    SocketPong,
    /// `["ct", message_str]` (CHAT_MESSAGE)
    Chat { message: String },
    /// `["cptR", turnstile_token]` (ahNum exempt)
    CaptchaResponse { token: String },
    /// `["ccr", nonce, b64_xor_result, fnv1a_hex]` (CHEAT_CHECK_RESPONSE)
    CheatCheckResponse {
        nonce: String,
        result: String,
        hash: String,
    },
    /// `["load"]`
    Load,
    /// Any other recognized or unrecognized C2S packet.
    Other { wire: String, args: Vec<MpValue> },
}

/// Decode a C2S binary WebSocket frame and optionally validate its 2-byte `ahNum` trailer.
pub fn parse_client_packet(
    payload: &[u8],
    ah: &mut AhNumState,
    strict_ah: bool,
) -> Result<ClientPacket, ProtocolError> {
    let (wire, args, trailer) = decode_c2s_frame(payload)?;
    if !trailer.is_empty() || strict_ah {
        let expected = ah.next_trailer(&wire);
        if strict_ah && trailer.as_slice() != expected {
            return Err(ProtocolError::InvalidPacket(format!(
                "ahNum trailer mismatch for {wire}: got {trailer:?}, expected {expected:?}"
            )));
        }
    }

    let pkt = match wire.as_str() {
        "en" => {
            // Accept both:
            // 1) Real shipped client 35-element enter array (`krunker_link.c:3386-3440`):
            //    ["en", [classIndex(0), spray(1), skins(2), hat(3), body(4), secondary(5),
            //            spectate(6), chall(7), team(8), ...], 16, 18, ...flags]
            // 2) Compact flat format: ["en", class_idx, team_or_nil, spectate_bool, password_or_nil, name_or_nil]
            if let Some(enter) = args.first().and_then(|v| v.as_array()) {
                let class_index = enter.first().and_then(|v| v.as_i64()).unwrap_or(1);
                let spectate = enter.get(6).and_then(|v| v.as_bool()).unwrap_or(false);
                let team = enter.get(8).and_then(|v| v.as_u64()).map(|n| n as u8);
                ClientPacket::EnterGame {
                    class_index,
                    team,
                    spectate,
                    name: None,
                }
            } else {
                let class_index = args.first().and_then(|v| v.as_i64()).unwrap_or(1);
                let team = args.get(1).and_then(|v| v.as_u64()).map(|n| n as u8);
                let spectate = args.get(2).and_then(|v| v.as_bool()).unwrap_or(false);
                let name = args.get(4).and_then(|v| v.as_str()).map(|s| s.to_string());
                ClientPacket::EnterGame {
                    class_index,
                    team,
                    spectate,
                    name,
                }
            }
        }
        "q" => {
            // Exact 15-field Krunker input frame (`krunker_link.c:3443`):
            // [0] isn, [1] dt_ms, [2] pitch(*1000), [3] yaw(*1000), [4] moveDir,
            // [5] shoot, [6] ads, [7] jump, [8] reload, [9] crouch,
            // [10] scroll, [11] wSwap, [12] slowdown/10, [13] reset, [14] interact
            let inner = args
                .first()
                .and_then(|v| v.as_array())
                .unwrap_or(args.as_slice());
            let truthy = |idx: usize| -> bool {
                inner.get(idx).map(|v| match v {
                    MpValue::Bool(b) => *b,
                    MpValue::Int(n) => *n != 0,
                    MpValue::Uint(n) => *n != 0,
                    MpValue::F64(f) => *f != 0.0,
                    _ => false,
                }).unwrap_or(false)
            };
            let norm_rad = |v: f64| -> f64 {
                if v.abs() > 10.0 { v / 1000.0 } else { v }
            };
            let seq = inner.first().and_then(|v| v.as_i64()).unwrap_or(0) as u32;
            let delta_ms = inner.get(1).and_then(|v| v.as_f64()).unwrap_or(50.0);
            let x_dire = norm_rad(inner.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0));
            let y_dire = norm_rad(inner.get(3).and_then(|v| v.as_f64()).unwrap_or(0.0));
            let move_dir = inner.get(4).and_then(|v| v.as_i64()).unwrap_or(-1);
            let shoot = truthy(5);
            let scope = truthy(6);
            let jump = truthy(7);
            let reload = truthy(8);
            let crouch = truthy(9);
            let scroll = inner.get(10).and_then(|v| v.as_i64()).unwrap_or(0);
            let weapon_swap = inner.get(11).and_then(|v| v.as_i64()).unwrap_or(0);
            let slowdown = inner.get(12).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let reset = inner.get(13).and_then(|v| v.as_i64()).unwrap_or(0);
            let interact = truthy(14);
            ClientPacket::Input {
                seq,
                delta_ms,
                x_dire,
                y_dire,
                move_dir,
                shoot,
                scope,
                jump,
                reload,
                crouch,
                scroll,
                weapon_swap,
                slowdown,
                reset,
                interact,
            }
        }
        "v" => {
            let input_sn = args.first().and_then(|v| v.as_i64()).unwrap_or(0) as u32;
            ClientPacket::SyncPong { input_sn }
        }
        "po" => ClientPacket::SocketPong,
        "ct" => {
            let message = args
                .first()
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            ClientPacket::Chat { message }
        }
        "cptR" => {
            let token = args
                .first()
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            ClientPacket::CaptchaResponse { token }
        }
        "ccr" => ClientPacket::CheatCheckResponse {
            nonce: args.first().and_then(|v| v.as_str()).unwrap_or("").to_string(),
            result: args.get(1).and_then(|v| v.as_str()).unwrap_or("").to_string(),
            hash: args.get(2).and_then(|v| v.as_str()).unwrap_or("").to_string(),
        },
        "load" => ClientPacket::Load,
        _ => ClientPacket::Other { wire, args },
    };
    Ok(pkt)
}

/// Convert Krunker 8-way `moveDir` (`0..=7`, `-1` = idle) to `(forward, right)`.
pub fn axes_from_move_dir(move_dir: i64) -> (f32, f32) {
    match move_dir {
        0 => (1.0, 0.0),
        1 => (0.7071, 0.7071),
        2 => (0.0, 1.0),
        3 => (-0.7071, 0.7071),
        4 => (-1.0, 0.0),
        5 => (-0.7071, -0.7071),
        6 => (0.0, -1.0),
        7 => (0.7071, -0.7071),
        _ => (0.0, 0.0),
    }
}
