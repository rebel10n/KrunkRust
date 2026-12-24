//! Regression tests for shipped `combat_kill_reward` (`player.c:3595-3675`),
//! the `13000` public score cap, and team/mode/rounds/best-of/overtime/`isEmptyLobby` rules
//! (`mode_round.c:344-635,1015-1039`).

use kr_server::protocol::{decode_s2c_frame, MpValue, S2cPacketId};
use kr_server::replication::encode_end_game_for_player;
use kr_server::scoring::{
    mode_rules_for, MatchPhase, RoundEvent, ScoringState, GAME_SCORE_CAP, MODE_OVERTIME_S,
};
use kr_server::sim::{default_weapon_table, resolve_hitscan_at, PlayerSim, SpatialWorld};
use kr_server::{protocol::ClientPacket, Room};

fn empty_world() -> SpatialWorld {
    SpatialWorld {
        map_index: 0,
        map_name: "Test".to_string(),
        colliders: Vec::new(),
        ramps: Vec::new(),
        grid: std::collections::HashMap::new(),
        spawns: vec![[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [40.0, 0.0, 0.0]],
        spawn_meta: Vec::new(),
        objectives: Vec::new(),
        death_y: -100.0,
    }
}

#[test]
fn shipped_combat_kill_reward_sniper_weapons_medals_and_13000_cap() {
    let weapons = default_weapon_table();
    let mut sc = ScoringState::default();
    let mut players = vec![
        PlayerSim::new(1, "A".to_string(), 0, [0.0, 0.0, 0.0]),
        PlayerSim::new(2, "B".to_string(), 0, [10.0, 0.0, 0.0]),
    ];

    // 1. Sniper hip (aim_val = 1.0): First Blood (25) + No Scope (100) = 125
    let r1 = sc
        .apply_damage(&mut players, 1, 2, 0, Some(&weapons[0]), 0.05, 100, false)
        .unwrap();
    assert_eq!(r1.score_delta, 125);
    assert_eq!(r1.killer_score, 125);
    assert_eq!(
        r1.medals.iter().map(|m| (m.name, m.score)).collect::<Vec<_>>(),
        vec![("First Blood", 25), ("No Scope", 100)]
    );

    // 2. Respawn B; B kills A with Sniper Quick Scope (aim_val=0.5, aim_dir=0) + Headshot + Revenge = 75 + 50 + 25 = 150
    players[1].alive = true;
    players[1].health = 100;
    players[1].aim_val = 0.5;
    players[1].aim_dir = 0;
    players[1].aim_time = 0.0;
    sc.clock_s = 5.0;
    let r2 = sc
        .apply_damage(&mut players, 2, 1, 0, Some(&weapons[0]), 0.05, 150, true)
        .unwrap();
    assert_eq!(r2.score_delta, 150);
    assert_eq!(
        r2.medals.iter().map(|m| (m.name, m.score)).collect::<Vec<_>>(),
        vec![("Revenge", 25), ("Quick Scope", 75), ("Headshot", 50)]
    );
    assert_eq!(players[1].last_killer_id, 0, "Revenge must clear last_killer_id");

    // 3. Releasing aim (aim_dir = 1) is NOT Quick Scope -> base 50; held ADS > 0.18s -> base 50
    players[0].alive = true;
    players[0].health = 100;
    players[1].aim_val = 0.5;
    players[1].aim_dir = 1;
    sc.clock_s = 10.0;
    let r3 = sc
        .apply_damage(&mut players, 2, 1, 0, Some(&weapons[0]), 0.05, 100, false)
        .unwrap();
    assert_eq!(r3.score_delta, 50);

    players[0].alive = true;
    players[0].health = 100;
    players[1].aim_val = 0.0;
    players[1].aim_dir = 0;
    players[1].aim_time = 0.25;
    sc.clock_s = 15.0;
    let r4 = sc
        .apply_damage(&mut players, 2, 1, 0, Some(&weapons[0]), 0.05, 100, false)
        .unwrap();
    assert_eq!(r4.score_delta, 50);

    // 4. Custom weapon.kill scores (Pistol=75, Revolver=50, Rocket=75, Crossbow=75) and Melee (150 + 25 HS)
    for (wid, expected) in [(2usize, 75), (4, 50), (8, 75), (13, 75)] {
        players[0].alive = true;
        players[0].health = 100;
        sc.clock_s += 5.0;
        let r = sc
            .apply_damage(&mut players, 2, 1, wid as i64, Some(&weapons[wid]), 0.05, 100, false)
            .unwrap();
        assert_eq!(r.score_delta, expected, "weapon {wid} kill score");
    }
    players[0].alive = true;
    players[0].health = 100;
    sc.clock_s += 5.0;
    let rm = sc
        .apply_damage(&mut players, 2, 1, 12, Some(&weapons[12]), 0.1, 100, true)
        .unwrap();
    assert_eq!(rm.score_delta, 175, "melee Execution 150 + Headshot 25");

    // 5. Situational medals: Longshot(25) + Close Call(20) + Comeback(25) + Buzzkill(25) + Mid Air(25) + Turbo(25) + Double(50)
    players[0].alive = true;
    players[0].health = 100;
    players[0].kill_streak = 10;
    players[1].health = 20;
    players[1].death_streak = 3;
    players[1].air_time = 0.5;
    players[1].vel_x = 180.0;
    sc.clock_s += 1.0; // within GAME_FEED_TIMER (2.0 s); streak 0 -> 1 gives Double Kill (50)
    players[1].streak = 0;
    let rs = sc
        .apply_damage(&mut players, 2, 1, 1, Some(&weapons[1]), 0.5, 100, false)
        .unwrap();
    // Base AR 50 + Longshot 25 + Close Call 20 + Comeback 25 + Buzzkill 25 + Mid Air 25 + Turbo 25 + Double Kill 50 = 245
    assert_eq!(rs.score_delta, 245);

    // 6. 13000 public score cap returns applied delta = 0 when capped (`player.c:3667`).
    players[0].alive = true;
    players[0].health = 100;
    players[1].score = GAME_SCORE_CAP - 10;
    players[1].death_streak = 0;
    players[1].health = 100;
    players[1].air_time = 0.0;
    players[1].vel_x = 0.0;
    sc.clock_s += 10.0;
    let rcap = sc
        .apply_damage(&mut players, 2, 1, 1, Some(&weapons[1]), 0.05, 100, false)
        .unwrap();
    assert_eq!(rcap.killer_score, GAME_SCORE_CAP);
    assert_eq!(rcap.score_delta, 0);

    // Non-pub / no_score_limit bypasses cap
    sc.no_score_limit = true;
    players[0].alive = true;
    players[0].health = 100;
    sc.clock_s += 10.0;
    let rnocap = sc
        .apply_damage(&mut players, 2, 1, 1, Some(&weapons[1]), 0.05, 100, false)
        .unwrap();
    assert_eq!(rnocap.killer_score, GAME_SCORE_CAP + 50);
    assert_eq!(rnocap.score_delta, 50);
}

#[test]
fn tdm_teams_friendly_fire_best_of_overtime_and_rounds() {
    let world = empty_world();
    let weapons = default_weapon_table();

    let mut room = Room::new("TDM:1", "sss", 20);
    room.world = world.clone();
    room.mode_index = 1;
    room.scoring.mode_index = 1;
    room.scoring.game_rounds = 3;
    room.scoring.rounds_left = 2;
    room.scoring.best_of = true;
    room.scoring.no_draws = true;
    room.scoring.match_duration_s = 10.0;
    room.scoring.time_left_s = 10.0;

    let s1 = room.add_client(Some("p1"));
    let s2 = room.add_client(Some("p2"));
    let s3 = room.add_client(Some("p3"));
    for sid in [s1, s2, s3] {
        room.handle_packet(sid, ClientPacket::Load);
        room.handle_packet(
            sid,
            ClientPacket::EnterGame {
                class_index: 1,
                team: None,
                spectate: false,
                name: None,
            },
        );
    }
    // mode_pick_team_of: 0,0 -> 2; 0,1 -> 1; 1,1 -> 2
    let t1 = room.players.iter().find(|p| p.id == s1).unwrap().team;
    let t2 = room.players.iter().find(|p| p.id == s2).unwrap().team;
    let t3 = room.players.iter().find(|p| p.id == s3).unwrap().team;
    assert_eq!((t1, t2, t3), (2, 1, 2));
    // Verify START_GAME carries all 8 shipped arguments (`v10_translate.c:1748-1757`), incl.
    // team at [1], moveLock=0 at [4], truthy valid flag 1 at [5], kpdData=nil at [6], class_index at [7].
    let start_args = room
        .drain_outbound(s1)
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::StartGame).then_some(args)
        })
        .expect("EnterGame must emit START_GAME");
    assert_eq!(start_args.len(), 8);
    assert_eq!(start_args[1].as_u64(), Some(u64::from(t1)));
    assert_eq!(start_args[2].as_bool(), Some(false));
    assert_eq!(start_args[3].as_u64(), Some(0));
    assert_eq!(start_args[4].as_u64(), Some(0));
    assert_eq!(start_args[5].as_u64(), Some(1));
    assert_eq!(start_args[6], MpValue::Nil);
    assert_eq!(start_args[7].as_i64(), Some(1));

    // Friendly fire blocked between s1 and s3 (both team 2)
    {
        let p3 = room.players.iter_mut().find(|p| p.id == s3).unwrap();
        p3.x = 0.0;
        p3.y = 0.0;
        p3.z = -20.0;
        let p1 = room.players.iter_mut().find(|p| p.id == s1).unwrap();
        p1.x = 0.0;
        p1.y = 0.0;
        p1.z = 0.0;
    }
    let ff = resolve_hitscan_at(s1, [0.0, 9.0, 0.0], [0.0, 0.0, -1.0], &weapons[0], &world, &room.players, None);
    assert!(ff.is_none(), "teammate must not be hit in TDM");

    // Round 1 tied 0-0 + no_draws -> Overtime (+60s, "ts" clear, "tx" popup)
    let _ = room.drain_outbound(s1);
    room.scoring.time_left_s = 0.02;
    room.tick(0.05);
    assert!(room.scoring.in_overtime);
    assert!((room.scoring.time_left_s - MODE_OVERTIME_S).abs() < 1e-6);
    let ot_frames = room.drain_outbound(s1);
    let saw_tx = ot_frames.iter().any(|f| {
        let (id, args, _) = decode_s2c_frame(f).unwrap();
        id == S2cPacketId::Unknown("tx".to_string())
            && args[0].as_str() == Some("Overtime")
            && args[1].as_str() == Some("+60 Seconds")
    });
    assert!(saw_tx, "missing Overtime tx popup");
    let saw_ts_clear = ot_frames.iter().any(|f| {
        let (id, args, _) = decode_s2c_frame(f).unwrap();
        id == S2cPacketId::TeamScore && args.is_empty()
    });
    assert!(saw_ts_clear, "best_of must broadcast empty ts clear");

    // Team 1 scores in OT -> round 1 goes to Team 1 -> emits "rds" [1, false, 1, {"1": 1}]
    room.scoring.team_scores[1] = 100;
    room.scoring.time_left_s = 0.02;
    room.tick(0.05);
    assert_eq!(room.scoring.rounds_left, 1);
    assert_eq!(room.scoring.team_round_wins[1], 1);
    assert_eq!(room.scoring.team_scores[1], 0);
    let rds_frames = room.drain_outbound(s1);
    let saw_rds = rds_frames.iter().any(|f| {
        let (id, args, _) = decode_s2c_frame(f).unwrap();
        id == S2cPacketId::Unknown("rds".to_string())
            && args[0].as_u64() == Some(1)
            && args[1].as_bool() == Some(false)
            && args[2].as_u64() == Some(1)
    });
    assert!(saw_rds, "missing rds round-switch packet");

    // Team 1 wins round 2 -> 2 * 2 >= 3 -> skips round 3 -> MatchEnded with win_team = 1
    let _ = room.drain_outbound(s1);
    let _ = room.drain_outbound(s2);
    room.scoring.team_scores[1] = 150;
    room.scoring.time_left_s = 0.02;
    room.tick(0.05);
    assert_eq!(room.scoring.phase, MatchPhase::Ended);
    let check_did_win = |frames: Vec<Vec<u8>>| -> (Option<i64>, Option<u64>, Option<u64>) {
        frames
            .iter()
            .find_map(|f| {
                let (id, args, _) = decode_s2c_frame(f).unwrap();
                if id != S2cPacketId::EndGame {
                    return None;
                }
                let mode_idx = match &args[2] {
                    MpValue::Map(m) => m
                        .iter()
                        .find(|(k, _)| k.as_str() == Some("modeIndex"))
                        .and_then(|(_, v)| v.as_u64()),
                    _ => None,
                };
                Some((args[1].as_i64(), args[3].as_u64(), mode_idx))
            })
            .unwrap()
    };
    assert_eq!(check_did_win(room.drain_outbound(s2)), (Some(1), Some(1), Some(1)));
    assert_eq!(check_did_win(room.drain_outbound(s1)), (Some(0), Some(1), Some(1)));
}

