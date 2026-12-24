//! Real loopback end-to-end tests for `kr-server` using `kr_live`'s real wire codec & WS client.

use kr_live::protocol::{
    decode_s2c_frame, encode_c2s_frame, AhNumState, C2sPacketId, MpValue, S2cPacketId,
    ADD_PLAYERS_STRIDE, SYNC_PLAYER_MIN_FIELDS, UPDATE_PLAYERS_STRIDE,
};
use kr_live::session::http_request;
use kr_live::ws::{WsClient, WsOpcode};
use kr_server::{KrServer, ServerConfig, HEARTBEAT_INTERVAL_MS, S2C_OPCODE_TABLE};
use std::time::{Duration, Instant};

fn read_until<F>(
    ws: &mut WsClient,
    timeout: Duration,
    mut pred: F,
) -> (S2cPacketId, Vec<MpValue>, Vec<u8>)
where
    F: FnMut(&S2cPacketId, &[MpValue]) -> bool,
{
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        let frame = ws.read_frame().expect("read ws frame");
        if frame.opcode == WsOpcode::Binary {
            let (id, args, trailer) = decode_s2c_frame(&frame.payload).expect("decode s2c frame");
            // Verify mandatory 2-byte S2C trailer required by sub_B7FF40 (IDA 0xb7ff40)
            assert_eq!(trailer.len(), 2, "S2C frame must carry 2-byte trailer");
            if pred(&id, &args) {
                return (id, args, trailer);
            }
        }
    }
    panic!("timed out waiting for expected S2C frame");
}

fn has_official_map(index: u32) -> bool {
    let Some(stem) = kr_assets::map_loader::official_map_stem(index) else {
        return false;
    };
    let rel = std::path::Path::new("maps")
        .join("official")
        .join(format!("{stem}.json"));
    if kr_assets::tex_loader::native_assets_dir().join(&rel).is_file() {
        return true;
    }
    if std::env::var_os("KRUNKER_NATIVE_ASSETS_DIR").is_some() {
        return false;
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("assets").join(&rel).is_file()))
        .unwrap_or(false)
}

#[test]
fn matchmaker_rest_contract_matches_captured_beta_format() {
    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let server = KrServer::spawn(ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        public_host: "127.0.0.1".to_string(),
        public_port: 0,
        region: "sss".to_string(),
        tick_rate: 20,
        // The wire-contract tests run against an empty room. The prewarmed lobby with
        // simulated players is a separate behavior covered by `resume_and_login`.
        lobby_bots: 0,
        ..ServerConfig::default()
    })
    .expect("spawn server");

    let base = format!("http://127.0.0.1:{}", server.local_addr.port());

    // 1. GET /generate-token -> <unix_ts>:<16-char-nonce>:<44-char-base64>
    let tok_resp = http_request(
        "GET",
        &format!("{base}/generate-token"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /generate-token");
    assert_eq!(tok_resp.status, 200);
    let raw_tok = tok_resp.body;
    let parts: Vec<&str> = raw_tok.trim().split(':').collect();
    assert_eq!(parts.len(), 3, "token must have 3 colon-separated parts: {raw_tok}");
    assert!(parts[0].parse::<u64>().is_ok(), "part 0 must be unix_ts");
    assert_eq!(parts[1].len(), 16, "part 1 must be 16-char nonce");
    assert_eq!(parts[2].len(), 44, "part 2 must be 44-char base64 sig");

    // 2. GET /ping-list?hostname=beta.krunker.io
    let plist_resp = http_request(
        "GET",
        &format!("{base}/ping-list?hostname=beta.krunker.io"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /ping-list");
    assert_eq!(plist_resp.status, 200);
    let plist_body = plist_resp.body;
    assert!(
        plist_body.contains("\"us-nj\":\"127.0.0.1:"),
        "expected client-recognized region us-nj in ping-list, got: {plist_body}"
    );
    assert!(!plist_body.contains("\"VA\":"));
    assert!(!plist_body.contains("\"sss\""));

    // 3. GET /ping -> "ok"
    let ping_resp = http_request(
        "GET",
        &format!("{base}/ping"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /ping");
    assert_eq!(ping_resp.status, 200);
    assert_eq!(ping_resp.body, "ok");

    // 4. GET /seek-game
    let seek_resp = http_request(
        "GET",
        &format!(
            "{base}/seek-game?hostname=beta.krunker.io&region=sss&autoChangeGame=false&validationToken={}",
            raw_tok.trim()
        ),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /seek-game");
    assert_eq!(seek_resp.status, 200);
    let seek_body = seek_resp.body;
    assert!(seek_body.contains("\"changeReason\":null"));
    assert!(
        seek_body.contains("\"gameId\":\"VA:fyz64\""),
        "expected VA:fyz64 when client sends region=sss, got: {seek_body}"
    );
    assert!(!seek_body.contains("\"SSS:"));
    assert!(seek_body.contains("\"host\":\"127.0.0.1\""));
    assert!(seek_body.contains("\"clientId\":\""));
    assert!(seek_body.contains("\"data\":{\"t\":\"e\"}"));

    // 5. GET /game-list
    let gl_resp = http_request(
        "GET",
        &format!("{base}/game-list?hostname=beta.krunker.io"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /game-list");
    assert_eq!(gl_resp.status, 200);
    let gl_body = gl_resp.body;
    assert!(
        gl_body.contains("[\"VA:fyz64\",\"us-nj\","),
        "expected VA:fyz64 with client region us-nj in game-list, got: {gl_body}"
    );
    assert!(!gl_body.contains("\"SSS:"));
    assert!(gl_body.contains("\"totalPlayerCount\":0"));

    // 6. GET /game-info (existing room -> 5-tuple; legacy SSS: alias -> same room; missing -> 404)
    let gi_resp = http_request(
        "GET",
        &format!("{base}/game-info?game=VA%3Afyz64"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /game-info");
    assert_eq!(gi_resp.status, 200);
    assert!(
        gi_resp.body.starts_with(r#"["VA:fyz64","us-nj",0,8,{"#),
        "expected 5-tuple for VA:fyz64 with client region us-nj, got: {}",
        gi_resp.body
    );
    assert!(gi_resp.body.ends_with("}]"));

    let gi_legacy = http_request(
        "GET",
        &format!("{base}/game-info?game=SSS%3Afyz64"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /game-info legacy");
    assert_eq!(gi_legacy.status, 200);
    assert_eq!(gi_legacy.body, gi_resp.body);

    let gi_mm = http_request(
        "GET",
        &format!("{base}/mm/game-info?game=SSS%3Afyz64"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /mm/game-info legacy");
    assert_eq!(gi_mm.status, 200);
    assert_eq!(gi_mm.body, gi_resp.body);

    let gi_404 = http_request(
        "GET",
        &format!("{base}/game-info?game=VA%3Anope999"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /game-info missing");
    assert_eq!(gi_404.status, 404);
    assert_eq!(gi_404.body, r#"{"error":"not found"}"#);
}

#[test]
fn loopback_handshake_snapshot_input_and_hit_registration() {
    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    assert_eq!(HEARTBEAT_INTERVAL_MS, 5_000);
    // Verify all 125 slots (0x08..=0x84) of kr_services_ingame_sub_863ca0 are present
    for op in 0x08u8..=0x84u8 {
        assert!(
            S2C_OPCODE_TABLE.iter().any(|(code, _, _)| *code == op),
            "missing opcode 0x{op:02x} in S2C_OPCODE_TABLE"
        );
    }

    let server = KrServer::spawn(ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        public_host: "127.0.0.1".to_string(),
        public_port: 0,
        region: "sss".to_string(),
        tick_rate: 20,
        strict_ah_num: true,
        // The wire-contract tests run against an empty room. The prewarmed lobby with
        // simulated players is a separate behavior covered by `resume_and_login`.
        lobby_bots: 0,
        ..ServerConfig::default()
    })
    .expect("spawn server");

    let port = server.local_addr.port();

    // Connect Player 1 (real client handshake URL with gameId, clientKey, at, luau=2)
    let url1 = format!(
        "ws://127.0.0.1:{port}/ws?gameId=SSS:fyz64&clientKey=p1-key&at=jwt-p1&luau=2"
    );
    let mut ws1 = WsClient::connect(&url1, &[]).expect("connect p1");
    let mut ah1 = AhNumState::new();

    // 1. Assert bootstrap: io-init -> load (NO init until client replies C2S load!)
    let (_, io_args, _) = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::IoInit
    });
    assert_eq!(io_args[0].as_str(), Some("p1-key"));

    let _ = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::InitLoad
    });
    // Reply C2S "load" -> triggers init -> ready -> t -> pi -> 0
    let load1 = encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah1);
    ws1.send_binary(&load1).expect("send load1");

    let (_, init_args, _) = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::InitGame
    });
    assert_eq!(init_args.len(), 22);
    assert_eq!(init_args[0].as_u64(), Some(0));
    assert_eq!(init_args[17].as_str(), Some("VA:fyz64"));

    let _ = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::SocketPing
    });
    // Reply with real C2S "po" + ahNum trailer
    let po1 = encode_c2s_frame(&C2sPacketId::Ping, &[], &mut ah1);
    ws1.send_binary(&po1).expect("send po1");

    // 2. Player 1 joins as class 1 (Hunter / Sniper, 100 damage -> 1-shot kill!)
    let en1 = encode_c2s_frame(
        &C2sPacketId::EnterGame,
        &[
            MpValue::Int(1),
            MpValue::Nil,
            MpValue::Bool(false),
            MpValue::Nil,
            MpValue::Str("vida".to_string()),
        ],
        &mut ah1,
    );
    ws1.send_binary(&en1).expect("send en1");

    // Assert ADD_PLAYERS ("0", stride 53) and SYNC_PLAYER ("l", 26+ fields)
    let (_, add1_args, _) = read_until(&mut ws1, Duration::from_secs(3), |id, args| {
        *id == S2cPacketId::AddPlayers
            && args
                .first()
                .and_then(|v| v.as_array())
                .is_some_and(|a| !a.is_empty())
    });
    let add1_list = add1_args[0].as_array().expect("add players flat list");
    assert_eq!(add1_list.len(), ADD_PLAYERS_STRIDE);
    assert_eq!(add1_list[5].as_str(), Some("vida"));

    let (_, sync1_args, _) = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::SyncPlayer
    });
    let sync1_state = sync1_args[0].as_array().expect("sync state array");
    assert!(sync1_state.len() >= SYNC_PLAYER_MIN_FIELDS);
    let initial_z = sync1_state[4].as_f64().unwrap();

    // 3. Input round-trip: move forward (moveDir=1 per krunker_link.c:13, yaw=0.0 -> moves along -Z)
    let inp1 = encode_c2s_frame(
        &C2sPacketId::Input,
        &[MpValue::Array(vec![
            MpValue::Uint(1),     // seq
            MpValue::F64(50.0),   // delta_ms
            MpValue::F64(0.0),    // xDire (pitch)
            MpValue::F64(0.0),    // yDire (yaw)
            MpValue::Int(1),      // moveDir (1 = forward)
            MpValue::Bool(false), // shoot
            MpValue::Bool(false), // scope
            MpValue::Bool(false), // jump
            MpValue::Bool(false), // crouch
            MpValue::Bool(false), // reload
            MpValue::Int(0),      // weaponSwap
        ])],
        &mut ah1,
    );
    ws1.send_binary(&inp1).expect("send inp1");

    let (_, sync_after_move, _) = read_until(&mut ws1, Duration::from_secs(3), |id, args| {
        *id == S2cPacketId::SyncPlayer
            && args
                .first()
                .and_then(|v| v.as_array())
                .and_then(|a| a.first())
                .and_then(|v| v.as_u64())
                == Some(1)
    });
    let moved_z = sync_after_move[0].as_array().unwrap()[4].as_f64().unwrap();
    assert!(
        moved_z < initial_z - 0.3,
        "expected player to move forward along -Z (dt clamped to v10 dltMx=33ms): initial={initial_z}, moved={moved_z}"
    );

    // Also verify UPDATE_PLAYERS ("k", stride 13) arrives from tick loop
    let (_, upd_args, _) = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::UpdatePlayers
    });
    let upd_list = upd_args[0].as_array().expect("update players flat list");
    assert_eq!(upd_list.len() % UPDATE_PLAYERS_STRIDE, 0);
    assert!(!upd_list.is_empty());

    // 4. Connect Player 2 (real official Burg spawns[1] = [94.5, 16.5, -402.0]), then place
    // Player 2 in Player 1's unobstructed -Z sightline on the real y=14.0 spawn deck for hit-reg.
    let url2 = format!(
        "ws://127.0.0.1:{port}/ws?gameId=SSS:fyz64&clientKey=p2-key&at=jwt-p2&luau=2"
    );
    let mut ws2 = WsClient::connect(&url2, &[]).expect("connect p2");
    let mut ah2 = AhNumState::new();
    let _ = read_until(&mut ws2, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::InitLoad
    });
    let load2 = encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah2);
    ws2.send_binary(&load2).expect("send load2");
    let _ = read_until(&mut ws2, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::SocketPing
    });
    let en2 = encode_c2s_frame(
        &C2sPacketId::EnterGame,
        &[
            MpValue::Int(1),
            MpValue::Nil,
            MpValue::Bool(false),
            MpValue::Nil,
            MpValue::Str("target".to_string()),
        ],
        &mut ah2,
    );
    ws2.send_binary(&en2).expect("send en2");
    let (_, sync2_args, _) = read_until(&mut ws2, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::SyncPlayer
    });
    let sync2_state = sync2_args[0].as_array().unwrap();
    assert_eq!(sync2_state[2].as_f64().unwrap(), 94.5);
    assert_eq!(sync2_state[3].as_f64().unwrap(), 16.5);
    assert_eq!(sync2_state[4].as_f64().unwrap(), -402.0);
    {
        let mut mgr = server.rooms.lock().unwrap();
        let room = mgr.rooms.get_mut("VA:fyz64").unwrap();
        assert_eq!(room.world.map_index, 0);
        assert_eq!(room.world.spawns[0], [-84.0, 14.0, 58.0]);
        if let Some(p2) = room.players.iter_mut().find(|p| p.name == "target") {
            p2.x = -84.0;
            p2.y = 14.0;
            p2.z = 28.0;
            p2.ground_y = 14.0;
            p2.state_history.clear();
        }
    }

    // 5. Player 1 aims along -Z (yaw = 0 => weapon_fire_direction(0, 0) = (0, 0, -1)) and shoots!
    let shot1 = encode_c2s_frame(
        &C2sPacketId::Input,
        &[MpValue::Array(vec![
            MpValue::Uint(2),
            MpValue::F64(50.0),
            MpValue::F64(0.0),  // pitch = 0 (eye height 9.5 at y=14 hits target body/head!)
            MpValue::F64(0.0),  // yaw = 0 -> -Z
            MpValue::Int(-1),   // idle
            MpValue::Bool(true), // shoot = true
            MpValue::Bool(false),
            MpValue::Bool(false),
            MpValue::Bool(false),
            MpValue::Bool(false),
            MpValue::Int(0),
        ])],
        &mut ah1,
    );
    ws1.send_binary(&shot1).expect("send shot1");

    // Assert Player 1 receives DO_DAMAGE ("4", argc 6) and KILL_PLAYER ("3", argc 6)
    let (_, dmg_args, _) = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::DoDamage
    });
    assert_eq!(dmg_args.len(), 6);
    assert!(dmg_args[1].as_i64().unwrap() >= 100);
    assert_eq!(dmg_args[3].as_bool(), Some(true)); // lethal kill

    let (_, kill_args, _) = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::KillPlayer
    });
    assert_eq!(kill_args.len(), 6);

    // Assert Player 2 receives CHANGE_HEALTH ("h", argc 6) with health == 0
    let (_, hp_args, _) = read_until(&mut ws2, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::ChangeHealth
    });
    assert_eq!(hp_args.len(), 6);
    assert_eq!(hp_args[0].as_i64(), Some(0));

    let _ = ws1.close(1000);
    let _ = ws2.close(1000);
}

