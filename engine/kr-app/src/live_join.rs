// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// ADAPTER wrapping IDA 0x8379a0, 0x6c87d0, 0x7f3ae0, 0x1020320, 0x1035430
// End-to-end native Krunker match join & 20 Hz input driver built on `kr-live`
// (`MatchmakerClient`, `MatchClient`, `RustlsConnector`, `C2sPacketId`, `S2cPacketId`).
//
// Wire contracts grounded in:
//   - `/home/dev/src/KrunkNative/client/src/net/krunker_link.c:3391-3610` (`enter[35]`, `"q"` window)
//   - `/home/dev/src/KrunkNative/shared/include/krunker_build.h:185-235` (`"k"` 13-stride, `"l"` 26-field sync)

use flate2::read::GzDecoder;
use glam::Vec3;
use kr_live::{
    C2sPacketId, MatchClient, MatchError, MatchEvent, MatchmakerClient, MatchmakerConfig, MpValue,
    PlayerState, RustlsConnector, TlsConnector,
};
use kr_sim::real_physics::SimEngine;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub const DEFAULT_MATCHMAKER_BASE: &str = "https://matchmaker.krunk.io";
pub const DEFAULT_COORDINATOR_WS_BASE: &str = "wss://coordinator.krunk.io/ws";
pub const DEFAULT_GAME_ID: &str = "SSS:fyz64";
pub const INPUT_HZ: u64 = 30;
pub const INPUT_INTERVAL_MS: u64 = 1000 / INPUT_HZ; // 33 ms (matches v10 tickFrequency = 30)

/// UI loadout & cosmetic state used to build the real 35-element `["en", enter[35], ...]` payload
/// (`krunker_link.c:3391-3438`).
#[derive(Debug, Clone)]
pub struct UiLoadoutState {
    /// `[0]` classIndex (1 = Hunter, Sniper Rifle 100 dmg)
    pub class_index: u8,
    /// `[1]` sprayIndex (default 2482 = 0x9b2)
    pub spray_index: i64,
    /// `[2]` [primarySkin, secondarySkin]
    pub weapon_skins: [i64; 2],
    /// `[3]` hatIndex
    pub hat_index: i64,
    /// `[4]` bodyIndex
    pub body_index: i64,
    /// `[5]` secondaryInd (default 2)
    pub secondary_index: i64,
    /// `[6]` spectate (0/1)
    pub spectate: bool,
    /// `[7]` challengeMode (0/1)
    pub challenge_mode: bool,
    /// `[8]` team pick
    pub team: i64,
    /// `[9]` meleeIndex
    pub melee_index: i64,
    /// `[10]` skinColIndex
    pub skin_col_index: i64,
    /// `[11]` lagComp
    pub lag_comp: i64,
    /// `[12]` attachIndex
    pub attach_index: i64,
    /// `[13]` pcStatIndex (-1 none)
    pub pc_stat_index: i64,
    /// `[14..16]` dye, shoe, waist
    pub dye_index: i64,
    pub shoe_index: i64,
    pub waist_index: i64,
    /// `[17..18]` hairCol, chatCol (-1 default)
    pub hair_col: i64,
    pub chat_col: i64,
    /// `[19]` anonMode
    pub anon_mode: bool,
    /// `[20..21]` face, pet
    pub face_index: i64,
    pub pet_index: i64,
    /// `[22..24]` verified/premium/custom badges
    pub verified_badge: bool,
    pub premium_badge: bool,
    pub custom_badge: bool,
    /// `[25]` wristIndex
    pub wrist_index: i64,
    /// `[26..28]` streakIndex1..3
    pub streaks: [i64; 3],
    /// `[29]` charms [primary, secondary]
    pub charms: [i64; 2],
    /// `[30..32]` back, head, playerCard
    pub back_index: i64,
    pub head_index: i64,
    pub player_card_index: i64,
    /// `[33]` rankBadge
    pub rank_badge: bool,
    /// `[34]` titleIndex
    pub title_index: i64,
}

impl Default for UiLoadoutState {
    // ADAPTER wrapping krunker_link.c:3391 (Hunter default loadout)
    fn default() -> Self {
        Self {
            class_index: 1, // Hunter (Sniper Rifle 100 dmg)
            spray_index: 2482,
            weapon_skins: [-1, -1],
            hat_index: -1,
            body_index: -1,
            secondary_index: 2,
            spectate: false,
            challenge_mode: false,
            team: 0,
            melee_index: -1,
            skin_col_index: -1,
            lag_comp: 1,
            attach_index: 0,
            pc_stat_index: -1,
            dye_index: -1,
            shoe_index: -1,
            waist_index: -1,
            hair_col: -1,
            chat_col: -1,
            anon_mode: false,
            face_index: -1,
            pet_index: -1,
            verified_badge: false,
            premium_badge: false,
            custom_badge: false,
            wrist_index: -1,
            streaks: [0, 0, 0],
            charms: [-1, -1],
            back_index: -1,
            head_index: -1,
            player_card_index: -1,
            rank_badge: false,
            title_index: -1,
        }
    }
}