#[test]
fn point_objectives_sdm_multi_team_and_empty_lobby_override() {
    let world = empty_world();
    let weapons = default_weapon_table();

    // Point (mode 2): objective=true, kills do NOT raise team_scores, objectives DO.
    let mut sc_pt = ScoringState::default();
    sc_pt.mode_index = 2;
    assert!(mode_rules_for(2).objective);
    let mut players = vec![
        PlayerSim::new(1, "A".to_string(), 1, [0.0, 0.0, 0.0]),
        PlayerSim::new(2, "B".to_string(), 2, [10.0, 0.0, 0.0]),
    ];
    let _ = sc_pt.apply_damage(&mut players, 1, 2, 1, Some(&weapons[1]), 0.05, 100, false);
    assert_eq!(sc_pt.team_scores[1], 0, "kill reward must not score Point team");
    let obj_delta = sc_pt.award_objective(&mut players, 1);
    assert_eq!(obj_delta, 25);
    assert_eq!(sc_pt.team_scores[1], 25);

    // SDM (mode 26): multi_team=4 picks 2, 1, 3, 4 (mode_round.c:616-625)
    let mut sc_sdm = ScoringState::default();
    sc_sdm.mode_index = 26;
    let mut sdm_players = Vec::new();
    let mut picked = Vec::new();
    for id in 1..=4 {
        let t = sc_sdm.pick_team(&sdm_players, 0);
        picked.push(t);
        sdm_players.push(PlayerSim::new(id, format!("P{id}"), t, [0.0, 0.0, 0.0]));
    }
    assert_eq!(picked, vec![2, 1, 3, 4]);

    // isEmptyLobby override (deob-10.0.3.js:221681): forces winner -1 and suppresses overtime
    let mut sc_empty = ScoringState::default();
    sc_empty.mode_index = 1;
    sc_empty.no_draws = true;
    sc_empty.empty_lobby_override = true;
    sc_empty.time_left_s = 0.02;
    let ev = sc_empty.tick(&mut players, &world, &weapons, 0.05);
    let RoundEvent::MatchEnded(summary) = ev.expect("must end without overtime") else {
        panic!("expected MatchEnded");
    };
    assert!(summary.empty_lobby_override);
    assert_eq!(summary.winner_id, 0);
    assert_eq!(summary.win_team, 0);
    let end_frame = encode_end_game_for_player(&summary, 1, 1);
    let (_, args, _) = decode_s2c_frame(&end_frame).unwrap();
    assert_eq!(args[1].as_i64(), Some(-1));
}

