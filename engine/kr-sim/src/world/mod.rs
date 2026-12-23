// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/mod.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod ai;
pub mod airdrop;
pub mod ao;
pub mod grid;
pub mod jsv;
pub mod manager;
pub mod map;
pub mod prefabs;
pub mod render_desc;
pub mod simplex;
pub mod spawnables;
pub mod terrain;
pub mod triggers;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x109af30 | size=487B | source=crates/kr-sim/src/world/mod.rs:371
// attributed_module=kr_sim::world | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/mod.rs:371 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109af30(mut a1: i64, mut a2: i64, mut a3: i8) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: u32 = 0_u32;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i8 = 0_i8;
    let mut v25: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc7560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = (a1.wrapping_add(58_i64));
                result = (a1.wrapping_add(1_i64));
                v5 = ((a1.wrapping_add(2_i64)) as u64);
                v6 = 0_i64;
                _pc = 1;
            }
            1 => {
                _pc = if ((a1.wrapping_add(59_i64)) != v6) { 2 } else { 23 };
            }
            2 => {
                v7 = ((v3.wrapping_add((4_i64.wrapping_mul(v6)))) as u64);
                _pc = if ((v5 as i64) <= (v7 as i64)) { 3 } else { 4 };
            }
            3 => {
                let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v3.wrapping_add((4_i64.wrapping_mul(v6))))]); 0_i64 }), 0_i64, 0_i64]);
                _pc = 4;
            }
            4 => {
                v6 = (v6 as i64).wrapping_add(1_i64) as i64;
                v8 = (792_i64.wrapping_mul((v7 as i64)));
                _pc = if ((result.wrapping_add((v8.wrapping_add(320_i64)))) == a2) { 5 } else { 22 };
            }
            5 => {
                v9 = (result.wrapping_add(v8));
                let _ = ((v9.wrapping_add(718_i64)), (a3 as i64));
                _pc = if ((v9.wrapping_add(224_i64)) != 0_i64) { 6 } else { 15 };
            }
            6 => {
                v10 = ((v9.wrapping_add(57_i64)) as u64);
                _pc = if ((a1.wrapping_add(101_i64)) > (v10 as i64)) { 7 } else { 8 };
            }
            7 => {
                let _ = (((a1.wrapping_add(100_i64)).wrapping_add(((1320_i64.wrapping_mul((v10 as i64))).wrapping_add(1312_i64)))), (a3 as i64));
                _pc = 8;
            }
            8 => {
                v11 = (a1.wrapping_add(321_i64));
                _pc = if (v11 == (a1.wrapping_add(319_i64))) { 9 } else { 10 };
            }
            9 => {
                v22 = a1;
                v23 = a2;
                v24 = ((a3 as i64) as i8);
                let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
                a3 = ((v24 as i64) as i8);
                a2 = v23;
                a1 = v22;
                _pc = 10;
            }
            10 => {
                v12 = (a1.wrapping_add(320_i64));
                v13 = (32_i64.wrapping_mul(v11));
                let _ = ((v12.wrapping_add(v13)), 0_i64);
                let _ = ((v12.wrapping_add((v13.wrapping_add(1_i64)))), (a3 as i64));
                let _ = ((v12.wrapping_add((v13.wrapping_add(4_i64)))), (v10 as i64));
                v14 = (v11.wrapping_add(1_i64));
                let _ = ((a1.wrapping_add(321_i64)), v14);
                _pc = if (v14 != (a1.wrapping_add(319_i64))) { 11 } else { 13 };
            }
            11 => {
                _pc = 20;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v20 = a1;
                v21 = a2;
                let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
                a2 = v21;
                a1 = v20;
                _pc = 19;
            }
            15 => {
                v14 = (a1.wrapping_add(321_i64));
                _pc = if (v14 == (a1.wrapping_add(319_i64))) { 16 } else { 18 };
            }
            16 => {
                _pc = 14;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                let _ = (((a1.wrapping_add(320_i64)).wrapping_add((32_i64.wrapping_mul(v14)))), 2_i64);
                let _ = ((a1.wrapping_add(321_i64)), (v14.wrapping_add(1_i64)));
                result = (a1.wrapping_add(1_i64));
                v5 = ((a1.wrapping_add(2_i64)) as u64);
                _pc = 23;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 1;
            }
            23 => {
                _pc = if ((v5 as i64) != 0_i64) { 24 } else { 34 };
            }
            24 => {
                v15 = (792_i64.wrapping_mul((v5 as i64)));
                v16 = (0_i64 as u32);
                v17 = 0_i64;
                _pc = 25;
            }
            25 => {
                _pc = if ((result.wrapping_add((v17.wrapping_add(320_i64)))) != a2) { 26 } else { 30 };
            }
            26 => {
                v16 = (v16 as i64).wrapping_add(1_i64) as u32;
                v17 = (v17 as i64).wrapping_add(792_i64);
                _pc = if (v15 == v17) { 27 } else { 29 };
            }
            27 => {
                return result;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 25;
            }
            30 => {
                v18 = ((v16 as i64) as u64);
                v19 = a1;
                result = sub_fc7560(&[0_i64, (0_i64.wrapping_add((792_i64.wrapping_mul((v16 as i64)))))]);
                _pc = if ((v19.wrapping_add(377_i64)) > (v18 as i64)) { 31 } else { 33 };
            }
            31 => {
                return memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((v19.wrapping_add(376_i64)).wrapping_add((368_i64.wrapping_mul((v18 as i64)))))]); 0_i64 }), 0_i64, 0_i64]);
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                return result;
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