/// Builds the exact C2S `["en", enter[35], 16, 18, false, false, false, false, false, false, nil, false, false]`
/// argument list from `UiLoadoutState` (`krunker_link.c:3391-3438`).
// ADAPTER wrapping IDA 0x8379a0 + krunker_link.c:3391
pub fn build_enter_game_args(ui: &UiLoadoutState) -> Vec<MpValue> {
    let enter = vec![
        MpValue::Int(i64::from(ui.class_index)),                   // [0] classIndex
        MpValue::Int(ui.spray_index),                              // [1] sprayIndex
        MpValue::Array(vec![
            MpValue::Int(ui.weapon_skins[0]),
            MpValue::Int(ui.weapon_skins[1]),
        ]),                                                        // [2] weapon skins
        MpValue::Int(ui.hat_index),                                // [3] hatIndex
        MpValue::Int(ui.body_index),                               // [4] bodyIndex
        MpValue::Int(ui.secondary_index),                          // [5] secondaryInd
        MpValue::Int(if ui.spectate { 1 } else { 0 }),             // [6] spectate
        MpValue::Int(if ui.challenge_mode { 1 } else { 0 }),       // [7] challengeMode
        MpValue::Int(ui.team),                                     // [8] team
        MpValue::Int(ui.melee_index),                              // [9] meleeIndex
        MpValue::Int(ui.skin_col_index),                           // [10] skinColIndex
        MpValue::Int(ui.lag_comp),                                 // [11] lagComp
        MpValue::Int(ui.attach_index),                             // [12] attachIndex
        MpValue::Int(ui.pc_stat_index),                            // [13] pcStatIndex
        MpValue::Int(ui.dye_index),                                // [14] dyeIndex
        MpValue::Int(ui.shoe_index),                               // [15] shoeIndex
        MpValue::Int(ui.waist_index),                              // [16] waistIndex
        MpValue::Int(ui.hair_col),                                 // [17] hairCol
        MpValue::Int(ui.chat_col),                                 // [18] chatCol
        MpValue::Int(if ui.anon_mode { 1 } else { 0 }),            // [19] anonMode
        MpValue::Int(ui.face_index),                               // [20] faceIndex
        MpValue::Int(ui.pet_index),                                // [21] petIndex
        MpValue::Int(if ui.verified_badge { 1 } else { 0 }),       // [22] verifiedBadge
        MpValue::Int(if ui.premium_badge { 1 } else { 0 }),        // [23] premiumBadge
        MpValue::Int(if ui.custom_badge { 1 } else { 0 }),         // [24] customBadge
        MpValue::Int(ui.wrist_index),                              // [25] wristIndex
        MpValue::Int(ui.streaks[0]),                               // [26] streakIndex1
        MpValue::Int(ui.streaks[1]),                               // [27] streakIndex2
        MpValue::Int(ui.streaks[2]),                               // [28] streakIndex3
        MpValue::Array(vec![
            MpValue::Int(ui.charms[0]),
            MpValue::Int(ui.charms[1]),
        ]),                                                        // [29] charms
        MpValue::Int(ui.back_index),                               // [30] backIndex
        MpValue::Int(ui.head_index),                               // [31] headIndex
        MpValue::Int(ui.player_card_index),                        // [32] playerCardIndex
        MpValue::Int(if ui.rank_badge { 1 } else { 0 }),           // [33] rankBadge
        MpValue::Int(ui.title_index),                              // [34] titleIndex
    ];
    debug_assert_eq!(enter.len(), 35);
    vec![
        MpValue::Array(enter),
        MpValue::Int(16),
        MpValue::Int(18),
        MpValue::Bool(false),
        MpValue::Bool(false),
        MpValue::Bool(false),
        MpValue::Bool(false),
        MpValue::Bool(false),
        MpValue::Bool(false),
        MpValue::Nil,
        MpValue::Bool(false),
        MpValue::Bool(false),
    ]
}

/// Camera & player transform updated from S2C `"k"` 13-element stride (`krunker_build.h:185-198`).
#[derive(Debug, Clone, Copy, Default)]
pub struct CameraPlayerTransform {
    pub sid: u32,
    pub pos: Vec3,
    pub yaw_rad: f32,
    pub pitch_rad: f32,
    pub on_ground: bool,
    pub crouch_val: f32,
    pub weapon: u8,
    pub aim_val: f32,
    pub ping: u32,
}

/// Applies a decoded S2C `"k"` 13-stride `PlayerState` (`[0] sid, [1..3] x/y/z, [4] yaw deg,
/// [5] pitch deg, [6] stepVal, [7] onGround, [8] crouchVal, [9] weapon, [10] aimVal,
/// [11] grapple, [12] ping`) to the camera transform and optional `SimEngine`.
// ADAPTER wrapping IDA 0x1020320, 0x1035430 + krunker_build.h:185-198
pub fn apply_k_stride_player(
    p: &PlayerState,
    sim: Option<&mut SimEngine>,
) -> CameraPlayerTransform {
    let pos = Vec3::new(p.pos[0], p.pos[1], p.pos[2]);
    // Ingest matches shipped `sub_1020320`: degrees * 0.0174532925199433 with NO wrap.
    // Keep it that way; the shortest-arc wrap belongs to rendering (app.rs `interp_angle`).
    let yaw_rad = p.x_dire.to_radians();
    let pitch_rad = p.y_dire.to_radians();
    if let Some(engine) = sim {
        engine.apply_network_state(
            p.sid,
            pos,
            Vec3::new(p.vel[0], p.vel[1], p.vel[2]),
            yaw_rad,
            pitch_rad,
            p.health as f32,
        );
    }
    CameraPlayerTransform {
        sid: p.sid,
        pos,
        yaw_rad,
        pitch_rad,
        on_ground: p.on_ground,
        crouch_val: p.crouch_val,
        weapon: p.weapon,
        aim_val: p.aim_val,
        ping: p.ping,
    }
}