#[test]
fn empty_room_emits_k_at_snf_and_never_repeats_add_players() {
    let mut room = Room::new("EMPTY:1", "sss", 20);
    room.world = empty_world();
    let sid = room.add_client(Some("spectator"));
    room.handle_packet(sid, ClientPacket::Load);
    let init_frames = room.drain_outbound(sid);
    assert_eq!(
        init_frames
            .iter()
            .filter(|f| decode_s2c_frame(f).unwrap().0 == S2cPacketId::AddPlayers)
            .count(),
        1,
        "load must emit ADD_PLAYERS exactly once"
    );
    let init_args = init_frames
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::InitGame).then_some(args)
        })
        .expect("load must emit INIT_GAME");
    assert_eq!(
        init_args[11],
        MpValue::Map(vec![(MpValue::Str("gor".to_string()), MpValue::Uint(1))]),
        "init args[11] syncData must carry gor: 1 (v10_translate.c:858-868)"
    );
    // At tick_rate=20 and default send_frequency=10 (divider=2), tick 1 skips "k" and tick 2 emits 1.
    room.tick(0.05);
    assert!(
        room.drain_outbound(sid)
            .iter()
            .all(|f| decode_s2c_frame(f).unwrap().0 != S2cPacketId::UpdatePlayers),
        "non-broadcast tick must not emit k"
    );
    room.tick(0.05);
    let tick_frames = room.drain_outbound(sid);
    let k_frames: Vec<_> = tick_frames
        .iter()
        .filter_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::UpdatePlayers).then_some(args)
        })
        .collect();
    assert_eq!(k_frames.len(), 1, "empty room must emit empty k snapshot at snf");
    assert_eq!(k_frames[0][0], MpValue::Array(Vec::new()));
    assert_eq!(k_frames[0][1].as_u64(), Some(10));
    assert!(
        !tick_frames
            .iter()
            .any(|f| decode_s2c_frame(f).unwrap().0 == S2cPacketId::AddPlayers),
        "tick must not repeat ADD_PLAYERS"
    );
}