#[test]
fn ready_packet_carries_truthy_arg_exact_bytes() {
    const EXPECTED_READY: &[u8] = &[0x92, 0xa5, 0x72, 0x65, 0x61, 0x64, 0x79, 0x01, 0x00, 0x00];
    let encoded = kr_server::replication::encode_ready();
    assert_eq!(encoded.as_slice(), EXPECTED_READY);
}

#[test]
fn two_kill_score_accumulation_is_additive() {
    use kr_server::replication::{encode_get_score, encode_init_load};
    // Verify init arg[4] is teamScores Array([]) (0x90), NOT Nil
    let init_raw = encode_init_load(0, 0, "Burg", 20, "SSS:fyz64");
    let (_, init_args, _) = decode_s2c_frame(&init_raw).unwrap();
    assert_eq!(init_args[4], MpValue::Array(Vec::new()));

    // Simulate client on_get_score (`krunker_link.c:1203`) across 2 lethal Hunter headshot kills (+150 each)
    let mut client_score = 0i64;
    let f1 = encode_get_score(150, false, 150, 1);
    let f2 = encode_get_score(150, false, 300, 1);
    const EXP_5: &[u8] = &[0x95, 0xa1, b'5', 0xcc, 0x96, 0xc2, 0xc2, 0x01, 0x00, 0x00];
    assert_eq!(f1.as_slice(), EXP_5);
    assert_eq!(f2.as_slice(), EXP_5);
    for raw in [&f1, &f2] {
        let (id, args, _) = decode_s2c_frame(raw).unwrap();
        assert_eq!(id, S2cPacketId::GetScore);
        let delta = args[0].as_i64().unwrap();
        let relay = args[1].as_bool().unwrap();
        let absolute = args[2].as_bool().unwrap();
        assert!(!relay && !absolute);
        client_score = if absolute { delta } else { client_score + delta };
    }
    assert_eq!(client_score, 300, "two 150-pt kills must accumulate to 300");
}

#[test]
fn adaptive_ahnum_learns_0xe1_and_0x02_and_resyncs_on_mismatch() {
    use kr_server::protocol::{
        parse_client_packet_adaptive, AdaptiveAhNumVerifier, AhCheckOutcome, ClientInputDeltaState,
    };

    let mut ds = ClientInputDeltaState::default();

    // 1. Build 10.0.7r1 (step 0xe1): frame 1 = 0e 01, frame 2 = 0c 02, cptR exempt
    let mut v1 = AdaptiveAhNumVerifier::default();
    let e1_f1: &[u8] = &[0x91, 0xa2, b'p', b'o', 0x0e, 0x01];
    let e1_f2: &[u8] = &[0x91, 0xa4, b'l', b'o', b'a', b'd', 0x0c, 0x02];
    let (_, o1) = parse_client_packet_adaptive(e1_f1, &mut v1, &mut ds).unwrap();
    assert_eq!(o1, AhCheckOutcome::Learned(0xe1));
    let (_, o2) = parse_client_packet_adaptive(e1_f2, &mut v1, &mut ds).unwrap();
    assert_eq!(o2, AhCheckOutcome::Valid(0xc2));

    let mut ah = AhNumState::new();
    let cpt = encode_c2s_frame(&C2sPacketId::CaptchaReply, &[MpValue::Str("tok".into())], &mut ah);
    let (_, oc) = parse_client_packet_adaptive(&cpt, &mut v1, &mut ds).unwrap();
    assert_eq!(oc, AhCheckOutcome::Exempt);

    // 2. Build 10.0.11 browser (step 0x02): po -> 00 02, load -> 00 04, mismatch -> 00 08 (rejected, expected stays 0x06)
    let mut v2 = AdaptiveAhNumVerifier::default();
    let b1: &[u8] = &[0x91, 0xa2, b'p', b'o', 0x00, 0x02];
    let b2: &[u8] = &[0x91, 0xa4, b'l', b'o', b'a', b'd', 0x00, 0x04];
    let b_bad: &[u8] = &[0x91, 0xa2, b'p', b'o', 0x00, 0x08];
    assert_eq!(parse_client_packet_adaptive(b1, &mut v2, &mut ds).unwrap().1, AhCheckOutcome::Learned(0x02));
    assert_eq!(parse_client_packet_adaptive(b2, &mut v2, &mut ds).unwrap().1, AhCheckOutcome::Valid(0x04));
    assert_eq!(
        parse_client_packet_adaptive(b_bad, &mut v2, &mut ds).unwrap().1,
        AhCheckOutcome::Mismatch { expected: 0x06, got: 0x08 }
    );
    assert_eq!(v2.consecutive_mismatches, 1);

    // 3. H1: 00 00 on every frame is REJECTED (never exempt, never pins step=0)
    let mut v3 = AdaptiveAhNumVerifier::default();
    let zero: &[u8] = &[0x91, 0xa2, b'p', b'o', 0x00, 0x00];
    assert_eq!(
        parse_client_packet_adaptive(zero, &mut v3, &mut ds).unwrap().1,
        AhCheckOutcome::Mismatch { expected: 0x02, got: 0x00 }
    );
    assert_eq!(v3.learned_step, None);

    // 4. H2: stripped trailer (len 0) on non-cptR is REJECTED
    let stripped: &[u8] = &[0x91, 0xa2, b'p', b'o'];
    assert_eq!(
        parse_client_packet_adaptive(stripped, &mut v3, &mut ds).unwrap().1,
        AhCheckOutcome::Mismatch { expected: 0x00, got: 0x00 }
    );

    // 5. H3: bogus first trailer (0x01 / 0x80) cannot lock a step
    let bogus01: &[u8] = &[0x91, 0xa2, b'p', b'o', 0x00, 0x01];
    assert_eq!(
        parse_client_packet_adaptive(bogus01, &mut v3, &mut ds).unwrap().1,
        AhCheckOutcome::Mismatch { expected: 0x02, got: 0x01 }
    );
    assert_eq!(v3.learned_step, None);
}

#[test]
fn batched_60hz_q_window_persists_held_keys_without_false_f_spam() {
    use kr_server::protocol::{
        parse_client_packet_adaptive, AdaptiveAhNumVerifier, ClientInputDeltaState, ClientPacket,
    };
    use kr_server::Room;

    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let mut room = Room::new("SSS:fyz64", "sss", 20);
    let sid = room.add_client(Some("batch-60hz"));
    room.handle_packet(sid, ClientPacket::Load);
    room.handle_packet(
        sid,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: Some("vida".into()),
        },
    );
    let _ = room.drain_outbound(sid);
    let z0 = room.players[0].z;

    let mut verifier = AdaptiveAhNumVerifier::default();
    let mut delta = ClientInputDeltaState::default();
    let mut ah = AhNumState::new();

    // Window 1: 6 frames @ 60 Hz ("161616161616", dtLen=2), frame 0 presses W (0-4: 1)
    let w1 = encode_c2s_frame(
        &C2sPacketId::Input,
        &[
            MpValue::Uint(0),
            MpValue::Uint(1),
            MpValue::Str("161616161616".into()),
            MpValue::Uint(2),
            MpValue::Array(vec![MpValue::Int(0), MpValue::Int(0)]),
            MpValue::Map(vec![(MpValue::Str("0-4".into()), MpValue::Int(1))]),
        ],
        &mut ah,
    );
    let (pkt1, _) = parse_client_packet_adaptive(&w1, &mut verifier, &mut delta).unwrap();
    room.handle_packet(sid, pkt1);
    let z1 = room.players[0].z;
    assert!(z1 < z0 - 1.0, "expected 6 frames of W movement: z0={z0} z1={z1}");
    let out1 = room.drain_outbound(sid);
    for f in &out1 {
        let (id, args, _) = decode_s2c_frame(f).unwrap();
        assert_ne!(id, S2cPacketId::Unknown("f".into()), "false SYNC_FAILED on window 1");
        if id == S2cPacketId::SyncPlayer {
            assert_eq!(args[0].as_array().unwrap().len(), 27, "expected 27-slot l");
        }
    }

    // Window 2: 6 more frames @ 60 Hz (firstIsn=7), NO changes map (5-arg window, W still held!)
    let w2 = encode_c2s_frame(
        &C2sPacketId::Input,
        &[
            MpValue::Uint(0),
            MpValue::Uint(7),
            MpValue::Str("161616161616".into()),
            MpValue::Uint(2),
            MpValue::Array(vec![MpValue::Int(0), MpValue::Int(0)]),
        ],
        &mut ah,
    );
    let (pkt2, _) = parse_client_packet_adaptive(&w2, &mut verifier, &mut delta).unwrap();
    room.handle_packet(sid, pkt2);
    let z2 = room.players[0].z;
    assert!(z2 < z1 - 2.5, "held W must persist across windows without changes map: z1={z1} z2={z2}");
    let out2 = room.drain_outbound(sid);
    for f in &out2 {
        let (id, _, _) = decode_s2c_frame(f).unwrap();
        assert_ne!(id, S2cPacketId::Unknown("f".into()), "false SYNC_FAILED on window 2");
    }
}

