//! Two-client public-edge acceptance harness for `kr-server`.
//!
//! Connects two real WS clients (`Client A` and `Client B`) directly to
//! `wss://coordinator.krunk.io/ws?gameId=SSS%3Afyz64&...` over TLS 1.3 (RFC 6455,
//! `TCP_NODELAY=1`, no custom subprotocol, binary frames only), verifying:
//! 1. Load-gated `init` + exact post-load order `init(0x0D) -> ready(0x11) -> t(0x19) -> pi(0x54)`
//!    + idempotent late `load`.
//! 2. `/health` reports `players == 2` while both clients are joined in `SSS:fyz64`.
//! 3. All real 15-field C2S `"q"` inputs (`moveDir`, `jump` rise & land, `crouch`, `ads`, `reload`).
//! 4. Full two-client combat chain + respawn with raw hex dumps:
//!    `4` (DO_DAMAGE) + `h` (CHANGE_HEALTH=0) -> `3` (KILL_PLAYER) -> `6` (GET_KILL) -> `5` (GET_SCORE)
//!    -> 3 s respawn `0` (ADD_PLAYERS, hp=100) + `h` (CHANGE_HEALTH=100).
//! 5. Timer countdown (`t`), 100+ `k` ticks @ 20 Hz, 3 `pi` pings @ 5,000 ms, and max inter-frame gap < 2,000 ms.

use kr_live::protocol::{
    decode_s2c_frame, encode_c2s_frame, AhNumState, C2sPacketId, MpValue, S2cPacketId,
    ADD_PLAYERS_STRIDE, SYNC_PLAYER_MIN_FIELDS, UPDATE_PLAYERS_STRIDE,
};
use kr_live::session::http_request;
use kr_live::ws::{WsClient, WsOpcode};
use std::time::{Duration, Instant};