#[test]
fn every_tick_emits_all_alive_players_in_k() {
    let mut room = Room::new("DELTA:1", "sss", 30);
    room.world = empty_world();
    let sid = room.add_client(Some("idle"));
    room.handle_packet(sid, ClientPacket::Load);
    let init_frames = room.drain_outbound(sid);
    let init_args = init_frames
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::InitGame).then_some(args)
        })
        .expect("load must emit INIT_GAME");
    assert_eq!(
        init_args[12],
        MpValue::Map(vec![
            (MpValue::Str("snf".to_string()), MpValue::Uint(10)),
            (MpValue::Str("tf".to_string()), MpValue::Uint(30)),
            (MpValue::Str("sf".to_string()), MpValue::Uint(1)),
        ]),
        "init args[12] must advertise snf=10, tf=30, sf=1"
    );

    room.handle_packet(
        sid,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: None,
        },
    );
    let _ = room.drain_outbound(sid);

    // At tick_rate=30 / send_frequency=10 (divider=3), every 3rd tick emits "k" with all alive
    // players so shipped v10 on_update_players (which calls players.hideAll() first) never blinks.
    let mut last_ts = 0u64;
    let mut k_count = 0usize;
    for tick_idx in 1..=30 {
        room.tick(1.0 / 30.0);
        let fi = room.drain_outbound(sid);
        let ki = fi.iter().find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::UpdatePlayers).then_some(args)
        });
        if tick_idx % 3 == 0 {
            let ki = ki.unwrap_or_else(|| panic!("tick {tick_idx} must emit k"));
            assert_eq!(
                ki[0].as_array().unwrap().len(),
                13,
                "tick {tick_idx} must include alive player (zero empty k frames)"
            );
            assert_eq!(ki[1].as_u64(), Some(10), "k snf must be 10 Hz");
            let ts = ki[2].as_u64().unwrap();
            assert!(ts >= last_ts);
            last_ts = ts;
            k_count += 1;
        } else {
            assert!(ki.is_none(), "tick {tick_idx} must not emit k between snf intervals");
        }
    }
    assert_eq!(k_count, 10, "30 ticks at 30 Hz must emit exactly 10 k broadcasts (10 Hz)");
}

