//! Authoritative state snapshot & delta replication matching the real Krunker S2C wire layout:
//! - `"0"` (`ADD_PLAYERS`): flat array, stride `53` (`KRUNKER_ADD_STRIDE`)
//! - `"k"` (`UPDATE_PLAYERS`): flat array, stride `13` (`KRUNKER_K_STRIDE`), plus `[sendRate, serverTime]`
//! - `"l"` (`SYNC_PLAYER`): `26+`-element authoritative local player state (`KRUNKER_SYNC_SEND_VALS`)
//! - `"2"` (`REMOVE_PLAYER`): `[sid]`
//! - `"3"` (`KILL_PLAYER`): `[victim_sid, deaths, killer_sid, stats, info_map, hide_feed]` (`argc = 6`)
//! - `"4"` (`DO_DAMAGE`): `[target_sid, damage, crit, kill, is_ai, silent]` (`argc = 6`)
//! - `"5"` (`GET_SCORE`): `[delta, relay, absolute, class_index]` (`argc = 4`)
//! - `"6"` (`GET_KILL`): `[victim_sid, killer_sid]`
//! - `"h"` (`CHANGE_HEALTH`): `[health, sid_or_nil, srcX, srcZ, no_hit_marker, reset_max]` (`argc = 6`)
//! - `"t"` (`UPDATE_TIMER`): `[seconds_left]`
//! - `"error"` (`ERROR`) / `"dc"` (`DISCONNECT`): `[reason]` (`sub_863CA0` case `18LL` = `0x1A` checks `"Connection Banned 0x3"`)

use crate::protocol::{
    encode_s2c_with_trailer, MpValue, S2cPacketId, ADD_PLAYERS_STRIDE, SYNC_PLAYER_MIN_FIELDS,
    UPDATE_PLAYERS_STRIDE,
};
use crate::scoring::{KillMedal, KillRecord, MatchEndSummary, MODE_TEAMS};
use crate::sim::PlayerSim;
use std::collections::HashMap;

/// Encode `"io-init"` `[socket_id]`.
pub fn encode_io_init(socket_id: &str) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::IoInit,
        &[MpValue::Str(socket_id.to_string())],
    )
}

/// Encode `"init"` (`INIT_GAME`, `0x0D`) with the full 22-argument schema expected by the
/// shipped Krunker client (`krunker_link.c:366-432` `on_init`):
/// `[0] map_index, [1] mode_index, [2] eventIndex, [3] 0, [4] config_map, [5] host_id(nil),
///  [6..9] 0/nil, [10] map_hash(""), [11..13] 0, [14] is_official(true), [15] is_comp(false),
///  [16] is_ranked(false), [17] sessionId(game_id), [18] roundId, [19] gameTimer_ms,
///  [20] overrideScripts(nil), [21] gameState(1)`.
pub fn encode_init_load(
    map_index: u32,
    mode_index: u32,
    map_name: &str,
    tick_rate: u32,
    game_id: &str,
) -> Vec<u8> {
    encode_init_load_round(
        map_index,
        mode_index,
        map_name,
        tick_rate,
        game_id,
        "round-1",
        240_000,
    )
}

/// Encode `"init"` (`INIT_GAME`, `0x0D`) with explicit `round_id`, `game_timer_ms`, and `team_scores`.
pub fn encode_init_load_round(
    map_index: u32,
    mode_index: u32,
    map_name: &str,
    tick_rate: u32,
    game_id: &str,
    round_id: &str,
    game_timer_ms: u64,
) -> Vec<u8> {
    encode_init_load_round_teams(
        map_index,
        mode_index,
        map_name,
        tick_rate,
        game_id,
        round_id,
        game_timer_ms,
        &[0; MODE_TEAMS],
    )
}

/// Encode `"init"` (`INIT_GAME`, `0x0D`) with active `[team, score, ""]` rows in arg `[4]`.
#[allow(clippy::too_many_arguments)]
pub fn encode_init_load_round_teams(
    map_index: u32,
    mode_index: u32,
    map_name: &str,
    tick_rate: u32,
    game_id: &str,
    round_id: &str,
    game_timer_ms: u64,
    team_scores: &[i32; MODE_TEAMS],
) -> Vec<u8> {
    encode_init_load_round_teams_with_host(
        map_index,
        mode_index,
        map_name,
        tick_rate,
        game_id,
        round_id,
        game_timer_ms,
        team_scores,
        None,
        true,
    )
}