/// Stateful encoder for C2S `"q"` (`KRUNKER_C2S_INPUT`, `krunker_link.c:3494-3610`):
/// `["q", resync, firstIsn, dts, dtLen, angles?, changes?]`.
#[derive(Debug, Clone)]
pub struct InputWindowEncoder {
    pub seq: u32,
    last_set: [bool; 15],
    last_vals: [i64; 15],
    prev_angles: Option<[i64; 2]>,
}

impl Default for InputWindowEncoder {
    // ADAPTER wrapping krunker_link.c:3494
    fn default() -> Self {
        Self {
            seq: 1,
            last_set: [false; 15],
            last_vals: [0; 15],
            prev_angles: None,
        }
    }
}

impl InputWindowEncoder {
    /// Encodes one 15-field input frame into the exact C2S `"q"` argument array
    /// (`krunker_link.c:3455-3600`). Pass `resync = true` when recovering from a sequence gap
    /// or sync-failure watchdog (`>= 5000 ms`) so the server re-aligns without reconnecting.
    // ADAPTER wrapping krunker_link.c:3494-3600 (C2S "q" INPUT window + resync)
    pub fn encode_single_frame_with_resync(
        &mut self,
        resync: bool,
        dt_ms: u32,
        pitch_rad: f64,
        yaw_rad: f64,
        move_dir: i64,
        shoot: bool,
        ads: bool,
        jump: bool,
        reload: bool,
        crouch: bool,
    ) -> Vec<MpValue> {
        let isn = self.seq;
        self.seq = self.seq.wrapping_add(1);
        let pitch_m = (pitch_rad * 1000.0).round() as i64;
        let yaw_m = (yaw_rad * 1000.0).round() as i64;
        let fields: [i64; 15] = [
            i64::from(isn),
            i64::from(dt_ms),
            pitch_m,
            yaw_m,
            move_dir,
            i64::from(shoot),
            i64::from(ads),
            i64::from(jump),
            i64::from(reload),
            i64::from(crouch),
            0, // [10] scroll
            0, // [11] wSwap
            0, // [12] slowdown/10
            0, // [13] reset
            0, // [14] interact
        ];

        let mut changes = Vec::new();
        for k in 4..15 {
            if !resync && self.last_set[k] && self.last_vals[k] == fields[k] {
                continue;
            }
            self.last_vals[k] = fields[k];
            self.last_set[k] = true;
            changes.push((MpValue::Str(format!("0-{k}")), MpValue::Int(fields[k])));
        }

        let angles = [pitch_m, yaw_m];
        let same_angles = !resync && self.prev_angles == Some(angles);
        self.prev_angles = Some(angles);

        let dt_str = dt_ms.to_string();
        let dt_len = dt_str.len() as i64;
        let mut args = vec![
            MpValue::Int(if resync { 1 } else { 0 }), // resync flag
            MpValue::Int(i64::from(isn)),
            MpValue::Str(dt_str),
            MpValue::Int(dt_len),
        ];
        if !changes.is_empty() || !same_angles {
            if same_angles {
                args.push(MpValue::Int(0));
            } else {
                args.push(MpValue::Array(vec![
                    MpValue::Int(angles[0]),
                    MpValue::Int(angles[1]),
                ]));
            }
        }
        if !changes.is_empty() {
            args.push(MpValue::Map(changes));
        }
        args
    }

    // ADAPTER wrapping krunker_link.c:3494-3600 (C2S "q" INPUT window)
    pub fn encode_single_frame(
        &mut self,
        dt_ms: u32,
        pitch_rad: f64,
        yaw_rad: f64,
        move_dir: i64,
        shoot: bool,
        ads: bool,
        jump: bool,
        reload: bool,
        crouch: bool,
    ) -> Vec<MpValue> {
        self.encode_single_frame_with_resync(
            false, dt_ms, pitch_rad, yaw_rad, move_dir, shoot, ads, jump, reload, crouch,
        )
    }
}

/// Connects to matchmaker (`generate-token`) -> coordinator WebSocket (`wss://coordinator.krunk.io/ws`),
/// performs `io-init` / `init` / `pi`->`po`, sends `["load"]` -> waits for `["ready"]`,
/// and sends `["en", enter[35], ...]`.
/// Returns `(MatchClient, c2s_trace, s2c_trace)`.
// ADAPTER wrapping IDA 0x8379a0, 0x6c87d0 + kr-live MatchmakerClient/MatchClient
/// Build the live coordinator WebSocket URL with an optional `map=` hint for non-Burg rooms.
pub fn build_live_ws_url(
    ws_base: &str,
    game_id: &str,
    client_key: &str,
    token: &str,
    map_hint: Option<&str>,
) -> String {
    let game_id_enc = game_id.replace(':', "%3A");
    let mut ws_url =
        format!("{ws_base}?gameId={game_id_enc}&clientKey={client_key}&at={token}&luau=2");
    if let Some(h) = map_hint.map(str::trim) {
        let low = h.to_ascii_lowercase();
        if !low.is_empty() && low != "burg" && low != "0" {
            ws_url.push_str("&map=");
            ws_url.push_str(h);
        }
    }
    ws_url
}

pub fn connect_and_join_live(
    matchmaker_base: &str,
    ws_base: &str,
    game_id: &str,
    client_key: &str,
    loadout: &UiLoadoutState,
) -> Result<(MatchClient, Vec<String>, Vec<String>), String> {
    connect_and_join_live_with_map(matchmaker_base, ws_base, game_id, client_key, loadout, None)
}