#[test]
fn q_batch_sizes_1_2_6_13_dropped_frame_synctimes_and_oob_field() {
    use kr_server::protocol::{
        unpack_q_window_stateful, ClientInputDeltaState, ClientPacket,
    };
    use kr_server::Room;

    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let mut room = Room::new("SSS:fyz64", "sss", 20);
    let sid = room.add_client(Some("batch-sizes"));
    room.handle_packet(sid, ClientPacket::Load);
    room.handle_packet(
        sid,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: Some("vida".into()),
        },
    );
    // Verify join itself emits 27-slot "l"
    let join_out = room.drain_outbound(sid);
    let join_l = join_out
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).ok()?;
            (id == S2cPacketId::SyncPlayer).then(|| args[0].as_array().unwrap().len())
        })
        .expect("join SYNC_PLAYER");
    assert_eq!(join_l, 27);

    let mut delta = ClientInputDeltaState::default();
    let mut next_isn = 1u32;

    // Test batch sizes 1, 2, 6, 13 sequentially (including dtLen=3 width, array dts, out-of-range 0-99, syncTimes)
    for &n in &[1usize, 2, 6, 13] {
        let dts_arg = if n == 2 {
            // dtLen == 0 array form (mixed widths 8 and 100)
            MpValue::Array(vec![MpValue::Uint(8), MpValue::Uint(100)])
        } else {
            // Equal-width string (width 2: "16" repeated n times)
            MpValue::Str("16".repeat(n))
        };
        let dt_len = if n == 2 { 0 } else { 2 };
        let args = vec![
            MpValue::Uint(0),
            MpValue::Uint(u64::from(next_isn)),
            dts_arg,
            MpValue::Uint(dt_len),
            MpValue::Array(vec![MpValue::Int(0), MpValue::Int(0)]),
            MpValue::Map(vec![
                (MpValue::Str("0-4".into()), MpValue::Int(1)),
                (MpValue::Str("0-99".into()), MpValue::Int(42)), // out-of-range field safely ignored
            ]),
            MpValue::Map(vec![
                (MpValue::Str("0".into()), MpValue::Uint(1_798_015_000_000)),
                (MpValue::Str("0p".into()), MpValue::F64(0.45)),
            ]),
        ];
        let frames = unpack_q_window_stateful(&args, &mut delta);
        assert_eq!(frames.len(), n);
        assert_eq!(frames[0].sync_tim_ms, Some(1_798_015_000_000));
        assert_eq!(frames[0].sync_prg, Some(0.45));
        next_isn += n as u32;
        room.handle_packet(sid, ClientPacket::InputBatch(frames));
        let out = room.drain_outbound(sid);
        for f in &out {
            let (id, _, _) = decode_s2c_frame(f).unwrap();
            assert_ne!(id, S2cPacketId::Unknown("f".into()), "unexpected f on batch size {n}");
        }
    }

    // Dropped-frame gap: skip 2 frames (next_isn + 2) -> emits exactly ONE f(6), then next sequential window emits ZERO f
    let gap_args = vec![
        MpValue::Uint(0),
        MpValue::Uint(u64::from(next_isn + 2)),
        MpValue::Str("1616".into()),
        MpValue::Uint(2),
    ];
    let gap_frames = unpack_q_window_stateful(&gap_args, &mut delta);
    room.handle_packet(sid, ClientPacket::InputBatch(gap_frames));
    let gap_out = room.drain_outbound(sid);
    let f_count = gap_out
        .iter()
        .filter(|f| decode_s2c_frame(f).unwrap().0.wire_name() == "f")
        .count();
    assert_eq!(f_count, 1, "expected 1 f(6) on real dropped-frame gap");

    // Next sequential window after resync: firstIsn = next_isn + 4 -> ZERO f
    let rec_args = vec![
        MpValue::Uint(1),
        MpValue::Uint(u64::from(next_isn + 4)),
        MpValue::Str("16".into()),
        MpValue::Uint(2),
    ];
    let rec_frames = unpack_q_window_stateful(&rec_args, &mut delta);
    assert!(rec_frames[0].resync);
    // Next non-resync window: firstIsn = next_isn + 5 -> ZERO f
    room.handle_packet(sid, ClientPacket::InputBatch(rec_frames));
    let _ = room.drain_outbound(sid);
    let clean_args = vec![
        MpValue::Uint(0),
        MpValue::Uint(u64::from(next_isn + 5)),
        MpValue::Str("16".into()),
        MpValue::Uint(2),
    ];
    let clean_frames = unpack_q_window_stateful(&clean_args, &mut delta);
    room.handle_packet(sid, ClientPacket::InputBatch(clean_frames));
    let clean_out = room.drain_outbound(sid);
    for f in &clean_out {
        assert_ne!(decode_s2c_frame(f).unwrap().0.wire_name(), "f");
    }

    // Exact byte-for-byte hexes from kr-connect/src/wire.rs:307-408 (112 B no-fire 0x97 + 142 B fire 0x98)
    use kr_server::protocol::{parse_client_packet_adaptive, AdaptiveAhNumVerifier, AhCheckOutcome};
    let no_fire_112b: &[u8] = &[
        0x97, 0xa1, 0x71, 0x00, 0x0a, 0xac, 0x31, 0x36, 0x31, 0x36, 0x31, 0x36, 0x31, 0x36, 0x31,
        0x36, 0x31, 0x36, 0x02, 0x92, 0x00, 0x00, 0xde, 0x00, 0x10, 0xa3, 0x30, 0x2d, 0x34, 0x00,
        0xa3, 0x30, 0x2d, 0x35, 0x00, 0xa3, 0x30, 0x2d, 0x36, 0x00, 0xa3, 0x30, 0x2d, 0x37, 0x00,
        0xa3, 0x30, 0x2d, 0x38, 0x00, 0xa3, 0x30, 0x2d, 0x39, 0x00, 0xa4, 0x30, 0x2d, 0x31, 0x30,
        0x00, 0xa4, 0x30, 0x2d, 0x31, 0x31, 0x00, 0xa4, 0x30, 0x2d, 0x31, 0x32, 0x00, 0xa4, 0x30,
        0x2d, 0x31, 0x33, 0x00, 0xa4, 0x30, 0x2d, 0x31, 0x34, 0x00, 0xa3, 0x31, 0x2d, 0x34, 0x01,
        0xa3, 0x32, 0x2d, 0x34, 0x02, 0xa3, 0x33, 0x2d, 0x34, 0x03, 0xa3, 0x34, 0x2d, 0x34, 0x04,
        0xa3, 0x35, 0x2d, 0x34, 0x05, 0x00, 0x02,
    ];
    let fire_142b: &[u8] = &[
        0x98, 0xa1, 0x71, 0x00, 0x0a, 0xac, 0x31, 0x36, 0x31, 0x36, 0x31, 0x36, 0x31, 0x36, 0x31,
        0x36, 0x31, 0x36, 0x02, 0x92, 0x00, 0x00, 0xde, 0x00, 0x12, 0xa3, 0x30, 0x2d, 0x34, 0x00,
        0xa3, 0x30, 0x2d, 0x35, 0x00, 0xa3, 0x30, 0x2d, 0x36, 0x00, 0xa3, 0x30, 0x2d, 0x37, 0x00,
        0xa3, 0x30, 0x2d, 0x38, 0x00, 0xa3, 0x30, 0x2d, 0x39, 0x00, 0xa4, 0x30, 0x2d, 0x31, 0x30,
        0x00, 0xa4, 0x30, 0x2d, 0x31, 0x31, 0x00, 0xa4, 0x30, 0x2d, 0x31, 0x32, 0x00, 0xa4, 0x30,
        0x2d, 0x31, 0x33, 0x00, 0xa4, 0x30, 0x2d, 0x31, 0x34, 0x00, 0xa3, 0x31, 0x2d, 0x34, 0x01,
        0xa3, 0x32, 0x2d, 0x34, 0x02, 0xa3, 0x32, 0x2d, 0x35, 0x01, 0xa3, 0x33, 0x2d, 0x34, 0x03,
        0xa3, 0x33, 0x2d, 0x35, 0x00, 0xa3, 0x34, 0x2d, 0x34, 0x04, 0xa3, 0x35, 0x2d, 0x34, 0x05,
        0x82, 0xa1, 0x32, 0xce, 0x00, 0x01, 0xe2, 0x40, 0xa2, 0x32, 0x70, 0xcb, 0x3f, 0xd0, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04,
    ];
    let mut av = AdaptiveAhNumVerifier::default();
    let mut ds = ClientInputDeltaState::default();
    let (p_nf, o_nf) = parse_client_packet_adaptive(no_fire_112b, &mut av, &mut ds).unwrap();
    assert_eq!(o_nf, AhCheckOutcome::Learned(0x02));
    if let ClientPacket::InputBatch(fs) = p_nf {
        assert_eq!(fs.len(), 6);
        assert_eq!(fs.iter().map(|f| f.move_dir).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4, 5]);
        assert!(fs.iter().all(|f| !f.shoot && f.sync_tim_ms.is_none()));
    } else {
        panic!("expected InputBatch");
    }
    let (p_f, o_f) = parse_client_packet_adaptive(fire_142b, &mut av, &mut ds).unwrap();
    assert_eq!(o_f, AhCheckOutcome::Valid(0x04));
    if let ClientPacket::InputBatch(fs) = p_f {
        assert_eq!(fs.len(), 6);
        assert!(fs[2].shoot);
        assert_eq!(fs[2].sync_tim_ms, Some(123_456));
        assert_eq!(fs[2].sync_prg, Some(0.25));
        assert!(!fs[3].shoot, "explicit key 3-5=0 must clear shoot back to false");
    } else {
        panic!("expected InputBatch");
    }
}

#[test]
fn lag_comp_rewind_with_synctimes_and_fractional_prg() {
    use kr_server::sim::{
        default_weapon_table, resolve_hitscan_at, weapon_fire_direction, PlayerSim, SpatialWorld,
    };

    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let world = SpatialWorld::load_default_burg();
    let weapons = default_weapon_table();
    let sniper = &weapons[0];

    // Target moves along +X on the unobstructed real Burg spawn deck (y=14.0, z=28.0):
    // t=1100 (last_sync) -> x=-94.0, t=1200 (new_sync / servTim, span=100ms) -> x=-74.0, t=1250 -> x=-64.0
    let shooter = PlayerSim::new(1, "shooter".into(), 0, [-84.0, 14.0, 58.0]);
    let mut target = PlayerSim::new(2, "runner".into(), 0, [-94.0, 14.0, 28.0]);
    for (ts, x) in [(1100u64, -94.0), (1200, -74.0), (1250, -64.0)] {
        target.x = x;
        target.record_state(ts);
    }

    let origin = shooter.eye_pos();
    let dir = weapon_fire_direction(0.0, 0.0);
    let players = [shooter, target];

    // Shipped sign (`krunker_link.c:3470-3477`): target_ms = servTim - prg * (new_sync - last_sync)
    let serv_tim = 1200.0;
    let span = 100.0;

    // 1. prg = 0.0 -> target_ms = 1200.0 (exact servTim, x = -74.0)
    assert!((players[1].rewind_pose(serv_tim - 0.0 * span).0 - (-74.0)).abs() < 1e-9);
    // 2. prg = 1.0 -> target_ms = 1100.0 (exact last_sync, x = -94.0)
    assert!((players[1].rewind_pose(serv_tim - 1.0 * span).0 - (-94.0)).abs() < 1e-9);
    // 3. prg = 0.5 -> target_ms = 1150.0 (OLDER position x = -84.0, NOT newer 1250.0 / x = -64.0!)
    let rewind_older = serv_tim - 0.5 * span; // 1150.0 -> x = -84.0
    let wrong_newer = serv_tim + 0.5 * span;  // 1250.0 -> x = -64.0
    assert!((players[1].rewind_pose(rewind_older).0 - (-84.0)).abs() < 1e-9);
    assert!((players[1].rewind_pose(wrong_newer).0 - (-64.0)).abs() < 1e-9);

    // Shooter at x=-84.0 HITS at rewind_older (1150.0 -> x=-84.0) and MISSES at wrong_newer (1250.0 -> x=-64.0)
    let hit = resolve_hitscan_at(1, origin, dir, sniper, &world, &players, Some(rewind_older))
        .expect("shot at x=-84.0 must hit backward-rewound target at servTim - 0.5*span (1150ms, x=-84.0)");
    assert_eq!(hit.target_id, 2);
    assert!(hit.damage >= 100);
    assert!(
        resolve_hitscan_at(1, origin, dir, sniper, &world, &players, Some(wrong_newer)).is_none(),
        "forward-shifted 1250ms (x=-64.0) must miss shooter at x=-84.0"
    );
}