/// Encode `"init"` (`INIT_GAME`, `0x0D`) with optional `host_id` (arg `[5]`) and `is_official`
/// flag (arg `[14]`), used for both official lobbies and `?sandbox` host sessions.
#[allow(clippy::too_many_arguments)]
pub fn encode_init_load_round_teams_with_host(
    map_index: u32,
    mode_index: u32,
    _map_name: &str,
    tick_rate: u32,
    game_id: &str,
    round_id: &str,
    game_timer_ms: u64,
    team_scores: &[i32; MODE_TEAMS],
    host_id: Option<&str>,
    is_official: bool,
) -> Vec<u8> {
    let send_freq = crate::protocol::DEFAULT_SEND_FREQUENCY_HZ
        .min(tick_rate)
        .max(1);
    let net_map = MpValue::Map(vec![
        (MpValue::Str("snf".to_string()), MpValue::Uint(u64::from(send_freq))),
        (MpValue::Str("tf".to_string()), MpValue::Uint(u64::from(tick_rate))),
        (MpValue::Str("sf".to_string()), MpValue::Uint(1)),
    ]);
    let mut ts_rows = Vec::new();
    for (t, &score) in team_scores.iter().enumerate().skip(1) {
        if score != 0 {
            ts_rows.push(MpValue::Array(vec![
                MpValue::Uint(t as u64),
                MpValue::Int(i64::from(score)),
                MpValue::Str(String::new()),
            ]));
        }
    }
    let lobby_config = MpValue::Map(Vec::new());
    // syncData (`v10_translate.c:858-868`, `v10_bridge_test.c:562-569`, `krunker_link_test.c:209,216`):
    // `gor: 1` marks a game in progress; omitting it makes beta's PROTO #448 call disconnect('000004').
    let sync_data = MpValue::Map(vec![(MpValue::Str("gor".to_string()), MpValue::Uint(1))]);
    let host_val = match host_id {
        Some(id) if !id.is_empty() => MpValue::Str(id.to_string()),
        _ => MpValue::Nil,
    };
    encode_s2c_with_trailer(
        &S2cPacketId::InitGame,
        &[
            MpValue::Uint(u64::from(map_index)),     // [0] map_index (0 = Burg)
            MpValue::Uint(u64::from(mode_index)),    // [1] mode_index (0 = FFA)
            MpValue::Uint(0),                        // [2] eventIndex
            MpValue::Uint(0),                        // [3] reserved/version
            MpValue::Array(ts_rows),                 // [4] teamScores: array of [team, score, flagStr] (krunker_link.c:1775)
            host_val,                                // [5] host_id (nil = official, socket_id = custom/sandbox host)
            lobby_config,                            // [6] lobby config map (KRUNKER_INIT_ARG_CONFIG = 6)
            MpValue::Nil,                            // [7]
            MpValue::Nil,                            // [8]
            MpValue::Nil,                            // [9] custom map object (nil = stock map)
            MpValue::Str(String::new()),             // [10] map_hash
            sync_data,                               // [11] syncData {"gor": 1}
            net_map,                                 // [12] networking rates {snf, tf, sf} (KRUNKER_INIT_ARG_NETWORKING = 12)
            MpValue::Uint(0),                        // [13]
            MpValue::Bool(is_official),              // [14] is_official
            MpValue::Bool(false),                    // [15] is_comp
            MpValue::Bool(false),                    // [16] is_ranked
            MpValue::Str(game_id.to_string()),       // [17] sessionId
            MpValue::Str(round_id.to_string()),      // [18] roundId
            MpValue::Uint(game_timer_ms),            // [19] gameTimer (ms)
            MpValue::Nil,                            // [20] overrideScripts
            MpValue::Uint(1),                        // [21] gameState (1 = active)
        ],
    )
}

/// Encode `"pi"` (`SOCKET_PING`) `[]`.
pub fn encode_socket_ping() -> Vec<u8> {
    encode_s2c_with_trailer(&S2cPacketId::SocketPing, &[])
}

/// Encode `"load"` (`INIT_LOAD`, `0x0F`) `[]`.
pub fn encode_init_load_signal() -> Vec<u8> {
    encode_s2c_with_trailer(&S2cPacketId::InitLoad, &[])
}

/// Encode `"ready"` (`READY`, `0x11`) `[1]` — `arg0` MUST be truthy (`1`) or the shipped
/// client immediately calls `ws.close(1000)` (`krunker_link_test.c:2704-2716`).
pub fn encode_ready() -> Vec<u8> {
    encode_s2c_with_trailer(&S2cPacketId::Ready, &[MpValue::Uint(1)])
}

/// Encode `"frs"` (`ENTER_GAME`, `0x56`) `[]` — acknowledges C2S `"en"`.
pub fn encode_enter_ack() -> Vec<u8> {
    encode_s2c_with_trailer(&S2cPacketId::EnterGame, &[])
}

/// Encode `"start"` (`START_GAME`, `0x12`) with all 8 shipped arguments
/// (`KrunkNative/server/bridge/v10_translate.c:1748-1757`, `v10_translate.h:443`,
/// `krunker_link.c:2104`):
/// `[formatted_timer, team, spectating, challMode(0), moveLock(0), valid(1), kpdData(nil), class_index]`.
/// Omitting `args[5]` makes beta's PROTO #416 call `disconnect(nil, undefined, '000003')`;
/// omitting `args[7]` throws `reading 'fPLock'` in `updateCamMouse`.
pub fn encode_start_game(seconds_left: i64, team: u8, spectating: bool, class_index: i64) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::StartGame,
        &[
            MpValue::Str(format_timer_mmss(seconds_left)), // [0] formatted timer
            MpValue::Uint(u64::from(team)),                // [1] team
            MpValue::Bool(spectating),                     // [2] spectating
            MpValue::Uint(0),                              // [3] challMode
            MpValue::Uint(0),                              // [4] moveLock (unlocked)
            MpValue::Uint(1),                              // [5] valid/started flag (required truthy)
            MpValue::Nil,                                  // [6] kpdData
            MpValue::Int(class_index),                     // [7] classIndex (for updateCamMouse/fPLock)
        ],
    )
}

/// Format countdown seconds as `"MM:SS"` matching Krunker's `formatTimer(gameTimer)`.
pub fn format_timer_mmss(seconds_left: i64) -> String {
    let s = seconds_left.max(0);
    format!("{:02}:{:02}", s / 60, s % 60)
}

/// Encode `"t"` (`UPDATE_TIMER`, `0x19`) `[formatted, state, raw_ms]` (`krunker_link.c:2011`):
/// - `arg0`: formatted `"MM:SS"` string
/// - `arg1`: timer state (`0` = normal countdown, `1` = next round, `2` = match over, `3` = abandoned)
/// - `arg2`: raw countdown milliseconds (`seconds_left * 1000`).
pub fn encode_update_timer(seconds_left: i64, state: u64) -> Vec<u8> {
    let s = seconds_left.max(0);
    encode_s2c_with_trailer(
        &S2cPacketId::UpdateTimer,
        &[
            MpValue::Str(format_timer_mmss(s)),
            MpValue::Uint(state),
            MpValue::Uint((s as u64) * 1000),
        ],
    )
}

