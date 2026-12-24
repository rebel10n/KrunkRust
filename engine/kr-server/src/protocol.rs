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
/// Authoritative simulation tick rate (Hz), matching v10 `tickFrequency = 30`.
pub const DEFAULT_TICK_RATE_HZ: u32 = 30;
/// Default `"k"` (`UPDATE_PLAYERS`) snapshot broadcast rate (Hz), matching v10 `sendFrequency = 10`.
pub const DEFAULT_SEND_FREQUENCY_HZ: u32 = 10;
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
    /// Optional `map` / `mapIndex` query hint; `None` means the default room map (Burg).
    pub map: Option<String>,
    pub client_key: Option<String>,
    pub access_token: Option<String>,
    pub luau: u8,
}

impl WsHandshakeParams {
    // IDA 0xf31f8e + IDA 0xb08ed0 (percent-decode)
    pub fn from_request_target(target: &str) -> Self {
        let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
        let mut game_id = String::new();
        let mut map = None;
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
                "map" | "mapIndex" => {
                    if !val.is_empty() {
                        map = Some(val);
                    }
                }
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
            game_id = crate::room::DEFAULT_LOBBY_GAME_ID.to_string();
        }
        Self {
            game_id,
            map,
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
    /// `["q", resync, firstIsn, dts, dtLen, angles, changes_map]` (or flat 15-field array).
    /// Exact layout from `KrunkNative/client/src/net/krunker_link.c:3443-3590`.
    Input {
        resync: bool,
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
    /// `["sbxh", payload]` (sandbox host request sent by `?sandbox` clients on S2C `"load"`)
    SandboxHost { payload: MpValue },
    /// `["sb", kind, arg]` (e.g. `["sb", "welc", saved_username_or_nil]` sent right after `["ready", 1]`)
    SpeechBubble { kind: String, arg: Option<String> },
    /// Multi-frame delta-compressed `"q"` batch (`krunker_link.c:3484-3596`).
    InputBatch(Vec<UnpackedInputFrame>),
    /// Any other recognized or unrecognized C2S packet.
    Other { wire: String, args: Vec<MpValue> },
}

/// Per-connection delta state for Krunker's delta-compressed `"q"` input windows
/// (`KrunkNative/client/src/net/krunker_link.c:3484-3596`).
/// Persists fields `4..=14` (`moveDir, shoot, ads, jump, reload, crouch, scroll, wSwap,
/// slowdown, reset, interact`) and last `(pitch, yaw)` across windows when keys are held.
#[derive(Debug, Clone)]
pub struct ClientInputDeltaState {
    pub pitch: f64,
    pub yaw: f64,
    pub move_dir: i64,
    pub shoot: bool,
    pub scope: bool,
    pub jump: bool,
    pub reload: bool,
    pub crouch: bool,
    pub scroll: i64,
    pub weapon_swap: i64,
    pub slowdown: f64,
    pub reset: i64,
    pub interact: bool,
}

impl Default for ClientInputDeltaState {
    fn default() -> Self {
        Self {
            pitch: 0.0,
            yaw: 0.0,
            move_dir: -1,
            shoot: false,
            scope: false,
            jump: false,
            reload: false,
            crouch: false,
            scroll: 0,
            weapon_swap: 0,
            slowdown: 0.0,
            reset: 0,
            interact: false,
        }
    }
}

/// One unpacked input frame from a multi-frame batched `"q"` window.
#[derive(Debug, Clone, PartialEq)]
pub struct UnpackedInputFrame {
    pub resync: bool,
    pub seq: u32,
    pub delta_ms: f64,
    pub x_dire: f64,
    pub y_dire: f64,
    pub move_dir: i64,
    pub shoot: bool,
    pub scope: bool,
    pub jump: bool,
    pub reload: bool,
    pub crouch: bool,
    pub scroll: i64,
    pub weapon_swap: i64,
    pub slowdown: f64,
    pub reset: i64,
    pub interact: bool,
    /// Lag-compensation server timestamp from 7th arg `syncTimes["<frame>"]` (`krunker_link.c:3565`).
    pub sync_tim_ms: Option<u64>,
    /// Interpolation fraction from 7th arg `syncTimes["<frame>p"]` (`krunker_link.c:3578`).
    pub sync_prg: Option<f64>,
}

/// Allowed shipped Krunker `KRUNKER_AHNUM_STEP` values:
/// - `0x02`: beta 10.0.11 (`IDA 0xb79180:52`, `0xb792d0:1132`, live `beta.krunk.io` browser)
/// - `0xe1`: 10.0.7r1 (`KrunkNative/shared/include/krunker_build.h:19`, `KRUNKER_AHKEY = 0x43e1`)
pub const ALLOWED_AHNUM_STEPS: &[u8] = &[0x02, 0xe1];

/// Per-connection adaptive `ahNum` trailer verifier (`krunker_build.h:16-24`, `krunker_proto.h:137-166`).
/// Only `"cptR"` is exempt. Closes all 5 audit holes:
/// - H1: `00 00` is NEVER exempt (always `Mismatch`).
/// - H2: missing/short/long trailer (`trailer.len() != 2`) on non-`cptR` is ALWAYS `Mismatch`.
/// - H3: only `ALLOWED_AHNUM_STEPS` (`{0x02, 0xe1}`) can be learned on frame 1.
/// - H4: callers MUST drop mismatched frames (never execute) and disconnect after `max_mismatches`.
/// - H5: `"f"` emission is rate-limited in `listener.rs` (not a per-frame oracle).
#[derive(Debug, Default, Clone)]
pub struct AdaptiveAhNumVerifier {
    pub learned_step: Option<u8>,
    pub expected: u8,
    pub validated_count: u64,
    pub consecutive_mismatches: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AhCheckOutcome {
    Exempt,
    Learned(u8),
    Valid(u8),
    Mismatch { expected: u8, got: u8 },
}

impl AdaptiveAhNumVerifier {
    pub fn check_and_step(&mut self, wire: &str, trailer: &[u8]) -> AhCheckOutcome {
        // ONLY exempt packet in shipped Krunker (`krunker_build.h:22-24`, `IDA 0xb79180:41`): "cptR"
        if wire == "cptR" {
            return AhCheckOutcome::Exempt;
        }
        // H2: stripped or malformed trailer length is a Mismatch, NEVER Exempt
        if trailer.len() != 2 {
            self.consecutive_mismatches += 1;
            return AhCheckOutcome::Mismatch {
                expected: self.expected,
                got: 0,
            };
        }
        let hi = trailer[0];
        let lo = trailer[1];
        if hi > 0x0f || lo > 0x0f {
            self.consecutive_mismatches += 1;
            return AhCheckOutcome::Mismatch {
                expected: self.expected,
                got: ((hi & 0x0f) << 4) | (lo & 0x0f),
            };
        }
        let got = (hi << 4) | lo;
        match self.learned_step {
            None => {
                // H1 + H3: 0x00 and any non-allowlisted first trailer are rejected immediately
                if !ALLOWED_AHNUM_STEPS.contains(&got) {
                    self.consecutive_mismatches += 1;
                    return AhCheckOutcome::Mismatch {
                        expected: 0x02,
                        got,
                    };
                }
                self.learned_step = Some(got);
                self.expected = got.wrapping_add(got);
                self.validated_count += 1;
                self.consecutive_mismatches = 0;
                AhCheckOutcome::Learned(got)
            }
            Some(step) => {
                if got == self.expected {
                    self.validated_count += 1;
                    self.consecutive_mismatches = 0;
                    self.expected = self.expected.wrapping_add(step);
                    AhCheckOutcome::Valid(got)
                } else {
                    self.consecutive_mismatches += 1;
                    AhCheckOutcome::Mismatch {
                        expected: self.expected,
                        got,
                    }
                }
            }
        }
    }
}

/// Non-core C2S tags explicitly classified as `ClientPacket::Other` (all defined in
/// `KrunkNative/shared/include/krunker_build.h` `KRUNKER_C2S_*`; logged once per connection):
/// - Gameplay extras / custom / prop-hunt / map: `int`, `intSec`, `drpw`, `spry`, `cnfm`, `cd`,
///   `maVote`, `vote`, `k0`, `k1`, `k2`, `fpSp`, `prpt`, `stlkrt`, `prp`, `prpR`, `mpos`, `code`, `chrsp`
/// - Moderation / social / custom scripting / bots: `v2k`, `kpd`, `rkpd`, `pnh`, `vc`, `sd`, `_0`, `custom`, `bots`, `bcfg`
/// - Trade mode (8 tags): `strd`, `trd`, `atrd`, `utrd`, `utrdc`, `dtrd`, `ctrd`, `tct`
pub const IGNORED_NON_FFA_C2S_TAGS: &[&str] = &[
    "int", "intSec", "drpw", "spry", "cnfm", "cd", "maVote", "vote", "k0", "k1", "k2", "fpSp",
    "prpt", "stlkrt", "prp", "prpR", "mpos", "code", "v2k", "kpd", "rkpd", "pnh", "vc", "sd", "_0",
    "custom", "bots", "bcfg", "chrsp", "strd", "trd", "atrd", "utrd", "utrdc", "dtrd", "ctrd",
    "tct",
];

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
            let val_truthy = |v: &MpValue| -> bool {
                match v {
                    MpValue::Bool(b) => *b,
                    MpValue::Int(n) => *n != 0,
                    MpValue::Uint(n) => *n != 0,
                    MpValue::F64(f) => *f != 0.0,
                    _ => false,
                }
            };
            // NON-SHIPPED COMPATIBILITY FALLBACK (Format B: flat 15-field array).
            // The shipped v10 client ALWAYS sends Format A (delta-compressed, `krunker_link.c:3484-3596`)
            // and NEVER sends Format B. The fractional-F64 `abs() > 10.0` branch below is our own
            // heuristic (the only remaining magnitude heuristic in the workspace, confined solely to
            // this non-shipped Format B compatibility path).
            let parse_flat_angle = |v: Option<&MpValue>| -> f64 {
                match v {
                    Some(MpValue::Int(n)) => (*n as f64) / 1000.0,
                    Some(MpValue::Uint(n)) => (*n as f64) / 1000.0,
                    Some(MpValue::F64(f)) => {
                        if f.fract() == 0.0 || f.abs() > 10.0 {
                            *f / 1000.0
                        } else {
                            *f
                        }
                    }
                    _ => 0.0,
                }
            };

            // Format A (real shipped client `krunker_link.c:3484-3596`, `kr-connect/src/wire.rs:302`):
            // ["q", resync(0), firstIsn(1), dts_str_or_arr(2), dt_len(3), angles?(4), changes_map?(5), syncTimes?(6)]
            if args.len() >= 4
                && matches!(args.get(2), Some(MpValue::Str(_) | MpValue::Array(_)))
            {
                let resync = args.first().map(&val_truthy).unwrap_or(false);
                let seq = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as u32;
                let dt_len = args.get(3).and_then(|v| v.as_i64()).unwrap_or(2).max(0) as usize;
                let delta_ms = match args.get(2) {
                    Some(MpValue::Str(s)) => {
                        let w = if dt_len > 0 { dt_len.min(s.len()) } else { s.len() };
                        s.get(..w)
                            .and_then(|chunk| chunk.parse::<f64>().ok())
                            .unwrap_or(50.0)
                    }
                    Some(MpValue::Array(arr)) => {
                        arr.first().and_then(|v| v.as_f64()).unwrap_or(50.0)
                    }
                    _ => 50.0,
                };
                let angles = args.get(4).and_then(|v| v.as_array());
                let x_dire = angles
                    .and_then(|a| a.first())
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0)
                    / 1000.0;
                let y_dire = angles
                    .and_then(|a| a.get(1))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0)
                    / 1000.0;
                let mut move_dir = -1i64;
                let mut shoot = false;
                let mut scope = false;
                let mut jump = false;
                let mut reload = false;
                let mut crouch = false;
                let mut scroll = 0i64;
                let mut weapon_swap = 0i64;
                let mut slowdown = 0.0f64;
                let mut reset = 0i64;
                let mut interact = false;
                if let Some(MpValue::Map(entries)) = args.get(5) {
                    for (k, v) in entries {
                        let Some(ks) = k.as_str() else { continue };
                        let field_idx = ks
                            .rsplit_once('-')
                            .and_then(|(_, f)| f.parse::<usize>().ok());
                        match field_idx {
                            Some(4) => move_dir = v.as_i64().unwrap_or(-1),
                            Some(5) => shoot = val_truthy(v),
                            Some(6) => scope = val_truthy(v),
                            Some(7) => jump = val_truthy(v),
                            Some(8) => reload = val_truthy(v),
                            Some(9) => crouch = val_truthy(v),
                            Some(10) => scroll = v.as_i64().unwrap_or(0),
                            Some(11) => weapon_swap = v.as_i64().unwrap_or(0),
                            Some(12) => slowdown = v.as_f64().unwrap_or(0.0),
                            Some(13) => reset = v.as_i64().unwrap_or(0),
                            Some(14) => interact = val_truthy(v),
                            _ => {}
                        }
                    }
                }
                ClientPacket::Input {
                    resync,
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
            } else {
                // Format B (flat 15-field array `krunker_link.c:3443`):
                // [0] isn, [1] dt_ms, [2] pitch(*1000), [3] yaw(*1000), [4] moveDir,
                // [5] shoot, [6] ads, [7] jump, [8] reload, [9] crouch,
                // [10] scroll, [11] wSwap, [12] slowdown/10, [13] reset, [14] interact
                let inner = args
                    .first()
                    .and_then(|v| v.as_array())
                    .unwrap_or(args.as_slice());
                let truthy = |idx: usize| -> bool {
                    inner.get(idx).map(&val_truthy).unwrap_or(false)
                };
                let seq = inner.first().and_then(|v| v.as_i64()).unwrap_or(0) as u32;
                let delta_ms = inner.get(1).and_then(|v| v.as_f64()).unwrap_or(50.0);
                let x_dire = parse_flat_angle(inner.get(2));
                let y_dire = parse_flat_angle(inner.get(3));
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
                    resync: false,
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
        }
        "v" => {
            let input_sn = args.first().and_then(|v| v.as_i64()).unwrap_or(0) as u32;
            ClientPacket::SyncPong { input_sn }
        }
        "po" => ClientPacket::SocketPong,
        "ct" => {
            // Shipped client (`krunker_link.c:3638, 3648`) sends ["ct", channel_int, text_str];
            // also accept legacy 1-arg ["ct", text_str] from kr-live.
            let message = args
                .get(1)
                .and_then(|v| v.as_str())
                .or_else(|| args.first().and_then(|v| v.as_str()))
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
        "sbxh" => ClientPacket::SandboxHost {
            payload: args.into_iter().next().unwrap_or(MpValue::Nil),
        },
        "sb" => {
            let kind = args
                .first()
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let arg = args.get(1).and_then(|v| v.as_str()).map(|s| s.to_string());
            ClientPacket::SpeechBubble { kind, arg }
        }
        _ => ClientPacket::Other { wire, args },
    };
    Ok(pkt)
}

/// Unpack a real delta-compressed multi-frame `"q"` window using per-client [`ClientInputDeltaState`]
/// (`krunker_link.c:3484-3596`: splits `dts` by `dtLen` or array, applies per-frame angle deltas and
/// `"<frame>-<field>"` changes onto `state` so held keys persist across windows).
pub fn unpack_q_window_stateful(
    args: &[MpValue],
    state: &mut ClientInputDeltaState,
) -> Vec<UnpackedInputFrame> {
    let val_truthy = |v: &MpValue| -> bool {
        match v {
            MpValue::Bool(b) => *b,
            MpValue::Int(n) => *n != 0,
            MpValue::Uint(n) => *n != 0,
            MpValue::F64(f) => *f != 0.0,
            _ => false,
        }
    };

    // Format A: ["q", resync(0), firstIsn(1), dts_str_or_num_or_arr(2), dtLen(3), angles?(4), changes?(5), syncTimes?(6)]
    if args.len() >= 4
        && matches!(
            args.get(2),
            Some(
                MpValue::Str(_)
                    | MpValue::Array(_)
                    | MpValue::Int(_)
                    | MpValue::Uint(_)
                    | MpValue::F64(_)
            )
        )
    {
        let resync = args.first().map(&val_truthy).unwrap_or(false);
        // Bug 5 fix: reset delta_state on accepted resync=1 (shipped client re-emits all 11 fields)
        if resync {
            *state = ClientInputDeltaState::default();
        }
        let first_isn = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as u32;
        let dt_len = args.get(3).and_then(|v| v.as_i64()).unwrap_or(2).max(0) as usize;
        let mut dts: Vec<f64> = Vec::new();
        match args.get(2) {
            Some(MpValue::Str(s)) if dt_len > 0 && !s.is_empty() => {
                let mut pos = 0;
                while pos + dt_len <= s.len() {
                    if let Ok(v) = s[pos..pos + dt_len].parse::<f64>() {
                        dts.push(v);
                    }
                    pos += dt_len;
                }
            }
            Some(MpValue::Array(arr)) => {
                for v in arr {
                    if let Some(f) = v.as_f64() {
                        dts.push(f);
                    }
                }
            }
            Some(v @ (MpValue::Int(_) | MpValue::Uint(_) | MpValue::F64(_))) => {
                if let Some(f) = v.as_f64() {
                    dts.push(f);
                }
            }
            _ => {}
        }
        if dts.is_empty() {
            dts.push(50.0);
        }
        let angles = args.get(4).and_then(|v| v.as_array());
        let changes_entries = match args.get(5) {
            Some(MpValue::Map(entries)) => Some(entries.as_slice()),
            _ => None,
        };
        let sync_times_entries = match args.get(6) {
            Some(MpValue::Map(entries)) => Some(entries.as_slice()),
            _ => None,
        };

        let mut frames = Vec::with_capacity(dts.len());
        for (idx, &dt_ms) in dts.iter().enumerate() {
            // Format A angles (`krunker_link.c:3447`) are ALWAYS milliradians (pitch*1000, yaw*1000)
            if let Some(ang) = angles {
                if idx == 0 {
                    if let Some(p0) = ang.first().and_then(|v| v.as_f64()) {
                        state.pitch = p0 / 1000.0;
                    }
                    if let Some(y0) = ang.get(1).and_then(|v| v.as_f64()) {
                        state.yaw = y0 / 1000.0;
                    }
                } else {
                    if let Some(dp) = ang.get(idx * 2).and_then(|v| v.as_f64()) {
                        state.pitch += dp / 1000.0;
                    }
                    if let Some(dy) = ang.get(idx * 2 + 1).and_then(|v| v.as_f64()) {
                        state.yaw += dy / 1000.0;
                    }
                }
            }
            if let Some(entries) = changes_entries {
                for (k, v) in entries {
                    let Some(ks) = k.as_str() else { continue };
                    let Some((f_str, field_str)) = ks.split_once('-') else { continue };
                    if f_str.parse::<usize>().ok() != Some(idx) {
                        continue;
                    }
                    match field_str.parse::<usize>().ok() {
                        Some(4) => state.move_dir = v.as_i64().unwrap_or(-1),
                        Some(5) => state.shoot = val_truthy(v),
                        Some(6) => state.scope = val_truthy(v),
                        Some(7) => state.jump = val_truthy(v),
                        Some(8) => state.reload = val_truthy(v),
                        Some(9) => state.crouch = val_truthy(v),
                        Some(10) => state.scroll = v.as_i64().unwrap_or(0),
                        Some(11) => state.weapon_swap = v.as_i64().unwrap_or(0),
                        Some(12) => state.slowdown = v.as_f64().unwrap_or(0.0),
                        Some(13) => state.reset = v.as_i64().unwrap_or(0),
                        Some(14) => state.interact = val_truthy(v),
                        _ => {}
                    }
                }
            }
            let mut sync_tim_ms = None;
            let mut sync_prg = None;
            if let Some(st) = sync_times_entries {
                let k_tim = format!("{idx}");
                let k_prg = format!("{idx}p");
                for (k, v) in st {
                    if let Some(ks) = k.as_str() {
                        if ks == k_tim {
                            sync_tim_ms = v.as_u64();
                        } else if ks == k_prg {
                            sync_prg = v.as_f64();
                        }
                    }
                }
            }
            // Per krunker_link.c:3578: "<j>p" is omitted when progress == 0.0
            if sync_tim_ms.is_some() && sync_prg.is_none() {
                sync_prg = Some(0.0);
            }
            frames.push(UnpackedInputFrame {
                resync: resync && idx == 0,
                seq: first_isn.wrapping_add(idx as u32),
                delta_ms: dt_ms,
                x_dire: state.pitch,
                y_dire: state.yaw,
                move_dir: state.move_dir,
                shoot: state.shoot,
                scope: state.scope,
                jump: state.jump,
                reload: state.reload,
                crouch: state.crouch,
                scroll: state.scroll,
                weapon_swap: state.weapon_swap,
                slowdown: state.slowdown,
                reset: state.reset,
                interact: state.interact,
                sync_tim_ms,
                sync_prg,
            });
        }
        frames
    } else {
        // NON-SHIPPED COMPATIBILITY FALLBACK (Format B: flat 15-field single frame).
        // The shipped v10 client ALWAYS sends Format A (delta-compressed, `krunker_link.c:3484-3596`)
        // and NEVER sends Format B. The fractional-F64 `abs() > 10.0` pass-through is our own
        // heuristic (the only remaining magnitude heuristic in the workspace, confined solely to
        // this non-shipped Format B compatibility path).
        let parse_flat_angle = |v: Option<&MpValue>| -> f64 {
            match v {
                Some(MpValue::Int(n)) => (*n as f64) / 1000.0,
                Some(MpValue::Uint(n)) => (*n as f64) / 1000.0,
                Some(MpValue::F64(f)) => {
                    if f.fract() == 0.0 || f.abs() > 10.0 {
                        *f / 1000.0
                    } else {
                        *f
                    }
                }
                _ => 0.0,
            }
        };
        let inner = args
            .first()
            .and_then(|v| v.as_array())
            .unwrap_or(args);
        let truthy = |idx: usize| -> bool { inner.get(idx).map(&val_truthy).unwrap_or(false) };
        let seq = inner.first().and_then(|v| v.as_i64()).unwrap_or(0) as u32;
        let delta_ms = inner.get(1).and_then(|v| v.as_f64()).unwrap_or(50.0);
        state.pitch = parse_flat_angle(inner.get(2));
        state.yaw = parse_flat_angle(inner.get(3));
        state.move_dir = inner.get(4).and_then(|v| v.as_i64()).unwrap_or(-1);
        state.shoot = truthy(5);
        state.scope = truthy(6);
        state.jump = truthy(7);
        state.reload = truthy(8);
        state.crouch = truthy(9);
        state.scroll = inner.get(10).and_then(|v| v.as_i64()).unwrap_or(0);
        state.weapon_swap = inner.get(11).and_then(|v| v.as_i64()).unwrap_or(0);
        state.slowdown = inner.get(12).and_then(|v| v.as_f64()).unwrap_or(0.0);
        state.reset = inner.get(13).and_then(|v| v.as_i64()).unwrap_or(0);
        state.interact = truthy(14);
        vec![UnpackedInputFrame {
            resync: false,
            seq,
            delta_ms,
            x_dire: state.pitch,
            y_dire: state.yaw,
            move_dir: state.move_dir,
            shoot: state.shoot,
            scope: state.scope,
            jump: state.jump,
            reload: state.reload,
            crouch: state.crouch,
            scroll: state.scroll,
            weapon_swap: state.weapon_swap,
            slowdown: state.slowdown,
            reset: state.reset,
            interact: state.interact,
            sync_tim_ms: None,
            sync_prg: None,
        }]
    }
}

/// Decode a C2S frame with adaptive per-connection `ahNum` learning & validation + stateful `"q"` unpacking.
pub fn parse_client_packet_adaptive(
    payload: &[u8],
    verifier: &mut AdaptiveAhNumVerifier,
    delta_state: &mut ClientInputDeltaState,
) -> Result<(ClientPacket, AhCheckOutcome), ProtocolError> {
    let (wire, args, trailer) = decode_c2s_frame(payload)?;
    let outcome = verifier.check_and_step(&wire, &trailer);
    // NEVER mutate per-client delta_state on a mismatched ahNum trailer!
    if matches!(outcome, AhCheckOutcome::Mismatch { .. }) {
        return Ok((ClientPacket::Other { wire, args }, outcome));
    }
    if wire == "q" {
        let is_format_a = args.len() >= 4
            && matches!(
                args.get(2),
                Some(
                    MpValue::Str(_)
                        | MpValue::Array(_)
                        | MpValue::Int(_)
                        | MpValue::Uint(_)
                        | MpValue::F64(_)
                )
            );
        if !is_format_a && args.len() > 1 && matches!(args.first(), Some(MpValue::Array(_))) {
            return Err(ProtocolError::InvalidPacket(
                "format B q frame accepts exactly 1 array arg (trailing syncTimes requires shipped Format A)"
                    .to_string(),
            ));
        }
        let frames = unpack_q_window_stateful(&args, delta_state);
        return Ok((ClientPacket::InputBatch(frames), outcome));
    }
    let mut dummy_ah = AhNumState::new();
    let pkt = parse_client_packet(payload, &mut dummy_ah, false)?;
    Ok((pkt, outcome))
}

/// Convert Krunker 8-way `moveDir` (`krunker_link.c:13`: `1` = forward, `3` = right, `5` = back,
/// `7` = left, `-1` = idle) to `(forward, right)`.
pub fn axes_from_move_dir(move_dir: i64) -> (f32, f32) {
    let d = std::f32::consts::FRAC_1_SQRT_2;
    match move_dir {
        1 => (1.0, 0.0),
        2 => (d, d),
        3 => (0.0, 1.0),
        4 => (-d, d),
        5 => (-1.0, 0.0),
        6 => (-d, -d),
        7 => (0.0, -1.0),
        0 => (d, -d),
        _ => (0.0, 0.0),
    }
}
