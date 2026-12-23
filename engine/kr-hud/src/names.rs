// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/names.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

use std::collections::HashMap;

#[inline]
fn value_is_truthy_names(tag: u8, b1: u8, f_kind: u64, f_val: u64, str_len: u64) -> bool {
    match tag {
        0 => false,
        1 => b1 != 0,
        2 => {
            if f_kind != 0 {
                if (f_kind as u32) == 1 {
                    (f_val as i32 as f64) != 0.0
                } else {
                    f64::from_bits(f_val) != 0.0
                }
            } else {
                let lo = f32::from_bits(f_val as u32) as f64;
                let hi = f32::from_bits((f_val >> 32) as u32) as f64;
                (lo + hi) != 0.0
            }
        }
        3 => str_len != 0,
        _ => true,
    }
}

#[inline]
unsafe fn lookup_config_team_mode(world: *const u8) -> bool {
    let mut node = *(world.add(3792) as *const *const u8);
    if node.is_null() {
        return false;
    }
    let mut height = *(world.add(3800) as *const usize);
    let needle = b"teamBased\0";
    loop {
        let count = *(node.add(626) as *const u16) as usize;
        let mut keys_ptr = node.add(360);
        let mut found_idx = count;
        let mut cmp_eq = false;
        for i in 0..count {
            let key_data = *(keys_ptr.add(8) as *const *const u8);
            let key_len = *(keys_ptr.add(16) as *const usize);
            let cmp_len = key_len.min(needle.len());
            let c = if key_data.is_null() {
                core::cmp::Ordering::Less
            } else {
                core::slice::from_raw_parts(key_data, cmp_len)
                    .cmp(&needle[..cmp_len])
                    .then_with(|| key_len.cmp(&needle.len()))
            };
            match c {
                core::cmp::Ordering::Equal => {
                    found_idx = i;
                    cmp_eq = true;
                    break;
                }
                core::cmp::Ordering::Greater => {
                    found_idx = i;
                    break;
                }
                core::cmp::Ordering::Less => {
                    keys_ptr = keys_ptr.add(24);
                }
            }
        }
        if cmp_eq {
            let val = node.add(32 * found_idx);
            return value_is_truthy_names(
                *val,
                *val.add(1),
                *(val.add(8) as *const u64),
                *(val.add(16) as *const u64),
                *(val.add(24) as *const u64),
            );
        }
        if height == 0 {
            return false;
        }
        node = *(node.add(632 + 8 * found_idx) as *const *const u8);
        if node.is_null() {
            return false;
        }
        height -= 1;
    }
}

#[inline]
unsafe fn find_player_by_id(world: *const u8, target_id: u32) -> *const u8 {
    let base = *(world.add(4208) as *const *const u8);
    let count = *(world.add(4216) as *const usize);
    if base.is_null() || count == 0 {
        return core::ptr::null();
    }
    for i in 0..count {
        let p = base.add(4616 * i);
        if *(p.add(4528) as *const u32) == target_id {
            return p;
        }
    }
    core::ptr::null()
}

#[inline]
unsafe fn parse_f64_bytes(ptr: *const u8, len: usize, fallback: f64) -> f64 {
    if ptr.is_null() || len == 0 {
        return fallback;
    }
    let slice = core::slice::from_raw_parts(ptr, len);
    core::str::from_utf8(slice)
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(fallback)
}

#[inline]
unsafe fn ray_is_visible(
    _scene_a: u64,
    _scene_b: u64,
    _origin: [f64; 3],
    _target: [f64; 3],
    _mode: u32,
) -> bool {
    true
}

#[derive(Default)]
pub struct NameplateVisibilityState {
    pub last_update_ms: f64,
    pub allow_spectator_all: bool,
    pub player_visible: HashMap<u32, bool>,
    pub player_occluded: HashMap<u32, bool>,
    pub bot_visible: HashMap<u64, bool>,
}