/// Encode `"0"` (`ADD_PLAYERS`) flat list with exact stride `53` (`KRUNKER_ADD_STRIDE`),
/// populating all 53 fields per `krunker_build.h:113-162` and `krunker_link.c:473-560`.
pub fn encode_add_players(players: &[(&str, &PlayerSim)]) -> Vec<u8> {
    let mut flat = Vec::with_capacity(players.len() * ADD_PLAYERS_STRIDE);
    for (socket_id, p) in players {
        let mut slot = vec![MpValue::Nil; ADD_PLAYERS_STRIDE];
        slot[0] = MpValue::Str((*socket_id).to_string()); // KRUNKER_ADD_ID
        slot[1] = MpValue::Uint(u64::from(p.id));         // KRUNKER_ADD_SID
        slot[2] = MpValue::F64(p.x);                      // KRUNKER_ADD_X
        slot[3] = MpValue::F64(p.y);                      // KRUNKER_ADD_Y
        slot[4] = MpValue::F64(p.z);                      // KRUNKER_ADD_Z
        slot[5] = MpValue::Str(p.name.clone());           // KRUNKER_ADD_NAME
        slot[6] = MpValue::Int(p.class_index);            // KRUNKER_ADD_CLASS_INDEX
        slot[7] = MpValue::Int(i64::from(p.health));      // KRUNKER_ADD_HEALTH
        slot[8] = MpValue::Int(i64::from(p.max_health));  // KRUNKER_ADD_MAX_HEALTH
        slot[9] = MpValue::Uint(u64::from(p.team));       // KRUNKER_ADD_TEAM
        slot[10] = MpValue::Uint(1);                      // KRUNKER_ADD_LEVEL
        slot[11] = MpValue::Str(String::new());           // KRUNKER_ADD_CLAN
        slot[12] = MpValue::Array(vec![
            MpValue::Int(i64::from(p.skins[0])),
            MpValue::Int(i64::from(p.skins[1])),
        ]); // KRUNKER_ADD_SKINS
        slot[13] = MpValue::Int(-1);                      // KRUNKER_ADD_HAT_INDEX
        slot[14] = MpValue::Int(-1);                      // KRUNKER_ADD_BODY_INDEX
        slot[15] = MpValue::Int(2);                       // KRUNKER_ADD_SEC_INDEX (Pistol)
        slot[16] = MpValue::Bool(false);                  // KRUNKER_ADD_IS_HACKER
        slot[17] = MpValue::Nil;                          // customLoadout (nil = class default)
        slot[18] = MpValue::F64(p.yaw);                   // KRUNKER_ADD_X_DIRE (yaw rad)
        slot[19] = MpValue::Int(-1);                      // KRUNKER_ADD_MELEE_INDEX
        slot[20] = MpValue::Uint(0);                      // KRUNKER_ADD_SKIN_COL_INDEX
        slot[21] = MpValue::Nil;                          // propID (nil = not Prop Hunt)
        slot[22] = MpValue::Uint(0);                      // KRUNKER_ADD_ATTACH_INDEX
        slot[23] = MpValue::Int(-1);                      // KRUNKER_ADD_PC_STAT_INDEX
        slot[24] = MpValue::Int(-1);                      // KRUNKER_ADD_DYE_INDEX
        slot[25] = MpValue::Bool(false);                  // KRUNKER_ADD_FEATURED
        slot[26] = MpValue::Int(-1);                      // KRUNKER_ADD_FLAG_INDEX
        slot[27] = MpValue::Uint(0);                      // KRUNKER_ADD_PREMIUM_T
        slot[28] = MpValue::Str(p.name.clone());          // KRUNKER_ADD_ALIAS
        slot[29] = MpValue::Int(-1);                      // KRUNKER_ADD_SHOE_INDEX
        slot[30] = MpValue::Int(-1);                      // KRUNKER_ADD_WAIST_INDEX
        slot[31] = MpValue::Uint(0);                      // KRUNKER_ADD_ACCID
        slot[32] = MpValue::Uint(0);                      // KRUNKER_ADD_HAIR_COL
        slot[33] = MpValue::Int(-1);                      // KRUNKER_ADD_FACE_INDEX
        slot[34] = MpValue::Int(-1);                      // KRUNKER_ADD_PET_INDEX
        slot[35] = MpValue::Int(-1);                      // KRUNKER_ADD_BADGE_INDEX
        slot[36] = MpValue::Int(-1);                      // KRUNKER_ADD_WRIST_INDEX
        slot[37] = MpValue::Bool(false);                  // KRUNKER_ADD_IS_JUGGERNAUT
        slot[38] = MpValue::F64(if p.head_mlt > 0.0 { p.head_mlt } else { 1.0 }); // KRUNKER_ADD_HEAD_MLT
        slot[39] = MpValue::Array(vec![MpValue::Int(-1), MpValue::Int(-1)]); // KRUNKER_ADD_CHARMS
        slot[40] = MpValue::Array(Vec::new());            // KRUNKER_ADD_UPGRADES
        slot[41] = MpValue::Int(-1);                      // KRUNKER_ADD_BACK_INDEX
        slot[42] = MpValue::Int(-1);                      // KRUNKER_ADD_HEAD_INDEX
        slot[43] = MpValue::Int(-1);                      // KRUNKER_ADD_PLAYER_CARD_INDEX
        slot[44] = MpValue::Bool(false);                  // KRUNKER_ADD_IS_BOT
        slot[45] = MpValue::Bool(false);                  // KRUNKER_ADD_BUSY
        slot[46] = MpValue::Uint(0);                      // KRUNKER_ADD_RANKED_RANK
        slot[47] = MpValue::Uint(0);                      // KRUNKER_ADD_CLAN_ID
        slot[48] = MpValue::Uint(0);                      // KRUNKER_ADD_CLAN_LOGO
        slot[49] = MpValue::Nil;                          // reserved in 10.0.3
        slot[50] = MpValue::Uint(0);                      // KRUNKER_ADD_CLAN_BANNER_COLOR
        slot[51] = MpValue::Bool(false);                  // KRUNKER_ADD_CREATOR_BADGE
        slot[52] = MpValue::Int(-1);                      // KRUNKER_ADD_TITLE_INDEX
        flat.extend(slot);
    }
    encode_s2c_with_trailer(&S2cPacketId::AddPlayers, &[MpValue::Array(flat)])
}