#[test]
fn sync_player_encodes_velocity_in_units_per_ms_and_throttles_to_1hz() {
    let mut room = Room::new("SYNC:1", "sss", 20);
    room.world = empty_world();
    let sid = room.add_client(Some("runner"));
    room.handle_packet(sid, ClientPacket::Load);
    room.handle_packet(
        sid,
        ClientPacket::EnterGame {
            class_index: 1,
            team: None,
            spectate: false,
            name: None,
        },
    );
    let _ = room.drain_outbound(sid);

    // First input emits SYNC_PLAYER immediately with velocity in units/ms (|vel| < 1.0, not 65.0)
    room.handle_packet(
        sid,
        ClientPacket::Input {
            resync: false,
            seq: 1,
            delta_ms: 50.0,
            x_dire: 0.0,
            y_dire: 0.0,
            move_dir: 1,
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
        },
    );
    let f1 = room.drain_outbound(sid);
    let l1 = f1
        .iter()
        .find_map(|f| {
            let (id, args, _) = decode_s2c_frame(f).unwrap();
            (id == S2cPacketId::SyncPlayer).then_some(args)
        })
        .expect("first input emits SYNC_PLAYER");
    let st = l1[0].as_array().unwrap();
    let vel_z = st[7].as_f64().unwrap();
    let expected_vel_z_u_per_ms = -(kr_server::sim::GROUND_ACCEL
        * kr_server::sim::class_speed_mlt(1)
        * 0.95 // Sniper Rifle spdMlt
        * 0.033 // v10 dltMx clamp (33 ms)
        * kr_server::sim::GROUND_DECEL.powf(33.0))
        / 1000.0;
    assert!(
        (vel_z - expected_vel_z_u_per_ms).abs() < 1e-6,
        "SYNC_PLAYER velZ must be in units/ms ({expected_vel_z_u_per_ms}), got {vel_z}"
    );

    // Immediate subsequent inputs within <1s must NOT flood SYNC_PLAYER
    let mut extra_l = 0usize;
    for seq in 2..=10 {
        room.handle_packet(
            sid,
            ClientPacket::Input {
                resync: false,
                seq,
                delta_ms: 50.0,
                x_dire: 0.0,
                y_dire: 0.0,
                move_dir: 1,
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
            },
        );
        extra_l += room
            .drain_outbound(sid)
            .iter()
            .filter(|f| decode_s2c_frame(f).unwrap().0 == S2cPacketId::SyncPlayer)
            .count();
    }
    assert_eq!(extra_l, 0, "SYNC_PLAYER must be throttled to 1 Hz (sf=1)");
}

