//! Movement, collision, ammo and reload checks on the real Sandstorm map and real game data.

use glam::Vec3;
use kr_assets::map_loader::load_map_by_name;
use kr_data::game_data::GameData;
use kr_entity::world_types::{GameMode, SimInput};
use kr_sim::engine::SimEngine;
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;

fn engine() -> SimEngine {
    let data = Arc::new(GameData::load_default().expect("game data"));
    let class = data.classes.iter().position(|c| c.name == "Hunter").expect("Hunter");
    SimEngine::new(data, load_map_by_name("sandstorm"), GameMode::Ffa, 0, class)
}

/// Run `ticks` steps of `input`, returning (start, end, min_y, max_y).
fn run(sim: &mut SimEngine, input: &SimInput, ticks: usize) -> (Vec3, Vec3, f32, f32) {
    let start = sim.local_player().pos;
    let (mut lo, mut hi) = (start.y, start.y);
    for _ in 0..ticks {
        sim.step(DT, input);
        let y = sim.local_player().pos.y;
        lo = lo.min(y);
        hi = hi.max(y);
    }
    (start, sim.local_player().pos, lo, hi)
}

/// Find a heading (16 compass steps) where all four axes run the full distance unobstructed.
fn open_heading() -> f32 {
    for k in 0..16 {
        let yaw = k as f32 * std::f32::consts::TAU / 16.0;
        let ok = [(1.0, 0.0), (-1.0, 0.0), (0.0, -1.0), (0.0, 1.0)].iter().all(|&(f, r)| {
            let mut sim = engine();
            let (s, e, _, _) = run(&mut sim, &SimInput { forward: f, right: r, yaw, ..SimInput::default() }, 9);
            (e - s).length() > 9.7
        });
        if ok {
            return yaw;
        }
    }
    panic!("no heading with four open axes at the first spawn");
}

#[test]
fn four_axes_move_with_expected_speed_and_opposite_signs() {
    // 9 ticks = 0.15 s at 65 u/s = 9.75 units (the spawn sits in a corridor about 26 units long).
    let expect = 65.0 * 9.0 / 60.0;
    let yaw = open_heading();
    eprintln!("AXIS heading yaw={yaw}");
    let mut mags = Vec::new();
    let mut deltas = Vec::new();
    for (name, fwd, right) in [("forward", 1.0, 0.0), ("backward", -1.0, 0.0), ("strafe_left", 0.0, -1.0), ("strafe_right", 0.0, 1.0)] {
        let mut sim = engine();
        let input = SimInput { forward: fwd, right, yaw, ..SimInput::default() };
        let (s, e, lo, hi) = run(&mut sim, &input, 9);
        let d = e - s;
        eprintln!("AXIS {name}: start={s:?} end={e:?} delta={d:?} |d|={:.4} expected={expect} y_range=[{lo},{hi}]", d.length());
        mags.push(d.length());
        deltas.push(d);
        assert!((d.length() - expect).abs() < expect * 0.03, "{name}: {}", d.length());
        assert!(lo >= s.y - 1e-3, "{name} sank to {lo}");
    }
    assert!(deltas[0].dot(deltas[1]) < 0.0);
    assert!(deltas[2].dot(deltas[3]) < 0.0);
    assert!((mags[0] - mags[1]).abs() < 0.5);
}

#[test]
fn forward_120_ticks_moves_player() {
    let mut sim = engine();
    let yaw = sim.local_player().yaw;
    let input = SimInput { forward: 1.0, yaw, ..SimInput::default() };
    let (s, e, lo, hi) = run(&mut sim, &input, 120);
    let d = e - s;
    eprintln!("FWD120: start={s:?} end={e:?} delta={d:?} |d|={:.4} expected_free_run={} y_range=[{lo},{hi}]", d.length(), 65.0 * 2.0);
    assert!(d.length() > 1.0);
}