/// Encode `"k"` (`UPDATE_PLAYERS`) flat list with exact stride `13` (`KRUNKER_K_STRIDE`),
/// plus `sendRate` and `serverTime`.
/// Offsets: `0=sid, 1=x, 2=y, 3=z, 4=xDire, 5=yDire, 6=stepVal, 7=onGround, 8=crouchVal,
/// 9=weapon, 10=aimVal, 11=grapple, 12=ping`.
pub fn encode_update_players(
    players: &[&PlayerSim],
    send_rate: u32,
    server_time_ms: u64,
) -> Vec<u8> {
    let mut flat = Vec::with_capacity(players.len() * UPDATE_PLAYERS_STRIDE);
    for p in players {
        flat.push(MpValue::Uint(u64::from(p.id))); // 0: sid
        flat.push(MpValue::F64(p.x)); // 1: x
        flat.push(MpValue::F64(p.y)); // 2: y
        flat.push(MpValue::F64(p.z)); // 3: z
        flat.push(MpValue::F64(p.yaw.to_degrees())); // 4: xDire (yaw in degrees, krunker_link.c:603)
        flat.push(MpValue::F64(p.pitch.to_degrees())); // 5: yDire (pitch in degrees, krunker_link.c:602)
        flat.push(MpValue::F64(p.step_val)); // 6: stepVal (walk cycle, krunker_link.c:607-608)
        flat.push(MpValue::Bool(p.on_ground)); // 7: onGround
        flat.push(MpValue::F64(if p.crouching { 1.0 } else { 0.0 })); // 8: crouchVal
        flat.push(MpValue::Uint(u64::from(p.weapon_slot))); // 9: weapon
        flat.push(MpValue::F64(p.aim_val)); // 10: aimVal (1.0 = hip, 0.0 = full ADS, krunker_link.c:605)
        flat.push(MpValue::Nil); // 11: grapple
        flat.push(MpValue::Uint(0)); // 12: ping
    }
    encode_s2c_with_trailer(
        &S2cPacketId::UpdatePlayers,
        &[
            MpValue::Array(flat),
            MpValue::Uint(u64::from(send_rate)),
            MpValue::Uint(server_time_ms),
        ],
    )
}

/// Encode `"l"` (`SYNC_PLAYER`) `26`-element authoritative state array (`KRUNKER_SYNC_SEND_VALS`).
pub fn encode_sync_player(p: &PlayerSim, ping_ms: u32) -> Vec<u8> {
    let mut state = vec![MpValue::Nil; SYNC_PLAYER_MIN_FIELDS];
    state[0] = MpValue::Uint(u64::from(p.last_input_seq)); // inputSN
    state[1] = MpValue::Uint(u64::from(ping_ms)); // ping
    state[2] = MpValue::F64(p.x); // x
    state[3] = MpValue::F64(p.y); // y
    state[4] = MpValue::F64(p.z); // z
    state[5] = MpValue::F64(p.vel_y / 1000.0); // velY (units/ms per constants_v10.c)
    state[6] = MpValue::F64(p.vel_x / 1000.0); // velX (units/ms per constants_v10.c)
    state[7] = MpValue::F64(p.vel_z / 1000.0); // velZ (units/ms per constants_v10.c)
    state[8] = MpValue::F64(p.yaw); // KRUNKER_SYNC_X_DIRE (yaw rad, krunker_link.c:695)
    state[9] = MpValue::Bool(p.on_ground); // onGround
    state[10] = MpValue::Bool(p.did_jump); // didJump
    state[11] = MpValue::Bool(p.wall_dir_index > 0 && !p.on_ground); // didJumpW
    state[12] = MpValue::Uint(u64::from(p.wall_jump_count)); // wallJumpC
    state[13] = MpValue::Uint(u64::from(p.wall_dir_index)); // onWall (0=none, 1..4=side)
    state[14] = MpValue::Bool(false); // onLadder
    state[15] = MpValue::F64((1.0 - p.aim_val).clamp(0.0, 1.0)); // aimVal (0.0=hip, 1.0=ADS)
    state[16] = MpValue::F64(if p.crouching { 1.0 } else { 0.0 }); // crouchVal
    state[17] = MpValue::Uint(u64::from(p.weapon_slot)); // weapon
    state[18] = MpValue::F64(p.slide_timer * 1000.0); // slideTimer (ms, krunker_link.c:702)
    state[19] = MpValue::Bool(p.can_slide); // canSlide
    state[20] = MpValue::Bool(false); // onTerrain
    state[21] = MpValue::F64(0.0); // xVelC
    state[22] = MpValue::F64(0.0); // zVelC
    state[23] = MpValue::Nil; // grapple
    state[24] = MpValue::F64(0.0); // canSlideT
    state[25] = MpValue::Uint(0); // _protected (numeric 0, krunker_link.c:648)
    encode_s2c_with_trailer(&S2cPacketId::SyncPlayer, &[MpValue::Array(state)])
}