#[test]
fn bighead_adjusted_height_uses_combat_head_scale_2_0() {
    use kr_server::sim::{PlayerSim, COMBAT_HEAD_SCALE};

    assert_eq!(COMBAT_HEAD_SCALE, 2.0);
    let mut p = PlayerSim::new(1, "bighead".into(), 0, [0.0, 0.0, 0.0]);
    // Standard FFA: height=11.0, head_mlt=1.0, mode_head_mlt=1.0 -> 11.0
    assert!((p.adjusted_height() - 11.0).abs() < 1e-9);
    // Bighead spawn head_mlt=2.5: 11.0 - 2.0 + 2.0 * 2.5 = 14.0
    p.head_mlt = 2.5;
    assert!((p.adjusted_height() - 14.0).abs() < 1e-9);
    // Bighead mode_head_mlt=2.0 (effective head_mlt=5.0): 11.0 - 2.0 + 2.0 * 5.0 = 19.0
    p.mode_head_mlt = 2.0;
    assert!((p.adjusted_height() - 19.0).abs() < 1e-9);
    p.record_state(1000);
    assert!((p.rewind_pose(1000.0).3 - 19.0).abs() < 1e-9);
}

#[test]
fn small_5_mrad_aim_in_both_paths_yields_0_005_rad_not_286_deg() {
    use kr_server::protocol::{
        parse_client_packet, parse_client_packet_adaptive, AdaptiveAhNumVerifier,
        ClientInputDeltaState, ClientPacket,
    };
    use kr_server::replication::encode_update_players;
    use kr_server::Room;

    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    // Exact flat frame G sent in live browser sweep: ["q", [1, 50, 5, 5, 1, 0, 0, 0, 0, 0, 0]]
    let mut ah_enc = AhNumState::new();
    let frame = encode_c2s_frame(
        &C2sPacketId::Input,
        &[MpValue::Array(vec![
            MpValue::Uint(1),
            MpValue::Uint(50),
            MpValue::Int(5), // 5 mrad pitch -> 0.005 rad = 0.2864788975654116 deg
            MpValue::Int(5), // 5 mrad yaw   -> 0.005 rad = 0.2864788975654116 deg
            MpValue::Int(1),
            MpValue::Int(0),
            MpValue::Int(0),
            MpValue::Int(0),
            MpValue::Int(0),
            MpValue::Int(0),
            MpValue::Int(0),
        ])],
        &mut ah_enc,
    );

    // Path 1: parse_client_packet (protocol.rs:589+)
    let mut ah_dec = AhNumState::new();
    let p1 = parse_client_packet(&frame, &mut ah_dec, true).unwrap();
    match p1 {
        ClientPacket::Input { x_dire, y_dire, .. } => {
            assert!((x_dire - 0.005).abs() < 1e-12, "path1 pitch={x_dire}");
            assert!((y_dire - 0.005).abs() < 1e-12, "path1 yaw={y_dire}");
        }
        other => panic!("unexpected: {other:?}"),
    }

    // Path 2: parse_client_packet_adaptive -> Room::handle_packet -> "k" UPDATE_PLAYERS
    let mut av = AdaptiveAhNumVerifier::default();
    let mut ds = ClientInputDeltaState::default();
    let (p2, _) = parse_client_packet_adaptive(&frame, &mut av, &mut ds).unwrap();
    let mut room = Room::new("SSS:fyz64", "sss", 20);
    let sid = room.add_client(Some("mrad-check"));
    room.handle_packet(sid, ClientPacket::Load);
    room.handle_packet(
        sid,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: Some("vida".into()),
        },
    );
    room.handle_packet(sid, p2);
    let p = &room.players[0];
    assert!((p.pitch - 0.005).abs() < 1e-6, "stored pitch={}", p.pitch);
    assert!((p.yaw - 0.005).abs() < 1e-6, "stored yaw={}", p.yaw);

    let k_raw = encode_update_players(&[p], 20, 1_798_015_000_000);
    let (_, k_args, _) = decode_s2c_frame(&k_raw).unwrap();
    let flat = k_args[0].as_array().unwrap();
    let expected_deg = 0.005_f64.to_degrees(); // 0.2864788975654116
    assert!((flat[4].as_f64().unwrap() - expected_deg).abs() < 1e-4);
    assert!((flat[5].as_f64().unwrap() - expected_deg).abs() < 1e-4);
}

#[test]
fn error_packet_is_byte_identical_to_captured_ws_frame() {
    const CAPTURED: &[u8] = &[
        0x93, 0xa5, 0x65, 0x72, 0x72, 0x6f, 0x72, 0xb5, 0x43, 0x6f, 0x6e, 0x6e, 0x65, 0x63, 0x74,
        0x69, 0x6f, 0x6e, 0x20, 0x42, 0x61, 0x6e, 0x6e, 0x65, 0x64, 0x20, 0x30, 0x78, 0x33, 0xa6,
        0x30, 0x30, 0x30, 0x30, 0x30, 0x39, 0x00, 0x00,
    ];
    let encoded = kr_server::replication::encode_error("Connection Banned 0x3", "000009");
    assert_eq!(encoded.len(), 38);
    assert_eq!(encoded.as_slice(), CAPTURED);
}

fn to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn dump_raw_join_and_tick_hex_frames() {
    use kr_server::protocol::ClientPacket;
    use kr_server::Room;

    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let mut room = Room::new("SSS:fyz64", "sss", 20);
    let sid = room.add_client(Some("74a7f1b4-74dc-4b75-aaf5-aa6dca0758b9"));
    let bootstrap = room.drain_outbound(sid);
    assert_eq!(bootstrap.len(), 2); // io-init, load (NO init before C2S load!)
    for (i, frame) in bootstrap.iter().enumerate() {
        assert_eq!(&frame[frame.len() - 2..], &[0x00, 0x00]);
        eprintln!("BOOTSTRAP[{i}] ({}B): {}", frame.len(), to_hex(frame));
    }

    room.handle_packet(sid, ClientPacket::Load);
    let post_load = room.drain_outbound(sid);
    assert_eq!(post_load.len(), 5); // init, ready, t, pi, 0 (ADD_PLAYERS)
    for (i, frame) in post_load.iter().enumerate() {
        assert_eq!(&frame[frame.len() - 2..], &[0x00, 0x00]);
        eprintln!("POST_LOAD[{i}] ({}B): {}", frame.len(), to_hex(frame));
    }

    // Late/duplicate C2S load MUST be idempotent (only 0 player list, NO second init!)
    room.handle_packet(sid, ClientPacket::Load);
    let dup_load = room.drain_outbound(sid);
    assert_eq!(dup_load.len(), 1);
    let (dup_id, _, _) = decode_s2c_frame(&dup_load[0]).unwrap();
    assert_eq!(dup_id, S2cPacketId::AddPlayers);

    room.handle_packet(
        sid,
        ClientPacket::EnterGame {
            class_index: 0,
            team: None,
            spectate: false,
            name: Some("vida".to_string()),
        },
    );
    let join_frames = room.drain_outbound(sid);
    assert_eq!(join_frames.len(), 6); // frs, start, 0 (ADD_PLAYERS stride 53), l (SYNC_PLAYER 27), uamo (UPDATE_AMMO), t (UPDATE_TIMER)
    for (i, frame) in join_frames.iter().enumerate() {
        assert_eq!(&frame[frame.len() - 2..], &[0x00, 0x00]);
        eprintln!("JOIN[{i}] ({}B): {}", frame.len(), to_hex(frame));
    }

    room.tick(0.05);
    let tick_frames = room.drain_outbound(sid);
    assert!(!tick_frames.is_empty());
    for (i, frame) in tick_frames.iter().enumerate() {
        assert_eq!(&frame[frame.len() - 2..], &[0x00, 0x00]);
        eprintln!("TICK[{i}] ({}B): {}", frame.len(), to_hex(frame));
    }
}

#[test]
fn round_end_countdown_and_next_round_flow() {
    use kr_server::protocol::ClientPacket;
    use kr_server::scoring::MatchPhase;
    use kr_server::Room;

    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let mut room = Room::new("SSS:fyz64", "sss", 20);
    let sid = room.add_client(Some("round-end-client"));
    room.handle_packet(sid, ClientPacket::Load);
    room.handle_packet(
        sid,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: Some("vida".to_string()),
        },
    );
    let _ = room.drain_outbound(sid);

    // Advance match timer to 0.05s remaining, then tick to 0 -> fires END_GAME ("end") + UPDATE_TIMER ("t", state=1)
    room.scoring.time_left_s = 0.05;
    room.tick(0.1);
    assert_eq!(room.scoring.phase, MatchPhase::Ended);
    let end_frames = room.drain_outbound(sid);
    let mut saw_end = false;
    let mut saw_intermission_t = false;
    for frame in &end_frames {
        let (id, args, trailer) = decode_s2c_frame(frame).unwrap();
        assert_eq!(trailer.as_slice(), &[0x00, 0x00]);
        if id == S2cPacketId::EndGame {
            assert_eq!(args.len(), 8);
            assert_eq!(args[0].as_u64(), Some(0)); // type = 0
            assert_eq!(args[1].as_i64(), Some(1)); // didWin = 1
            eprintln!("ROUND_END_FRAME_END ({}B): {}", frame.len(), to_hex(frame));
            saw_end = true;
        } else if id == S2cPacketId::UpdateTimer && args[1].as_u64() == Some(1) {
            assert_eq!(args[0].as_str(), Some("00:25"));
            assert_eq!(args[2].as_u64(), Some(25_000));
            eprintln!("ROUND_END_FRAME_T1 ({}B): {}", frame.len(), to_hex(frame));
            saw_intermission_t = true;
        }
    }
    assert!(saw_end, "missing END_GAME at t=0");
    assert!(saw_intermission_t, "missing state=1 UPDATE_TIMER at t=0");

    // Finish intermission -> triggers next round init("round-2") + ready + t(04:00, state=0)
    // + ADD_PLAYERS("0") + CHANGE_HEALTH("h") + SYNC_PLAYER("l") + UPDATE_LEADERS("7")
    room.scoring.intermission_left_s = 0.05;
    room.tick(0.1);
    assert_eq!(room.scoring.phase, MatchPhase::Active);
    assert_eq!(room.round_number, 2);
    let next_frames = room.drain_outbound(sid);
    let ids: Vec<S2cPacketId> = next_frames
        .iter()
        .map(|f| decode_s2c_frame(f).unwrap().0)
        .collect();
    assert!(ids.contains(&S2cPacketId::InitGame), "missing next-round init");
    assert!(ids.contains(&S2cPacketId::Ready), "missing next-round ready");
    assert!(ids.contains(&S2cPacketId::UpdateTimer), "missing next-round t");
    assert!(ids.contains(&S2cPacketId::AddPlayers), "missing next-round 0");
    assert!(ids.contains(&S2cPacketId::ChangeHealth), "missing next-round h");
    assert!(ids.contains(&S2cPacketId::SyncPlayer), "missing next-round l");
    assert!(ids.contains(&S2cPacketId::UpdateLeaders), "missing next-round 7");
    let init_round_id = next_frames
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::InitGame).then(|| args[18].as_str().map(str::to_string))
        })
        .flatten();
    assert_eq!(init_round_id.as_deref(), Some("round-2"));
}