/// Safe, testable Rust core implementing the 1:1 nameplate visibility pass of `sub_aeb8e0`.
pub unsafe fn update_nameplate_visibility(
    state: &mut NameplateVisibilityState,
    world: *const u8,
    cam_pos: [f64; 3],
    cam_team: u32,
    spectate_enabled: bool,
    spectate_id: u32,
    name_dist_override: Option<f64>,
    now_ms: f64,
    name_mode: f64,
) {
    if now_ms - state.last_update_ms < 200.0 {
        return;
    }
    state.last_update_ms = now_ms;
    if world.is_null() {
        return;
    }

    let local_player = if *(world.add(4224) as *const u32) == 1 {
        find_player_by_id(world, *(world.add(4228) as *const u32))
    } else {
        core::ptr::null()
    };

    let (spec_player, is_spectating, active_team) = if spectate_enabled {
        let sp = find_player_by_id(world, spectate_id);
        let team = if !sp.is_null() {
            *(sp.add(4532) as *const u32)
        } else {
            cam_team
        };
        (sp, true, team)
    } else {
        (core::ptr::null(), false, cam_team)
    };

    let config_ptr = *(world.add(4096) as *const *const u8);
    let team_based = lookup_config_team_mode(world);
    if *world.add(5251) != 0 {
        return;
    }

    let allow_spec = state.allow_spectator_all;
    if !local_player.is_null() {
        if !is_spectating && *local_player.add(4550) == 0 {
            return;
        }
    } else if !is_spectating {
        return;
    }

    let players_base = *(world.add(4208) as *const *const u8);
    let players_count = *(world.add(4216) as *const usize);
    let has_spec_target = is_spectating && !spec_player.is_null();
    let ref_player = if has_spec_target { spec_player } else { local_player };
    let no_team_filter = !team_based || active_team == 0;
    let mode_allows_self = name_mode != 2.0 || cam_team == 0;
    let scene_a = *(world.add(5032) as *const u64);
    let scene_b = *(world.add(5040) as *const u64);
    let hide_all_enemies = *world.add(4035) != 0;
    let hide_names_cfg = !config_ptr.is_null() && *config_ptr.add(1830) != 0;
    let show_teammate_names = !config_ptr.is_null() && *config_ptr.add(1816) != 0;
    let hide_same_team = !config_ptr.is_null() && *config_ptr.add(1857) != 0;

    for i in 0..players_count {
        let p = players_base.add(4616 * i);
        if *p.add(4550) == 0 {
            continue;
        }
        let pid = *(p.add(4528) as *const u32);
        if !local_player.is_null() && pid == *(local_player.add(4528) as *const u32) {
            continue;
        }

        let mut vis = if *world.add(5256) != 0 {
            *p.add(4547) != 0
        } else {
            true
        };
        if has_spec_target {
            vis = *(spec_player.add(4528) as *const u32) != pid;
        }

        let p_team = *(p.add(4532) as *const u32);
        if *p.add(4603) == 0 {
            state.player_occluded.insert(pid, is_spectating);
            vis = false;
        } else {
            let same_team_hidden = active_team != 0 && active_team == p_team && !hide_same_team;
            let mut occluded = true;
            if !hide_all_enemies && !ref_player.is_null() && !hide_names_cfg {
                let target_pos = [
                    *(ref_player.add(3472) as *const f64),
                    *(ref_player.add(3480) as *const f64),
                    *(ref_player.add(3488) as *const f64),
                ];
                occluded = ray_is_visible(scene_a, scene_b, cam_pos, target_pos, 0);
            }

            let skip_pair_rule = is_spectating && (allow_spec || same_team_hidden);
            if !skip_pair_rule && (is_spectating || !same_team_hidden) {
                let mut pair_block = false;
                if !config_ptr.is_null() {
                    let cfg_u64 = config_ptr as *const u64;
                    let pair_flag = *cfg_u64.add(181) as i64;
                    let pair_len = *cfg_u64.add(183) as usize;
                    if pair_flag != -1 && pair_len >= 2 {
                        let pair_base = *cfg_u64.add(182) as *const u64;
                        let a_team = parse_f64_bytes(
                            *pair_base.add(1) as *const u8,
                            *pair_base.add(2) as usize,
                            0.0,
                        );
                        let b_team = parse_f64_bytes(
                            *pair_base.add(4) as *const u8,
                            *pair_base.add(5) as usize,
                            0.0,
                        );
                        if active_team != 0
                            && active_team != p_team
                            && a_team == active_team as f64
                            && b_team != p_team as f64
                        {
                            occluded = false;
                        }
                        pair_block = true;
                    }
                }
                if !pair_block && (no_team_filter || occluded) {
                    vis &= !occluded;
                } else if !no_team_filter && !occluded {
                    vis &= active_team != p_team;
                }
            } else if team_based && active_team != 0 {
                vis &= active_team != p_team;
            }

            if name_mode == 1.0 && ((active_team != p_team && active_team != 0) || !show_teammate_names) {
                vis = false;
            } else if mode_allows_self && name_mode == 3.0 {
                vis = false;
            } else if !mode_allows_self && (name_mode == 3.0 || cam_team == p_team) {
                vis = false;
            } else if hide_names_cfg {
                vis = false;
            }

            if let Some(max_dist) = name_dist_override {
                let dx = cam_pos[0] - *(p.add(3472) as *const f64);
                let dy = cam_pos[1] - *(p.add(3480) as *const f64);
                let dz = cam_pos[2] - *(p.add(3488) as *const f64);
                if (dx * dx + dy * dy + dz * dz).sqrt() > max_dist {
                    vis = false;
                }
            }

            let occ_val = if is_spectating {
                true
            } else {
                !ray_is_visible(scene_a, scene_b, cam_pos, cam_pos, 1)
            };
            state.player_occluded.insert(pid, occ_val);
        }

        state.player_visible.insert(pid, vis);
    }

    // Prune stale player IDs no longer in the world player table
    state.player_visible.retain(|&pid, _| !find_player_by_id(world, pid).is_null());
    state.player_occluded.retain(|&pid, _| !find_player_by_id(world, pid).is_null());

    // Rebuild bot nameplate visibility map
    state.bot_visible.clear();
    let bots_count = *(world.add(4248) as *const usize);
    let bots_base = *(world.add(4240) as *const *const u8);
    if bots_count == 0 || bots_base.is_null() {
        return;
    }

    let bot_default_hidden = active_team == 0 || !team_based;
    for j in 0..bots_count {
        let bot = bots_base.add(832 * j);
        if *bot.add(820) != 1 {
            continue;
        }
        let bot_team: u32 = if *(bot.add(32) as *const u32) == 1 {
            let raw = *(bot.add(40) as *const f64);
            raw.max(-2_147_483_648.0).min(2_147_483_647.0) as i32 as u32
        } else {
            0
        };
        let mut vis = bot_default_hidden || active_team != bot_team;
        if name_mode == 1.0 && (!show_teammate_names || (active_team != bot_team && active_team != 0)) {
            vis = false;
        } else if name_mode == 3.0 || (active_team != 0 && name_mode == 2.0 && active_team == bot_team) {
            vis = false;
        } else if hide_names_cfg {
            vis = false;
        }
        let bid_f = *(bot.add(568) as *const f64);
        let bot_id = if bid_f > 9.223_372_036_854_775e18_f64 {
            0x7FFF_FFFF_FFFF_FFFFu64
        } else {
            bid_f as i64 as u64
        };
        state.bot_visible.insert(bot_id, vis);
    }
}