/// Encode `"l"` (`SYNC_PLAYER`) full 27-element state array (`26` base fields + `[26]` controlled-entity tail `0`,
/// `krunker_link.c:648`).
pub fn encode_sync_player_v27(p: &PlayerSim, ping_ms: u32) -> Vec<u8> {
    let mut state = vec![MpValue::Nil; SYNC_PLAYER_MIN_FIELDS + 1];
    state[0] = MpValue::Uint(u64::from(p.last_input_seq));
    state[1] = MpValue::Uint(u64::from(ping_ms));
    state[2] = MpValue::F64(p.x);
    state[3] = MpValue::F64(p.y);
    state[4] = MpValue::F64(p.z);
    state[5] = MpValue::F64(p.vel_y / 1000.0);
    state[6] = MpValue::F64(p.vel_x / 1000.0);
    state[7] = MpValue::F64(p.vel_z / 1000.0);
    state[8] = MpValue::F64(p.yaw);
    state[9] = MpValue::Bool(p.on_ground);
    state[10] = MpValue::Bool(p.did_jump);
    state[11] = MpValue::Bool(p.wall_dir_index > 0 && !p.on_ground);
    state[12] = MpValue::Uint(u64::from(p.wall_jump_count));
    state[13] = MpValue::Uint(u64::from(p.wall_dir_index));
    state[14] = MpValue::Bool(false);
    state[15] = MpValue::F64((1.0 - p.aim_val).clamp(0.0, 1.0));
    state[16] = MpValue::F64(p.crouch_val.clamp(0.0, 1.0));
    state[17] = MpValue::Uint(u64::from(p.weapon_slot));
    state[18] = MpValue::F64(p.slide_timer * 1000.0);
    state[19] = MpValue::Bool(p.can_slide);
    state[20] = MpValue::Bool(false);
    state[21] = MpValue::F64(0.0);
    state[22] = MpValue::F64(0.0);
    state[23] = MpValue::Nil;
    state[24] = MpValue::F64(p.can_slide_timer * 1000.0);
    state[25] = MpValue::Uint(0);
    state[26] = MpValue::Uint(0); // controlled-entity tail
    encode_s2c_with_trailer(&S2cPacketId::SyncPlayer, &[MpValue::Array(state)])
}

/// Encode `"uamo"` (`UPDATE_AMMO`, `0x3F`) `[ammos, reserves]` (`game.deob.js:266652-266658`,
/// `v10_translate.c:4037-4061`). Non-finite or negative slots (melee) encode as `Nil`.
pub fn encode_update_ammo(p: &PlayerSim) -> Vec<u8> {
    let encode_slot = |v: &f64| -> MpValue {
        if v.is_finite() && *v >= 0.0 {
            MpValue::Int(v.round() as i64)
        } else {
            MpValue::Nil
        }
    };
    let ammos: Vec<MpValue> = p.ammos.iter().map(encode_slot).collect();
    let reserves: MpValue = if p.max_ammos.is_empty() {
        MpValue::Nil
    } else {
        MpValue::Array(p.max_ammos.iter().map(encode_slot).collect())
    };
    encode_s2c_with_trailer(&S2cPacketId::UpdateAmmo, &[MpValue::Array(ammos), reserves])
}

/// Encode `"f"` (`SYNC_FAILED`, `0x1F`) `[code]` (`krunker_link.c:3121-3144`).
/// Triggers client `input_encoder_forget()` and sets `resync=1` on the next `"q"` window.
pub fn encode_sync_failed(code: u32) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::Unknown("f".to_string()),
        &[MpValue::Uint(u64::from(code))],
    )
}

/// Encode `"2"` (`REMOVE_PLAYER`) `[sid]`.
pub fn encode_remove_player(sid: u32) -> Vec<u8> {
    encode_s2c_with_trailer(&S2cPacketId::RemovePlayer, &[MpValue::Uint(u64::from(sid))])
}

/// Encode `"4"` (`DO_DAMAGE`) `[target_sid, damage, crit, kill, is_ai, silent]` (`argc = 6`).
pub fn encode_do_damage(
    target_sid: u32,
    damage: i32,
    crit: bool,
    kill: bool,
    is_ai: bool,
    silent: bool,
) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::DoDamage,
        &[
            MpValue::Uint(u64::from(target_sid)),
            MpValue::Int(i64::from(damage)),
            MpValue::Bool(crit),
            MpValue::Bool(kill),
            MpValue::Bool(is_ai),
            MpValue::Bool(silent),
        ],
    )
}

/// Encode `"h"` (`CHANGE_HEALTH`) `[health, sid_or_nil, srcX, srcZ, no_hit_marker, reset_max]` (`argc = 6`).
pub fn encode_change_health(
    health: i32,
    sid_or_nil: Option<u32>,
    src_x: f64,
    src_z: f64,
    no_hit_marker: bool,
    reset_max: bool,
) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::ChangeHealth,
        &[
            MpValue::Int(i64::from(health)),
            match sid_or_nil {
                Some(s) => MpValue::Uint(u64::from(s)),
                None => MpValue::Nil,
            },
            MpValue::F64(src_x),
            MpValue::F64(src_z),
            MpValue::Bool(no_hit_marker),
            MpValue::Bool(reset_max),
        ],
    )
}