#[test]
fn round_lifecycle_end_blocks_combat_per_player_win_no_dead_f_spam_and_clean_restart() {
    use kr_server::protocol::{ClientPacket, UnpackedInputFrame};
    use kr_server::scoring::{MatchPhase, DEFAULT_INTERMISSION_S, DEFAULT_SCORE_LIMIT};
    use kr_server::Room;

    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    assert_eq!(DEFAULT_SCORE_LIMIT, 0, "FFA default matches shipped game.c:41");
    assert_eq!(
        DEFAULT_INTERMISSION_S, 25.0,
        "end timer matches shipped GAME_END_TIMER = 25.0f"
    );

    let mut room = Room::new("SSS:fyz64", "sss", 20);
    let sid_a = room.add_client(Some("loop-a"));
    let sid_b = room.add_client(Some("loop-b"));
    for (sid, name) in [(sid_a, "A"), (sid_b, "B")] {
        room.handle_packet(sid, ClientPacket::Load);
        room.handle_packet(
            sid,
            ClientPacket::EnterGame {
                class_index: 1, // Hunter (Sniper Rifle)
                team: None,
                spectate: false,
                name: Some(name.to_string()),
            },
        );
    }

    // Place A and B in clear line of sight at Burg spawn 0.
    {
        let pa = room.players.iter_mut().find(|p| p.id == sid_a).unwrap();
        pa.x = -84.0;
        pa.y = 14.0;
        pa.z = 58.0;
        pa.ground_y = 14.0;
        pa.on_ground = true;
        pa.fire_cooldown = 0.0;
    }
    {
        let pb = room.players.iter_mut().find(|p| p.id == sid_b).unwrap();
        pb.x = -84.0;
        pb.y = 14.0;
        pb.z = 38.0;
        pb.ground_y = 14.0;
        pb.on_ground = true;
    }
    // Tick 4 seconds in FFA: objective zones must NOT award score in mode 0.
    for _ in 0..80 {
        room.tick(0.05);
    }
    assert_eq!(
        room.players.iter().find(|p| p.id == sid_a).unwrap().score,
        0,
        "FFA mode 0 must not run objective capture scoring"
    );
    let _ = room.drain_outbound(sid_a);
    let _ = room.drain_outbound(sid_b);

    // A shoots B in the head (yaw = 0 looks along -Z from z=58 toward z=38).
    let make_input = |seq: u32, yaw: f64, move_dir: i64, shoot: bool| UnpackedInputFrame {
        resync: false,
        seq,
        delta_ms: 50.0,
        x_dire: 0.0,
        y_dire: yaw,
        move_dir,
        shoot,
        scope: false,
        jump: false,
        crouch: false,
        reload: false,
        scroll: 0,
        weapon_swap: 0,
        slowdown: 0.0,
        reset: 0,
        interact: false,
        sync_tim_ms: None,
        sync_prg: None,
    };
    room.handle_packet(sid_a, ClientPacket::InputBatch(vec![make_input(1, 0.0, -1, true)]));
    room.tick(0.05);
    let a_kill_frames = room.drain_outbound(sid_a);
    let a_ids: Vec<S2cPacketId> = a_kill_frames
        .iter()
        .map(|f| decode_s2c_frame(f).unwrap().0)
        .collect();
    assert!(a_ids.contains(&S2cPacketId::DoDamage));
    assert!(a_ids.contains(&S2cPacketId::GetKill));
    assert!(a_ids.contains(&S2cPacketId::KillPlayer));
    assert!(a_ids.contains(&S2cPacketId::GetScore));
    assert!(a_ids.contains(&S2cPacketId::UpdateLeaders), "missing UPDATE_LEADERS after kill");
    let leaders_payload = a_kill_frames
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::UpdateLeaders).then(|| args[0].clone())
        })
        .unwrap();
    assert_eq!(
        leaders_payload,
        MpValue::Array(vec![
            MpValue::Uint(u64::from(sid_a)),
            // Shipped combat_kill_reward: First Blood (25) + Sniper No Scope (100) + Headshot (50) = 175
            MpValue::Uint(175),
            MpValue::Uint(u64::from(sid_b)),
            MpValue::Uint(0),
        ])
    );

    // Dead B sends 5 sequential "q" frames -> must emit ZERO "f" SYNC_FAILED packets.
    let _ = room.drain_outbound(sid_b);
    for seq in 1..=5 {
        room.handle_packet(sid_b, ClientPacket::InputBatch(vec![make_input(seq, 0.0, -1, false)]));
    }
    let b_dead_frames = room.drain_outbound(sid_b);
    let b_dead_f = b_dead_frames
        .iter()
        .filter(|f| decode_s2c_frame(f).unwrap().0 == S2cPacketId::SyncFailed)
        .count();
    assert_eq!(b_dead_f, 0, "dead player must not receive SYNC_FAILED [6] spam");

    // Respawn B and verify seq=6 proceeds without desync.
    room.tick(3.0);
    let _ = room.drain_outbound(sid_b);
    room.handle_packet(sid_b, ClientPacket::InputBatch(vec![make_input(6, 0.0, -1, false)]));
    let b_respawn_f = room
        .drain_outbound(sid_b)
        .iter()
        .filter(|f| decode_s2c_frame(f).unwrap().0 == S2cPacketId::SyncFailed)
        .count();
    assert_eq!(b_respawn_f, 0, "first input after respawn must not emit SYNC_FAILED");

    // Place B back in front of A and verify a high score does NOT end FFA when score_limit=0.
    {
        let pa = room.players.iter_mut().find(|p| p.id == sid_a).unwrap();
        pa.score = 10_000;
        pa.fire_cooldown = 0.0;
        let pb = room.players.iter_mut().find(|p| p.id == sid_b).unwrap();
        pb.x = -84.0;
        pb.y = 14.0;
        pb.z = 38.0;
        pb.ground_y = 14.0;
        pb.on_ground = true;
    }
    room.tick(0.05);
    assert_eq!(room.scoring.phase, MatchPhase::Active);

    // Expire clock -> A gets didWin=1, B gets didWin=0.
    let _ = room.drain_outbound(sid_a);
    let _ = room.drain_outbound(sid_b);
    room.scoring.time_left_s = 0.02;
    room.tick(0.05);
    assert_eq!(room.scoring.phase, MatchPhase::Ended);
    let a_did_win = room
        .drain_outbound(sid_a)
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::EndGame).then(|| args[1].as_i64())
        })
        .flatten();
    let b_did_win = room
        .drain_outbound(sid_b)
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::EndGame).then(|| args[1].as_i64())
        })
        .flatten();
    assert_eq!(a_did_win, Some(1), "winner must receive didWin=1");
    assert_eq!(b_did_win, Some(0), "loser must receive didWin=0");

    // During post-match end timer, A firing and moving at B must do NOTHING.
    let a_pos_before = {
        let pa = room.players.iter().find(|p| p.id == sid_a).unwrap();
        (pa.x, pa.y, pa.z, pa.score)
    };
    let b_hp_before = room.players.iter().find(|p| p.id == sid_b).unwrap().health;
    room.handle_packet(sid_a, ClientPacket::InputBatch(vec![make_input(2, 0.0, 1, true)]));
    room.tick(0.05);
    let a_post = room.drain_outbound(sid_a);
    assert!(
        !a_post.iter().any(|f| matches!(
            decode_s2c_frame(f).unwrap().0,
            S2cPacketId::DoDamage | S2cPacketId::KillPlayer | S2cPacketId::GetScore
        )),
        "post-match end timer must block damage, kills, and score"
    );
    let pa_after = room.players.iter().find(|p| p.id == sid_a).unwrap();
    let pb_after = room.players.iter().find(|p| p.id == sid_b).unwrap();
    assert_eq!((pa_after.x, pa_after.y, pa_after.z, pa_after.score), a_pos_before);
    assert_eq!(pb_after.health, b_hp_before);

    // Finish 25 s post-match timer -> both A and B get round-2 init, 0, h, l, 7, and clean seq=3 input.
    room.scoring.intermission_left_s = 0.02;
    room.tick(0.05);
    assert_eq!(room.scoring.phase, MatchPhase::Active);
    assert_eq!(room.round_number, 2);
    for sid in [sid_a, sid_b] {
        let frames = room.drain_outbound(sid);
        let ids: Vec<S2cPacketId> = frames
            .iter()
            .map(|f| decode_s2c_frame(f).unwrap().0)
            .collect();
        assert!(ids.contains(&S2cPacketId::InitGame));
        assert!(ids.contains(&S2cPacketId::Ready));
        assert!(ids.contains(&S2cPacketId::UpdateTimer));
        assert!(ids.contains(&S2cPacketId::AddPlayers));
        assert!(ids.contains(&S2cPacketId::ChangeHealth));
        assert!(ids.contains(&S2cPacketId::SyncPlayer));
        assert!(ids.contains(&S2cPacketId::UpdateLeaders));
    }
    room.handle_packet(sid_a, ClientPacket::InputBatch(vec![make_input(3, 0.0, -1, false)]));
    let a_restart_f = room
        .drain_outbound(sid_a)
        .iter()
        .filter(|f| decode_s2c_frame(f).unwrap().0 == S2cPacketId::SyncFailed)
        .count();
    assert_eq!(a_restart_f, 0, "first input after new round must not emit SYNC_FAILED");
}

