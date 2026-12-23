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

#[test]
fn matchmaker_rest_contract_matches_captured_beta_format() {
    let server = KrServer::spawn(ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        public_host: "127.0.0.1".to_string(),
        public_port: 0,
        region: "sss".to_string(),
        tick_rate: 20,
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
    assert!(plist_body.contains("\"sss\":\"127.0.0.1:"));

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
    assert!(seek_body.contains("\"gameId\":\"SSS:fyz64\""));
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
    assert!(gl_body.contains("\"SSS:fyz64\""));
    assert!(gl_body.contains("\"totalPlayerCount\":0"));
}

#[test]
fn loopback_handshake_snapshot_input_and_hit_registration() {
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
    assert_eq!(init_args[17].as_str(), Some("SSS:fyz64"));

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

    // 3. Input round-trip: move forward (moveDir=0, yaw=0.0 -> moves along -Z)
    let inp1 = encode_c2s_frame(
        &C2sPacketId::Input,
        &[MpValue::Array(vec![
            MpValue::Uint(1),     // seq
            MpValue::F64(50.0),   // delta_ms
            MpValue::F64(0.0),    // xDire (pitch)
            MpValue::F64(0.0),    // yDire (yaw)
            MpValue::Int(0),      // moveDir (forward)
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
        moved_z < initial_z - 1.0,
        "expected player to move forward along -Z: initial={initial_z}, moved={moved_z}"
    );

    // Also verify UPDATE_PLAYERS ("k", stride 13) arrives from tick loop
    let (_, upd_args, _) = read_until(&mut ws1, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::UpdatePlayers
    });
    let upd_list = upd_args[0].as_array().expect("update players flat list");
    assert_eq!(upd_list.len() % UPDATE_PLAYERS_STRIDE, 0);
    assert!(!upd_list.is_empty());

    // 4. Connect Player 2 (spawns at [0.0, 0.0, 20.0], directly in +Z from Player 1 at [0.0, 0.0, ~-43.25])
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
    let _ = read_until(&mut ws2, Duration::from_secs(3), |id, _| {
        *id == S2cPacketId::SyncPlayer
    });

    // 5. Player 1 aims along +Z (yaw = PI => weapon_fire_direction(PI, 0) = (0, 0, +1)) and shoots!
    let shot1 = encode_c2s_frame(
        &C2sPacketId::Input,
        &[MpValue::Array(vec![
            MpValue::Uint(2),
            MpValue::F64(50.0),
            MpValue::F64(0.0),                  // pitch = 0 (eye height 9.5 hits target body/head!)
            MpValue::F64(std::f64::consts::PI), // yaw = PI -> +Z
            MpValue::Int(-1),                   // idle
            MpValue::Bool(true),                // shoot = true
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
    assert_eq!(join_frames.len(), 5); // frs, start, 0 (ADD_PLAYERS stride 53), l (SYNC_PLAYER 26), t (UPDATE_TIMER)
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
            assert_eq!(args.len(), 4);
            assert_eq!(args[0].as_u64(), Some(0)); // type = 0
            assert_eq!(args[1].as_i64(), Some(1)); // didWin = 1
            eprintln!("ROUND_END_FRAME_END ({}B): {}", frame.len(), to_hex(frame));
            saw_end = true;
        } else if id == S2cPacketId::UpdateTimer && args[1].as_u64() == Some(1) {
            assert_eq!(args[0].as_str(), Some("00:10"));
            assert_eq!(args[2].as_u64(), Some(10_000));
            eprintln!("ROUND_END_FRAME_T1 ({}B): {}", frame.len(), to_hex(frame));
            saw_intermission_t = true;
        }
    }
    assert!(saw_end, "missing END_GAME at t=0");
    assert!(saw_intermission_t, "missing state=1 UPDATE_TIMER at t=0");

    // Finish intermission -> triggers next round init + ready + t(04:00, state=0)
    room.scoring.intermission_left_s = 0.05;
    room.tick(0.1);
    assert_eq!(room.scoring.phase, MatchPhase::Active);
    let next_frames = room.drain_outbound(sid);
    let ids: Vec<S2cPacketId> = next_frames
        .iter()
        .map(|f| decode_s2c_frame(f).unwrap().0)
        .collect();
    assert!(ids.contains(&S2cPacketId::InitGame), "missing next-round init");
    assert!(ids.contains(&S2cPacketId::Ready), "missing next-round ready");
    assert!(ids.contains(&S2cPacketId::UpdateTimer), "missing next-round t");
}