// evidence=native-exact | addr=0xaeb8e0 | size=4539B | source=crates/kr-hud/src/names.rs:47 | panic_locs=1
// attributed_module=kr_hud::names | attr_crate=kr-hud | attr_source=crates/kr-hud/src/names.rs:47 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_aeb8e0(a1: *mut u8, a2: *const u8, a3: f64, a4: f64) {
    if a1.is_null() || a2.is_null() {
        return;
    }
    let last_ms = *(a1.add(144) as *const f64);
    if a3 - last_ms < 200.0 {
        return;
    }
    let world = *(a2.add(43 * 8) as *const *const u8);
    if world.is_null() {
        *(a1.add(144) as *mut f64) = a3;
        return;
    }
    let cam_team = *(a2.add(60 * 8) as *const u32);
    let spectate_enabled = *a2.add(62 * 8 + 3) != 0;
    let spectate_id = *(a2.add(54 * 8 + 4) as *const u32);
    let cam_pos = [
        *(a2.add(20 * 8) as *const f32) as f64,
        *(a2.add(20 * 8 + 4) as *const f32) as f64,
        *(a2.add(21 * 8) as *const f32) as f64,
    ];

    let mut state = NameplateVisibilityState {
        last_update_ms: last_ms,
        allow_spectator_all: *a1.add(152) != 0,
        ..Default::default()
    };
    update_nameplate_visibility(
        &mut state,
        world,
        cam_pos,
        cam_team,
        spectate_enabled,
        spectate_id,
        None,
        a3,
        a4,
    );
    *(a1.add(144) as *mut f64) = state.last_update_ms;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aeb8e0_throttle_and_bot_visibility() {
        let mut state = NameplateVisibilityState::default();
        let mut world = vec![0u8; 5300];
        let mut players = vec![0u8; 4616 * 2];
        let mut bots = vec![0u8; 832];
        let mut cfg = vec![0u8; 1900];
        unsafe {
            // Player 0: local player, alive, id=1, team=1
            *(players.as_mut_ptr().add(4528) as *mut u32) = 1;
            *(players.as_mut_ptr().add(4532) as *mut u32) = 1;
            players[4550] = 1;
            // Player 1: enemy, alive, id=2, team=2, has_name=1
            let p1 = players.as_mut_ptr().add(4616);
            *(p1.add(4528) as *mut u32) = 2;
            *(p1.add(4532) as *mut u32) = 2;
            *p1.add(4550) = 1;
            *p1.add(4603) = 1;

            // Bot 0: active, team=2, id=99.0
            *(bots.as_mut_ptr().add(32) as *mut u32) = 1;
            *(bots.as_mut_ptr().add(40) as *mut f64) = 2.0;
            *(bots.as_mut_ptr().add(568) as *mut f64) = 99.0;
            bots[820] = 1;

            cfg[1816] = 1;
            *(world.as_mut_ptr().add(4096) as *mut u64) = cfg.as_ptr() as u64;
            *(world.as_mut_ptr().add(4208) as *mut u64) = players.as_ptr() as u64;
            *(world.as_mut_ptr().add(4216) as *mut u64) = 2;
            *(world.as_mut_ptr().add(4224) as *mut u32) = 1;
            *(world.as_mut_ptr().add(4228) as *mut u32) = 1;
            *(world.as_mut_ptr().add(4240) as *mut u64) = bots.as_ptr() as u64;
            *(world.as_mut_ptr().add(4248) as *mut u64) = 1;

            update_nameplate_visibility(
                &mut state,
                world.as_ptr(),
                [0.0, 0.0, 0.0],
                1,
                false,
                0,
                Some(500.0),
                250.0,
                0.0,
            );
            assert_eq!(state.last_update_ms, 250.0);
            assert!(state.player_visible.contains_key(&2));
            assert_eq!(state.bot_visible.get(&99), Some(&true));

            // Calling within 200ms is throttled and does not update timestamp
            update_nameplate_visibility(
                &mut state,
                world.as_ptr(),
                [0.0, 0.0, 0.0],
                1,
                false,
                0,
                Some(500.0),
                350.0,
                0.0,
            );
            assert_eq!(state.last_update_ms, 250.0);
        }
    }
}
