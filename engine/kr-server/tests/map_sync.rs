//! Server and client must resolve the same map for a room, and an unknown map id must fail
//! loudly instead of falling back to Burg.

use kr_assets::map_loader::try_load_map_by_index;
use kr_server::protocol::{decode_s2c_frame, WsHandshakeParams};
use kr_server::replication::encode_init_load;
use kr_server::room::RoomManager;

fn maps_present() -> bool {
    let dir = kr_assets::tex_loader::native_assets_dir().join("maps/official");
    dir.join("00_burg.json").is_file() && dir.join("02_sandstorm.json").is_file()
}

#[test]
fn client_loads_the_map_the_server_simulates() {
    if !maps_present() {
        eprintln!("skip: official maps missing");
        return;
    }
    let mut mgr = RoomManager::new("sss", 20);
    for (game, hint, want_index) in [
        ("T:burg", None, 0u32),
        ("T:sand", Some("sandstorm"), 2),
        ("T:sand2", Some("2"), 2),
    ] {
        let room = mgr.try_get_or_create(game, hint).expect("known map");
        let init = encode_init_load(
            room.world.map_index,
            0,
            &room.world.map_name,
            20,
            &room.game_id,
        );
        let (_, args, _) = decode_s2c_frame(&init).unwrap();
        let wire_index = args[0].as_u64().unwrap() as u32;
        assert_eq!(wire_index, want_index, "init[0] for {game}");
        // The client resolves init[0] through the same loader and tree.
        let client_map = try_load_map_by_index(wire_index).expect("client load");
        assert_eq!(client_map.name, room.world.map_name, "{game} map name");
        assert_eq!(client_map.spawns.len(), room.world.spawns.len(), "{game} spawns");
        let first = client_map.spawns[0].pos;
        let srv = room.world.spawns[0];
        assert_eq!(
            [f64::from(first.x), f64::from(first.y), f64::from(first.z)],
            srv,
            "{game} first spawn"
        );
    }
    let burg = mgr.rooms["T:burg"].world.spawns.clone();
    let sand = mgr.rooms["T:sand"].world.spawns.clone();
    assert_ne!(burg, sand, "different map ids must give different geometry");
}

#[test]
fn unknown_map_id_is_an_error_and_creates_no_room() {
    if !maps_present() {
        return;
    }
    let mut mgr = RoomManager::new("sss", 20);
    let before = mgr.rooms.len();
    for bad in ["nope_map", "999", "-1", "../etc/passwd"] {
        let err = mgr.try_get_or_create("T:bad", Some(bad));
        assert!(err.is_err(), "map hint {bad:?} must not resolve");
    }
    assert_eq!(mgr.rooms.len(), before, "failed joins must not create rooms");
}

#[test]
fn conflicting_map_hint_routes_to_separate_room_for_requested_map() {
    if !maps_present() {
        return;
    }
    let mut mgr = RoomManager::new("sss", 20);
    // SSS:fyz64 is created at startup on Burg (map_index 0).
    let burg_id = {
        let room = mgr.try_get_or_create("SSS:fyz64", Some("burg")).expect("burg hint");
        assert_eq!(room.world.map_index, 0);
        room.game_id.clone()
    };
    assert_eq!(burg_id, "VA:fyz64");

    // Asking for Sandstorm (map_index 2) against SSS:fyz64 must NOT error and must NOT
    // mutate VA:fyz64. It must route to a separate room running map_index 2.
    let sand_id = {
        let room = mgr
            .try_get_or_create("SSS:fyz64", Some("sandstorm"))
            .expect("sandstorm hint on existing burg room");
        assert_eq!(room.world.map_index, 2);
        room.game_id.clone()
    };
    assert_ne!(sand_id, "VA:fyz64");
    assert_eq!(mgr.rooms["VA:fyz64"].world.map_index, 0, "existing room map must stay Burg");
    assert_eq!(mgr.rooms[&sand_id].world.map_index, 2);

    // A second request for map 2 on the same base gameId reuses the same alternate room.
    let sand_id_2 = mgr
        .try_get_or_create("SSS:fyz64", Some("2"))
        .expect("numeric hint for same map")
        .game_id
        .clone();
    assert_eq!(sand_id_2, sand_id);

    // An unknown map hint against an existing room still fails and creates nothing.
    let count_before = mgr.rooms.len();
    assert!(mgr.try_get_or_create("SSS:fyz64", Some("999")).is_err());
    assert_eq!(mgr.rooms.len(), count_before);
}

#[test]
fn ws_handshake_carries_the_map_hint() {
    let p = WsHandshakeParams::from_request_target("/ws?gameId=SSS%3Afyz64&map=sandstorm");
    assert_eq!(p.game_id, "SSS:fyz64");
    assert_eq!(p.map.as_deref(), Some("sandstorm"));
    let q = WsHandshakeParams::from_request_target("/ws?gameId=SSS%3Afyz64");
    assert_eq!(q.map, None);
}
