// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/overlay/render.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

extern "C" {
    fn malloc(size: usize) -> *mut u8;
    fn realloc(ptr: *mut u8, size: usize) -> *mut u8;
}

#[inline]
unsafe fn grow_radial_cmd_vec(hdr: *mut u64) {
    let old_cap = *hdr as usize;
    let old_ptr = *hdr.add(1) as *mut u8;
    let new_cap = if old_cap == 0 { 8 } else { old_cap * 2 };
    let new_bytes = new_cap * 208;
    let new_ptr = if old_cap == 0 || old_ptr.is_null() {
        malloc(new_bytes)
    } else {
        realloc(old_ptr, new_bytes)
    };
    if new_ptr.is_null() {
        panic!("radial wheel draw command allocation failed");
    }
    *hdr = new_cap as u64;
    *hdr.add(1) = new_ptr as u64;
}

#[inline]
unsafe fn grow_save_stack(stack_hdr: *mut u64) {
    let old_cap = *stack_hdr as usize;
    let old_ptr = *stack_hdr.add(1) as *mut u8;
    let new_cap = if old_cap == 0 { 8 } else { old_cap * 2 };
    let new_bytes = new_cap * 12;
    let new_ptr = if old_cap == 0 || old_ptr.is_null() {
        malloc(new_bytes)
    } else {
        realloc(old_ptr, new_bytes)
    };
    if new_ptr.is_null() {
        panic!("canvas save stack allocation failed");
    }
    *stack_hdr = new_cap as u64;
    *stack_hdr.add(1) = new_ptr as u64;
}

// evidence=native-exact | addr=0xac4430 | size=89759B | source=crates/kr-hud/src/overlay/render.rs:120 | panic_locs=6
// attributed_module=kr_hud::overlay::render | attr_crate=kr-hud | attr_source=crates/kr-hud/src/overlay/render.rs:120 | confidence=high
pub fn sub_ac4430() {
    todo!()
}

// evidence=native-exact | addr=0xae4810 | size=13788B | source=crates/kr-hud/src/overlay/render.rs:1655 | panic_locs=2
// attributed_module=kr_hud::overlay::render | attr_crate=kr-hud | attr_source=crates/kr-hud/src/overlay/render.rs:1655 | confidence=high
pub fn sub_ae4810() {
    todo!()
}

