// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/viewstack.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x1303ef0 | size=784B | source=crates/kr-ui/src/viewstack.rs:272
// attributed_module=kr_ui::viewstack | attr_crate=kr-ui | attr_source=crates/kr-ui/src/viewstack.rs:272 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1303ef0(mut a1: i64, mut a2: u64, mut a3: i64) {
    let mut dest: i64 = 0_i64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: bool = false;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i32 = 0_i32;
    let mut v22: u64 = 0_u64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i32 = 0_i32;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v5: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1303b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1303bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = ((a2 as i64) as u64);
                v4 = ((a1.wrapping_add(2_i64)) as u64);
                _pc = if ((a2 as i64) >= (v4 as i64)) { 1 } else { 3 };
            }
            1 => {
                _pc = 5;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v5 = (a1.wrapping_add(1_i64));
                v8 = (176_i64.wrapping_mul((a2 as i64)));
                v28 = (v5.wrapping_add((176_i64.wrapping_mul((a2 as i64)))));
                v9 = v28;
                let _ = memcpy(&[dest, (0_i64.wrapping_add(1_i64)), 0_i64]);
                v10 = (v5.wrapping_add((v8.wrapping_add(176_i64))));
                v3 = ((a2 as i64) as u64);
                v11 = a1;
                v12 = ((!(v3 as i64)) as u64);
                let _ = memmove(&[0_i64, 0_i64, (0_i64.wrapping_mul(((v4 as i64).wrapping_add((!(v3 as i64))))))]);
                let _ = ((a1.wrapping_add(2_i64)), (((v4 as i64).wrapping_neg()).wrapping_neg()));
                _pc = if (v9 == -1_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                v32 = v9;
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
                v14 = ((a1.wrapping_add(5_i64)) as u64);
                _pc = if ((v3 as i64) < (v14 as i64)) { 7 } else { 46 };
            }
            7 => {
                v15 = (a1.wrapping_add(4_i64));
                v16 = (v15.wrapping_add((24_i64.wrapping_mul((v3 as i64)))));
                _pc = if (v16 != 1_i64) { 8 } else { 10 };
            }
            8 => {
                let _ = memmove(&[0_i64, (0_i64.wrapping_add(24_i64)), (0_i64.wrapping_mul(((v14 as i64).wrapping_add((v12 as i64)))))]);
                let _ = ((a1.wrapping_add(5_i64)), ((v14 as i64).wrapping_sub(1_i64)));
                _pc = 47;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v17 = (v15.wrapping_add(((24_i64.wrapping_mul((v3 as i64))).wrapping_add(8_i64))));
                v18 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v18 as i64) != 0_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = BUG(&[]);
                _pc = 12;
            }
            12 => {
                v19 = (v16.wrapping_add(1_i64));
                _pc = if (((v14 as i64) >= 2_i64) && ((v16.wrapping_add(1_i64)) != 0_i64)) { 13 } else { 34 };
            }
            13 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v16.wrapping_add(2_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); ({ let _ = 0_i64; ({ let _ = a3; 0_i64 }) }) });
                v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v18 as i64) != 0_i64) { 14 } else { 18 };
            }
            14 => {
                let _ = sub_1303bb0(&[0_i64]);
                v20 = ((v11.wrapping_add(5_i64)) as u64);
                _pc = if ((v3 as i64) >= (v20 as i64)) { 15 } else { 17 };
            }
            15 => {
                _pc = 47;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 22;
            }
            18 => {
                v20 = ((v11.wrapping_add(5_i64)) as u64);
                _pc = if ((v3 as i64) >= (v20 as i64)) { 19 } else { 21 };
            }
            19 => {
                _pc = 47;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v24 = ((v11.wrapping_add(4_i64)).wrapping_add((24_i64.wrapping_mul((v3 as i64)))));
                v25 = (v24 as i32);
                v30 = (v24.wrapping_add(1_i64));
                let _ = memmove(&[0_i64, (0_i64.wrapping_add(3_i64)), (0_i64.wrapping_mul(((v20 as i64).wrapping_add((v12 as i64)))))]);
                v22 = (((v20 as i64).wrapping_sub(1_i64)) as u64);
                let _ = ((v11.wrapping_add(5_i64)), (v22 as i64));
                _pc = if ((v25 as i64) == 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 47;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v23 = v30;
                _pc = if ((v25 as i64) != 2_i64) { 26 } else { 32 };
            }
            26 => {
                v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if (!((v18 as i64) != 0_i64)) { 27 } else { 29 };
            }
            27 => {
                _pc = 47;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                let _ = sub_1303bb0(&[0_i64]);
                _pc = 47;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
                _pc = 34;
            }
            34 => {
                v29 = (v16.wrapping_add(2_i64));
                v21 = (v16 as i32);
                let _ = memmove(&[0_i64, (0_i64.wrapping_add(24_i64)), (0_i64.wrapping_mul(((v14 as i64).wrapping_add((v12 as i64)))))]);
                v22 = (((v14 as i64).wrapping_sub(1_i64)) as u64);
                let _ = ((v11.wrapping_add(5_i64)), (v22 as i64));
                _pc = if ((v21 as i64) != 0_i64) { 35 } else { 41 };
            }
            35 => {
                _pc = if ((v21 as i64) == 2_i64) { 36 } else { 38 };
            }
            36 => {
                _pc = 33;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v18 as i64) != 0_i64) { 39 } else { 40 };
            }
            39 => {
                let _ = sub_1303bb0(&[0_i64]);
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v13 = v29;
                _pc = if (!((v18 as i64) != 0_i64)) { 42 } else { 44 };
            }
            42 => {
                _pc = 47;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v23 = v19;
                _pc = 30;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v26 = v38;
                _pc = if (v38 != 0_i64) { 48 } else { 51 };
            }
            48 => {
                let _ = ({ let _ = (0_i64.wrapping_add(((((v39.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); ({ let _ = 0_i64; 0_i64 }) });
                let _ = sub_1303b00(&[0_i64, 0_i64]);
                v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v18 as i64) != 0_i64) { 49 } else { 50 };
            }
            49 => {
                let _ = sub_1307e60(&[0_i64]);
                _pc = 50;
            }
            50 => {
                _pc = 52;
            }
            51 => {
                let _ = sub_1303b00(&[0_i64, 0_i64]);
                _pc = 52;
            }
            52 => {
                _pc = if (v34 > 0_i64) { 53 } else { 54 };
            }
            53 => {
                let _ = free(&[ptr]);
                _pc = 54;
            }
            54 => {
                _pc = if (v36 > 0_i64) { 55 } else { 56 };
            }
            55 => {
                let _ = free(&[0_i64]);
                _pc = 56;
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