#[test]
fn walls_clamp_movement_and_floor_holds() {
    for yaw in [0.0f32, 1.5707964, 3.1415927, -1.5707964] {
        let mut sim = engine();
        let input = SimInput { forward: 1.0, yaw, ..SimInput::default() };
        let (s, e, lo, hi) = run(&mut sim, &input, 1200); // 20 s = 1300 units if nothing stopped us
        let (_, e2, _, _) = run(&mut sim, &input, 60);
        let travelled = (e - s).length();
        eprintln!("WALL yaw={yaw}: start={s:?} end={e:?} travelled={travelled:.2} (free run 1300) after_60_more={:.4} y_range=[{lo},{hi}]", (e2 - e).length());
        assert!(travelled < 1300.0 * 0.95, "walked through everything: {travelled}");
        assert!(lo > s.y - 20.0, "fell through floor, min y {lo}");
    }
}

#[test]
fn jump_leaves_ground_and_lands_back() {
    let mut sim = engine();
    let yaw = sim.local_player().yaw;
    let (s, _, _, hi) = run(&mut sim, &SimInput { jump: true, yaw, ..SimInput::default() }, 1);
    let (_, e, _, hi2) = run(&mut sim, &SimInput { yaw, ..SimInput::default() }, 120);
    eprintln!("JUMP: start_y={} apex={} end_y={}", s.y, hi.max(hi2), e.y);
    assert!(hi.max(hi2) > s.y + 5.0, "jump apex too low");
    assert!((e.y - s.y).abs() < 1e-3, "did not land on the same floor");
}

#[test]
fn firing_consumes_ammo_flashes_and_reload_refills() {
    let mut sim = engine();
    let yaw = sim.local_player().yaw;
    let before = sim.local_player();
    eprintln!("AMMO before: {}/{} flash={}", before.ammo, before.max_ammo, before.muzzle_flash);
    assert_eq!(before.ammo, before.max_ammo);
    let fire = SimInput { shoot: true, yaw, ..SimInput::default() };
    sim.step(DT, &fire);
    let after = sim.local_player();
    eprintln!("AMMO after 1 shot: {}/{} flash={}", after.ammo, after.max_ammo, after.muzzle_flash);
    assert_eq!(after.ammo, before.ammo - 1);
    assert!(after.muzzle_flash > 0.9);
    // Holding the trigger on a semi-auto weapon inside the fire delay does not fire again.
    for _ in 0..10 {
        sim.step(DT, &fire);
    }
    assert_eq!(sim.local_player().ammo, before.ammo - 1);
    // Flash decays to zero.
    for _ in 0..20 {
        sim.step(DT, &SimInput { yaw, ..SimInput::default() });
    }
    assert_eq!(sim.local_player().muzzle_flash, 0.0);
    // Reload refills the magazine after the reload time.
    sim.step(DT, &SimInput { reload: true, yaw, ..SimInput::default() });
    assert!(sim.local_player().reloading);
    for _ in 0..180 {
        sim.step(DT, &SimInput { yaw, ..SimInput::default() });
    }
    let done = sim.local_player();
    eprintln!("AMMO after reload: {}/{} reloading={}", done.ammo, done.max_ammo, done.reloading);
    assert_eq!(done.ammo, done.max_ammo);
    assert!(!done.reloading);
}

#[test]
fn empty_magazine_auto_reloads_when_trigger_pulled() {
    let mut sim = engine();
    let yaw = sim.local_player().yaw;
    for _ in 0..3 {
        sim.step(DT, &SimInput { shoot: true, yaw, ..SimInput::default() });
        for _ in 0..70 {
            sim.step(DT, &SimInput { yaw, ..SimInput::default() });
        }
    }
    assert_eq!(sim.local_player().ammo, 0);
    sim.step(DT, &SimInput { shoot: true, yaw, ..SimInput::default() });
    assert!(sim.local_player().reloading);
}