#[cold]
#[inline(never)]
pub(crate) fn panic_bounds_check_172658(index: usize, len: usize, _loc: usize) -> ! {
    panic!("index out of bounds: the len is {len} but the index is {index}");
}

#[inline(always)]
fn cmpord_sd_mask(a: f64, b: f64) -> u64 {
    if !a.is_nan() && !b.is_nan() {
        u64::MAX
    } else {
        0
    }
}

// evidence=ida-playable | addr=0x109aec0 | size=107B | source=crates/kr-sim/src/world/mod.rs:388
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_109aec0(mut a1: i64, mut a2: i64, mut a3: i128) -> i64 {
    use self::cmpord_sd_mask as _mm_cmpord_sd;
    use self::panic_bounds_check_172658 as sub_172658;
    unsafe {
        let q = a1 as *const u64;
        let v3: usize = *q.add(71) as usize;
        let v4: *const u8 = *q.add(70) as *const u8;
        let v5: *mut u8 = *q.add(1) as *mut u8;
        let v6: u64 = *q.add(2);
        let a3_bits: u64 = a3 as u64;
        let a3_f64: f64 = f64::from_bits(a3_bits);
        let mut i: usize = 0;
        while v3 != i {
            let v8: u64 = (v4.add(4 * i) as *const u32).read_unaligned() as u64;
            if v6 <= v8 {
                sub_172658(v8 as usize, v6 as usize, 0);
            }
            let v9: usize = 792 * (v8 as usize);
            if (v5.add(v9 + 320) as *const i64).read_unaligned() == a2 {
                let sanitized = _mm_cmpord_sd(a3_f64, a3_f64) & a3_bits;
                (v5.add(v9 + 640) as *mut u64).write_unaligned(sanitized);
                return 0;
            }
            i += 1;
        }
    }
    0
}

#[cfg(test)]
mod lifted_world_mod_tests {
    use super::sub_109aec0;

    #[test]
    fn test_109aec0_updates_matching_object_and_sanitizes_nan() {
        let mut world = vec![0u64; 80];
        let mut objects = vec![0u8; 792 * 3];
        let indices: [u32; 2] = [2, 1];
        // Object 1 has id 42 at +320
        objects[792 + 320..792 + 328].copy_from_slice(&42i64.to_le_bytes());
        world[1] = objects.as_mut_ptr() as u64;
        world[2] = 3;
        world[70] = indices.as_ptr() as u64;
        world[71] = 2;

        let val: f64 = 12.5;
        sub_109aec0(world.as_ptr() as i64, 42, val.to_bits() as i128);
        let got = f64::from_le_bytes(objects[792 + 640..792 + 648].try_into().unwrap());
        assert_eq!(got, 12.5);

        // NaN should be sanitized to 0.0
        sub_109aec0(world.as_ptr() as i64, 42, f64::NAN.to_bits() as i128);
        let got_nan = f64::from_le_bytes(objects[792 + 640..792 + 648].try_into().unwrap());
        assert_eq!(got_nan, 0.0);
    }
}