#[test]
fn wire_byte_exactness_all_s2c_commands() {
    use kr_server::replication::*;
    use kr_server::scoring::{KillRecord, MatchEndSummary, ScoreboardEntry};
    use kr_server::sim::PlayerSim;

    let p = PlayerSim::new(1, "vida".to_string(), 0, [0.0, 0.0, -40.0]);
    let kill = KillRecord {
        killer_id: 1,
        killer_name: "vida".to_string(),
        victim_id: 2,
        victim_name: "Guest_2".to_string(),
        weapon_idx: 0,
        headshot: true,
        killer_score: 150,
        score_delta: 150,
        medals: Vec::new(),
    };
    let summary = MatchEndSummary {
        winner_id: 1,
        winner_name: "vida".to_string(),
        mode_index: 0,
        win_team: 0,
        empty_lobby_override: false,
        scoreboard: vec![ScoreboardEntry {
            player_id: 1,
            name: "vida".to_string(),
            score: 150,
            kills: 1,
            deaths: 0,
        }],
    };

    let cases: Vec<(&str, S2cPacketId, usize, Vec<u8>)> = vec![
        ("io-init", S2cPacketId::IoInit, 1, encode_io_init("sock-1")),
        ("load", S2cPacketId::InitLoad, 0, encode_init_load_signal()),
        ("init", S2cPacketId::InitGame, 22, encode_init_load(0, 0, "Burg", 20, "SSS:fyz64")),
        ("ready", S2cPacketId::Ready, 1, encode_ready()),
        ("frs", S2cPacketId::EnterGame, 0, encode_enter_ack()),
        ("start", S2cPacketId::StartGame, 8, encode_start_game(240, 0, false, 1)),
        ("t", S2cPacketId::UpdateTimer, 3, encode_update_timer(107, 0)),
        ("pi", S2cPacketId::SocketPing, 0, encode_socket_ping()),
        ("0", S2cPacketId::AddPlayers, 1, encode_add_players(&[("sock-1", &p)])),
        ("k", S2cPacketId::UpdatePlayers, 3, encode_update_players(&[&p], 20, 1_798_011_820_000)),
        ("l", S2cPacketId::SyncPlayer, 1, encode_sync_player(&p, 12)),
        ("2", S2cPacketId::RemovePlayer, 1, encode_remove_player(2)),
        ("3", S2cPacketId::KillPlayer, 6, encode_kill_player(&kill, 1)),
        ("4", S2cPacketId::DoDamage, 6, encode_do_damage(2, 150, true, true, false, false)),
        ("5", S2cPacketId::GetScore, 4, encode_get_score(150, false, 150, 1)),
        ("6", S2cPacketId::GetKill, 4, encode_get_kill(2, 1)),
        ("h", S2cPacketId::ChangeHealth, 6, encode_change_health(0, None, 0.0, -40.0, false, false)),
        ("ch", S2cPacketId::AddChat, 5, encode_chat("vida", "gg")),
        ("end", S2cPacketId::EndGame, 8, encode_end_game(&summary)),
        ("error", S2cPacketId::Error, 2, encode_error("Connection Banned 0x3", "000009")),
        ("dc", S2cPacketId::Disconnect, 1, encode_disconnect("bye")),
    ];

    for (tag, expected_id, expected_argc, raw) in &cases {
        // 1. Trailer MUST be 2 zero bytes [0x00, 0x00]
        assert!(raw.len() >= 4);
        assert_eq!(&raw[raw.len() - 2..], &[0x00, 0x00], "{tag}: bad trailer");
        // 2. First byte must be msgpack array header (fixarray 0x90..=0x9f or array16 0xdc)
        assert!(
            (raw[0] >= 0x91 && raw[0] <= 0x9f) || raw[0] == 0xdc,
            "{tag}: expected msgpack array header, got 0x{:02x}",
            raw[0]
        );
        // 3. Tag string immediately follows array header
        let tag_start = if raw[0] == 0xdc { 3 } else { 1 };
        let tag_len = (raw[tag_start] & 0x1f) as usize;
        assert_eq!(
            &raw[tag_start + 1..tag_start + 1 + tag_len],
            tag.as_bytes(),
            "{tag}: wire tag mismatch"
        );
        // 4. Decode through shipped decoder (kr_live) and verify id + exact arity
        let (dec_id, args, trailer) = decode_s2c_frame(raw).expect("decode_s2c_frame");
        assert_eq!(dec_id, *expected_id, "{tag}: decoded id mismatch");
        assert_eq!(args.len(), *expected_argc, "{tag}: argc mismatch");
        assert_eq!(trailer.as_slice(), &[0x00, 0x00]);

        // 5. Verify exact nil vs typed slots on "0" (53) and "l" (26)
        if *tag == "0" {
            let flat = args[0].as_array().unwrap();
            assert_eq!(flat.len(), ADD_PLAYERS_STRIDE);
            assert!(matches!(flat[17], MpValue::Nil), "0[17] customLoadout must be nil");
            assert!(matches!(flat[21], MpValue::Nil), "0[21] propID must be nil");
            assert!(matches!(flat[49], MpValue::Nil), "0[49] reserved must be nil");
            assert_eq!(flat[15].as_i64(), Some(2)); // secIndex
            assert_eq!(flat[28].as_str(), Some("vida")); // alias
            assert_eq!(flat[38].as_f64(), Some(1.0)); // headMlt
        } else if *tag == "3" {
            let death_stats = args[3].as_array().expect("3[3] deathStats must be array");
            assert_eq!(death_stats.len(), 4, "3[3] deathStats must have 4 elements");
            assert_eq!(death_stats[0].as_i64(), Some(kill.weapon_idx));
            assert_eq!(death_stats[1].as_u64(), Some(0));
            assert!(matches!(death_stats[2], MpValue::Nil), "3[3][2] pcStat must be nil");
            let life = death_stats[3].as_array().expect("3[3][3] lifeStats must be array");
            assert_eq!(life.len(), 5, "3[3][3] lifeStats must have 5 elements");
        } else if *tag == "l" {
            let st = args[0].as_array().unwrap();
            assert_eq!(st.len(), SYNC_PLAYER_MIN_FIELDS);
            assert!(matches!(st[23], MpValue::Nil), "l[23] grapple must be nil");
            assert_eq!(st[13].as_u64(), Some(0)); // onWall numeric 0..4
            assert_eq!(st[15].as_f64(), Some(0.0)); // aimVal wire hip=0.0 (ADS=1.0)
        }

        eprintln!("WIRE_HEX[{tag}] ({}B): {}", raw.len(), to_hex(raw));
    }

    // 6. Verify all 15 C2S "q" fields (including scroll, slowdown, reset, interact)
    let mut ah = AhNumState::new();
    let q15 = encode_c2s_frame(
        &C2sPacketId::Input,
        &[MpValue::Array(vec![
            MpValue::Uint(7),
            MpValue::F64(50.0),
            MpValue::F64(0.0),
            MpValue::F64(0.0),
            MpValue::Int(0),
            MpValue::Int(0),
            MpValue::Int(1),
            MpValue::Int(1),
            MpValue::Int(0),
            MpValue::Int(0),
            MpValue::Int(1),    // scroll
            MpValue::Int(0),    // wSwap
            MpValue::F64(0.5),  // slowdown
            MpValue::Int(1),    // reset
            MpValue::Int(1),    // interact
        ])],
        &mut ah,
    );
    let mut srv_ah = AhNumState::new();
    let pkt = kr_server::protocol::parse_client_packet(&q15, &mut srv_ah, true).unwrap();
    match pkt {
        kr_server::protocol::ClientPacket::Input {
            seq,
            scroll,
            slowdown,
            reset,
            interact,
            ..
        } => {
            assert_eq!(seq, 7);
            assert_eq!(scroll, 1);
            assert_eq!(slowdown, 0.5);
            assert_eq!(reset, 1);
            assert!(interact);
        }
        other => panic!("unexpected packet: {other:?}"),
    }

    // 7. Verify sparse changes-map C2S "q" format (`krunker_link.c:3484`, `kr-connect/src/wire.rs:302`):
    // fixarray(7): ["q", resync=0, firstIsn=1, dts="50", dtLen=2, [0, 3142], {"0-4":0, "0-5":1, "0-6":1, "0-7":1, "0-9":1}]
    let q_map_frame = encode_c2s_frame(
        &C2sPacketId::Input,
        &[
            MpValue::Int(0),
            MpValue::Int(1),
            MpValue::Str("50".to_string()),
            MpValue::Int(2),
            MpValue::Array(vec![MpValue::Int(0), MpValue::Int(3142)]),
            MpValue::Map(vec![
                (MpValue::Str("0-4".to_string()), MpValue::Int(0)),
                (MpValue::Str("0-5".to_string()), MpValue::Int(1)),
                (MpValue::Str("0-6".to_string()), MpValue::Int(1)),
                (MpValue::Str("0-7".to_string()), MpValue::Int(1)),
                (MpValue::Str("0-9".to_string()), MpValue::Int(1)),
            ]),
        ],
        &mut ah,
    );
    let pkt_map = kr_server::protocol::parse_client_packet(&q_map_frame, &mut srv_ah, true).unwrap();
    match pkt_map {
        kr_server::protocol::ClientPacket::Input {
            seq,
            delta_ms,
            y_dire,
            move_dir,
            shoot,
            scope,
            jump,
            crouch,
            ..
        } => {
            assert_eq!(seq, 1);
            assert_eq!(delta_ms, 50.0);
            assert!((y_dire - 3.142).abs() < 1e-6);
            assert_eq!(move_dir, 0);
            assert!(shoot && scope && jump && crouch);
        }
        other => panic!("unexpected map packet: {other:?}"),
    }
}

#[test]
fn shipped_format_a_synctimes_rewinds_target_to_older_position() {
    use kr_server::protocol::{
        parse_client_packet_adaptive, AdaptiveAhNumVerifier, ClientInputDeltaState, ClientPacket,
    };
    use kr_server::room::{now_ms, Room};

    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let mut room = Room::new("SSS:syncA", "sss", 20);
    let sid_a = room.add_client(Some("sock-a"));
    let sid_b = room.add_client(Some("sock-b"));
    room.handle_packet(
        sid_a,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: Some("A".to_string()),
        },
    );
    room.handle_packet(
        sid_b,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: Some("B".to_string()),
        },
    );

    // Place shooter A at real Burg spawns[0] (-84, 14, 58) and record B's history moving laterally at z=28, y=14.
    let now = now_ms();
    if let Some(pa) = room.players.iter_mut().find(|p| p.id == sid_a) {
        pa.x = -84.0;
        pa.y = 14.0;
        pa.z = 58.0;
        pa.ground_y = 14.0;
        pa.fire_cooldown = 0.0;
    }
    if let Some(pb) = room.players.iter_mut().find(|p| p.id == sid_b) {
        pb.state_history.clear();
        pb.y = 14.0;
        pb.z = 28.0;
        pb.ground_y = 14.0;
        // t = now - 100 ms: x = -89.0
        pb.x = -89.0;
        pb.record_state(now - 100);
        // t = now - 50 ms: x = -79.0 (midpoint at now - 75 ms is x = -84.0)
        pb.x = -79.0;
        pb.record_state(now - 50);
        // t = now: x = -59.0 (far off-axis)
        pb.x = -59.0;
        pb.record_state(now);
    }

    // 1. Verify BOTH string dts ("50") and numeric dts (50) parse identically in Format A.
    let mut ah = AhNumState::new();
    let mut verifier = AdaptiveAhNumVerifier::default();
    let mut delta = ClientInputDeltaState::default();
    let q_str_dts = encode_c2s_frame(
        &C2sPacketId::Input,
        &[
            MpValue::Int(0),
            MpValue::Int(1),
            MpValue::Str("50".to_string()),
            MpValue::Int(2),
            MpValue::Array(vec![MpValue::Int(0), MpValue::Int(0)]),
            MpValue::Map(vec![
                (MpValue::Str("0-4".to_string()), MpValue::Int(-1)),
                (MpValue::Str("0-5".to_string()), MpValue::Int(1)),
            ]),
        ],
        &mut ah,
    );
    let (pkt_str, _) =
        parse_client_packet_adaptive(&q_str_dts, &mut verifier, &mut delta).unwrap();
    match &pkt_str {
        ClientPacket::InputBatch(frames) => {
            assert_eq!(frames.len(), 1);
            assert_eq!(frames[0].delta_ms, 50.0);
        }
        other => panic!("expected InputBatch, got {other:?}"),
    }
    let initial_hp = room.players.iter().find(|p| p.id == sid_b).unwrap().health;
    // Control (no syncTimes) aimed at yaw=0 -> MISSES B at present x=25.
    room.handle_packet(sid_a, pkt_str);
    assert_eq!(
        room.players.iter().find(|p| p.id == sid_b).unwrap().health,
        initial_hp,
        "control shot without syncTimes must miss B at present x=25"
    );

    // Numeric dts = 50 (instead of "50") with non-zero "0p": 0.5 (0.0..1.0 scale, NOT 50).
    // Rewinds backward: (now - 50) - 0.5 * 50 ms = now - 75 ms -> interpolated x = 0.0 -> HIT!
    if let Some(pa) = room.players.iter_mut().find(|p| p.id == sid_a) {
        pa.fire_cooldown = 0.0;
    }
    let q_num_dts_half = encode_c2s_frame(
        &C2sPacketId::Input,
        &[
            MpValue::Int(0),
            MpValue::Int(2),
            MpValue::Int(50),
            MpValue::Int(2),
            MpValue::Array(vec![MpValue::Int(0), MpValue::Int(0)]),
            MpValue::Map(vec![(MpValue::Str("0-5".to_string()), MpValue::Int(1))]),
            MpValue::Map(vec![
                (MpValue::Str("0".to_string()), MpValue::Uint(now - 50)),
                (MpValue::Str("0p".to_string()), MpValue::F64(0.5)),
            ]),
        ],
        &mut ah,
    );
    let (pkt_half, _) =
        parse_client_packet_adaptive(&q_num_dts_half, &mut verifier, &mut delta).unwrap();
    match &pkt_half {
        ClientPacket::InputBatch(frames) => {
            assert_eq!(frames.len(), 1);
            assert_eq!(frames[0].delta_ms, 50.0, "numeric dts=50 must match string \"50\"");
            assert_eq!(frames[0].sync_tim_ms, Some(now - 50));
            assert_eq!(frames[0].sync_prg, Some(0.5));
        }
        other => panic!("expected InputBatch, got {other:?}"),
    }
    room.handle_packet(sid_a, pkt_half);
    let hp_after_half = room.players.iter().find(|p| p.id == sid_b).unwrap().health;
    assert!(
        hp_after_half < initial_hp,
        "lag-compensated Format A shot with syncTimes {{\"0\": now-50, \"0p\": 0.5}} must rewind halfway to x=0 and hit"
    );

    // 3. Out-of-scale "0p": 50.0 must be clamped to 1.0 (NOT 50x span = 2500 ms -> -500 ms floor):
    //    (now - 50) - clamp(50.0, 0.0, 1.0) * 50 ms = now - 100 ms where B was at x=-5.0 (off-axis from yaw=0 -> MISS).
    if let Some(pa) = room.players.iter_mut().find(|p| p.id == sid_a) {
        pa.fire_cooldown = 0.0;
    }
    let q_oob_prg = encode_c2s_frame(
        &C2sPacketId::Input,
        &[
            MpValue::Int(0),
            MpValue::Int(3),
            MpValue::Array(vec![MpValue::Int(16), MpValue::Int(100)]),
            MpValue::Int(0),
            MpValue::Array(vec![MpValue::Int(0), MpValue::Int(0)]),
            MpValue::Map(vec![(MpValue::Str("0-5".to_string()), MpValue::Int(1))]),
            MpValue::Map(vec![
                (MpValue::Str("0".to_string()), MpValue::Uint(now - 50)),
                (MpValue::Str("0p".to_string()), MpValue::F64(50.0)),
            ]),
        ],
        &mut ah,
    );
    let (pkt_oob, _) =
        parse_client_packet_adaptive(&q_oob_prg, &mut verifier, &mut delta).unwrap();
    match &pkt_oob {
        ClientPacket::InputBatch(frames) => {
            assert_eq!(frames.len(), 2, "dts array with dtLen=0 must unpack 2 frames");
            assert_eq!(frames[0].delta_ms, 16.0);
            assert_eq!(frames[1].delta_ms, 100.0);
            assert_eq!(frames[0].sync_prg, Some(50.0));
        }
        other => panic!("expected InputBatch, got {other:?}"),
    }
    room.handle_packet(sid_a, pkt_oob);
    assert_eq!(
        room.players.iter().find(|p| p.id == sid_b).unwrap().health,
        hp_after_half,
        "out-of-scale \"0p\": 50.0 clamps to 1.0 (t=now-100ms, x=-5.0) and must not hit x=0"
    );
}