#[test]
fn encode_end_game_emits_full_eight_arg_shape() {
    use kr_server::replication::{encode_end_game, encode_end_game_full};
    use kr_server::scoring::ScoreboardEntry;

    let summary = kr_server::scoring::MatchEndSummary {
        winner_id: 7,
        winner_name: "p7".to_string(),
        mode_index: 1,
        win_team: 2,
        empty_lobby_override: false,
        scoreboard: vec![ScoreboardEntry {
            player_id: 7,
            name: "p7".to_string(),
            score: 350,
            kills: 3,
            deaths: 1,
        }],
    };
    let raw = encode_end_game(&summary);
    assert_eq!(raw, encode_end_game_full(&summary));
    let (id, args, trailer) = decode_s2c_frame(&raw).expect("decode end frame");
    assert_eq!(id, S2cPacketId::EndGame);
    assert_eq!(trailer.as_slice(), &[0x00, 0x00]);
    assert_eq!(args.len(), 8);
    assert_eq!(args[0].as_u64(), Some(0)); // type
    assert_eq!(args[1].as_i64(), Some(1)); // didWin
    let MpValue::Map(ref end_data) = args[2] else {
        panic!("expected endData map, got {:?}", args[2]);
    };
    assert!(end_data.iter().any(|(k, v)| k.as_str() == Some("ed") && v.as_array().is_some()));
    assert!(end_data.iter().any(|(k, v)| k.as_str() == Some("mts")
        && v.as_array().and_then(|a| a.first()).and_then(|s| s.as_str()) == Some("1-0")));
    assert!(end_data.iter().any(|(k, v)| k.as_str() == Some("vo") && v.as_array().is_some()));
    assert!(end_data.iter().any(|(k, v)| k.as_str() == Some("modeIndex") && v.as_u64() == Some(1)));
    assert_eq!(args[3].as_u64(), Some(2)); // winTeam
    assert_eq!(args[4].as_u64(), Some(0)); // endIndex
    assert_eq!(args[5].as_u64(), Some(0)); // reward
    assert!(matches!(args[6], MpValue::Nil)); // bpData
    assert_eq!(args[7].as_array().map(|a| a.len()), Some(0)); // items

    let mut empty_summary = summary;
    empty_summary.empty_lobby_override = true;
    let (_, empty_args, _) = decode_s2c_frame(&encode_end_game(&empty_summary)).unwrap();
    assert_eq!(empty_args.len(), 8);
    assert_eq!(empty_args[1].as_i64(), Some(-1));
}