/// Encode `"3"` (`KILL_PLAYER`) `[victim_sid, deaths, killer_sid, death_stats, info_map, hide_feed]` (`argc = 6`).
/// `death_stats` matches `game.deob.js:203048` and `266952-267010`:
/// `[weapon_idx, killer_class_stat, pc_stat_or_nil, [time_survived_ms, shots_fired, accuracy_str, kills, score]]`.
pub fn encode_kill_player(rec: &KillRecord, victim_deaths: u32) -> Vec<u8> {
    let death_stats = MpValue::Array(vec![
        MpValue::Int(rec.weapon_idx),
        MpValue::Uint(0),
        MpValue::Nil,
        MpValue::Array(vec![
            MpValue::Uint(0),
            MpValue::Uint(0),
            MpValue::Str("0%".to_string()),
            MpValue::Uint(0),
            MpValue::Uint(0),
        ]),
    ]);
    let info = MpValue::Map(vec![
        (MpValue::Str("wId".to_string()), MpValue::Int(rec.weapon_idx)),
        (MpValue::Str("fs".to_string()), MpValue::Bool(false)),
        (MpValue::Str("hs".to_string()), MpValue::Bool(rec.headshot)),
        (MpValue::Str("wb".to_string()), MpValue::Bool(false)),
        (MpValue::Str("pj".to_string()), MpValue::Bool(false)),
        (MpValue::Str("stk".to_string()), MpValue::Nil),
    ]);
    encode_s2c_with_trailer(
        &S2cPacketId::KillPlayer,
        &[
            MpValue::Uint(u64::from(rec.victim_id)),
            MpValue::Uint(u64::from(victim_deaths)),
            MpValue::Uint(u64::from(rec.killer_id)),
            death_stats,
            info,
            MpValue::Bool(false),
        ],
    )
}

/// Encode `"5"` (`GET_SCORE`, `0x3A`) `[delta, relay, absolute_bool, class_index]` (`argc = 4`,
/// `krunker_link.c:1203`, `krunker_link_test.c:260`: `arg[2]` is a BOOL; `false` = incremental `+= delta`).
pub fn encode_get_score(delta: i32, relay: bool, _absolute_score: i32, class_index: i64) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::GetScore,
        &[
            MpValue::Int(i64::from(delta)),
            MpValue::Bool(relay),
            MpValue::Bool(false),
            MpValue::Int(class_index),
        ],
    )
}

/// Encode `"6"` (`GET_KILL`, `0x31`) `[medals_array, killSound, totalKills, inc]`
/// (`krunker_link.c:1161,1218`).
pub fn encode_get_kill(_victim_sid: u32, total_kills: u32) -> Vec<u8> {
    encode_get_kill_medals(&[], total_kills)
}

/// Encode `"6"` (`GET_KILL`, `0x31`) with shipped 4-tuple medals `[name, score, 0, 1]`.
pub fn encode_get_kill_medals(medals: &[KillMedal], total_kills: u32) -> Vec<u8> {
    let mut flat = Vec::with_capacity(medals.len() * 4);
    for m in medals {
        flat.push(MpValue::Str(m.name.to_string()));
        flat.push(MpValue::Int(i64::from(m.score)));
        flat.push(MpValue::Uint(0));
        flat.push(MpValue::Uint(1));
    }
    encode_s2c_with_trailer(
        &S2cPacketId::GetKill,
        &[
            MpValue::Array(flat),
            MpValue::Uint(0),
            MpValue::Uint(u64::from(total_kills)),
            MpValue::Uint(1),
        ],
    )
}

/// Encode `"ts"` (`TEAM_SCORE`, `0x18`): `Some((team, score))` updates one team; `None` clears all
/// (`krunker_link.c:1189-1190`).
pub fn encode_team_score(update: Option<(u8, i32)>) -> Vec<u8> {
    match update {
        Some((team, score)) => encode_s2c_with_trailer(
            &S2cPacketId::TeamScore,
            &[MpValue::Uint(u64::from(team)), MpValue::Int(i64::from(score))],
        ),
        None => encode_s2c_with_trailer(&S2cPacketId::TeamScore, &[]),
    }
}

/// Encode `"rds"` (`UPDATE_ROUNDS_DIS`): `[rounds_left, false, win_team, team_round_wins_map]`
/// (`mode_net.c:258`, `krunker_link.c:1471`).
pub fn encode_rounds(
    rounds_left: u32,
    win_team: u8,
    has_round_wins: bool,
    team_round_wins: &[i32; MODE_TEAMS],
) -> Vec<u8> {
    let wins = if has_round_wins {
        let mut entries = Vec::new();
        for (t, &w) in team_round_wins.iter().enumerate().skip(1) {
            if w > 0 {
                entries.push((MpValue::Str(t.to_string()), MpValue::Int(i64::from(w))));
            }
        }
        MpValue::Map(entries)
    } else {
        MpValue::Nil
    };
    encode_s2c_with_trailer(
        &S2cPacketId::Unknown("rds".to_string()),
        &[
            MpValue::Uint(u64::from(rounds_left)),
            MpValue::Bool(false),
            MpValue::Uint(u64::from(win_team)),
            wins,
        ],
    )
}

/// Encode `"tx"` text popup (`mode_net.c:274`: `"Overtime"`, `"+60 Seconds"`).
pub fn encode_text_popup(title: &str, text: &str) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::Unknown("tx".to_string()),
        &[
            MpValue::Str(title.to_string()),
            MpValue::Str(text.to_string()),
        ],
    )
}

/// Encode `"ch"` (`ADD_CHAT`, `0x2A`) `[team(0), sender_name, message, kind(0), color(nil)]`
/// (`krunker_link.c:878`, `krunker_link_test.c:619`).
pub fn encode_chat(sender_name: &str, message: &str) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::AddChat,
        &[
            MpValue::Uint(0),
            MpValue::Str(sender_name.to_string()),
            MpValue::Str(message.to_string()),
            MpValue::Uint(0),
            MpValue::Nil,
        ],
    )
}

/// Encode `"sb"` (`SHOW_SPEECH_BUBBLE`, `0x97`) `[html, ms, sigh]` (`krunker_link_test.c:2719`).
pub fn encode_speech_bubble(html: &str, ms: u64, sigh: bool) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::Unknown("sb".to_string()),
        &[
            MpValue::Str(html.to_string()),
            MpValue::Uint(ms),
            MpValue::Bool(sigh),
        ],
    )
}