#[test]
fn format_b_with_third_element_refused_with_invalid_protocol_000003() {
    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let server = KrServer::spawn(ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        public_host: "127.0.0.1".to_string(),
        public_port: 0,
        region: "sss".to_string(),
        tick_rate: 20,
        strict_ah_num: false,
        // The wire-contract tests run against an empty room. The prewarmed lobby with
        // simulated players is a separate behavior covered by `resume_and_login`.
        lobby_bots: 0,
        ..ServerConfig::default()
    })
    .expect("spawn server");

    let mut ws = WsClient::connect(
        &format!(
            "ws://127.0.0.1:{}/ws?gameId=SSS%3Afyz64&clientKey=fmtb-test&at=tok&luau=2",
            server.local_addr.port()
        ),
        &[],
    )
    .expect("ws connect");

    // Drain initial io-init + load
    let _ = ws.read_frame().expect("io-init");
    let _ = ws.read_frame().expect("load");

    // Send valid load first so ahNum step=0x02 is learned cleanly
    let mut ah = AhNumState::new();
    let load_frame = encode_c2s_frame(&C2sPacketId::Custom("load".to_string()), &[], &mut ah);
    ws.send_binary(&load_frame).expect("send load");

    // Now send G's 3-element Format B frame: ["q", [2, 50, ...], {"0": ..., "0p": 0}] with valid ahNum!
    let bad_fmt_b = encode_c2s_frame(
        &C2sPacketId::Input,
        &[
            MpValue::Array(vec![
                MpValue::Int(2),
                MpValue::Int(50),
                MpValue::Int(0),
                MpValue::Int(2303),
                MpValue::Int(-1),
                MpValue::Int(1),
                MpValue::Int(0),
                MpValue::Int(0),
                MpValue::Int(0),
                MpValue::Int(0),
                MpValue::Int(0),
            ]),
            MpValue::Map(vec![
                (MpValue::Str("0".to_string()), MpValue::Uint(1_798_019_549_516)),
                (MpValue::Str("0p".to_string()), MpValue::Int(0)),
            ]),
        ],
        &mut ah,
    );
    ws.send_binary(&bad_fmt_b).expect("send 3-elem Format B");

    let mut saw_invalid_protocol = false;
    let mut saw_close_1008 = false;
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline && (!saw_invalid_protocol || !saw_close_1008) {
        match ws.read_frame() {
            Ok(frame) if frame.opcode == WsOpcode::Binary => {
                if let Ok((S2cPacketId::Error, args, _)) = decode_s2c_frame(&frame.payload) {
                    if args.first().and_then(|v| v.as_str()) == Some("Invalid Protocol")
                        && args.get(1).and_then(|v| v.as_str()) == Some("000003")
                    {
                        saw_invalid_protocol = true;
                    }
                }
            }
            Ok(frame) if frame.opcode == WsOpcode::Close => {
                if frame.payload.len() >= 2
                    && u16::from_be_bytes([frame.payload[0], frame.payload[1]]) == 1008
                {
                    saw_close_1008 = true;
                }
                break;
            }
            Ok(_) => {}
            Err(e) => {
                if e.to_string().contains("1008") {
                    saw_close_1008 = true;
                }
                break;
            }
        }
    }

    drop(server);
    assert!(
        saw_invalid_protocol,
        "3-element Format B frame must be refused with [\"error\", \"Invalid Protocol\", \"000003\"]"
    );
    assert!(
        saw_close_1008,
        "3-element Format B frame must close with WS 1008"
    );
}

#[test]
fn server_world_loads_real_official_burg_and_matches_physics_semantics() {
    use kr_server::replication::encode_init_load;
    use kr_server::sim::{
        default_weapon_table, proc_inputs_step, step_vertical, PlayerInputStep, PlayerSim,
        SpatialWorld, WorldCollider, CLIMB_HEIGHT, PLAYER_RADIUS, SPATIAL_CELL_SIZE,
    };

    // 1. Canonical radius alignment (shipped krunker.i64 Player+3624 = 2.45) and wall clamp math.
    assert!((PLAYER_RADIUS - 2.45).abs() < 1e-6, "PLAYER_RADIUS={PLAYER_RADIUS}");
    assert_eq!(kr_entity::world_types::PLAYER_RADIUS as f64, PLAYER_RADIUS);
    {
        let floor = WorldCollider {
            x: 0.0,
            y: -1.0,
            z: -100.0,
            half_x: 160.0,
            half_y: 1.0,
            half_z: 100.0,
            ..Default::default()
        };
        let wall = WorldCollider {
            x: 0.0,
            y: 20.0,
            z: -160.0,
            half_x: 160.0,
            half_y: 20.0,
            half_z: 4.0,
            ..Default::default()
        };
        let mut grid = std::collections::HashMap::new();
        for (idx, col) in [&floor, &wall].into_iter().enumerate() {
            let (x0, y0, z0, x1, y1, z1) =
                kr_server::sim::spatial_hash_cell_bounds(col, SPATIAL_CELL_SIZE);
            for gx in x0..=x1 {
                for gy in y0..=y1 {
                    for gz in z0..=z1 {
                        grid.entry((gx, gy, gz)).or_insert_with(Vec::new).push(idx);
                    }
                }
            }
        }
        let clamp_world = SpatialWorld {
            map_index: 0,
            map_name: "ClampCheck".to_string(),
            colliders: vec![floor, wall],
            ramps: Vec::new(),
            grid,
            spawns: vec![[0.0, 0.0, -40.0]],
            spawn_meta: Vec::new(),
            objectives: Vec::new(),
            death_y: -100.0,
        };
        let mut p = PlayerSim::new(1, "clamp".into(), 0, [0.0, 0.0, -40.0]);
        let wt = default_weapon_table();
        let step_fwd = PlayerInputStep {
            forward: 1.0,
            ..Default::default()
        };
        for _ in 0..80 {
            proc_inputs_step(&mut p, &step_fwd, &clamp_world, &wt, 0.05);
        }
        // Inner wall face = -156.0; radius = 2.45 -> collides at z <= -153.55.
        // Real v10 acceleration + exponential decay approaches and clamps cleanly before -153.55.
        assert!(p.z > -153.55 && p.z < -150.0, "got z={}", p.z);
    }

    // 2. Real official Burg loaded via kr_assets::map_loader.
    if !has_official_map(0) || !has_official_map(2) {
        eprintln!(
            "skip: official maps 0/2 (00_burg.json, 02_sandstorm.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let world = SpatialWorld::load_default_burg();
    assert_eq!(world.map_index, 0);
    assert_eq!(world.map_name, "Burg");
    assert_eq!(world.colliders.len(), 327);
    assert_eq!(world.ramps.len(), 19);
    assert_eq!(world.spawns.len(), 9);
    assert_eq!(world.spawns[0], [-84.0, 14.0, 58.0]);
    assert_eq!(world.death_y, -100.0);
    assert_eq!(world.objectives.len(), 4);

    // init[0] encodes real map_index (0 for Burg, 2 for Sandstorm).
    let init0 = encode_init_load(world.map_index, 0, &world.map_name, 20, "SSS:fyz64");
    let (_, args0, _) = decode_s2c_frame(&init0).unwrap();
    assert_eq!(args0[0].as_u64(), Some(0));
    let sand = SpatialWorld::load_official(2).expect("load official sandstorm");
    assert_eq!(sand.map_index, 2);
    assert_eq!(sand.map_name, "Sandstorm");
    assert_eq!(sand.colliders.len(), 290);
    assert_eq!(sand.ramps.len(), 13);
    assert_eq!(sand.spawns[0], [0.0, 13.0, -3.0]);
    let init2 = encode_init_load(sand.map_index, 0, &sand.map_name, 20, "SSS:sand");
    let (_, args2, _) = decode_s2c_frame(&init2).unwrap();
    assert_eq!(args2[0].as_u64(), Some(2));

    // 3. Real elevated floor (y=14.0), jump landing, and idle step_vertical do NOT clamp to 0.0.
    let wt = default_weapon_table();
    let mut p = PlayerSim::new(1, "burg".into(), 0, world.spawns[0]);
    proc_inputs_step(&mut p, &PlayerInputStep::default(), &world, &wt, 0.05);
    assert_eq!(p.y, 14.0);
    assert!(p.on_ground);
    proc_inputs_step(
        &mut p,
        &PlayerInputStep {
            jump: true,
            ..Default::default()
        },
        &world,
        &wt,
        0.05,
    );
    assert!(p.y > 14.0 && !p.on_ground);
    for _ in 0..40 {
        step_vertical(&mut p, &world, 0.05);
    }
    assert!((p.y - 14.0).abs() < 1e-9, "must land back on y=14.0 deck, got {}", p.y);
    assert!(p.on_ground);

    // 4. Walking up real Burg ramp[2] (x[-172..-162], y[11..14], z[-41.5..1.5], +X).
    let mut rp = PlayerSim::new(1, "ramp".into(), 0, [-171.0, 11.3, -20.0]);
    for _ in 0..5 {
        proc_inputs_step(
            &mut rp,
            &PlayerInputStep {
                right: 1.0,
                ..Default::default()
            },
            &world,
            &wt,
            0.05,
        );
    }
    assert!(rp.x > -165.0 && rp.y > 12.5, "expected ramp climb, got ({}, {})", rp.x, rp.y);
    assert!(rp.y <= 14.0 + 1e-6);

    // 5. Axis-separated slide along wall, step-up <= CLIMB_HEIGHT (3.0), ceiling clamp, and kill plane.
    assert_eq!(CLIMB_HEIGHT, 3.0);
    let mut fp = PlayerSim::new(1, "fall".into(), 0, [5000.0, -98.0, 5000.0]);
    fp.on_ground = false;
    fp.vel_y = -100.0;
    let fell = step_vertical(&mut fp, &world, 0.05);
    assert!(fell, "step_vertical must report crossing death_y instead of silently teleporting");
    assert!(fp.y <= world.death_y);
    assert_eq!(fp.x, 5000.0);

    // Slide test on Sandstorm box[0] with wall along -Z: diagonal input slides along +X.
    let mut sp = PlayerSim::new(1, "slide".into(), 0, sand.spawns[0]);
    for _ in 0..30 {
        proc_inputs_step(
            &mut sp,
            &PlayerInputStep {
                forward: 1.0,
                right: 1.0,
                ..Default::default()
            },
            &sand,
            &wt,
            0.05,
        );
    }
    assert!(sp.x > 10.0, "diagonal push into -Z wall must still slide +X: x={} z={}", sp.x, sp.z);

    // 6. Yaw wrap matches player_wrap_yaw (`KrunkNative/shared/src/player.c:2225-2228`):
    //    keeps dividend sign, wraps into (-2pi, 2pi), non-finite -> 0.0.
    use kr_server::replication::encode_update_players;
    use kr_server::sim::wrap_yaw;
    assert_eq!(wrap_yaw(f64::NAN), 0.0);
    assert_eq!(wrap_yaw(f64::INFINITY), 0.0);
    assert_eq!(wrap_yaw(f64::NEG_INFINITY), 0.0);
    let mut yp = PlayerSim::new(1, "yaw".into(), 0, world.spawns[0]);
    proc_inputs_step(
        &mut yp,
        &PlayerInputStep {
            yaw: 7.0,
            ..Default::default()
        },
        &world,
        &wt,
        0.05,
    );
    let (_, k7_args, _) = decode_s2c_frame(&encode_update_players(&[&yp], 20, 1000)).unwrap();
    let deg7 = k7_args[0].as_array().unwrap()[4].as_f64().unwrap();
    assert!((deg7 - 41.07047).abs() < 1e-3, "yaw 7000 mrad -> {deg7}, expected 41.07047");

    proc_inputs_step(
        &mut yp,
        &PlayerInputStep {
            yaw: 12.0,
            ..Default::default()
        },
        &world,
        &wt,
        0.05,
    );
    let (_, k12_args, _) = decode_s2c_frame(&encode_update_players(&[&yp], 20, 1050)).unwrap();
    let deg12 = k12_args[0].as_array().unwrap()[4].as_f64().unwrap();
    assert!((deg12 - 327.5494).abs() < 1e-3, "yaw 12000 mrad -> {deg12}, expected 327.5494");

    proc_inputs_step(
        &mut yp,
        &PlayerInputStep {
            yaw: -7.0,
            ..Default::default()
        },
        &world,
        &wt,
        0.05,
    );
    assert!((yp.yaw.to_degrees() - (-41.07047)).abs() < 1e-3, "yaw -7000 mrad -> {}", yp.yaw.to_degrees());
}

#[test]
fn fire_direction_matches_shipped_sincos_yaw_plus_pi() {
    use kr_server::sim::weapon_fire_direction;
    use std::f64::consts::{FRAC_PI_2, PI};

    // Expected unit vectors from shipped 0x1002680 (0x1005c48..0x1005d5d):
    // (-sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch)).
    let cases: [(f64, f64, [f64; 3]); 10] = [
        (0.0, 0.0, [0.0, 0.0, -1.0]),
        (FRAC_PI_2, 0.0, [-1.0, 0.0, 0.0]),
        (PI, 0.0, [0.0, 0.0, 1.0]),
        (-FRAC_PI_2, 0.0, [1.0, 0.0, 0.0]),
        (PI, 0.0, [0.0, 0.0, 1.0]),
        (0.0, -FRAC_PI_2, [0.0, -1.0, 0.0]),
        (FRAC_PI_2, -FRAC_PI_2, [0.0, -1.0, 0.0]),
        (PI, -FRAC_PI_2, [0.0, -1.0, 0.0]),
        (-FRAC_PI_2, -FRAC_PI_2, [0.0, -1.0, 0.0]),
        (PI, -FRAC_PI_2, [0.0, -1.0, 0.0]),
    ];

    for (yaw, pitch, exp) in cases {
        let got = weapon_fire_direction(yaw, pitch);
        assert!(
            (got[0] - exp[0]).abs() < 1e-12
                && (got[1] - exp[1]).abs() < 1e-12
                && (got[2] - exp[2]).abs() < 1e-12,
            "weapon_fire_direction({yaw}, {pitch}) = {got:?}, expected {exp:?}"
        );
    }
}

#[test]
fn movement_direction_matches_shipped_default_mov_and_fire() {
    use kr_server::sim::{
        class_speed_mlt, default_weapon_table, proc_inputs_step, weapon_fire_direction,
        PlayerInputStep, PlayerSim, SpatialWorld, GROUND_ACCEL, GROUND_DECEL,
    };
    use std::collections::HashMap;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    // Unobstructed world so velocity reflects the pure Default.mov horizontal basis.
    let world = SpatialWorld {
        map_index: 0,
        map_name: "empty".into(),
        colliders: Vec::new(),
        ramps: Vec::new(),
        grid: HashMap::new(),
        spawns: vec![[0.0, 0.0, 0.0]],
        spawn_meta: Vec::new(),
        objectives: Vec::new(),
        death_y: -100.0,
    };
    let wt = default_weapon_table();
    let dt = 0.05;
    let expected_step_vel = GROUND_ACCEL * class_speed_mlt(0) * dt * GROUND_DECEL.powf(dt * 1000.0);

    for yaw in [
        0.0,
        FRAC_PI_4,
        FRAC_PI_2,
        3.0 * FRAC_PI_4,
        PI,
        -FRAC_PI_4,
        -FRAC_PI_2,
        -3.0 * FRAC_PI_4,
    ] {
        let mut p = PlayerSim::new(1, "mover".into(), 0, [0.0, 0.0, 0.0]);
        proc_inputs_step(
            &mut p,
            &PlayerInputStep {
                forward: 1.0,
                yaw: yaw as f32,
                ..Default::default()
            },
            &world,
            &wt,
            dt,
        );
        let fire = weapon_fire_direction(p.yaw, 0.0);
        assert!(
            (p.vel_x - fire[0] * expected_step_vel).abs() < 1e-5
                && (p.vel_z - fire[2] * expected_step_vel).abs() < 1e-5,
            "yaw={yaw}: forward vel=({}, {}) vs fire*speed=({}, {})",
            p.vel_x,
            p.vel_z,
            fire[0] * expected_step_vel,
            fire[2] * expected_step_vel
        );

        let mut pr = PlayerSim::new(1, "mover_right".into(), 0, [0.0, 0.0, 0.0]);
        proc_inputs_step(
            &mut pr,
            &PlayerInputStep {
                right: 1.0,
                yaw: yaw as f32,
                ..Default::default()
            },
            &world,
            &wt,
            dt,
        );
        let (sy, cy) = pr.yaw.sin_cos();
        assert!(
            (pr.vel_x - cy * expected_step_vel).abs() < 1e-5
                && (pr.vel_z - (-sy) * expected_step_vel).abs() < 1e-5,
            "yaw={yaw}: right vel=({}, {}) expected ({}, {})",
            pr.vel_x,
            pr.vel_z,
            cy * expected_step_vel,
            -sy * expected_step_vel
        );
    }
}

#[test]
fn hitscan_straight_ahead_hits_target() {
    use kr_server::sim::{
        default_weapon_table, resolve_hitscan, weapon_fire_direction, PlayerSim, SpatialWorld,
    };
    use std::collections::HashMap;
    use std::f64::consts::FRAC_PI_2;

    let world = SpatialWorld {
        map_index: 0,
        map_name: "empty".into(),
        colliders: Vec::new(),
        ramps: Vec::new(),
        grid: HashMap::new(),
        spawns: vec![[0.0, 0.0, 0.0]],
        spawn_meta: Vec::new(),
        objectives: Vec::new(),
        death_y: -100.0,
    };
    let wt = default_weapon_table();
    let sniper = &wt[0];

    // Straight ahead at yaw=0, pitch=0 is -Z: target at (0, 0, -50) must be hit.
    let shooter = PlayerSim::new(1, "shooter".into(), 0, [0.0, 0.0, 0.0]);
    let target_neg_z = PlayerSim::new(2, "target_neg_z".into(), 0, [0.0, 0.0, -50.0]);
    let dir0 = weapon_fire_direction(0.0, 0.0);
    let hit0 = resolve_hitscan(1, shooter.eye_pos(), dir0, sniper, &world, &[shooter.clone(), target_neg_z])
        .expect("shot at yaw=0, pitch=0 must hit target straight ahead on -Z");
    assert_eq!(hit0.target_id, 2);
    assert!(hit0.damage >= 100);

    // At yaw=+PI/2, pitch=0, fire goes along -X: target at (-50, 0, 0) hits, target at (+50, 0, 0) misses.
    let target_neg_x = PlayerSim::new(3, "target_neg_x".into(), 0, [-50.0, 0.0, 0.0]);
    let target_pos_x = PlayerSim::new(4, "target_pos_x".into(), 0, [50.0, 0.0, 0.0]);
    let dir_left = weapon_fire_direction(FRAC_PI_2, 0.0);
    let hit_left = resolve_hitscan(
        1,
        shooter.eye_pos(),
        dir_left,
        sniper,
        &world,
        &[shooter.clone(), target_neg_x, target_pos_x],
    )
    .expect("shot at yaw=+PI/2, pitch=0 must hit target at -X, not +X");
    assert_eq!(hit_left.target_id, 3);
}

#[test]
fn sandbox_seek_game_and_sbxh_handshake_enters_game() {
    if !has_official_map(0) {
        eprintln!(
            "skip: official map 0 (00_burg.json) missing under {}",
            kr_assets::tex_loader::native_assets_dir().display()
        );
        return;
    }
    let server = KrServer::spawn(ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        public_host: "127.0.0.1".to_string(),
        public_port: 0,
        region: "sss".to_string(),
        tick_rate: 20,
        lobby_bots: 0,
        ..ServerConfig::default()
    })
    .expect("spawn kr-server");
    let port = server.local_addr.port();

    // 1. GET /seek-game?sandbox=1 allocates a dedicated SBX: room
    let seek_resp = http_request(
        "GET",
        &format!("http://127.0.0.1:{port}/seek-game?sandbox=1&hostname=rust.krunk.io"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /seek-game?sandbox=1");
    assert_eq!(seek_resp.status, 200, "seek-game?sandbox=1 failed: {}", seek_resp.body);
    let marker = "\"gameId\":\"";
    let start = seek_resp
        .body
        .find(marker)
        .expect("gameId in seek response")
        + marker.len();
    let end = seek_resp.body[start..]
        .find('"')
        .expect("closing quote for gameId")
        + start;
    let game_id = &seek_resp.body[start..end];
    assert!(
        game_id.starts_with("SBX:"),
        "expected SBX: room for ?sandbox, got {game_id}"
    );

    // 2. Connect WS -> receive io-init + load -> send C2S ["sbxh", {}] (no C2S "load")
    let url = format!("ws://127.0.0.1:{port}/ws?gameId={game_id}&clientKey=sbx-key&luau=2");
    let mut ws = WsClient::connect(&url, &[]).expect("connect sandbox ws");
    let (_, io_args, _) = read_until(&mut ws, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::IoInit
    });
    let sock_id = io_args[0].as_str().expect("socket id").to_string();
    let _ = read_until(&mut ws, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::InitLoad
    });

    let mut ah = AhNumState::new();
    let sbxh = encode_c2s_frame(
        &C2sPacketId::Custom("sbxh".to_string()),
        &[MpValue::Map(Vec::new())],
        &mut ah,
    );
    ws.send_binary(&sbxh).expect("send sbxh");

    // 3. Server must reply with S2C init (host_id == sock_id, is_official == false) + ready
    let (_, init_args, _) = read_until(&mut ws, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::InitGame
    });
    assert_eq!(init_args[5].as_str(), Some(sock_id.as_str()));
    assert_eq!(init_args[14].as_bool(), Some(false));
    let (_, ready_args, _) = read_until(&mut ws, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::Ready
    });
    assert_eq!(ready_args[0].as_u64(), Some(1));

    // 4. EnterGame succeeds and emits START_GAME
    let en = encode_c2s_frame(
        &C2sPacketId::EnterGame,
        &[
            MpValue::Int(0),
            MpValue::Nil,
            MpValue::Bool(false),
            MpValue::Nil,
            MpValue::Str("sandboxer".into()),
        ],
        &mut ah,
    );
    ws.send_binary(&en).expect("send en");
    let _ = read_until(&mut ws, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::StartGame
    });
}

