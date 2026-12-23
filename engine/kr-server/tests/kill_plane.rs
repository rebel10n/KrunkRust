//! Kill plane and respawn rules on the real official Burg (`00_burg.json`).
//!
//! Shipped behavior (`KrunkNative/shared/src/game.c:1126-1129`, `player.c:288,3830-3965`,
//! `modes/mode_round.c:697-851`, `shared/include/shared.h:2155`):
//! - `step_vertical` detects `y <= death_y` (-100.0) and returns `true` without teleporting.
//! - The room broadcasts `KILL_PLAYER` ("3") to everyone with `killer_sid = 0`, `wId = -1`, and
//!   NO preceding `CHANGE_HEALTH` ("h").
//! - Respawn runs after `GAME_DEATH_DELAY` (2.8 s) and uses `select_spawn_point` (filtering out
//!   `comp` spawns `spawn[7]`/`spawn[8]` in FFA and occupied spawns, maximizing sight/distance
//!   safety), emitting `ADD_PLAYERS` ("0"), `CHANGE_HEALTH` ("h", 100, reset_max=true), and
//!   `SYNC_PLAYER` ("l") with zero velocity.

use kr_live::protocol::{decode_s2c_frame, S2cPacketId, ADD_PLAYERS_STRIDE};
use kr_server::protocol::ClientPacket;
use kr_server::scoring::DEFAULT_RESPAWN_DELAY_S;
use kr_server::sim::{step_vertical, PlayerSim, SpatialWorld};
use kr_server::Room;

#[test]
fn player_below_death_y_respawns_using_shipped_spawn_rule() {
    let maps = kr_assets::tex_loader::native_assets_dir().join("maps/official/00_burg.json");
    if !maps.is_file() {
        eprintln!("SKIP kill_plane: {} missing", maps.display());
        return;
    }
    let world = SpatialWorld::load_default_burg();
    assert_eq!(world.death_y, -100.0);
    // Burg has 9 spawns: 0..=6 are FFA non-comp, 7 and 8 are comp-only (team_only=true).
    assert_eq!(world.spawns.len(), 9);
    assert!(!world.spawn_meta[0].comp);
    assert!(world.spawn_meta[7].comp && world.spawn_meta[8].comp);

    // Old buggy rule derived spawn from player.id: spawn_for_index(3) == [-142, -7, -191].
    let mut p = PlayerSim::new(3, "faller".to_string(), 0, [5000.0, -60.0, 5000.0]);
    p.vel_y = -50.0;
    let mut fell_tick = None;
    for tick in 0..400 {
        if step_vertical(&mut p, &world, 0.05) {
            fell_tick = Some(tick);
            break;
        }
    }
    let t = fell_tick.expect("player never crossed death_y");
    assert!(t > 0);
    assert!(p.y <= world.death_y);
    assert_eq!(p.x, 5000.0, "step_vertical must not silently teleport");

    // Shipped rule (`game_get_spawn_point`): solo FFA player chooses among non-comp spawns 0..=6.
    // With tie_pick = 0, expected spawn is spawn[0] = [-84.0, 14.0, 58.0], NOT spawn[3] = [-142, -7, -191].
    let selected = world.select_spawn_point(p.id, p.team, &[p.clone()], false, 0);
    assert_eq!(selected, [-84.0, 14.0, 58.0]);
    for tie in 0..7 {
        let s = world.select_spawn_point(p.id, p.team, &[p.clone()], false, tie);
        assert_eq!(s, world.spawns[tie]);
        assert_ne!(s, world.spawns[7], "FFA respawn must never pick comp spawn[7]");
        assert_ne!(s, world.spawns[8], "FFA respawn must never pick comp spawn[8]");
    }

    // Occupied-spawn avoidance: standing on spawn[0] prevents respawning onto spawn[0].
    let blocker = PlayerSim::new(99, "blocker".to_string(), 0, world.spawns[0]);
    let away = world.select_spawn_point(p.id, p.team, &[p.clone(), blocker], false, 0);
    assert_ne!(away, world.spawns[0]);
    assert_ne!(away, world.spawns[7]);
    assert_ne!(away, world.spawns[8]);
}

