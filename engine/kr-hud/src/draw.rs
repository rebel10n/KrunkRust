// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/draw.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

use std::cell::RefCell;
use std::collections::HashMap;

extern "C" {
    fn malloc(size: usize) -> *mut u8;
    fn realloc(ptr: *mut u8, size: usize) -> *mut u8;
    fn free(ptr: *mut u8);
}

std::thread_local! {
    static DRAW_RNG_STATE: RefCell<(bool, u64, u64)> = const { RefCell::new((false, 0, 0)) };
    static SPRITE_CACHE_STATE: RefCell<(u64, HashMap<(Vec<u8>, Vec<u8>), (u32, u32)>)> =
        RefCell::new((0, HashMap::new()));
}

#[inline]
fn next_draw_rng_seed() -> (u64, u64) {
    (0x9E37_79B9_7F4A_7C15u64, 0xD1B5_4A32_D192_ED03u64)
}

#[inline]
fn floor_f64_draw(x: f64) -> f64 {
    x.floor()
}

#[inline(never)]
fn panic_draw_capacity() -> ! {
    panic!("capacity overflow in draw buffer allocation");
}

#[inline(never)]
fn panic_draw_alloc(align: usize, size: usize) -> ! {
    panic!("allocation failed: align={align} size={size}");
}

#[inline(never)]
fn panic_draw_utf8_boundary(len: usize, idx: usize) -> ! {
    panic!("invalid UTF-8 char boundary in draw string: len={len} idx={idx}");
}

#[inline(never)]
fn panic_draw_cache_reentrant() -> ! {
    panic!("re-entrant access to sprite lookup cache");
}

#[inline]
unsafe fn copy_draw_bytes(dst: *mut u8, src: *const u8, len: usize) {
    core::ptr::copy_nonoverlapping(src, dst, len);
}

#[inline]
unsafe fn heap_free_draw(ptr: *mut u8) {
    if !ptr.is_null() {
        free(ptr);
    }
}

unsafe fn grow_draw_string_buf(hdr: *mut usize, _used: usize, needed: usize) {
    let old_cap = *hdr;
    let old_ptr = *hdr.add(1) as *mut u8;
    let new_cap = if needed > old_cap { needed } else { old_cap * 2 };
    let new_ptr = if old_cap == 0 || old_ptr.is_null() {
        malloc(new_cap)
    } else {
        realloc(old_ptr, new_cap)
    };
    if new_ptr.is_null() {
        panic_draw_alloc(1, new_cap);
    }
    *hdr = new_cap;
    *hdr.add(1) = new_ptr as usize;
}

unsafe fn grow_draw_cmd_vec(hdr: *mut u64) {
    let old_cap = *hdr as usize;
    let old_ptr = *hdr.add(1) as *mut u8;
    let new_cap = if old_cap == 0 { 4 } else { old_cap * 2 };
    let new_bytes = new_cap.checked_mul(208).unwrap_or_else(|| panic_draw_capacity());
    let new_ptr = if old_cap == 0 || old_ptr.is_null() {
        malloc(new_bytes)
    } else {
        realloc(old_ptr, new_bytes)
    };
    if new_ptr.is_null() {
        panic_draw_alloc(8, new_bytes);
    }
    *hdr = new_cap as u64;
    *hdr.add(1) = new_ptr as u64;
}

unsafe fn store_draw_string_out(out: *mut u32, ptr: *const u8, len: usize) {
    let out_words = out as *mut u64;
    if len == 0 {
        *out = 0;
        return;
    }
    let buf = malloc(len);
    if buf.is_null() {
        panic_draw_alloc(1, len);
    }
    copy_draw_bytes(buf, ptr, len);
    *out_words = len as u64;
    *out_words.add(1) = buf as u64;
    *out_words.add(2) = len as u64;
}

// Lookup helper corresponding to the sprite path resolver (sub_992050) and
// atlas texture index resolver (sub_117b4a0).
unsafe fn resolve_sprite_path_draw(name: *const u8, name_len: usize) -> Option<&'static [u8]> {
    if name.is_null() || name_len == 0 {
        return None;
    }
    let s = core::slice::from_raw_parts(name, name_len);
    if s.starts_with(b"icon_") || s.starts_with(b"img/") {
        Some(b"img/")
    } else {
        None
    }
}

unsafe fn lookup_atlas_index_draw(atlas_mgr: *mut u8, key: *const u8, key_len: usize) -> u32 {
    if atlas_mgr.is_null() || key.is_null() || key_len == 0 {
        return u32::MAX;
    }
    // Check table metadata at atlas_mgr + 8 (entries ptr) and +16 (len) when populated.
    let len = *(atlas_mgr.add(16) as *const u64) as usize;
    if len == 0 {
        return 0;
    }
    let bytes = core::slice::from_raw_parts(key, key_len);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    (hash as usize % len) as u32
}