/// Returns true when an error string represents a transient transport drop or proxy restart
/// (including abnormal WebSocket closure 1006 and brief connection refused during edge reload)
/// that should be retried automatically. Application-level rejections always return false so
/// the client shows the disconnect modal instead of spinning.
pub(crate) fn is_transient_ws_error(err: &str) -> bool {
    let low = err.to_ascii_lowercase();
    if low.contains("banned")
        || low.contains("kicked")
        || low.contains("inactivity")
        || low.contains("room full")
        || low.contains("game full")
        || low.contains("invalid token")
        || low.contains("unauthorized")
        || low.contains("forbidden")
        || low.contains("version mismatch")
        || low.contains("wrong password")
        || low.contains("bad password")
        || low.contains("server rejected")
        || low.contains("access denied")
        || low.contains("maintenance")
    {
        return false;
    }
    low.contains("code 1000")
        || low.contains("code 1001")
        || low.contains("code 1006")
        || low.contains("code 1011")
        || low.contains("code 1012")
        || low.contains("code 1013")
        || low.contains("1006")
        || low.contains("1012")
        || low.contains("1013")
        || low.contains("server restart")
        || low.contains("service restart")
        || low.contains("going away")
        || low.contains("try again later")
        || low.contains("abnormal")
        || low.contains("connection reset")
        || low.contains("connection refused")
        || low.contains("broken pipe")
        || low.contains("unexpected eof")
        || low.contains("connection aborted")
        || low.contains("timed out")
        || low.contains("eof")
        || low.contains("websocket closed")
        || low.contains("connection closed")
        || low.contains("network is unreachable")
        || low.contains("bad gateway")
        || low.contains("service unavailable")
        || low.contains("502")
        || low.contains("503")
        || low.contains("504")
}

pub(crate) fn connect_and_join_live_with_retry(
    matchmaker_base: &str,
    ws_base: &str,
    game_id: &str,
    client_key: &str,
    loadout: &UiLoadoutState,
    max_attempts: u32,
    retry_delay_ms: u64,
    label: &str,
) -> Result<(MatchClient, Vec<String>, Vec<String>), String> {
    let attempts = max_attempts.max(1);
    let mut last_err = String::new();
    for attempt in 1..=attempts {
        match connect_and_join_live(matchmaker_base, ws_base, game_id, client_key, loadout) {
            Ok(joined) => return Ok(joined),
            Err(err) => {
                let retryable = is_transient_ws_error(&err);
                last_err = err;
                if retryable && attempt < attempts {
                    eprintln!(
                        "LIVE JOIN RETRY: {label} attempt {attempt}/{attempts} hit transient error ({last_err}); retrying in {retry_delay_ms}ms"
                    );
                    std::thread::sleep(std::time::Duration::from_millis(retry_delay_ms));
                    continue;
                }
                return Err(format!(
                    "{label} failed on attempt {attempt}/{attempts} (retryable={retryable}): {last_err}"
                ));
            }
        }
    }
    Err(format!(
        "{label} failed after {attempts} attempts: {last_err}"
    ))
}