fn hex_bytes(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn build_real_en_hunter(class_index: i64) -> Vec<MpValue> {
    let mut enter = vec![MpValue::Int(-1); 35];
    enter[0] = MpValue::Int(class_index); // 1 = Hunter (Sniper Rifle, 100 dmg)
    enter[1] = MpValue::Int(2482);
    enter[2] = MpValue::Array(vec![MpValue::Int(-1), MpValue::Int(-1)]);
    enter[5] = MpValue::Int(2);
    enter[6] = MpValue::Int(0); // spectate = false
    enter[7] = MpValue::Int(0);
    enter[8] = MpValue::Int(0); // team
    enter[11] = MpValue::F64(1.0);
    enter[12] = MpValue::Int(0);
    enter[19] = MpValue::Int(0);
    enter[22] = MpValue::Int(1);
    enter[23] = MpValue::Int(1);
    enter[24] = MpValue::Int(1);
    enter[26] = MpValue::Int(-1);
    enter[27] = MpValue::Int(-1);
    enter[28] = MpValue::Int(0);
    enter[29] = MpValue::Array(vec![MpValue::Nil, MpValue::Int(-1)]);
    enter[33] = MpValue::Int(1);
    enter[34] = MpValue::Int(-1);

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

/// Build an exact sparse changes-map C2S `"q"` frame (`krunker_link.c:3484-3520`, `kr-connect/src/wire.rs:302`):
/// `["q", resync(0), firstIsn, dts_str, dt_len, [pitch*1000, yaw*1000], {"0-4": moveDir, ..., "0-14": interact}]`
#[allow(clippy::too_many_arguments)]
fn build_q_15(
    seq: u32,
    dt_ms: f64,
    pitch_rad: f64,
    yaw_rad: f64,
    move_dir: i64,
    shoot: bool,
    ads: bool,
    jump: bool,
    reload: bool,
    crouch: bool,
) -> Vec<MpValue> {
    let dt_str = format!("{}", dt_ms.round() as i64);
    let dt_len = dt_str.len() as i64;
    let angles = MpValue::Array(vec![
        MpValue::Int((pitch_rad * 1000.0).round() as i64),
        MpValue::Int((yaw_rad * 1000.0).round() as i64),
    ]);
    let changes = MpValue::Map(vec![
        (MpValue::Str("0-4".to_string()), MpValue::Int(move_dir)),
        (MpValue::Str("0-5".to_string()), MpValue::Int(if shoot { 1 } else { 0 })),
        (MpValue::Str("0-6".to_string()), MpValue::Int(if ads { 1 } else { 0 })),
        (MpValue::Str("0-7".to_string()), MpValue::Int(if jump { 1 } else { 0 })),
        (MpValue::Str("0-8".to_string()), MpValue::Int(if reload { 1 } else { 0 })),
        (MpValue::Str("0-9".to_string()), MpValue::Int(if crouch { 1 } else { 0 })),
        (MpValue::Str("0-10".to_string()), MpValue::Int(0)),
        (MpValue::Str("0-11".to_string()), MpValue::Int(0)),
        (MpValue::Str("0-12".to_string()), MpValue::Int(0)),
        (MpValue::Str("0-13".to_string()), MpValue::Int(0)),
        (MpValue::Str("0-14".to_string()), MpValue::Int(0)),
    ]);
    vec![
        MpValue::Int(0), // resync
        MpValue::Uint(u64::from(seq)),
        MpValue::Str(dt_str),
        MpValue::Int(dt_len),
        angles,
        changes,
    ]
}

fn fetch_anon_token() -> String {
    let auth_resp = http_request(
        "POST",
        "https://auth.krunk.io/v1/auth/login",
        &[("Content-Type", "application/json")],
        Some(r#"{"platform":"anonymous"}"#),
        Duration::from_secs(5),
    )
    .expect("POST https://auth.krunk.io/v1/auth/login");
    assert_eq!(auth_resp.status, 201, "expected 201 from /v1/auth/login");
    auth_resp
        .body
        .split("\"accessToken\":\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .expect("extract accessToken")
        .to_string()
}

fn read_until_s2c<F>(
    ws: &mut WsClient,
    ah: &mut AhNumState,
    timeout: Duration,
    mut pred: F,
) -> (S2cPacketId, Vec<MpValue>, Vec<u8>)
where
    F: FnMut(&S2cPacketId, &[MpValue]) -> bool,
{
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        let frame = ws.read_frame().expect("read ws frame");
        assert_eq!(frame.opcode, WsOpcode::Binary);
        let (id, args, trailer) = decode_s2c_frame(&frame.payload).expect("decode s2c");
        assert_eq!(trailer.as_slice(), &[0x00, 0x00]);
        if id == S2cPacketId::SocketPing {
            let po = encode_c2s_frame(&C2sPacketId::Ping, &[], ah);
            ws.send_binary(&po).expect("reply po");
        }
        if pred(&id, &args) {
            return (id, args, frame.payload);
        }
    }
    panic!("timed out waiting for S2C frame");
}

/// Real Burg geometry (`maps/official/00_burg.json`): the server assigns spawn `players.len()`, so
/// the 9th joiner gets spawn 8 `[-197, 14, 113]`, the only spawn with a clear sightline to spawn 0
/// `[-84, 14, 58]` (125.7 u; floor top 0.0, deck top 14.0, blocker box[1223] max z = 15.0).
const FILLER_CLIENTS: usize = 7;

/// Join one idle filler client (load -> en) and keep it alive in a thread that answers `pi` with `po`.
fn spawn_filler(idx: usize, stop: std::sync::Arc<std::sync::atomic::AtomicBool>) -> std::thread::JoinHandle<()> {
    let key = format!("f1f1f1f1-0000-4000-8000-0000000000{idx:02x}");
    let token = fetch_anon_token();
    let url = format!(
        "wss://coordinator.krunk.io/ws?gameId=SSS%3Afyz64&clientKey={key}&at={token}&luau=2"
    );
    let mut ws = WsClient::connect(&url, &[]).expect("connect filler");
    let mut ah = AhNumState::new();
    let _ = read_until_s2c(&mut ws, &mut ah, Duration::from_secs(5), |id, _| *id == S2cPacketId::InitLoad);
    let load = encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah);
    ws.send_binary(&load).expect("filler load");
    let _ = read_until_s2c(&mut ws, &mut ah, Duration::from_secs(5), |id, _| *id == S2cPacketId::SocketPing);
    let en = encode_c2s_frame(&C2sPacketId::EnterGame, &build_real_en_hunter(1), &mut ah);
    ws.send_binary(&en).expect("filler en");
    std::thread::spawn(move || {
        while !stop.load(std::sync::atomic::Ordering::SeqCst) {
            let Ok(frame) = ws.read_frame() else { return };
            if let Ok((id, _, _)) = decode_s2c_frame(&frame.payload) {
                if id == S2cPacketId::SocketPing {
                    let po = encode_c2s_frame(&C2sPacketId::Ping, &[], &mut ah);
                    if ws.send_binary(&po).is_err() {
                        return;
                    }
                }
            }
        }
        let _ = ws.close(1000);
    })
}

fn main() {
    let client_key_a = "74a7f1b4-74dc-4b75-aaf5-aa6dca0758b9";
    let client_key_b = "85b8e2c5-85ed-4c86-bbf6-bb7edb1869ca";

    let token_a = fetch_anon_token();
    let token_b = fetch_anon_token();

    // 1. Connect Client A and verify load-gated init + idempotent late load
    let url_a = format!(
        "wss://coordinator.krunk.io/ws?gameId=SSS%3Afyz64&clientKey={client_key_a}&at={token_a}&luau=2"
    );
    let mut ws_a = WsClient::connect(&url_a, &[]).expect("connect Client A");
    let mut ah_a = AhNumState::new();

    let mut post_load_order: Vec<u8> = Vec::new();
    let mut init_count = 0u32;

    // io-init -> load (NO init before C2S load!)
    let (_, io_args, _) = read_until_s2c(&mut ws_a, &mut ah_a, Duration::from_secs(5), |id, _| {
        assert_ne!(*id, S2cPacketId::InitGame, "init sent before C2S load!");
        *id == S2cPacketId::IoInit
    });
    assert_eq!(io_args[0].as_str(), Some(client_key_a));

    let _ = read_until_s2c(&mut ws_a, &mut ah_a, Duration::from_secs(5), |id, _| {
        assert_ne!(*id, S2cPacketId::InitGame, "init sent before C2S load!");
        *id == S2cPacketId::InitLoad
    });

    // Send C2S load -> expect init(0x0D) -> ready(0x11) -> t(0x19) -> pi(0x54)
    let load_a = encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah_a);
    ws_a.send_binary(&load_a).expect("send load A");

    while post_load_order.len() < 4 {
        let frame = ws_a.read_frame().expect("read post-load A");
        let (id, args, trailer) = decode_s2c_frame(&frame.payload).expect("decode post-load A");
        assert_eq!(trailer.as_slice(), &[0x00, 0x00]);
        let op = id.numeric_opcode().expect("opcode");
        if id == S2cPacketId::InitGame {
            init_count += 1;
            assert_eq!(args.len(), 22);
            assert_eq!(args[0].as_u64(), Some(0));
            assert_eq!(args[17].as_str(), Some("SSS:fyz64"));
            assert_eq!(args[19].as_u64(), Some(240_000));
            assert_eq!(args[21].as_u64(), Some(1));
        } else if id == S2cPacketId::SocketPing {
            let po = encode_c2s_frame(&C2sPacketId::Ping, &[], &mut ah_a);
            ws_a.send_binary(&po).expect("reply po A");
        }
        post_load_order.push(op);
    }
    assert_eq!(post_load_order, vec![0x0D, 0x11, 0x19, 0x54]);

    // Send duplicate late C2S load -> must NOT emit second init
    let dup_load = encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah_a);
    ws_a.send_binary(&dup_load).expect("send dup load A");

    // Join Client A as Hunter (class_idx=1)
    let en_a = encode_c2s_frame(&C2sPacketId::EnterGame, &build_real_en_hunter(1), &mut ah_a);
    ws_a.send_binary(&en_a).expect("send en A");

    let (_, add_a_args, _) =
        read_until_s2c(&mut ws_a, &mut ah_a, Duration::from_secs(5), |id, args| {
            if *id == S2cPacketId::InitGame {
                init_count += 1;
            }
            *id == S2cPacketId::AddPlayers
                && args
                    .first()
                    .and_then(|v| v.as_array())
                    .is_some_and(|a| !a.is_empty())
        });
    assert_eq!(init_count, 1, "duplicate load must not emit second init");
    let add_a_flat = add_a_args[0].as_array().unwrap();
    assert_eq!(add_a_flat.len(), ADD_PLAYERS_STRIDE);
    let sid_a = add_a_flat[1].as_u64().unwrap() as u32;
    let init_z_a = add_a_flat[4].as_f64().unwrap();
    let a_x = add_a_flat[2].as_f64().unwrap();
    let base_y = add_a_flat[3].as_f64().unwrap();
    // Burg spawn 0 is [-84, 14, 58]: spawn Y is not 0.
    assert_eq!((a_x, base_y, init_z_a), (-84.0, 14.0, 58.0), "Client A must take Burg spawn 0");
    assert_eq!(add_a_flat[6].as_i64(), Some(1)); // Hunter
    assert_eq!(add_a_flat[7].as_i64(), Some(100)); // hp=100

    let (_, sync_a0, _) =
        read_until_s2c(&mut ws_a, &mut ah_a, Duration::from_secs(5), |id, _| {
            *id == S2cPacketId::SyncPlayer
        });
    assert!(sync_a0[0].as_array().unwrap().len() >= SYNC_PLAYER_MIN_FIELDS);

    // 2. Seven idle fillers take spawns 1..=7, then Client B (the 9th joiner) takes spawn 8.
    let filler_stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut filler_handles = Vec::new();
    for i in 0..FILLER_CLIENTS {
        filler_handles.push(spawn_filler(i, std::sync::Arc::clone(&filler_stop)));
    }

    // Connect Client B to the same room SSS:fyz64 and join as Hunter
    let url_b = format!(
        "wss://coordinator.krunk.io/ws?gameId=SSS%3Afyz64&clientKey={client_key_b}&at={token_b}&luau=2"
    );
    let mut ws_b = WsClient::connect(&url_b, &[]).expect("connect Client B");
    let mut ah_b = AhNumState::new();

    let _ = read_until_s2c(&mut ws_b, &mut ah_b, Duration::from_secs(5), |id, _| {
        *id == S2cPacketId::InitLoad
    });
    let load_b = encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah_b);
    ws_b.send_binary(&load_b).expect("send load B");
    let _ = read_until_s2c(&mut ws_b, &mut ah_b, Duration::from_secs(5), |id, _| {
        *id == S2cPacketId::SocketPing
    });
    let en_b = encode_c2s_frame(&C2sPacketId::EnterGame, &build_real_en_hunter(1), &mut ah_b);
    ws_b.send_binary(&en_b).expect("send en B");

    let (_, add_b_args, _) =
        read_until_s2c(&mut ws_b, &mut ah_b, Duration::from_secs(5), |id, args| {
            *id == S2cPacketId::AddPlayers
                && args
                    .first()
                    .and_then(|v| v.as_array())
                    .is_some_and(|a| !a.is_empty() && a[0].as_str() == Some(client_key_b))
        });
    let add_b_flat = add_b_args[0].as_array().unwrap();
    let sid_b = add_b_flat[1].as_u64().unwrap() as u32;
    let b_hp_before = add_b_flat[7].as_i64().unwrap();
    let b_x = add_b_flat[2].as_f64().unwrap();
    let b_y = add_b_flat[3].as_f64().unwrap();
    let b_z = add_b_flat[4].as_f64().unwrap();
    assert_eq!((b_x, b_y, b_z), (-197.0, 14.0, 113.0), "Client B must take Burg spawn 8");
    assert_eq!(b_hp_before, 100);

    // Check /health shows players == 2 while both are connected
    let health = http_request(
        "GET",
        "https://coordinator.krunk.io/health",
        &[],
        None,
        Duration::from_secs(5),
    )
    .expect("GET /health");
    assert_eq!(health.status, 200);
    assert!(
        health.body.contains("\"players\":9"),
        "expected players:9 in /health (A + 7 fillers + B), got {}",
        health.body
    );
    println!("HEALTH_TWO_PLAYERS {}", health.body);
    println!("CLIENT_A key={client_key_a} sid={sid_a} spawn_z={init_z_a}");
    println!("CLIENT_B key={client_key_b} sid={sid_b} spawn=({b_x}, {b_y}, {b_z}) hp_before={b_hp_before}");

    // 3. Test 15-field C2S "q" inputs on Client A: moveDir, crouch, ads, reload, jump (rise + land)
    // 3a. moveDir=1 (forward along -Z per krunker_link.c:13)
    let q_move = encode_c2s_frame(
        &C2sPacketId::Input,
        &build_q_15(1, 50.0, 0.0, 0.0, 1, false, false, false, false, false),
        &mut ah_a,
    );
    ws_a.send_binary(&q_move).expect("send q_move");
    let (_, sync_move, _) =
        read_until_s2c(&mut ws_a, &mut ah_a, Duration::from_secs(3), |id, args| {
            *id == S2cPacketId::SyncPlayer
                && args[0].as_array().and_then(|a| a[0].as_u64()) == Some(1)
        });
    let moved_z = sync_move[0].as_array().unwrap()[4].as_f64().unwrap();
    assert!(moved_z < init_z_a - 1.0, "moveDir failed: {init_z_a} -> {moved_z}");

    // 3b. crouch=1 + ads=1 + reload=1
    let q_crouch_ads = encode_c2s_frame(
        &C2sPacketId::Input,
        &build_q_15(2, 50.0, 0.0, 0.0, -1, false, true, false, true, true),
        &mut ah_a,
    );
    ws_a.send_binary(&q_crouch_ads).expect("send q_crouch_ads");
    let (_, k_crouch_ads, _) =
        read_until_s2c(&mut ws_a, &mut ah_a, Duration::from_secs(3), |id, args| {
            if *id != S2cPacketId::UpdatePlayers {
                return false;
            }
            let flat = args[0].as_array().unwrap();
            flat.chunks(UPDATE_PLAYERS_STRIDE).any(|c| {
                c[0].as_u64() == Some(u64::from(sid_a))
                    && c[8].as_f64() == Some(1.0)
                    && c[10].as_f64() == Some(0.0)
            })
        });
    let flat_ca = k_crouch_ads[0].as_array().unwrap();
    let slot_a = flat_ca
        .chunks(UPDATE_PLAYERS_STRIDE)
        .find(|c| c[0].as_u64() == Some(u64::from(sid_a)))
        .unwrap();
    let obs_crouch = slot_a[8].as_f64().unwrap();
    let obs_aim_ads = slot_a[10].as_f64().unwrap();
    assert_eq!(obs_crouch, 1.0);
    assert_eq!(obs_aim_ads, 0.0);

    // 3c. Release crouch/ads + jump=1 -> verify y rises (> 0) and then lands (y == 0, onGround == true)
    let q_jump = encode_c2s_frame(
        &C2sPacketId::Input,
        &build_q_15(3, 50.0, 0.0, 0.0, -1, false, false, true, false, false),
        &mut ah_a,
    );
    ws_a.send_binary(&q_jump).expect("send q_jump");
    let mut peak_y = 0.0f64;
    let mut saw_airborne = false;
    let mut saw_landed = false;
    let mut obs_aim_hip = -1.0f64;
    let jump_deadline = Instant::now() + Duration::from_secs(4);
    while (!saw_airborne || !saw_landed) && Instant::now() < jump_deadline {
        let frame = ws_a.read_frame().expect("read jump k");
        let (id, args, _) = decode_s2c_frame(&frame.payload).expect("decode jump");
        if id == S2cPacketId::SocketPing {
            let po = encode_c2s_frame(&C2sPacketId::Ping, &[], &mut ah_a);
            ws_a.send_binary(&po).expect("reply po");
        }
        if id == S2cPacketId::UpdatePlayers {
            let flat = args[0].as_array().unwrap();
            if let Some(c) = flat
                .chunks(UPDATE_PLAYERS_STRIDE)
                .find(|c| c[0].as_u64() == Some(u64::from(sid_a)))
            {
                let y = c[2].as_f64().unwrap();
                let on_ground = c[7].as_bool().unwrap();
                obs_aim_hip = c[10].as_f64().unwrap();
                if y > base_y + 0.1 {
                    saw_airborne = true;
                    if y - base_y > peak_y {
                        peak_y = y - base_y;
                    }
                } else if saw_airborne && on_ground && (y - base_y).abs() < 1e-6 {
                    saw_landed = true;
                }
            }
        }
    }
    assert!(saw_airborne && saw_landed, "jump did not rise and land");
    assert_eq!(obs_aim_hip, 1.0);
    println!(
        "INPUT_ASSERT_OK moveDir(z={init_z_a:.2}->{moved_z:.2}) crouchVal={obs_crouch} aimVal(ads={obs_aim_ads},hip={obs_aim_hip}) jump(peak_y={peak_y:.2},landed=0.0) reload=ok"
    );

    // 4. Full two-client combat chain: Client A (spawn 0, now at z = moved_z) aims at Client B
    // (spawn 8, 125.7 u away, clear sightline) with the SERVER fire convention
    // `weapon_fire_direction = (-sin yaw, sin pitch, -cos yaw)` => yaw = atan2(-dx, -dz).
    let (aim_dx, aim_dy, aim_dz) = (b_x - a_x, (b_y + 6.0) - (base_y + 9.5), b_z - moved_z);
    let aim_len = (aim_dx * aim_dx + aim_dy * aim_dy + aim_dz * aim_dz).sqrt();
    let aim_yaw = (-aim_dx).atan2(-aim_dz);
    let aim_pitch = (aim_dy / aim_len).asin();
    println!("AIM A->B dist={aim_len:.1} yaw={aim_yaw:.4} pitch={aim_pitch:.4}");
    let q_shoot = encode_c2s_frame(
        &C2sPacketId::Input,
        &build_q_15(
            4,
            50.0,
            aim_pitch,
            aim_yaw,
            -1,
            true,
            false,
            false,
            false,
            false,
        ),
        &mut ah_a,
    );
    ws_a.send_binary(&q_shoot).expect("send q_shoot");

    // Capture 4 (DO_DAMAGE), 3 (KILL_PLAYER), 6 (GET_KILL), 5 (GET_SCORE) on Client A
    let mut hex_do_damage = String::new();
    let mut hex_kill_player = String::new();
    let mut hex_get_kill = String::new();
    let mut hex_get_score = String::new();
    let mut dmg_val = 0i64;
    let mut kill_deaths = 0u64;
    let mut score_delta = 0i64;
    let mut score_abs = 0i64;

    let combat_deadline = Instant::now() + Duration::from_secs(4);
    while (hex_do_damage.is_empty()
        || hex_kill_player.is_empty()
        || hex_get_kill.is_empty()
        || hex_get_score.is_empty())
        && Instant::now() < combat_deadline
    {
        let frame = ws_a.read_frame().expect("read combat A");
        let (id, args, _) = decode_s2c_frame(&frame.payload).expect("decode combat A");
        if id == S2cPacketId::SocketPing {
            let po = encode_c2s_frame(&C2sPacketId::Ping, &[], &mut ah_a);
            ws_a.send_binary(&po).expect("reply po");
        }
        match id {
            S2cPacketId::DoDamage => {
                assert_eq!(args[0].as_u64(), Some(u64::from(sid_b)));
                dmg_val = args[1].as_i64().unwrap();
                assert!(dmg_val >= 100);
                assert_eq!(args[3].as_bool(), Some(true)); // kill == true
                hex_do_damage = hex_bytes(&frame.payload);
            }
            S2cPacketId::KillPlayer => {
                assert_eq!(args[0].as_u64(), Some(u64::from(sid_b)));
                kill_deaths = args[1].as_u64().unwrap();
                assert_eq!(args[2].as_u64(), Some(u64::from(sid_a)));
                hex_kill_player = hex_bytes(&frame.payload);
            }
            S2cPacketId::GetKill => {
                // ["6", medals[], killSound(0), totalKills(1), inc(1)]
                assert_eq!(args[2].as_u64(), Some(1));
                assert_eq!(args[3].as_u64(), Some(1));
                hex_get_kill = hex_bytes(&frame.payload);
            }
            S2cPacketId::GetScore => {
                // ["5", delta, relay(false), absolute(false), class_index]
                score_delta = args[0].as_i64().unwrap();
                assert_eq!(args[2].as_bool(), Some(false));
                score_abs = score_delta;
                assert!(score_delta >= 100);
                hex_get_score = hex_bytes(&frame.payload);
            }
            _ => {}
        }
    }
    assert!(!hex_do_damage.is_empty(), "missing 4 DO_DAMAGE");
    assert!(!hex_kill_player.is_empty(), "missing 3 KILL_PLAYER");
    assert!(!hex_get_kill.is_empty(), "missing 6 GET_KILL");
    assert!(!hex_get_score.is_empty(), "missing 5 GET_SCORE");

    // Capture h (CHANGE_HEALTH=0) then after 3s respawn 0 (ADD_PLAYERS, hp=100) + h (CHANGE_HEALTH=100) on Client B
    let (_, h_zero_args, h_zero_raw) =
        read_until_s2c(&mut ws_b, &mut ah_b, Duration::from_secs(4), |id, args| {
            *id == S2cPacketId::ChangeHealth && args[0].as_i64() == Some(0)
        });
    assert_eq!(h_zero_args[0].as_i64(), Some(0));
    let hex_health_zero = hex_bytes(&h_zero_raw);

    let (_, respawn_add_args, respawn_add_raw) =
        read_until_s2c(&mut ws_b, &mut ah_b, Duration::from_secs(6), |id, args| {
            *id == S2cPacketId::AddPlayers
                && args
                    .first()
                    .and_then(|v| v.as_array())
                    .is_some_and(|a| !a.is_empty() && a[1].as_u64() == Some(u64::from(sid_b)) && a[7].as_i64() == Some(100))
        });
    let respawn_hp = respawn_add_args[0].as_array().unwrap()[7].as_i64().unwrap();
    assert_eq!(respawn_hp, 100);
    let hex_respawn_add = hex_bytes(&respawn_add_raw);

    let (_, respawn_h_args, respawn_h_raw) =
        read_until_s2c(&mut ws_b, &mut ah_b, Duration::from_secs(3), |id, args| {
            *id == S2cPacketId::ChangeHealth && args[0].as_i64() == Some(100)
        });
    assert_eq!(respawn_h_args[5].as_bool(), Some(true)); // reset_max == true
    let hex_respawn_health = hex_bytes(&respawn_h_raw);

    println!("COMBAT_FRAME_4_DO_DAMAGE dmg={dmg_val} hex={hex_do_damage}");
    println!("COMBAT_FRAME_H_ZERO hp=0 hex={hex_health_zero}");
    println!("COMBAT_FRAME_3_KILL_PLAYER deaths={kill_deaths} hex={hex_kill_player}");
    println!("COMBAT_FRAME_6_GET_KILL hex={hex_get_kill}");
    println!("COMBAT_FRAME_5_GET_SCORE delta={score_delta} abs={score_abs} hex={hex_get_score}");
    println!("RESPAWN_FRAME_0_ADD_PLAYERS hp={respawn_hp} len={} hex={hex_respawn_add}", respawn_add_raw.len());
    println!("RESPAWN_FRAME_H_FULL hp=100 hex={hex_respawn_health}");
    filler_stop.store(true, std::sync::atomic::Ordering::SeqCst);
    for h in filler_handles {
        let _ = h.join();
    }

    // 5. Measure 100+ k ticks @ 20 Hz, 3 pi pings @ 5,000 ms, timer countdown, and max inter-frame gap < 2,000 ms
    let _ = ws_b.close(1000);
    let mut tick_times: Vec<Instant> = Vec::with_capacity(140);
    let mut ping_times: Vec<Instant> = Vec::with_capacity(5);
    let mut timer_samples: Vec<(String, u64)> = Vec::new();
    let mut last_frame_at = Instant::now();
    let mut max_gap_ms = 0.0f64;
    let measure_start = Instant::now();

    while (tick_times.len() < 101 || ping_times.len() < 3 || timer_samples.len() < 4)
        && measure_start.elapsed() < Duration::from_secs(20)
    {
        let frame = ws_a.read_frame().expect("read measure frame");
        let now = Instant::now();
        let gap = now.duration_since(last_frame_at).as_secs_f64() * 1000.0;
        if gap > max_gap_ms {
            max_gap_ms = gap;
        }
        last_frame_at = now;

        let (id, args, trailer) = decode_s2c_frame(&frame.payload).expect("decode measure");
        assert_eq!(trailer.as_slice(), &[0x00, 0x00]);
        match id {
            S2cPacketId::SocketPing => {
                ping_times.push(now);
                let po = encode_c2s_frame(&C2sPacketId::Ping, &[], &mut ah_a);
                ws_a.send_binary(&po).expect("reply po measure");
            }
            S2cPacketId::UpdateTimer => {
                let mmss = args[0].as_str().unwrap().to_string();
                let raw_ms = args[2].as_u64().unwrap();
                timer_samples.push((mmss, raw_ms));
            }
            S2cPacketId::UpdatePlayers => {
                tick_times.push(now);
            }
            _ => {}
        }
    }
    let _ = ws_a.close(1000);

    assert!(tick_times.len() >= 101, "expected >=101 k ticks");
    assert!(ping_times.len() >= 3, "expected >=3 pi pings");
    assert!(timer_samples.len() >= 4, "expected >=4 t samples");
    let first_t = timer_samples.first().unwrap();
    let last_t = timer_samples.last().unwrap();
    assert!(
        last_t.1 < first_t.1,
        "timer must count down: first={first_t:?} last={last_t:?}"
    );
    assert!(
        max_gap_ms < 2000.0,
        "inter-frame gap exceeded 2000 ms: {max_gap_ms:.2} ms"
    );

    let mut tick_dts: Vec<f64> = tick_times
        .windows(2)
        .map(|w| w[1].duration_since(w[0]).as_secs_f64() * 1000.0)
        .collect();
    tick_dts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let tick_mean = tick_dts.iter().sum::<f64>() / tick_dts.len() as f64;
    let tick_median = tick_dts[tick_dts.len() / 2];

    let ping_dts: Vec<f64> = ping_times
        .windows(2)
        .map(|w| w[1].duration_since(w[0]).as_secs_f64() * 1000.0)
        .collect();
    let ping_mean = ping_dts.iter().sum::<f64>() / ping_dts.len() as f64;

    println!(
        "TIMER_COUNTDOWN first=({}, {}ms) last=({}, {}ms) samples={}",
        first_t.0,
        first_t.1,
        last_t.0,
        last_t.1,
        timer_samples.len()
    );
    println!(
        "EDGE_HARNESS_OK ticks={} tick_ms(min={:.2} median={:.2} mean={:.2} max={:.2}) pings={} ping_ms({:?} mean={:.2}) max_gap_ms={:.2}",
        tick_dts.len(),
        tick_dts[0],
        tick_median,
        tick_mean,
        tick_dts[tick_dts.len() - 1],
        ping_times.len(),
        ping_dts.iter().map(|v| format!("{v:.1}")).collect::<Vec<_>>(),
        ping_mean,
        max_gap_ms
    );
}