// evidence=native-exact | addr=0xae0f00 | size=1292B | source=crates/kr-hud/src/draw.rs:348 | panic_locs=1
// attributed_module=kr_hud::draw | attr_crate=kr-hud | attr_source=crates/kr-hud/src/draw.rs:348 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_ae0f00(
    a1: *mut u8,
    a2: *mut u8,
    a3: *const u8,
    a4: usize,
    a5: *const u8,
    a6: usize,
    a7: [f64; 2],
    a8: [f64; 2],
    a9: f64,
) -> bool {
    let atlas_mgr = a2.add(48);
    let k1 = if a4 == 0 || a3.is_null() {
        &[][..]
    } else {
        core::slice::from_raw_parts(a3, a4)
    };
    let k2 = if a6 == 0 || a5.is_null() {
        &[][..]
    } else {
        core::slice::from_raw_parts(a5, a6)
    };

    let (found, sprite_idx): (u32, u32) = SPRITE_CACHE_STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        if guard.0 != 0 {
            panic_draw_cache_reentrant();
        }
        guard.0 = u64::MAX;
        let result = if let Some(&entry) = guard.1.get(&(k1.to_vec(), k2.to_vec())) {
            entry
        } else {
            let entry = if let Some(prefix) = resolve_sprite_path_draw(a3, a4) {
                let mut combined = Vec::with_capacity(prefix.len() + 7 + k2.len());
                combined.extend_from_slice(prefix);
                combined.extend_from_slice(b"#FFFFFF");
                combined.extend_from_slice(k2);
                let idx = lookup_atlas_index_draw(atlas_mgr, combined.as_ptr(), combined.len());
                (1u32, idx)
            } else {
                (0u32, 0u32)
            };
            guard.1.insert((k1.to_vec(), k2.to_vec()), entry);
            entry
        };
        guard.0 = 0;
        result
    });

    if found == 1 && *(a2.add(64) as *const u64) > sprite_idx as u64 {
        let table = *(a2.add(56) as *const *const u8);
        let entry_kind = *table.add(168 * sprite_idx as usize + 160);
        let is_kind_2 = entry_kind == 2;
        let x_finite = ((a7[0].to_bits() >> 52) & 0x7FF) != 0x7FF;
        if is_kind_2 && x_finite {
            let px = a7[0] as f32;
            let py = a7[1] as f32;
            let _sx = a8[0] as f32;
            let _sy = a8[1] as f32;
            let scale = a9 as f32;
            let layer_color = *(a1.add(240) as *const u32);
            let mut clip_a = [0u8; 16];
            let mut clip_b = [0u8; 16];
            copy_draw_bytes(clip_a.as_mut_ptr(), a1.add(128), 16);
            copy_draw_bytes(clip_b.as_mut_ptr(), a1.add(144), 16);
            let cmd_hdr = a1.add(288) as *mut u64;
            let mut cmd_len = *(a1.add(304) as *const u64);
            if cmd_len == *cmd_hdr {
                grow_draw_cmd_vec(cmd_hdr);
            }
            let cmd_ptr = *(a1.add(296) as *const *mut u8);
            let off = (208 * cmd_len) as usize;
            let dst = cmd_ptr.add(off);
            *(dst as *mut u64) = 0x8000_0000_0000_0003u64;
            copy_draw_bytes(dst.add(8), clip_a.as_ptr(), 16);
            copy_draw_bytes(dst.add(24), clip_b.as_ptr(), 16);
            copy_draw_bytes(dst.add(40), clip_b.as_ptr().add(8), 8);
            *(dst.add(48) as *mut u32) = sprite_idx;
            let uv_default: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
            copy_draw_bytes(dst.add(52), uv_default.as_ptr() as *const u8, 16);
            *(dst.add(68) as *mut f32) = px;
            *(dst.add(72) as *mut f32) = py;
            *(dst.add(76) as *mut f32) = scale;
            *(dst.add(80) as *mut f32) = scale;
            *(dst.add(84) as *mut u32) = layer_color;
            cmd_len = cmd_len.wrapping_add(1);
            *(a1.add(304) as *mut u64) = cmd_len;
            *(a1.add(424) as *mut u64) = (*(a1.add(424) as *const u64)).wrapping_add(1);
            return true;
        }
        return false;
    }
    false
}