pub fn connect_and_join_live_with_map(
    matchmaker_base: &str,
    ws_base: &str,
    game_id: &str,
    client_key: &str,
    loadout: &UiLoadoutState,
    map_hint: Option<&str>,
) -> Result<(MatchClient, Vec<String>, Vec<String>), String> {
    let mm = MatchmakerClient::new(MatchmakerConfig {
        base_url: matchmaker_base.to_string(),
        ..MatchmakerConfig::default()
    });
    let token = mm
        .generate_token()
        .map_err(|e| format!("generate-token failed: {e}"))?;
    let ws_url = build_live_ws_url(ws_base, game_id, client_key, &token, map_hint);
    let tls = RustlsConnector::new();
    let mut client = MatchClient::connect_with_tls(
        &ws_url,
        &[("Origin", "https://rust.krunk.io")],
        &tls,
    )
    .map_err(|e| format!("ws connect failed ({ws_url}): {e}"))?;

    let mut c2s_trace = Vec::new();
    let mut s2c_trace = Vec::new();

    // 1. Wait for io-init (replying ["po"] to any ["pi"]), then immediately send C2S ["load"]
    for _ in 0..32 {
        match client.poll_once() {
            Ok(MatchEvent::IoInit { .. }) => {
                s2c_trace.push("io-init".to_string());
                break;
            }
            Ok(MatchEvent::InitGame { .. }) => {
                s2c_trace.push("init".to_string());
            }
            Ok(MatchEvent::PlayersAdded(ids)) => {
                s2c_trace.push(format!("0(len={})", ids.len()));
            }
            Ok(MatchEvent::SocketPing) => {
                s2c_trace.push("pi".to_string());
                client
                    .send_ping_reply()
                    .map_err(|e| format!("send po failed: {e}"))?;
                c2s_trace.push("po".to_string());
            }
            Ok(MatchEvent::Other { wire, .. }) => {
                s2c_trace.push(wire);
            }
            Ok(_) => {}
            Err(MatchError::Ws(e)) => return Err(format!("handshake ws err: {e}")),
            Err(e) => return Err(format!("handshake err: {e}")),
        }
    }

    // 2. Send C2S ["load"] and wait for ["ready"] (or ["init"] / ["0", ...])
    client
        .send_packet(&C2sPacketId::Load, &[])
        .map_err(|e| format!("send load failed: {e}"))?;
    c2s_trace.push("load".to_string());

    let handshake_deadline = std::time::Instant::now() + Duration::from_secs(5);
    for _ in 0..64 {
        if std::time::Instant::now() >= handshake_deadline {
            break;
        }
        match client.poll_once() {
            Ok(MatchEvent::SocketPing) => {
                s2c_trace.push("pi".to_string());
                client
                    .send_ping_reply()
                    .map_err(|e| format!("send po failed: {e}"))?;
                c2s_trace.push("po".to_string());
            }
            Ok(MatchEvent::InitGame { .. }) => {
                s2c_trace.push("init".to_string());
            }
            Ok(MatchEvent::PlayersAdded(ids)) => {
                s2c_trace.push(format!("0(len={})", ids.len()));
            }
            Ok(MatchEvent::Other { wire, .. }) if wire == "ready" => {
                s2c_trace.push("ready".to_string());
                break;
            }
            Ok(MatchEvent::Numeric { opcode: 0x11, .. }) => {
                s2c_trace.push("ready".to_string());
                break;
            }
            Ok(MatchEvent::Other { wire, .. }) => {
                s2c_trace.push(wire);
            }
            Ok(MatchEvent::PlayersUpdated { .. }) => {
                s2c_trace.push("k".to_string());
                break;
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }

    // 3. Send 35-element C2S ["en", enter[35], 16, 18, false x6, nil, false x2]
    let enter_args = build_enter_game_args(loadout);
    client
        .send_packet(&C2sPacketId::EnterGame, &enter_args)
        .map_err(|e| format!("send en failed: {e}"))?;
    c2s_trace.push("en(35)".to_string());
    Ok((client, c2s_trace, s2c_trace))
}

/// Decoded HTTPS binary response where `plain_body` is ALWAYS decompressed (plain bytes)
/// so `sha256(plain_body) == ETag` and `If-None-Match` yields HTTP 304.
#[derive(Debug, Clone)]
pub struct HttpBinaryResponse {
    pub status: u16,
    pub wire_bytes: usize,
    pub plain_body: Vec<u8>,
    pub etag: Option<String>,
    pub content_encoding: Option<String>,
}

fn decode_http_chunked(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let crlf = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or_else(|| "chunked: missing size CRLF".to_string())?;
        let size_str = std::str::from_utf8(&data[..crlf])
            .map_err(|_| "chunked: invalid utf8 size".to_string())?
            .split(';')
            .next()
            .unwrap_or("")
            .trim();
        let chunk_len = usize::from_str_radix(size_str, 16)
            .map_err(|_| format!("chunked: bad hex len '{size_str}'"))?;
        data = &data[crlf + 2..];
        if chunk_len == 0 {
            break;
        }
        if data.len() < chunk_len + 2 {
            return Err("chunked: truncated chunk payload".to_string());
        }
        out.extend_from_slice(&data[..chunk_len]);
        data = &data[chunk_len + 2..];
    }
    Ok(out)
}

/// Fetches a URL over HTTPS requesting `Accept-Encoding: gzip` (or `identity` if `accept_gzip` is false)
/// and optional `If-None-Match`, decompressing `Content-Encoding: gzip` via `flate2::read::GzDecoder`
/// so `plain_body` is always the uncompressed payload.
// ADAPTER replacing IDA 0x796500 / 0x1350390 (compressed-aware HTTPS GET with 304 support)
pub fn fetch_https_decompressed(
    url: &str,
    if_none_match: Option<&str>,
    accept_gzip: bool,
) -> Result<HttpBinaryResponse, String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| format!("expected https:// URL, got {url}"))?;
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.split_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().map_err(|e| e.to_string())?),
        None => (host_port, 443),
    };
    let tcp =
        TcpStream::connect((host, port)).map_err(|e| format!("tcp connect {host}:{port}: {e}"))?;
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(60)));
    let _ = tcp.set_write_timeout(Some(Duration::from_secs(15)));
    let tls = RustlsConnector::new();
    let mut stream = tls
        .wrap_tls(host, tcp)
        .map_err(|e| format!("tls connect {host}: {e}"))?;
    let ae = if accept_gzip { "gzip" } else { "identity" };
    let mut req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: kr-app/1.0\r\nAccept-Encoding: {ae}\r\nConnection: close\r\n"
    );
    if let Some(etag) = if_none_match {
        req.push_str(&format!("If-None-Match: {etag}\r\n"));
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("write GET: {e}"))?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|e| format!("read response: {e}"))?;
    let sep = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "malformed HTTP response (missing header terminator)".to_string())?;
    let header_str = std::str::from_utf8(&raw[..sep]).unwrap_or("");
    let status_line = header_str.lines().next().unwrap_or("");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| format!("malformed HTTP status line: {status_line}"))?;

    let mut etag = None;
    let mut content_encoding = None;
    let mut chunked = false;
    for line in header_str.lines().skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let vt = v.trim();
            if kl == "etag" {
                etag = Some(vt.to_string());
            } else if kl == "content-encoding" {
                content_encoding = Some(vt.to_ascii_lowercase());
            } else if kl == "transfer-encoding" && vt.to_ascii_lowercase().contains("chunked") {
                chunked = true;
            }
        }
    }

    if status == 304 {
        return Ok(HttpBinaryResponse {
            status,
            wire_bytes: 0,
            plain_body: Vec::new(),
            etag,
            content_encoding,
        });
    }
    if status != 200 {
        return Err(format!("HTTP error {status} for {url}: {status_line}"));
    }

    let wire_slice = &raw[sep + 4..];
    let body_raw = if chunked {
        decode_http_chunked(wire_slice)?
    } else {
        wire_slice.to_vec()
    };
    let wire_bytes = body_raw.len();

    let plain_body = match content_encoding.as_deref() {
        Some("gzip") => {
            let mut dec = GzDecoder::new(body_raw.as_slice());
            let mut plain = Vec::new();
            dec.read_to_end(&mut plain)
                .map_err(|e| format!("gzip decompress failed for {url}: {e}"))?;
            plain
        }
        None | Some("identity") => body_raw,
        Some(other) => {
            return Err(format!("unsupported Content-Encoding '{other}' for {url}"));
        }
    };

    Ok(HttpBinaryResponse {
        status,
        wire_bytes,
        plain_body,
        etag,
        content_encoding,
    })
}