#[test]
fn seek_game_honors_game_and_game_id_query_params() {
    let server = KrServer::spawn(ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        public_host: "127.0.0.1".to_string(),
        public_port: 0,
        region: "sss".to_string(),
        tick_rate: 20,
        lobby_bots: 0,
        ..ServerConfig::default()
    })
    .expect("spawn kr-server");
    let port = server.local_addr.port();

    // v10.0.3 matchmakerSeek sends `?game=<id>` instead of `?gameId=<id>`.
    let game_resp = http_request(
        "GET",
        &format!("http://127.0.0.1:{port}/seek-game?hostname=rust.krunk.io&region=us-nj&autoChangeGame=false&game=VA%3Afyz64-m3"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /seek-game?game=");
    assert_eq!(game_resp.status, 200);
    assert!(
        game_resp.body.contains(r#""gameId":"VA:fyz64-m3""#),
        "expected seek-game to honor game=, got: {}",
        game_resp.body
    );

    let game_id_resp = http_request(
        "GET",
        &format!("http://127.0.0.1:{port}/seek-game?hostname=rust.krunk.io&region=us-nj&autoChangeGame=false&gameId=VA%3Acustom9"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /seek-game?gameId=");
    assert_eq!(game_id_resp.status, 200);
    assert!(
        game_id_resp.body.contains(r#""gameId":"VA:custom9""#),
        "expected seek-game to keep honoring gameId=, got: {}",
        game_id_resp.body
    );
}

#[test]
fn sandbox_seek_routes_coordinator_to_staging_and_hides_from_game_list() {
    let server = KrServer::spawn(ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        public_host: "coordinator.krunk.io".to_string(),
        public_port: 443,
        region: "VA".to_string(),
        tick_rate: 20,
        lobby_bots: 0,
        ..ServerConfig::default()
    })
    .expect("spawn kr-server");
    let port = server.local_addr.port();

    let pub_resp = http_request(
        "GET",
        &format!("http://127.0.0.1:{port}/seek-game?hostname=rust.krunk.io"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /seek-game public");
    assert_eq!(pub_resp.status, 200);
    assert!(
        pub_resp.body.contains(r#""host":"coordinator.krunk.io""#),
        "public seek should keep coordinator.krunk.io, got: {}",
        pub_resp.body
    );

    let sbx_resp = http_request(
        "GET",
        &format!("http://127.0.0.1:{port}/seek-game?sandbox=true&hostname=rust.krunk.io"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /seek-game?sandbox=true");
    assert_eq!(sbx_resp.status, 200);
    assert!(
        sbx_resp.body.contains(r#""gameId":"SBX:"#),
        "expected SBX: room, got: {}",
        sbx_resp.body
    );
    assert!(
        sbx_resp.body.contains(r#""host":"staging.krunk.io""#),
        "sandbox seek on coordinator.krunk.io must route WS to staging.krunk.io (kr-server:8084), got: {}",
        sbx_resp.body
    );

    let list_resp = http_request(
        "GET",
        &format!("http://127.0.0.1:{port}/game-list"),
        &[],
        None,
        Duration::from_secs(3),
    )
    .expect("GET /game-list");
    assert_eq!(list_resp.status, 200);
    assert!(
        !list_resp.body.contains("SBX:"),
        "private SBX: room must not leak into /game-list: {}",
        list_resp.body
    );
}