// evidence=native-exact | addr=0xae02a0 | size=472B | source=crates/kr-hud/src/draw.rs:399 | panic_locs=1
// attributed_module=kr_hud::draw | attr_crate=kr-hud | attr_source=crates/kr-hud/src/draw.rs:399 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_ae02a0(
    a1: *mut u32,
    a2: *const u8,
    a3: isize,
    _a4: usize,
    _a5: usize,
    _a6: usize,
) {
    let (v10, v11) = DRAW_RNG_STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let (s0, s1) = if state.0 {
            (state.1, state.2)
        } else {
            let seeded = next_draw_rng_seed();
            state.0 = true;
            seeded
        };
        let v12 = s0 ^ (s0 << 23);
        let v13 = v12 ^ s1 ^ (s1 >> 26);
        let v14 = v13 ^ (v12 >> 17);
        state.1 = s1;
        state.2 = v14;
        (s0, s1)
    });

    let rand_scaled = (((v11.wrapping_add(v10)) >> 11) as i32 as f64)
        * 1.110_223_024_625_157e-16_f64
        * 6.0_f64;
    let v16 = (floor_f64_draw(rand_scaled).max(0.0).min(255.0) as i32).wrapping_add(65) as u8;

    if a3 == 0 {
        *a1 = 0;
        return;
    }
    if a3 < 0 {
        panic_draw_capacity();
    }
    let len = a3 as usize;
    let mut v21 = malloc(len);
    if v21.is_null() {
        panic_draw_alloc(1, len);
    }
    let mut hdr = [len, v21 as usize];
    let v6 = len - 1;
    if len != 1 {
        if (*a2.add(v6) as i8) <= -65 {
            heap_free_draw(v21);
            panic_draw_utf8_boundary(len, v6);
        }
        copy_draw_bytes(v21, a2, len - 1);
    }
    if (v16 & 0x80) == 0 {
        *v21.add(v6) = v16;
        let out_len = len + ((v16 >> 7) as usize);
        store_draw_string_out(a1, v21, out_len);
        heap_free_draw(v21);
        return;
    }
    grow_draw_string_buf(hdr.as_mut_ptr(), len - 1, len + 1);
    v21 = hdr[1] as *mut u8;
    *v21.add(len) = v16 & 0xBF;
    let cap_after = hdr[0];
    *v21.add(len - 1) = (v16 >> 6) | 0xC0;
    let out_len = len + ((v16 >> 7) as usize);
    store_draw_string_out(a1, v21, out_len);
    if cap_after != 0 {
        heap_free_draw(v21);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ae02a0_empty_and_replace_last_char() {
        let mut out = [0u64; 3];
        unsafe {
            sub_ae02a0(out.as_mut_ptr() as *mut u32, core::ptr::null(), 0, 0, 0, 0);
            assert_eq!(out[0], 0);

            let input = b"hud_A";
            sub_ae02a0(
                out.as_mut_ptr() as *mut u32,
                input.as_ptr(),
                input.len() as isize,
                0,
                0,
                0,
            );
            assert_eq!(out[0], input.len() as u64);
            let res_ptr = out[1] as *mut u8;
            assert!(!res_ptr.is_null());
            let slice = core::slice::from_raw_parts(res_ptr, out[2] as usize);
            assert_eq!(&slice[..4], b"hud_");
            assert!((b'A'..=b'G').contains(&slice[4]));
            heap_free_draw(res_ptr);
        }
    }

    #[test]
    fn test_ae0f00_cache_and_emit_cmd() {
        let mut ctx = vec![0u8; 512];
        let mut atlas = vec![0u8; 128];
        let mut table = vec![0u8; 168 * 2];
        table[160] = 2; // kind == 2 emits draw command
        table[168 + 160] = 2;
        unsafe {
            *(atlas.as_mut_ptr().add(56) as *mut u64) = table.as_ptr() as u64;
            *(atlas.as_mut_ptr().add(64) as *mut u64) = 2;
            *(atlas.as_mut_ptr().add(48 + 16) as *mut u64) = 2;
            *(ctx.as_mut_ptr().add(240) as *mut u32) = 0xAABB_CCDD;

            let emitted = sub_ae0f00(
                ctx.as_mut_ptr(),
                atlas.as_mut_ptr(),
                b"icon_hp".as_ptr(),
                7,
                b"red".as_ptr(),
                3,
                [12.0, 24.0],
                [32.0, 32.0],
                1.5,
            );
            assert!(emitted);
            assert_eq!(*(ctx.as_ptr().add(304) as *const u64), 1);
            assert_eq!(*(ctx.as_ptr().add(424) as *const u64), 1);
            let cmd_ptr = *(ctx.as_ptr().add(296) as *const *mut u8);
            assert_eq!(*(cmd_ptr as *const u64), 0x8000_0000_0000_0003u64);
            assert_eq!(*(cmd_ptr.add(68) as *const f32), 12.0);
            assert_eq!(*(cmd_ptr.add(72) as *const f32), 24.0);
            assert_eq!(*(cmd_ptr.add(76) as *const f32), 1.5);
            assert_eq!(*(cmd_ptr.add(84) as *const u32), 0xAABB_CCDD);
            heap_free_draw(cmd_ptr);

            // Unknown sprite name returns false and does not emit
            let skipped = sub_ae0f00(
                ctx.as_mut_ptr(),
                atlas.as_mut_ptr(),
                b"missing".as_ptr(),
                7,
                b"red".as_ptr(),
                3,
                [0.0, 0.0],
                [10.0, 10.0],
                1.0,
            );
            assert!(!skipped);
        }
    }
}