/// Encode `"end"` (`END_GAME`, `0x78`) full 8-arg shipped shape (`krunker_link.c:1636`):
/// `[type(0), didWin, endData{ed, mts, vo, modeIndex}, winTeam, endIndex(0), reward(0), bpData(nil), items([])]`.
/// Delegates to `encode_end_game_full` so all `"end"` encoders share `encode_end_game_with_did_win`.
pub fn encode_end_game(summary: &MatchEndSummary) -> Vec<u8> {
    encode_end_game_full(summary)
}

/// Encode `"7"` (`UPDATE_LEADERS`, `0x28`) flat array `[sid, score, ...]` sorted descending
/// by score then kills (default `leaderStats = ["score"]`, `krunker_link.c:1237`).
pub fn encode_update_leaders(players: &[&PlayerSim]) -> Vec<u8> {
    let mut sorted: Vec<&PlayerSim> = players.to_vec();
    sorted.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.kills.cmp(&a.kills))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut flat = Vec::with_capacity(sorted.len() * 2);
    for p in sorted {
        flat.push(MpValue::Uint(u64::from(p.id)));
        flat.push(MpValue::Int(i64::from(p.score)));
    }
    encode_s2c_with_trailer(&S2cPacketId::UpdateLeaders, &[MpValue::Array(flat)])
}

/// Encode `"end"` (`END_GAME`, `0x78`) full 8-arg shipped shape (`krunker_link.c:1636`):
/// `[type(0), didWin, endData, winTeam(0), endIndex(0), reward(0), bpData(nil), items([])]`.
pub fn encode_end_game_full(summary: &MatchEndSummary) -> Vec<u8> {
    let did_win = if summary.empty_lobby_override || summary.winner_id == 0 {
        -1
    } else {
        1
    };
    encode_end_game_with_did_win(summary, did_win)
}

/// Encode `"end"` (`END_GAME`, `0x78`) with per-viewer `didWin` (`game.c:638-648`):
/// `1` for winner, `0` for loser, `-1` for draw or `empty_lobby_override`.
pub fn encode_end_game_for_player(
    summary: &MatchEndSummary,
    viewer_sid: u32,
    viewer_team: u8,
) -> Vec<u8> {
    let did_win = if summary.empty_lobby_override {
        -1
    } else if summary.win_team > 0 {
        if viewer_team == summary.win_team {
            1
        } else {
            0
        }
    } else if summary.winner_id == 0 {
        -1
    } else if summary.winner_id == viewer_sid {
        1
    } else {
        0
    };
    encode_end_game_with_did_win(summary, did_win)
}

fn encode_end_game_with_did_win(summary: &MatchEndSummary, did_win: i64) -> Vec<u8> {
    let mut ed = Vec::with_capacity(summary.scoreboard.len() * 6);
    for e in &summary.scoreboard {
        ed.push(MpValue::Uint(u64::from(e.player_id)));
        ed.push(MpValue::Array(vec![
            MpValue::Str(e.name.clone()),
            MpValue::Str(String::new()),
        ]));
        ed.push(MpValue::Int(i64::from(e.score)));
        ed.push(MpValue::Uint(u64::from(e.kills)));
        ed.push(MpValue::Uint(u64::from(e.deaths)));
        ed.push(MpValue::Uint(0));
    }
    let end_data = MpValue::Map(vec![
        (MpValue::Str("ed".to_string()), MpValue::Array(ed)),
        (
            MpValue::Str("mts".to_string()),
            MpValue::Array(vec![MpValue::Str(format!("{}-0", summary.mode_index))]),
        ),
        (MpValue::Str("vo".to_string()), MpValue::Array(vec![MpValue::Uint(0)])),
        (
            MpValue::Str("modeIndex".to_string()),
            MpValue::Uint(u64::from(summary.mode_index)),
        ),
    ]);
    encode_s2c_with_trailer(
        &S2cPacketId::EndGame,
        &[
            MpValue::Uint(0),                            // [0] type
            MpValue::Int(did_win),                       // [1] didWin (1 = win, 0 = loss, -1 = draw)
            end_data,                                    // [2] endData
            MpValue::Uint(u64::from(summary.win_team)),  // [3] winTeam
            MpValue::Uint(0),                            // [4] endIndex
            MpValue::Uint(0),                            // [5] reward
            MpValue::Nil,                                // [6] bpData
            MpValue::Array(Vec::new()),                  // [7] items
        ],
    )
}

/// Encode `"error"` (`ERROR`, `0x1A`) `[message, code]` + 2 trailing zero bytes (`00 00`).
/// Byte-identical to the captured FRVR frame (`WS_CAPTURE.json`):
/// `93 a5 "error" b5 "Connection Banned 0x3" a6 "000009" 00 00` (38 bytes).
pub fn encode_error(reason: &str, code: &str) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::Error,
        &[
            MpValue::Str(reason.to_string()),
            MpValue::Str(code.to_string()),
        ],
    )
}

/// Encode `"dc"` (`DISCONNECT`, `0x1B`) `[reason]`.
pub fn encode_disconnect(reason: &str) -> Vec<u8> {
    encode_s2c_with_trailer(&S2cPacketId::Disconnect, &[MpValue::Str(reason.to_string())])
}

/// Delta replication state tracking per-entity quantized snapshots so unchanged players
/// can be skipped on non-keyframe ticks.
#[derive(Debug, Default)]
pub struct ReplicationTracker {
    last_sent: HashMap<u32, [i64; 6]>,
    keyframe_counter: u32,
}