/// Radial spray/emote wheel renderer lifted 1:1 from `sub_ae7df0`.
// evidence=native-exact | addr=0xae7df0 | size=4231B | source=crates/kr-hud/src/overlay/render.rs:1902 | panic_locs=1
// attributed_module=kr_hud::overlay::render | attr_crate=kr-hud | attr_source=crates/kr-hud/src/overlay/render.rs:1902 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_ae7df0(a1: *mut u8, a2: *mut u8, a3: *const u64, a4: *const u8, a5: u8) -> u8 {
    let mut open = *a1.add(3592);
    if open == 1 {
        let dt = *(a4.add(16) as *const f64);
        *(a1.add(3560) as *mut f64) += dt;
    }
    if *a4.add(85) != 1 {
        return open;
    }
    open ^= 1;
    let timer = *(a1.add(3560) as *const f64);
    let delay = *(a1.add(3584) as *const f64);
    if open != 0 || timer < delay {
        return open;
    }
    let item_count = *(a1.add(3096) as *const usize);
    if a5 != 0 || item_count == 0 {
        return 1;
    }

    // Save canvas state onto stack at a2
    let save_len = *(a2.add(16) as *const usize);
    if save_len == *(a2 as *const usize) {
        grow_save_stack(a2 as *mut u64);
    }
    let save_buf = *(a2.add(8) as *const *mut u8);
    let saved_id = *(a2.add(24) as *const u64);
    let saved_flag = *a2.add(56);
    *(save_buf.add(12 * save_len) as *mut u64) = saved_id;
    *save_buf.add(12 * save_len + 8) = saved_flag;
    *(a2.add(16) as *mut usize) = save_len + 1;

    let canvas = *(a2.add(32) as *const *mut u8);
    let screen_w = *(a4 as *const f64) * 0.5;
    let screen_h = *(a4.add(8) as *const f64) * 0.5;
    let inner_r = screen_h * 0.4;
    let outer_r = inner_r * 1.33;
    let step_rad = core::f64::consts::TAU / (item_count as f64);

    // Apply translate(screen_w, screen_h) to canvas 2D transform at canvas+128
    let m0 = *(canvas.add(128) as *const f32);
    let m1 = *(canvas.add(132) as *const f32);
    let m2 = *(canvas.add(136) as *const f32);
    let m3 = *(canvas.add(140) as *const f32);
    *(canvas.add(144) as *mut f32) += m0 * (screen_w as f32) + m2 * (screen_h as f32);
    *(canvas.add(148) as *mut f32) += m1 * (screen_w as f32) + m3 * (screen_h as f32);

    // Background disk color (#0a0a0a, alpha 0.7) and outer ring line width
    *(canvas.add(240) as *mut f32) = 0.7;
    *(canvas.add(32) as *mut u32) = 0;
    *(canvas.add(36) as *mut f32) = 0.090_196_08;
    *(canvas.add(40) as *mut f32) = 0.090_196_08;
    *(canvas.add(44) as *mut f32) = 0.090_196_08;
    *(canvas.add(48) as *mut f32) = 1.0;

    let lw = inner_r / 1.9;
    *(canvas.add(240) as *mut f32) = 1.0;
    if lw.is_finite() && lw >= 0.0 {
        *(canvas.add(244) as *mut f32) = lw as f32;
    }
    *(canvas.add(80) as *mut u32) = 0;
    *(canvas.add(84) as *mut f32) = 0.811_764_7;
    *(canvas.add(88) as *mut f32) = 0.811_764_7;
    *(canvas.add(92) as *mut f32) = 0.811_764_7;
    *(canvas.add(96) as *mut f32) = 1.0;

    // Selected sector highlight color
    let selected_raw = *(a1.add(3568) as *const i64);
    let selected_idx = if selected_raw > 0 {
        selected_raw as usize
    } else {
        0
    };
    *(canvas.add(84) as *mut f32) = 0.333_333_34;
    *(canvas.add(88) as *mut f32) = 0.674_509_8;
    *(canvas.add(92) as *mut f32) = 0.933_333_34;
    *(canvas.add(96) as *mut f32) = 1.0;

    let items_base = *(a1.add(3088) as *const *const u8);
    let dt = *(a4.add(16) as *const f64);

    // Advance animated preview frame for currently selected item
    if selected_idx < item_count {
        let sel = items_base.add(136 * selected_idx) as *mut u8;
        let has_anim = *(sel.add(32) as *const u64) != 0;
        let frame_count = *(sel.add(40) as *const f64);
        if has_anim && frame_count != 0.0 {
            if *sel.add(48) == 0 {
                *(sel.add(48) as *mut u64) = 1;
                *(sel.add(56) as *mut f64) = 0.0;
            }
            let cur_timer = if *(sel.add(64) as *const u32) == 1 {
                *(sel.add(72) as *const f64)
            } else {
                let period = *(sel.add(128) as *const f64);
                *(sel.add(64) as *mut u64) = 1;
                period
            };
            let next_timer = cur_timer - dt;
            *(sel.add(72) as *mut f64) = next_timer;
            if next_timer <= 0.0 {
                let period = *(sel.add(128) as *const f64);
                *(sel.add(72) as *mut f64) = period;
                let mut frame = *(sel.add(56) as *const f64) + 1.0;
                if frame >= frame_count {
                    frame = 0.0;
                }
                *(sel.add(56) as *mut f64) = frame;
            }
        }
    }

    // Emit one 80x80 quad draw command per wheel item positioned on outer_r
    let mut angle = -0.5 * step_rad;
    let cmd_hdr = canvas.add(288) as *mut u64;
    let uv_default: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
    let atlas_ctx = *(a2.add(40) as *const *const u8);

    for i in 0..item_count {
        let item = items_base.add(136 * i + 32) as *mut u8;
        angle += step_rad;
        let (sin_a, cos_a) = angle.sin_cos();
        let px = cos_a * outer_r - 40.0;
        let py = sin_a * outer_r - 40.0;
        if !px.is_finite() || !py.is_finite() {
            continue;
        }
        // Advance animation state for non-selected animated entries
        if *(item as *const u32) == 1 {
            let fc = *(item.add(8) as *const f64);
            if fc != 0.0 && i != selected_idx {
                let period = *(item.add(96) as *const f64);
                if *(item.add(16) as *const u64) == 0 {
                    *(item.add(16) as *mut u64) = 1;
                    *(item.add(24) as *mut f64) = 0.0;
                }
                if *(item.add(32) as *const u64) == 0 {
                    *(item.add(32) as *mut u64) = 1;
                    *(item.add(40) as *mut f64) = period;
                }
                let t = *(item.add(40) as *const f64) - dt;
                *(item.add(40) as *mut f64) = t;
                if t <= 0.0 {
                    *(item.add(40) as *mut f64) = period;
                    let mut f = *(item.add(24) as *const f64) + 1.0;
                    if f >= fc {
                        f = 0.0;
                    }
                    *(item.add(24) as *mut f64) = f;
                }
            }
        }
        let sprite_idx = if !atlas_ctx.is_null() {
            let count = *(atlas_ctx.add(64) as *const u64);
            if count > 0 { (i as u64 % count) as u32 } else { 0 }
        } else {
            0
        };
        let cmd_len = *(canvas.add(304) as *const u64);
        if cmd_len == *cmd_hdr {
            grow_radial_cmd_vec(cmd_hdr);
        }
        let cmd_ptr = *(canvas.add(296) as *const *mut u8);
        let dst = cmd_ptr.add((208 * cmd_len) as usize);
        *(dst as *mut u64) = 0x8000_0000_0000_0003u64;
        core::ptr::copy_nonoverlapping(canvas.add(128), dst.add(8), 40);
        *(dst.add(48) as *mut u32) = sprite_idx;
        core::ptr::copy_nonoverlapping(uv_default.as_ptr() as *const u8, dst.add(52), 16);
        *(dst.add(68) as *mut f32) = px as f32;
        *(dst.add(72) as *mut f32) = py as f32;
        *(dst.add(76) as *mut f32) = 80.0;
        *(dst.add(80) as *mut f32) = 80.0;
        *(dst.add(84) as *mut u32) = *(canvas.add(240) as *const u32);
        *(canvas.add(304) as *mut u64) = cmd_len + 1;
        *(canvas.add(424) as *mut u64) = (*(canvas.add(424) as *const u64)).wrapping_add(1);
    }

    // Pop canvas save stack
    let cur_len = *(a2.add(16) as *const usize);
    if cur_len != 0 {
        let next_len = cur_len - 1;
        *(a2.add(16) as *mut usize) = next_len;
        let sb = *(a2.add(8) as *const *const u8);
        *(a2.add(24) as *mut u64) = *(sb.add(12 * next_len) as *const u64);
        *a2.add(56) = *sb.add(12 * next_len + 8);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" {
        fn free(ptr: *mut u8);
    }

    #[test]
    fn test_ae7df0_radial_wheel_emits_quads() {
        let mut wheel = vec![0u8; 4096];
        let mut state = vec![0u8; 64];
        let mut canvas = vec![0u8; 512];
        let mut viewport = vec![0u8; 128];
        let mut items = vec![0u8; 136 * 3];
        let dummy_atlas = [0u64; 2];

        unsafe {
            // Identity 2D matrix at canvas+128
            *(canvas.as_mut_ptr().add(128) as *mut f32) = 1.0;
            *(canvas.as_mut_ptr().add(140) as *mut f32) = 1.0;

            *(state.as_mut_ptr().add(32) as *mut u64) = canvas.as_mut_ptr() as u64;
            *(viewport.as_mut_ptr() as *mut f64) = 1280.0;
            *(viewport.as_mut_ptr().add(8) as *mut f64) = 720.0;
            *(viewport.as_mut_ptr().add(16) as *mut f64) = 16.0;
            viewport[85] = 1;

            wheel[3592] = 1;
            *(wheel.as_mut_ptr().add(3584) as *mut f64) = 10.0;
            *(wheel.as_mut_ptr().add(3088) as *mut u64) = items.as_mut_ptr() as u64;
            *(wheel.as_mut_ptr().add(3096) as *mut u64) = 3;

            let ret = sub_ae7df0(
                wheel.as_mut_ptr(),
                state.as_mut_ptr(),
                dummy_atlas.as_ptr(),
                viewport.as_ptr(),
                0,
            );
            assert_eq!(ret, 0);
            assert_eq!(*(canvas.as_ptr().add(304) as *const u64), 3);
            assert_eq!(*(canvas.as_ptr().add(424) as *const u64), 3);
            let cmd_ptr = *(canvas.as_ptr().add(296) as *const *mut u8);
            assert_eq!(*(cmd_ptr.add(76) as *const f32), 80.0);
            assert_eq!(*(cmd_ptr.add(80) as *const f32), 80.0);
            free(cmd_ptr);
            let save_ptr = *(state.as_ptr().add(8) as *const *mut u8);
            if !save_ptr.is_null() {
                free(save_ptr);
            }
        }
    }
}