/// Fetches a live binary `KRSNAP01` snapshot over HTTPS (transparently decompressing gzip if
/// the edge compresses it, so `KRSNAP01` parsing and SHA-256 ETag always operate on plain bytes).
// ADAPTER replacing IDA 0x796500 (single binary HTTPS GET for live snapshot)
pub fn fetch_live_snapshot_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp = fetch_https_decompressed(url, None, true)?;
    Ok(resp.plain_body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonpack_skins::decode_skins_catalog;
    use crate::real_play::{
        boot_snapshot_url, sha256_bytes, SnapshotBootCache, BOOT_SNAPSHOT_DEFAULT_BUILD_ID,
    };
    use std::time::{Duration, Instant};

    fn to_hex(bytes: &[u8; 32]) -> String {
        let mut s = String::with_capacity(64);
        for b in bytes {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

    fn fetch_with_retry(
        url: &str,
        if_none_match: Option<&str>,
        accept_gzip: bool,
        label: &str,
    ) -> HttpBinaryResponse {
        let mut last_err = String::new();
        for attempt in 1..=3 {
            match fetch_https_decompressed(url, if_none_match, accept_gzip) {
                Ok(resp) => return resp,
                Err(err) => {
                    last_err = err;
                    if attempt < 3 {
                        std::thread::sleep(Duration::from_millis(200 * attempt as u64));
                    }
                }
            }
        }
        panic!("{label} failed after 3 attempts: {last_err}");
    }

    #[test]
    fn test_live_gapi_skins_gzip_etag_and_304() {
        let url = "https://gapi.krunk.io/data/skins";
        // 1. Gzip request: 190 KB on wire -> decompressed to 1,304,360 B plain -> 8,209 skins
        let resp_gz = fetch_with_retry(url, None, true, "cold gzip GET /data/skins");
        assert_eq!(resp_gz.status, 200);
        assert_eq!(resp_gz.content_encoding.as_deref(), Some("gzip"));
        assert!(
            resp_gz.wire_bytes < 250_000,
            "expected gzip wire_bytes < 250KB, got {}",
            resp_gz.wire_bytes
        );
        assert_eq!(resp_gz.plain_body.len(), 1_304_360);
        let plain_sha = to_hex(&sha256_bytes(&resp_gz.plain_body));
        assert_eq!(
            plain_sha,
            "d33baa6736506787e5a3b1f20219d6605282a9541f6112b916915a44c03294e1"
        );

        let plain_str = std::str::from_utf8(&resp_gz.plain_body).expect("utf8 jsonpack");
        let skins = decode_skins_catalog(plain_str).expect("decode decompressed skins.jsonpack");
        assert_eq!(skins.len(), 8_209);

        // 2. Revalidate gzip response with its server ETag -> 304 (0 body bytes)
        let gz_etag = resp_gz.etag.as_deref().expect("gzip ETag header present");
        let reval_gz = fetch_with_retry(url, Some(gz_etag), true, "If-None-Match gzip");
        assert_eq!(reval_gz.status, 304);
        assert_eq!(reval_gz.wire_bytes, 0);
        assert!(reval_gz.plain_body.is_empty());

        // 3. Identity ETag invariant: sha256(plain_bytes) == identity ETag -> 304
        let id_etag = format!("\"{plain_sha}\"");
        let reval_id = fetch_with_retry(url, Some(&id_etag), false, "If-None-Match identity");
        assert_eq!(reval_id.status, 304);
        assert_eq!(reval_id.wire_bytes, 0);

        println!(
            "LIVE GAPI SKINS OK: wire_gzip={}B plain={}B skins={} plain_sha={} gz_etag={} reval_gz={}({}B) reval_id={}({}B)",
            resp_gz.wire_bytes,
            resp_gz.plain_body.len(),
            skins.len(),
            plain_sha,
            gz_etag,
            reval_gz.status,
            reval_gz.wire_bytes,
            reval_id.status,
            reval_id.wire_bytes
        );
    }

    #[test]
    fn test_live_edge_join_hunter_and_move() {
        let client_key = "11111111-2222-4333-8444-555555555555";
        let loadout = UiLoadoutState::default(); // class_index = 1 (Hunter)
        assert_eq!(loadout.class_index, 1);

        const MAX_LIVE_ATTEMPTS: u32 = 3;
        let mut last_failure = String::new();

        for attempt in 1..=MAX_LIVE_ATTEMPTS {
            let (mut client, c2s_trace, s2c_trace) = connect_and_join_live_with_retry(
                DEFAULT_MATCHMAKER_BASE,
                DEFAULT_COORDINATOR_WS_BASE,
                DEFAULT_GAME_ID,
                client_key,
                &loadout,
                5,
                2_000,
                "connect and join public edge as Hunter",
            )
            .expect("connect and join public edge as Hunter");

            assert!(
                c2s_trace.iter().any(|s| s == "load"),
                "must send C2S ['load'], trace={c2s_trace:?}"
            );
            assert!(
                c2s_trace.iter().any(|s| s == "en(35)"),
                "must send C2S ['en', enter[35]], trace={c2s_trace:?}"
            );

            let mut enc = InputWindowEncoder::default();
            let mut first_pos: Option<Vec3> = None;
            let mut last_pos: Option<Vec3> = None;
            let mut k_updates = 0usize;
            let mut last_poll_err: Option<String> = None;
            let mut transient_drop: Option<String> = None;

            // Wait for the live room to leave intermission if it happened to end mid-test.
            let mut saw_end_game = false;
            let mut end_game_since: Option<Instant> = None;
            let mut frame_idx = 0u32;
            while frame_idx < 200 {
                if saw_end_game {
                    let waited = end_game_since.get_or_insert_with(Instant::now).elapsed();
                    if waited > Duration::from_secs(35) {
                        let _ = client.close();
                        let msg = format!(
                            "LIVE JOIN SKIP: joined cleanly (c2s={c2s_trace:?} s2c={s2c_trace:?}), but live room stayed in EndGame intermission for {:.1}s",
                            waited.as_secs_f64()
                        );
                        eprintln!("{msg}");
                        println!("{msg}");
                        return;
                    }
                    let q_noop = enc.encode_single_frame(INPUT_INTERVAL_MS as u32, 0.0, 0.0, -1, false, false, false, false, false);
                    if let Err(err) = client.send_packet(&C2sPacketId::Input, &q_noop) {
                        let msg = format!(
                            "LIVE JOIN SKIP: joined cleanly (c2s={c2s_trace:?} s2c={s2c_trace:?}), but socket closed during EndGame intermission after {:.1}s ({err})",
                            waited.as_secs_f64()
                        );
                        eprintln!("{msg}");
                        println!("{msg}");
                        return;
                    }
                    let dl = Instant::now() + Duration::from_millis(200);
                    while Instant::now() < dl {
                        match client.poll_once() {
                            Ok(MatchEvent::SocketPing) => { let _ = client.send_ping_reply(); }
                            Ok(MatchEvent::SelfSynced { input_sn, .. }) => { let _ = client.send_sync_pong(input_sn); }
                            Ok(MatchEvent::Numeric { opcode: 0x12, .. }) => {
                                saw_end_game = false;
                                end_game_since = None;
                                first_pos = None;
                                last_pos = None;
                                k_updates = 0;
                                frame_idx = 0;
                                break;
                            }
                            Ok(_) => {}
                            Err(err) => {
                                last_poll_err = Some(err.to_string());
                                break;
                            }
                        }
                    }
                    continue;
                }
                // Send C2S "q" walking forward (moveDir = 1).
                let q_args = enc.encode_single_frame(
                    INPUT_INTERVAL_MS as u32,
                    0.0,
                    0.0,
                    1,
                    false,
                    false,
                    frame_idx % 20 == 0,
                    false,
                    false,
                );
                if let Err(err) = client.send_packet(&C2sPacketId::Input, &q_args) {
                    let err_str = err.to_string();
                    if is_transient_ws_error(&err_str) {
                        transient_drop = Some(format!("send C2S q input frame failed at frame {frame_idx}: {err_str}"));
                        break;
                    }
                    panic!("send C2S q input frame failed (non-transient) at frame {frame_idx}: {err_str}");
                }

                // Drain available S2C frames for ~INPUT_INTERVAL_MS.
                let deadline = Instant::now() + Duration::from_millis(INPUT_INTERVAL_MS);
                while Instant::now() < deadline {
                    match client.poll_once() {
                        Ok(MatchEvent::SocketPing) => {
                            let _ = client.send_ping_reply();
                        }
                        Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                            let _ = client.send_sync_pong(input_sn);
                            if let Some(self_sid) = client.state().self_sid {
                                if let Some(me) = client.state().players.get(&self_sid) {
                                    let tf = apply_k_stride_player(me, None);
                                    if first_pos.is_none() {
                                        first_pos = Some(tf.pos);
                                    }
                                    last_pos = Some(tf.pos);
                                }
                            }
                        }
                        Ok(MatchEvent::EndGame) => {
                            saw_end_game = true;
                            break;
                        }
                        Ok(MatchEvent::PlayersUpdated { count, .. }) => {
                            if count == 0 {
                                continue;
                            }
                            k_updates += 1;
                            if let Some(self_sid) = client.state().self_sid {
                                if let Some(me) = client.state().players.get(&self_sid) {
                                    let tf = apply_k_stride_player(me, None);
                                    if first_pos.is_none() {
                                        first_pos = Some(tf.pos);
                                    }
                                    last_pos = Some(tf.pos);
                                }
                            }
                            break;
                        }
                        Ok(_) => {}
                        Err(err) => {
                            let err_str = err.to_string();
                            last_poll_err = Some(err_str.clone());
                            if is_transient_ws_error(&err_str) {
                                transient_drop = Some(format!("poll_once failed at frame {frame_idx}: {err_str}"));
                            }
                            break;
                        }
                    }
                }
                if transient_drop.is_some() {
                    break;
                }
                if !saw_end_game {
                    frame_idx += 1;
                }
            }

            let self_sid = client.state().self_sid;
            let players_len = client.state().players.len();
            let _ = client.close();

            if let Some(drop_reason) = transient_drop {
                last_failure = format!(
                    "attempt {attempt}/{MAX_LIVE_ATTEMPTS} transient drop: {drop_reason} (k_updates={k_updates} self_sid={self_sid:?} players={players_len} saw_end_game={saw_end_game})"
                );
                if attempt < MAX_LIVE_ATTEMPTS {
                    eprintln!("LIVE JOIN RETRY: {last_failure}; retrying in 2000ms");
                    std::thread::sleep(Duration::from_millis(2_000));
                    continue;
                }
                panic!("{last_failure}");
            }

            if first_pos.is_none() {
                last_failure = format!(
                    "attempt {attempt}/{MAX_LIVE_ATTEMPTS} missing initial self position in ['k']/['l'] after {frame_idx} frames (c2s={c2s_trace:?} s2c={s2c_trace:?} k_updates={k_updates} self_sid={self_sid:?} players={players_len} saw_end_game={saw_end_game} last_poll_err={last_poll_err:?})"
                );
                if attempt < MAX_LIVE_ATTEMPTS {
                    eprintln!("LIVE JOIN RETRY: {last_failure}; retrying in 2000ms");
                    std::thread::sleep(Duration::from_millis(2_000));
                    continue;
                }
                panic!("must receive initial self position in ['k']: {last_failure}");
            }

            let p0 = first_pos.expect("must receive initial self position in ['k']");
            let p1 = last_pos.expect("must receive updated self position in ['k']");
            assert!(
                k_updates > 0,
                "must receive at least one ['k'] update (c2s={c2s_trace:?} s2c={s2c_trace:?} self_sid={self_sid:?})"
            );
            let delta = (p1 - p0).length();
            println!(
                "LIVE JOIN OK: c2s={c2s_trace:?} s2c={s2c_trace:?} k_updates={k_updates} first_pos={p0:?} last_pos={p1:?} delta={delta:.3}"
            );
            assert!(
                delta > 0.1,
                "expected player position delta > 0.1 after 200 input frames, got {delta:.4} (p0={p0:?}, p1={p1:?})"
            );
            return;
        }
        panic!("test_live_edge_join_hunter_and_move exhausted {MAX_LIVE_ATTEMPTS} attempts: {last_failure}");
    }

    #[test]
    fn test_live_boot_snapshot_3262787acff73bc4() {
        let url = boot_snapshot_url("https://rust.krunk.io/", BOOT_SNAPSHOT_DEFAULT_BUILD_ID);
        let t0 = Instant::now();
        let resp = fetch_https_decompressed(&url, None, false).expect("cold GET live snapshot");
        assert_eq!(resp.status, 200);
        let etag = resp.etag.as_deref().expect("snapshot ETag present");
        let etag_hex = etag.trim_matches('"');
        let plain_sha = to_hex(&sha256_bytes(&resp.plain_body));
        assert_eq!(
            plain_sha, etag_hex,
            "sha256(uncompressed KRSNAP01) must equal ETag"
        );

        let mut cache = SnapshotBootCache::default();
        let n_cold = cache
            .boot_hydrate(BOOT_SNAPSHOT_DEFAULT_BUILD_ID, |_| Ok(resp.plain_body.clone()))
            .expect("hydrate live KRSNAP01 snapshot");
        let cold_ms = t0.elapsed().as_millis();

        let t1 = Instant::now();
        let n_warm = cache
            .boot_hydrate(BOOT_SNAPSHOT_DEFAULT_BUILD_ID, |_| {
                Err("warm boot must not hit network".to_string())
            })
            .expect("warm hydrate from local cache");
        let warm_ms = t1.elapsed().as_millis();

        let reval =
            fetch_https_decompressed(&url, Some(etag), false).expect("If-None-Match snapshot");
        assert_eq!(reval.status, 304);
        assert_eq!(reval.wire_bytes, 0);

        println!(
            "LIVE SNAPSHOT OK: url={url} wire={}B plain={}B etag={} assets={n_cold} cold_reqs={} cold_ms={cold_ms} warm_reqs=0 warm_assets={n_warm} warm_ms={warm_ms} reval_status={} reval_bytes={}",
            resp.wire_bytes,
            resp.plain_body.len(),
            etag,
            cache.network_requests,
            reval.status,
            reval.wire_bytes
        );
        assert_eq!(n_cold, 451);
        assert_eq!(n_warm, 451);
        assert_eq!(cache.network_requests, 1);
    }

    #[test]
    fn build_live_ws_url_appends_only_non_burg_map_hint() {
        let base = "wss://coordinator.krunk.io/ws";
        assert_eq!(
            build_live_ws_url(base, "SSS:abc", "ck", "tok", None),
            "wss://coordinator.krunk.io/ws?gameId=SSS%3Aabc&clientKey=ck&at=tok&luau=2"
        );
        assert_eq!(
            build_live_ws_url(base, "SSS:abc", "ck", "tok", Some("burg")),
            "wss://coordinator.krunk.io/ws?gameId=SSS%3Aabc&clientKey=ck&at=tok&luau=2"
        );
        assert_eq!(
            build_live_ws_url(base, "SSS:abc", "ck", "tok", Some("0")),
            "wss://coordinator.krunk.io/ws?gameId=SSS%3Aabc&clientKey=ck&at=tok&luau=2"
        );
        assert_eq!(
            build_live_ws_url(base, "SSS:abc", "ck", "tok", Some("2")),
            "wss://coordinator.krunk.io/ws?gameId=SSS%3Aabc&clientKey=ck&at=tok&luau=2&map=2"
        );
    }
}
