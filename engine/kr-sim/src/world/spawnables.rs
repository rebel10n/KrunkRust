// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/spawnables.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x1032840 | size=635B | source=crates/kr-sim/src/world/spawnables.rs:315
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1032840(mut a1: i64, mut a2: i64) {
    let mut dest: i64 = 0_i64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i32 = 0_i32;
    let mut v24: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: u64 = 0_u64;
    let mut v33: i8 = 0_i8;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: bool = false;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1cb900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = (a1.wrapping_add(1_i64));
                v4 = (a1.wrapping_add(2_i64));
                v5 = (v3.wrapping_add((400_i64.wrapping_mul(v4))));
                v6 = (-400_i64.wrapping_mul(v4));
                v7 = v4;
                _pc = 1;
            }
            1 => {
                _pc = if (v6 != 0_i64) { 2 } else { 37 };
            }
            2 => {
                v8 = 0_i64;
                v6 = (v6 as i64).wrapping_add(400_i64);
                v9 = ((if ((v5.wrapping_sub(128_i64)) == a2) { 1_i64 } else { 0_i64 }) != 0_i64);
                v5 = (v5 as i64).wrapping_sub(400_i64);
                _pc = if ((v9 as i64) != 0_i64) { 3 } else { 36 };
            }
            3 => {
                v20 = (v3.wrapping_add((400_i64.wrapping_mul(v7))));
                let _ = memcpy(&[dest, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((400_i64.wrapping_mul(v7)).wrapping_add((v3.wrapping_add(8_i64))))]); 0_i64 }), 0_i64]);
                let _ = memmove(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((400_i64.wrapping_mul(v7)).wrapping_add(v3))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((400_i64.wrapping_mul(v7)).wrapping_add((v3.wrapping_add(400_i64))))]); 0_i64 }), (0_i64.wrapping_mul((v4.wrapping_sub(v8))))]);
                v10 = (v4.wrapping_sub(1_i64));
                let _ = ((a1.wrapping_add(2_i64)), v10);
                _pc = if (v20 == 2_i64) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
                _pc = 5;
            }
            5 => {
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v33 as i64) != 0_i64) { 6 } else { 9 };
            }
            6 => {
                v11 = (a1.wrapping_add(5_i64));
                _pc = if (v11 == (a1.wrapping_add(3_i64))) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_1cb900(&[(0_i64.wrapping_add(3_i64))]);
                _pc = 8;
            }
            8 => {
                v12 = (a1.wrapping_add(4_i64));
                v13 = (v11.wrapping_shl((6_i64 as u32)));
                let _ = ((v12.wrapping_add(v13)), 3_i64);
                let _ = ((v12.wrapping_add((v13.wrapping_add(8_i64)))), a2);
                let _ = ((a1.wrapping_add(5_i64)), (v11.wrapping_add(1_i64)));
                _pc = 9;
            }
            9 => {
                _pc = if ((v32 as i64) >= 25_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 11;
            }
            11 => {
                _pc = if ((v32 as i64) == 2_i64) { 12 } else { 19 };
            }
            12 => {
                v14 = (a1.wrapping_add(5_i64));
                _pc = if (v14 == (a1.wrapping_add(3_i64))) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_1cb900(&[(0_i64.wrapping_add(3_i64))]);
                _pc = 14;
            }
            14 => {
                v15 = (a1.wrapping_add(4_i64));
                v16 = (v14.wrapping_shl((6_i64 as u32)));
                let _ = ((v15.wrapping_add(v16)), 5_i64);
                let _ = ((v15.wrapping_add((v16.wrapping_add(8_i64)))), 0_i64);
                let _ = ((v15.wrapping_add((v16.wrapping_add(16_i64)))), 5_i64);
                v17 = (v14.wrapping_add(1_i64));
                let _ = ((a1.wrapping_add(5_i64)), v17);
                _pc = if (v17 != (a1.wrapping_add(3_i64))) { 15 } else { 17 };
            }
            15 => {
                _pc = 24;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = sub_1cb900(&[(0_i64.wrapping_add(3_i64))]);
                _pc = 23;
            }
            19 => {
                v17 = (a1.wrapping_add(5_i64));
                _pc = if (v17 == (a1.wrapping_add(3_i64))) { 20 } else { 22 };
            }
            20 => {
                _pc = 18;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v18 = (a1.wrapping_add(4_i64));
                v19 = (v17.wrapping_shl((6_i64 as u32)));
                let _ = ((v18.wrapping_add(v19)), 1_i64);
                let _ = ((v18.wrapping_add((v19.wrapping_add(8_i64)))), a2);
                let _ = ((a1.wrapping_add(5_i64)), (v17.wrapping_add(1_i64)));
                let _ = sub_f40b00(&[0_i64]);
                _pc = if ((v31.wrapping_add(0_i64)) != 255_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = sub_f40b00(&[0_i64]);
                _pc = 26;
            }
            26 => {
                _pc = if ((v23 as i64) != 2_i64) { 27 } else { 34 };
            }
            27 => {
                _pc = if (v24 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[ptr]);
                _pc = 29;
            }
            29 => {
                _pc = if (v26 != 0_i64) { 30 } else { 31 };
            }
            30 => {
                let _ = free(&[0_i64]);
                _pc = 31;
            }
            31 => {
                _pc = if (v28 > 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = free(&[0_i64]);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                return;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 1;
            }
            37 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
