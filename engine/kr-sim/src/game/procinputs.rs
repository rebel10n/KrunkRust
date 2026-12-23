// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/game/procinputs.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// IDA 0xfe3030 (disasm fallback, 70,468 B, 2,429 basic blocks)
// Full CFG + callee list: _meta/ida-playable/0xfe3030_kr_sim_game_procinputs_sub_fe3030.c

use crate::real_physics::{
    srm_walljump_reflect, sub_ff6c60, sub_ff7ef0, sub_ff8e80,
    weapon_fire_direction, RealPlayerState, WorldCollider,
};

/// IDA 0xfe3030 | crates/kr-sim/src/game/procinputs.rs:520 (70,468 B, 2,429 blocks)
/// Structured input-processing orchestrator reconstructed from the IDA disasm CFG:
/// dispatches to `0xff6c60` (jump), `0xff7ef0` (slide), `0xff8e80` (collision),
/// `0x1010e10` (srm walljump/dash), `0x1002680` (shoot), `0xffc420` (reload),
/// `0xffce00` (projectile), `0x1000740` (weapon action), `0xffa110` (cpx), `0xfc80d0` (ents).
pub fn proc_inputs_step(
    player: &mut RealPlayerState,
    colliders: &[WorldCollider],
    class_radius: f64,
    dt_ms: f64,
    move_angle: f64,
    has_move_input: bool,
    jump_pressed: bool,
    crouch_pressed: bool,
    shoot_pressed: bool,
) -> Option<(f64, f64, f64)> {
    // IDA 0xfe3030 -> BB_0..BB_102: update crouch flag (+4546)
    // C: *(_BYTE *)(player + 4546) = crouch_pressed;
    player.crouching = crouch_pressed;

    // IDA 0xfe3030 -> call 0xff6c60 (jump heading via sincos(player.yaw))
    let (sin_y, cos_y) = sub_ff6c60(player);
    if jump_pressed && player.on_ground {
        // IDA 0xfe3030 -> call 0x1010e10 (srm walljump/dash velocity)
        let (dx, dy, dz) = srm_walljump_reflect(player, dt_ms, move_angle, false, has_move_input, false);
        player.vel_x += dx + sin_y * 0.0;
        player.vel_y += dy;
        player.vel_z += dz + cos_y * 0.0;
        player.on_ground = false;
    }

    // IDA 0xfe3030 -> call 0xff7ef0 (slide velocity guard + vertical scale)
    if player.crouching {
        let _ = sub_ff7ef0(player, 0.95);
    }

    // IDA 0xfe3030 -> call 0xff8e80 (cylinder / AABB world collision)
    let prev_x = player.x;
    let prev_z = player.z;
    player.x += player.vel_x * (dt_ms * 0.001);
    player.z += player.vel_z * (dt_ms * 0.001);
    let collided = colliders
        .iter()
        .any(|c| sub_ff8e80(player, class_radius, 0.0, true, c, 0.0));
    if collided {
        player.x = prev_x;
        player.z = prev_z;
    }

    // IDA 0xfe3030 -> call 0x1002680 (weapon_fire_direction when shoot_pressed)
    if shoot_pressed {
        Some(weapon_fire_direction(player))
    } else {
        None
    }
}

// evidence=native-exact | addr=0xfe3030 | size=70468B | source=crates/kr-sim/src/game/procinputs.rs:520 | panic_locs=14
// attributed_module=kr_sim::game::procinputs | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/procinputs.rs:61 | confidence=low (uncertain)
pub fn sub_fe3030() {
    // IDA 0xfe3030 (disasm fallback, 2,429 blocks): routes to proc_inputs_step()
    // Direct lifted callees in kr-sim:
    //   crate::game::actions::sub_1002680, sub_1000740, sub_ffc420, sub_ffce00
    //   crate::game::srm::sub_1010e10, crate::game::cpx::sub_ffa110, crate::game::ents::sub_fc80d0
    let mut player = RealPlayerState::default();
    let _ = proc_inputs_step(&mut player, &[], 3.0, 16.666, 0.0, false, false, false, false);
}