#[test]
fn kill_plane_emits_broadcast_kill_without_health_and_respawns_after_delay() {
    let maps = kr_assets::tex_loader::native_assets_dir().join("maps/official/00_burg.json");
    if !maps.is_file() {
        eprintln!("SKIP kill_plane room: {} missing", maps.display());
        return;
    }
    let mut room = Room::new("SSS:kp", "sss", 20);
    let victim_sid = room.add_client(Some("victim-sock"));
    let observer_sid = room.add_client(Some("observer-sock"));
    room.handle_packet(victim_sid, ClientPacket::Load);
    room.handle_packet(observer_sid, ClientPacket::Load);
    room.handle_packet(
        victim_sid,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: Some("faller".into()),
        },
    );
    let _ = room.drain_outbound(victim_sid);
    let _ = room.drain_outbound(observer_sid);

    // Place victim over void just above death_y falling downward.
    room.players[0].x = 5000.0;
    room.players[0].y = -99.0;
    room.players[0].z = 5000.0;
    room.players[0].vel_x = 65.0;
    room.players[0].vel_y = -180.0;
    room.players[0].vel_z = -0.05;
    room.players[0].on_ground = false;

    room.tick(0.05);
    let v_death_frames = room.drain_outbound(victim_sid);
    let o_death_frames = room.drain_outbound(observer_sid);

    let v_decoded: Vec<_> = v_death_frames
        .iter()
        .map(|f| decode_s2c_frame(f).expect("decode victim frame"))
        .collect();
    let o_decoded: Vec<_> = o_death_frames
        .iter()
        .map(|f| decode_s2c_frame(f).expect("decode observer frame"))
        .collect();

    // Shipped game.c:1128 emits NO CHANGE_HEALTH ("h") before KILL_PLAYER ("3").
    assert!(
        !v_decoded.iter().any(|(id, _, _)| *id == S2cPacketId::ChangeHealth),
        "kill-plane fall must not send CHANGE_HEALTH before KILL_PLAYER"
    );
    assert!(
        !v_decoded.iter().any(|(id, _, _)| *id == S2cPacketId::UpdatePlayers),
        "dead player must not emit UPDATE_PLAYERS"
    );

    let (_, v_kill_args, _) = v_decoded
        .iter()
        .find(|(id, _, _)| *id == S2cPacketId::KillPlayer)
        .expect("victim must receive KILL_PLAYER");
    let (_, o_kill_args, _) = o_decoded
        .iter()
        .find(|(id, _, _)| *id == S2cPacketId::KillPlayer)
        .expect("observer must receive broadcast KILL_PLAYER");
    assert_eq!(v_kill_args, o_kill_args);
    assert_eq!(v_kill_args.len(), 6);
    assert_eq!(v_kill_args[0].as_u64(), Some(u64::from(victim_sid)));
    assert_eq!(v_kill_args[1].as_u64(), Some(1)); // victim_deaths = 1
    assert_eq!(v_kill_args[2].as_u64(), Some(0)); // killer_sid = 0 (world/fall)
    let info = &v_kill_args[4];
    assert_eq!(info.map_get("wId").and_then(|v| v.as_i64()), Some(-1));
    assert_eq!(info.map_get("hs").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(v_kill_args[5].as_bool(), Some(false));
    assert!(!room.players[0].alive);
    assert_eq!(DEFAULT_RESPAWN_DELAY_S, 2.8);

    // Still dead before GAME_DEATH_DELAY (2.8 s) elapses.
    for _ in 0..50 {
        room.tick(0.05); // 2.5 s total
    }
    assert!(!room.players[0].alive);
    let _ = room.drain_outbound(victim_sid);
    let _ = room.drain_outbound(observer_sid);

    // Cross 2.8 s -> respawn emits "0" (ADD_PLAYERS), "h" (100, reset_max=true), "l" (vel=0).
    for _ in 0..10 {
        room.tick(0.05); // +0.5 s => 3.0 s total
    }
    assert!(room.players[0].alive);
    let v_respawn: Vec<_> = room
        .drain_outbound(victim_sid)
        .iter()
        .map(|f| decode_s2c_frame(f).expect("decode respawn frame"))
        .collect();
    let (_, add_args, _) = v_respawn
        .iter()
        .find(|(id, _, _)| *id == S2cPacketId::AddPlayers)
        .expect("respawn must emit ADD_PLAYERS");
    let add_list = add_args[0].as_array().unwrap();
    assert_eq!(add_list.len(), ADD_PLAYERS_STRIDE);
    let rx = add_list[2].as_f64().unwrap();
    let ry = add_list[3].as_f64().unwrap();
    let rz = add_list[4].as_f64().unwrap();
    assert_eq!(add_list[7].as_i64(), Some(100));
    let non_comp = &room.world.spawns[0..7];
    assert!(
        non_comp.iter().any(|&s| s == [rx, ry, rz]),
        "respawn [{rx}, {ry}, {rz}] must be one of non-comp spawns 0..=6"
    );

    let (_, h_args, _) = v_respawn
        .iter()
        .find(|(id, _, _)| *id == S2cPacketId::ChangeHealth)
        .expect("respawn must emit CHANGE_HEALTH");
    assert_eq!(h_args[0].as_i64(), Some(100));
    assert_eq!(h_args[5].as_bool(), Some(true));

    let (_, l_args, _) = v_respawn
        .iter()
        .find(|(id, _, _)| *id == S2cPacketId::SyncPlayer)
        .expect("respawn must emit SYNC_PLAYER");
    let st = l_args[0].as_array().unwrap();
    assert_eq!([st[2].as_f64().unwrap(), st[3].as_f64().unwrap(), st[4].as_f64().unwrap()], [rx, ry, rz]);
    assert_eq!([st[6].as_f64().unwrap(), st[5].as_f64().unwrap(), st[7].as_f64().unwrap()], [0.0, 0.0, 0.0]);
    assert_eq!(st[9].as_bool(), Some(true));
}
