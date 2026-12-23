//! Kill plane on the real official Burg: a player pushed below `death_y` (-100) is put back on the
//! spawn of its id with zero velocity (`sim.rs` `step_vertical`). Needs the official maps
//! (`KRUNKER_NATIVE_ASSETS_DIR` or the devbox default); skips when they are missing.

use kr_server::sim::{step_vertical, PlayerSim, SpatialWorld};

#[test]
fn player_below_death_y_respawns_on_map_spawn() {
    let maps = kr_assets::tex_loader::native_assets_dir().join("maps/official/00_burg.json");
    if !maps.is_file() {
        eprintln!("SKIP kill_plane: {} missing", maps.display());
        return;
    }
    let world = SpatialWorld::load_default_burg();
    assert_eq!(world.death_y, -100.0);
    let spawn = world.spawn_for_index(3);
    // Far outside the map footprint: nothing to stand on.
    let mut p = PlayerSim::new(3, "faller".to_string(), 0, [5000.0, -60.0, 5000.0]);
    p.vel_y = -50.0;
    let mut fell_ticks = 0;
    let mut respawned_at = None;
    for tick in 0..400 {
        step_vertical(&mut p, &world, 0.05);
        if p.y < -90.0 && fell_ticks == 0 {
            fell_ticks = tick;
        }
        if p.x < 1000.0 {
            respawned_at = Some(tick);
            break;
        }
    }
    eprintln!(
        "KILLPLANE server death_y={} spawn_for_index(3)={spawn:?} fell_below -90 at tick {fell_ticks}, respawned at tick {respawned_at:?}, pos=({}, {}, {}) vel=({}, {}, {}) on_ground={}",
        world.death_y, p.x, p.y, p.z, p.vel_x, p.vel_y, p.vel_z, p.on_ground
    );
    let t = respawned_at.expect("player never respawned after crossing death_y");
    assert!(t > 0);
    assert_eq!([p.x, p.y, p.z], spawn);
    assert_eq!((p.vel_x, p.vel_y, p.vel_z), (0.0, 0.0, 0.0));
    assert!(p.on_ground);
}