impl ReplicationTracker {
    /// Emit EVERY alive player on EVERY `"k"` broadcast (`KrunkNative/server/src/net.c:2972-2984`).
    /// Shipped v10 `on_update_players` calls `players.hideAll()` before processing the list
    /// (`deob-10.0.3.js:258582`), so omitting an unchanged alive player hides them and causes
    /// 1 Hz blink/snap glitches on the closed FRVR WASM client.
    pub fn select_delta<'a>(&mut self, players: &'a [PlayerSim]) -> Vec<&'a PlayerSim> {
        self.keyframe_counter = self.keyframe_counter.wrapping_add(1);
        let mut out = Vec::with_capacity(players.len());
        for p in players {
            if !p.alive {
                self.last_sent.remove(&p.id);
                continue;
            }
            let sig = [
                (p.x * 100.0) as i64,
                (p.y * 100.0) as i64,
                (p.z * 100.0) as i64,
                (p.yaw * 1000.0) as i64,
                (p.pitch * 1000.0) as i64,
                i64::from(p.health)
                    | ((p.alive as i64) << 16)
                    | ((p.weapon_slot as i64) << 24)
                    | ((p.crouching as i64) << 32)
                    | ((p.on_ground as i64) << 33)
                    | ((((p.aim_val * 100.0).round() as i64) & 0xff) << 34),
            ];
            self.last_sent.insert(p.id, sig);
            out.push(p);
        }
        out
    }

    pub fn remove_player(&mut self, sid: u32) {
        self.last_sent.remove(&sid);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::decode_s2c_frame;

    fn decode_sync_state(frame: &[u8]) -> Vec<MpValue> {
        let (id, args, _trailer) = decode_s2c_frame(frame).expect("decode sync packet");
        assert_eq!(id, S2cPacketId::SyncPlayer);
        match args.into_iter().next().expect("sync state array") {
            MpValue::Array(items) => items,
            other => panic!("expected state array, got {other:?}"),
        }
    }

    #[test]
    fn aim_val_wire_encoding_hipfire_and_ads() {
        let mut p = PlayerSim::new(1, "alice".into(), 0, [0.0; 3]);
        // Hipfire: kr-server stores aim_val=1.0, wire protocol expects 0.0.
        p.aim_val = 1.0;
        let s26 = decode_sync_state(&encode_sync_player(&p, 10));
        let s27 = decode_sync_state(&encode_sync_player_v27(&p, 10));
        assert_eq!(s26[15].as_f64(), Some(0.0));
        assert_eq!(s27[15].as_f64(), Some(0.0));

        // Full ADS: kr-server stores aim_val=0.0, wire protocol expects 1.0.
        p.aim_val = 0.0;
        let s26_ads = decode_sync_state(&encode_sync_player(&p, 10));
        let s27_ads = decode_sync_state(&encode_sync_player_v27(&p, 10));
        assert_eq!(s26_ads[15].as_f64(), Some(1.0));
        assert_eq!(s27_ads[15].as_f64(), Some(1.0));
    }

    #[test]
    fn can_slide_wire_encoding_matches_player_flag() {
        let mut p = PlayerSim::new(1, "alice".into(), 0, [0.0; 3]);
        // Grounded but slide consumed -> wire canSlide must be false.
        p.on_ground = true;
        p.can_slide = false;
        assert_eq!(decode_sync_state(&encode_sync_player(&p, 5))[19], MpValue::Bool(false));
        assert_eq!(decode_sync_state(&encode_sync_player_v27(&p, 5))[19], MpValue::Bool(false));

        // Airborne but slide ready -> wire canSlide must be true.
        p.on_ground = false;
        p.can_slide = true;
        assert_eq!(decode_sync_state(&encode_sync_player(&p, 5))[19], MpValue::Bool(true));
        assert_eq!(decode_sync_state(&encode_sync_player_v27(&p, 5))[19], MpValue::Bool(true));
    }

    #[test]
    fn update_ammo_encodes_clips_and_nil_for_melee() {
        use kr_live::protocol::{decode_s2c_frame, S2cPacketId};
        let mut p = PlayerSim::new(1, "alice".into(), 0, [0.0; 3]);
        p.ammos = vec![3.0, 10.0, f64::NAN];
        p.max_ammos = vec![12.0, 30.0, f64::NAN];
        let frame = encode_update_ammo(&p);
        let (id, args, _) = decode_s2c_frame(&frame).expect("decode uamo");
        assert_eq!(id, S2cPacketId::UpdateAmmo);
        assert_eq!(args.len(), 2);
        let ammos = args[0].as_array().expect("ammos array");
        assert_eq!(ammos, &[MpValue::Uint(3), MpValue::Uint(10), MpValue::Nil]);
        let reserves = args[1].as_array().expect("reserves array");
        assert_eq!(reserves, &[MpValue::Uint(12), MpValue::Uint(30), MpValue::Nil]);
    }

    #[test]
    fn kill_player_negative_weapon_idx_preserves_minus_one_wid() {
        let rec = KillRecord {
            killer_id: 0,
            killer_name: String::new(),
            victim_id: 2,
            victim_name: "bob".into(),
            weapon_idx: -1,
            headshot: false,
            killer_score: 0,
            score_delta: 0,
            medals: Vec::new(),
        };
        let frame = encode_kill_player(&rec, 1);
        let (id, args, _) = decode_s2c_frame(&frame).expect("decode kill");
        assert_eq!(id, S2cPacketId::KillPlayer);
        assert_eq!(args.len(), 6);
        let death_stats = args[3].as_array().expect("deathStats array");
        assert_eq!(death_stats.len(), 4);
        assert_eq!(death_stats[0].as_i64(), Some(-1));
        assert_eq!(args[4].map_get("wId").and_then(|v| v.as_i64()), Some(-1));
    }
}
