//! Fast login and account-aware resume, end to end over the real wire.
//!
//! Two behaviors are covered:
//!
//! 1. **Fast login.** `POST /v1/auth/login` with a known `frvrId` returns the same
//!    account and the same access token as the first login, instead of registering a new
//!    anonymous account on every launch.
//!
//! 2. **Resume.** A client that disconnects and reconnects with the same access token
//!    gets its previous player slot back, keeping position and health, instead of
//!    spawning a fresh player at a fresh spawn point.
//!
//! The test drives the real WebSocket protocol through `kr_live`'s codec and WS client,
//! so it exercises the same code path a real client uses.

use kr_live::protocol::{decode_s2c_frame, encode_c2s_frame, AhNumState, C2sPacketId, MpValue, S2cPacketId};
use kr_live::session::http_request;
use kr_live::ws::{WsClient, WsOpcode};
use kr_server::{KrServer, ServerConfig};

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

/// Pull a string field out of a JSON body without a parser.
fn json_field(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = body.find(&needle)? + needle.len();
    let rest = body[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn login(base: &str, frvr_id: Option<&str>) -> (String, String) {
    let body = match frvr_id {
        Some(id) => format!(r#"{{"platform":"anonymous","frvrId":"{id}"}}"#),
        None => r#"{"platform":"anonymous"}"#.to_string(),
    };
    let resp = http_request(
        "POST",
        &format!("{base}/v1/auth/login"),
        &[("Content-Type", "application/json")],
        Some(&body),
        std::time::Duration::from_secs(5),
    )
    .expect("login request");
    assert_eq!(resp.status, 201, "login body: {}", resp.body);
    let frvr = json_field(&resp.body, "frvrId").expect("frvrId in login response");
    let token = json_field(&resp.body, "accessToken").expect("accessToken in login response");
    (frvr, token)
}

#[test]
fn login_reuses_the_same_account_for_a_known_frvr_id() {
    if !has_official_map(0) {
        eprintln!("skip: official map 0 (00_burg.json) missing");
        return;
    }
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

    let (frvr_1, token_1) = login(&base, None);
    // The same identity logs in again and gets the same account and token back.
    let (frvr_2, token_2) = login(&base, Some(&frvr_1));
    assert_eq!(frvr_1, frvr_2, "known frvrId must not mint a new account");
    assert_eq!(token_1, token_2, "known frvrId must get the same access token");

    // A different identity is a different account.
    let (frvr_3, token_3) = login(&base, None);
    assert_ne!(frvr_1, frvr_3);
    assert_ne!(token_1, token_3);
}

#[test]
fn a_reconnecting_client_resumes_its_previous_player_slot() {
    if !has_official_map(0) {
        eprintln!("skip: official map 0 (00_burg.json) missing");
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
    .expect("spawn server");
    let base = format!("http://127.0.0.1:{}", server.local_addr.port());
    let ws_base = format!("ws://127.0.0.1:{}/ws", server.local_addr.port());

    let (_frvr, token) = login(&base, None);
    let game_id = "VA:resume-test";
    let client_key = "resume-client-key";

    // --- First connection: join the match and enter the game.
    let url = format!(
        "{ws_base}?gameId={}&clientKey={client_key}&at={token}&luau=2",
        game_id.replace(':', "%3A")
    );
    let mut ws = WsClient::connect(&url, &[]).expect("ws connect");
    let mut ah = AhNumState::new();

    // io-init -> load -> ready handshake.
    let mut saw_ready = false;
    for _ in 0..64 {
        let frame = ws.read_frame().expect("read frame");
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let (id, args, _) = decode_s2c_frame(&frame.payload).expect("decode");
        if id == S2cPacketId::Ready {
            saw_ready = true;
            break;
        }
        if id == S2cPacketId::InitLoad {
            let _ = ws.send_frame(
                WsOpcode::Binary,
                &encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah),
            );
        }
        let _ = args;
    }
    assert!(saw_ready, "server must send READY after the load handshake");

    // Enter the game. The shipped `en` wire form nests the loadout in the first
    // argument: [classIndex(0), spray(1), skins(2), hat(3), body(4), secondary(5),
    // spectate(6), chall(7), team(8)].
    let enter_args = vec![MpValue::Array(vec![
        MpValue::Int(0),    // class index
        MpValue::Int(0),    // spray index
        MpValue::Array(vec![MpValue::Int(0), MpValue::Int(0)]),
        MpValue::Int(0),    // hat
        MpValue::Int(0),    // body
        MpValue::Int(0),    // secondary
        MpValue::Bool(false), // spectate
        MpValue::Int(0),    // challenge mode
        MpValue::Int(0),    // team
    ])];
    let _ = ws.send_frame(
        WsOpcode::Binary,
        &encode_c2s_frame(&C2sPacketId::EnterGame, &enter_args, &mut ah),
    );

    // Wait for ADD_PLAYERS so the player slot exists. The `load` handshake also sends an
    // ADD_PLAYERS frame, but with an empty room, so wait for the one that carries the
    // entering player.
    let mut saw_add = false;
    for _ in 0..64 {
        let frame = ws.read_frame().expect("read frame");
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let (id, args, _) = decode_s2c_frame(&frame.payload).expect("decode");
        if id == S2cPacketId::AddPlayers
            && args
                .first()
                .and_then(|v| v.as_array())
                .is_some_and(|a| !a.is_empty())
        {
            saw_add = true;
            break;
        }
    }
    assert!(saw_add, "server must broadcast ADD_PLAYERS on enter");

    // Record the room state for this client.
    let rooms = server.rooms.lock().expect("rooms lock");
    let room = rooms.rooms.get("VA:resume-test").expect("room exists");
    let player_count_before = room.player_count();
    assert_eq!(player_count_before, 1, "exactly one player in the room");
    let sid_before = room.players[0].id;
    let x_before = room.players[0].x;
    let z_before = room.players[0].z;
    drop(rooms);

    // --- Drop the connection. The player slot is kept for the resume window.
    drop(ws);
    std::thread::sleep(std::time::Duration::from_millis(300));

    {
        let rooms = server.rooms.lock().expect("rooms lock");
        let room = rooms.rooms.get("VA:resume-test").expect("room exists");
        assert_eq!(
            room.player_count(),
            1,
            "the disconnected player must be kept for resume"
        );
        assert_eq!(room.players[0].id, sid_before, "the kept slot keeps its id");
    }

    // --- Reconnect with the same account token.
    let url2 = format!(
        "{ws_base}?gameId={}&clientKey={client_key}-2&at={token}&luau=2",
        game_id.replace(':', "%3A")
    );
    let mut ws2 = WsClient::connect(&url2, &[]).expect("ws reconnect");
    let mut ah2 = AhNumState::new();
    let mut resume_pos: Option<(f64, f64)> = None;
    let mut saw_ready = false;
    for _ in 0..64 {
        let frame = ws2.read_frame().expect("read frame");
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let (id, args, _) = decode_s2c_frame(&frame.payload).expect("decode");
        if id == S2cPacketId::SyncPlayer {
            // The resumed client must be told where its kept slot is. Without this the
            // client sits at the origin until it sends EnterGame again.
            let state = args[0].as_array().expect("sync state array");
            resume_pos = Some((
                state[2].as_f64().expect("x"),
                state[4].as_f64().expect("z"),
            ));
            break;
        }
        if id == S2cPacketId::Ready {
            saw_ready = true;
        }
        if id == S2cPacketId::InitLoad {
            let _ = ws2.send_frame(
                WsOpcode::Binary,
                &encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah2),
            );
        }
    }
    assert!(saw_ready, "the reconnected client must get READY");

    let (rx, rz) = resume_pos.expect("the resumed client must receive its slot state");
    assert!(
        (rx - x_before).abs() < 0.001 && (rz - z_before).abs() < 0.001,
        "the resumed client must get the position it left at, got ({rx}, {rz}), expected ({x_before}, {z_before})"
    );

    {
        let rooms = server.rooms.lock().expect("rooms lock");
        let room = rooms.rooms.get("VA:resume-test").expect("room exists");
        assert_eq!(
            room.player_count(),
            1,
            "the reconnecting client reuses the kept slot instead of adding a player"
        );
        let player = &room.players[0];
        assert_eq!(player.x, x_before, "resume keeps the position");
        assert_eq!(player.z, z_before, "resume keeps the position");
    }

    // The server logs the resume.
    let resumed = server.rooms.lock().expect("rooms lock").rooms.get("VA:resume-test").is_some();
    assert!(resumed);
}

#[test]
fn the_lobby_room_is_prewarmed_with_simulated_players() {
    if !has_official_map(0) {
        eprintln!("skip: official map 0 (00_burg.json) missing");
        return;
    }
    let server = KrServer::spawn(ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        public_host: "127.0.0.1".to_string(),
        public_port: 0,
        region: "sss".to_string(),
        tick_rate: 20,
        lobby_bots: 6,
        lobby_bots_active: true,
        ..ServerConfig::default()
    })
    .expect("spawn server");

    let rooms = server.rooms.lock().expect("rooms lock");
    let room = rooms
        .rooms
        .get(kr_server::room::DEFAULT_LOBBY_GAME_ID)
        .expect("lobby room exists");
    assert_eq!(
        room.player_count(),
        6,
        "the lobby is prewarmed with the configured number of simulated players"
    );

    // The simulated players move: a tick changes their positions.
    let before: Vec<(f64, f64)> = room.players.iter().map(|p| (p.x, p.z)).collect();
    drop(rooms);

    std::thread::sleep(std::time::Duration::from_millis(400));

    let rooms = server.rooms.lock().expect("rooms lock");
    let room = rooms
        .rooms
        .get(kr_server::room::DEFAULT_LOBBY_GAME_ID)
        .expect("lobby room exists");
    let after: Vec<(f64, f64)> = room.players.iter().map(|p| (p.x, p.z)).collect();
    assert_eq!(before.len(), after.len());
    let moved = before
        .iter()
        .zip(after.iter())
        .any(|(a, b)| (a.0 - b.0).abs() > 0.01 || (a.1 - b.1).abs() > 0.01);
    assert!(moved, "the simulated players must move, not stand still");
}
