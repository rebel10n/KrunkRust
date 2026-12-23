// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-script/src/ks/parse.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xe33a70 | size=165B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e33a70(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    let mut ptr: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v11: u32 = 0_u32;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = ((a1.wrapping_add(2_i64)) as u64);
                v7 = ((a1.wrapping_add(3_i64)) as u64);
                _pc = if ((v7 as i64) >= (v6 as i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
                _pc = 2;
            }
            2 => {
                v9 = ((a1.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v7 as i64)))));
                result = sub_e33a20(&[0_i64, a2, a3, a4, a5, a6]);
                _pc = if (result != 0_i64) { 3 } else { 16 };
            }
            3 => {
                v11 = (result as u32);
                let _ = sub_e34110(&[0_i64, 0_i64]);
                _pc = if ((v7 as i64) < ((v6 as i64).wrapping_sub(1_i64))) { 4 } else { 5 };
            }
            4 => {
                let _ = ((a1.wrapping_add(3_i64)), ((v7 as i64).wrapping_add(1_i64)));
                _pc = 5;
            }
            5 => {
                _pc = if ((v12.wrapping_add(0_i64)) == 42_i64) { 6 } else { 11 };
            }
            6 => {
                result = (v11 as i64);
                _pc = if (v13 != 0_i64) { 7 } else { 10 };
            }
            7 => {
                _pc = 8;
            }
            8 => {
                let _ = free(&[ptr]);
                return (v11 as i64);
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 15;
            }
            11 => {
                result = (v11 as i64);
                _pc = if ((((v12.wrapping_add(0_i64)) == 43_i64) || ((v12.wrapping_add(0_i64)) == 61_i64)) && (v13 != 0_i64)) { 12 } else { 14 };
            }
            12 => {
                _pc = 8;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                return result;
            }
            17 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xe33b20 | size=725B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e33b20(mut a1: i64, mut a2: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i32 = 0_i32;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i8 = 0_i8;
    let mut v24: i64 = 0_i64;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                v2 = ((a2.wrapping_add(2_i64)) as u64);
                v3 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v3 as i64) >= (v2 as i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
                _pc = 2;
            }
            2 => {
                v6 = (a2.wrapping_add(1_i64));
                v7 = (v6.wrapping_add((40_i64.wrapping_mul((v3 as i64)))));
                _pc = if ((v7.wrapping_sub(52_i64)) >= 4_i64) { 3 } else { 8 };
            }
            3 => {
                let _ = ((v31.wrapping_add(0_i64)), 0_i64);
                let _ = ((v31.wrapping_add(1_i64)), 29_i64);
                let _ = sub_e36530(&[0_i64, 0_i64]);
                v24 = v33;
                let _ = (0_i64, 0_i64);
                ptr = v31;
                let _ = (0_i64, 0_i64);
                let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v33.wrapping_add(0_i64)) != 0_i64) { 4 } else { 5 };
            }
            4 => {
                let _ = free(&[(0_i64.wrapping_add(1_i64))]);
                _pc = 5;
            }
            5 => {
                v21 = (v7.wrapping_add(32_i64));
                v24 = v32;
                let _ = (0_i64, 0_i64);
                let _ = sub_30d440(&[a1, 0_i64, 0_i64]);
                let _ = ((a1.wrapping_add(24_i64)), v21);
                _pc = if ((v32.wrapping_add(0_i64)) != 0_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = free(&[(0_i64.wrapping_add(1_i64))]);
                _pc = 7;
            }
            7 => {
                _pc = 37;
            }
            8 => {
                v23 = (((v6.wrapping_add((40_i64.wrapping_mul((v3 as i64))))).wrapping_sub(52_i64)) as i8);
                let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((v3 as i64)))))]);
                v12 = (((v2 as i64).wrapping_sub(1_i64)) as u64);
                _pc = if ((v3 as i64) < ((v2 as i64).wrapping_sub(1_i64))) { 9 } else { 10 };
            }
            9 => {
                let _ = ((a2.wrapping_add(3_i64)), 0_i64);
                _pc = 10;
            }
            10 => {
                _pc = if (((v24 == 42_i64) || ((v24 == 43_i64) || (v24 == 61_i64))) && (0_i64 != 0_i64)) { 11 } else { 12 };
            }
            11 => {
                let _ = free(&[ptr]);
                _pc = 12;
            }
            12 => {
                v29 = a1;
                v28 = ((v2 as i64) as u64);
                _pc = if ((v3 as i64) >= (v2 as i64)) { 13 } else { 15 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                v30 = a2;
                v13 = (0_i64 as i32);
                _pc = 16;
            }
            16 => {
                _pc = if (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((v3 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 17 } else { 36 };
            }
            17 => {
                v18 = (((v3 as i64).wrapping_add(1_i64)) as u64);
                _pc = if ((v12 as i64) < ((v3 as i64).wrapping_add(1_i64))) { 18 } else { 19 };
            }
            18 => {
                v18 = ((v12 as i64) as u64);
                _pc = 19;
            }
            19 => {
                _pc = if (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((v18 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 20 } else { 22 };
            }
            20 => {
                _pc = 36;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((v3 as i64)))))]);
                v19 = v30;
                _pc = if ((v3 as i64) < (v12 as i64)) { 23 } else { 24 };
            }
            23 => {
                let _ = ((v30.wrapping_add(3_i64)), 0_i64);
                _pc = 24;
            }
            24 => {
                v20 = ((v28 as i64) as u64);
                _pc = if (((v24 == 42_i64) || ((v24 == 43_i64) || (v24 == 61_i64))) && (0_i64 != 0_i64)) { 25 } else { 26 };
            }
            25 => {
                let _ = free(&[ptr]);
                _pc = 26;
            }
            26 => {
                _pc = if ((v3 as i64) >= (v20 as i64)) { 27 } else { 28 };
            }
            27 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 28;
            }
            28 => {
                let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((v3 as i64)))))]);
                _pc = if ((v3 as i64) < (v12 as i64)) { 29 } else { 30 };
            }
            29 => {
                let _ = ((v19.wrapping_add(3_i64)), 0_i64);
                _pc = 30;
            }
            30 => {
                _pc = if (((v24 == 42_i64) || ((v24 == 43_i64) || (v24 == 61_i64))) && (0_i64 != 0_i64)) { 31 } else { 32 };
            }
            31 => {
                let _ = free(&[ptr]);
                _pc = 32;
            }
            32 => {
                v13 = (v13 as i64).wrapping_add(1_i64) as i32;
                _pc = if ((v3 as i64) >= (v20 as i64)) { 33 } else { 35 };
            }
            33 => {
                _pc = 14;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 16;
            }
            36 => {
                v22 = v29;
                let _ = ((v29.wrapping_add(8_i64)), (v13 as i64));
                let _ = ((v22.wrapping_add(12_i64)), (v23 as i64));
                let _ = (v22, -1_i64);
                _pc = 37;
            }
            37 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe33e00 | size=343B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e33e00(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    let _ = ((v20.wrapping_add(0_i64)), a4);
    let _ = ((v20.wrapping_add(1_i64)), a5);
    if (sub_e33a70(&[0_i64, 0_i64, a3, a4, a5, a6]) != 0_i64) {
        let _ = (a1, -1_i64);
    } else {
        v18 = v20;
        ptr = 0_i64;
        let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
        v17 = v13;
        v8 = v14;
        let _ = ((v21.wrapping_add(0_i64)), v14);
        let _ = ((v21.wrapping_add(1_i64)), v15);
        v9 = ((a2.wrapping_add(2_i64)) as u64);
        v10 = ((a2.wrapping_add(3_i64)) as u64);
        if ((v10 as i64) >= (v9 as i64)) {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
        }
        v11 = ((a2.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v10 as i64)))));
        let _ = sub_e36530(&[0_i64, 0_i64]);
        v13 = v18;
        v14 = 0_i64;
        v15 = v21;
        let _ = (0_i64, 0_i64);
        let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
        if (v18 != 0_i64) {
            let _ = free(&[ptr]);
        }
        v12 = (v11.wrapping_add(32_i64));
        v13 = v22;
        v14 = 0_i64;
        let _ = sub_30d440(&[a1, 0_i64, 0_i64]);
        let _ = ((a1.wrapping_add(3_i64)), v12);
        if ((v22.wrapping_add(0_i64)) != 0_i64) {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
        }
        if (v17 != 0_i64) {
            let _ = free(&[0_i64]);
        }
    }
}

// evidence=ida-playable | addr=0xe33f60 | size=423B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e33f60(mut a1: i64, mut a2: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v3: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i32 = 0_i32;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    v2 = ((a2.wrapping_add(2_i64)) as u64);
    v3 = ((a2.wrapping_add(3_i64)) as u64);
    if ((v3 as i64) >= (v2 as i64)) {
        let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
    }
    v6 = ((a2.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v3 as i64)))));
    let _ = sub_e34110(&[0_i64, 0_i64]);
    v7 = ((((v13.wrapping_add(0_i64)) as u8) as i64) as i32);
    if ((((v13.wrapping_add(0_i64)) as u8) as i64) == 61_i64) {
        let _ = sub_e34110(&[0_i64, 0_i64]);
        if ((v3 as i64) < ((v2 as i64).wrapping_sub(1_i64))) {
            let _ = ((a2.wrapping_add(3_i64)), ((v3 as i64).wrapping_add(1_i64)));
        }
        if (((v9 == 42_i64) || ((v9 == 43_i64) || (v9 == 61_i64))) && (0_i64 != 0_i64)) {
            let _ = free(&[ptr]);
        }
        let _ = ((a1.wrapping_add(24_i64)), (v13.wrapping_add(3_i64)));
        let _ = ((a1.wrapping_add(8_i64)), (v13.wrapping_add(1_i64)));
        let _ = (a1, -1_i64);
    } else {
        let _ = ((v14.wrapping_add(0_i64)), 0_i64);
        let _ = ((v14.wrapping_add(1_i64)), 5_i64);
        let _ = sub_e36530(&[0_i64, 0_i64]);
        v9 = v16;
        let _ = (0_i64, 0_i64);
        ptr = v14;
        let _ = (0_i64, 0_i64);
        let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
        if ((v16.wrapping_add(0_i64)) != 0_i64) {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
        }
        v8 = (v6.wrapping_add(32_i64));
        v9 = v15;
        let _ = (0_i64, 0_i64);
        let _ = sub_30d440(&[a1, 0_i64, 0_i64]);
        let _ = ((a1.wrapping_add(24_i64)), v8);
        if ((v15.wrapping_add(0_i64)) != 0_i64) {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
        }
        if ((((v7 as i64) == 42_i64) || (((v7 as i64) == 43_i64) || ((v7 as i64) == 61_i64))) && ((v13.wrapping_add(1_i64)) != 0_i64)) {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
        }
    }
}

// evidence=ida-playable | addr=0xe341b0 | size=580B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e341b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i32 = 0_i32;
    let mut v17: i8 = 0_i8;
    let mut v18: i64 = 0_i64;
    let mut v19: u8 = 0_u8;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5c990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = ((a2.wrapping_add(2_i64)) as u64);
                v7 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v7 as i64) < (v6 as i64)) { 1 } else { 30 };
            }
            1 => {
                v10 = ((a2.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v7 as i64)))));
                _pc = if (sub_e33a20(&[0_i64, 0_i64, a3, a4, a5, a6]) != 0_i64) { 2 } else { 12 };
            }
            2 => {
                let _ = sub_e34110(&[0_i64, 0_i64]);
                _pc = if ((v7 as i64) < ((v6 as i64).wrapping_sub(1_i64))) { 3 } else { 4 };
            }
            3 => {
                let _ = ((a2.wrapping_add(3_i64)), ((v7 as i64).wrapping_add(1_i64)));
                _pc = 4;
            }
            4 => {
                _pc = if ((((((v20.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((v20.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((v20.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((v20.wrapping_add(1_i64)) != 0_i64)) { 5 } else { 6 };
            }
            5 => {
                let _ = free(&[(0_i64.wrapping_add(2_i64))]);
                _pc = 6;
            }
            6 => {
                let _ = sub_e5c990(&[0_i64, a2]);
                v11 = (v20.wrapping_add(0_i64));
                let _ = qmemcpy(&[v21, (v20.wrapping_add(1_i64)), 24_i64]);
                _pc = if ((v20.wrapping_add(0_i64)) != -1_i64) { 7 } else { 10 };
            }
            7 => {
                _pc = 8;
            }
            8 => {
                let _ = qmemcpy(&[(a1.wrapping_add(16_i64)), v21, 24_i64]);
                let _ = ((a1.wrapping_add(8_i64)), v11);
                let _ = (a1, 1_i64);
                return (0_i64.wrapping_add(1_i64));
            }
            9 => {
                _pc = 10;
            }
            10 => {
                let _ = qmemcpy(&[(a1.wrapping_add(8_i64)), v21, 24_i64]);
                let _ = ((a1.wrapping_add(36_i64)), -1_i64);
                _pc = 25;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = sub_e33b20(&[0_i64, a2]);
                result = (v20.wrapping_add(0_i64));
                v16 = ((v20.wrapping_add(1_i64)) as i32);
                v17 = ((((((v20.wrapping_add(1_i64)) as u64) >> 32) as u8) as i64) as i8);
                _pc = if ((v20.wrapping_add(0_i64)) != -1_i64) { 13 } else { 15 };
            }
            13 => {
                let _ = ((a1.wrapping_add(36_i64)), ((((v20.wrapping_add(3_i64)) as u64) >> 32) as i64));
                let _ = ((a1.wrapping_add(21_i64)), ((v20.wrapping_add(1_i64)).wrapping_add(5_i64)));
                let _ = ((a1.wrapping_add(8_i64)), result);
                let _ = ((a1.wrapping_add(16_i64)), (v16 as i64));
                let _ = ((a1.wrapping_add(20_i64)), (v17 as i64));
                let _ = (a1, 1_i64);
                return result;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v19 = ((((((v20.wrapping_add(1_i64)) as u64) >> 32) as u8) as i64) as u8);
                v6 = ((a2.wrapping_add(2_i64)) as u64);
                v7 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v7 as i64) < (v6 as i64)) { 16 } else { 29 };
            }
            16 => {
                v18 = ((a2.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v7 as i64)))));
                _pc = if (sub_e33a20(&[0_i64, 0_i64, ({ let _ = (0_i64, [(v20.wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]) != 0_i64) { 17 } else { 27 };
            }
            17 => {
                let _ = sub_e34110(&[0_i64, 0_i64]);
                _pc = if ((v7 as i64) < ((v6 as i64).wrapping_sub(1_i64))) { 18 } else { 19 };
            }
            18 => {
                let _ = ((a2.wrapping_add(3_i64)), ((v7 as i64).wrapping_add(1_i64)));
                _pc = 19;
            }
            19 => {
                _pc = if ((((((v20.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((v20.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((v20.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((v20.wrapping_add(1_i64)) != 0_i64)) { 20 } else { 21 };
            }
            20 => {
                let _ = free(&[(0_i64.wrapping_add(2_i64))]);
                _pc = 21;
            }
            21 => {
                let _ = sub_e5c990(&[0_i64, a2]);
                v11 = (v20.wrapping_add(0_i64));
                let _ = qmemcpy(&[v21, (v20.wrapping_add(1_i64)), 24_i64]);
                _pc = if ((v20.wrapping_add(0_i64)) != -1_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 8;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                let _ = qmemcpy(&[(a1.wrapping_add(8_i64)), v21, 24_i64]);
                let _ = ((a1.wrapping_add(32_i64)), (v16 as i64));
                let _ = ((a1.wrapping_add(36_i64)), (v19 as i64));
                _pc = 25;
            }
            25 => {
                let _ = (a1, 0_i64);
                return 0_i64;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = ((a1.wrapping_add(8_i64)), -1_i64);
                let _ = ((a1.wrapping_add(16_i64)), (v16 as i64));
                let _ = ((a1.wrapping_add(20_i64)), (v19 as i64));
                let _ = (a1, 0_i64);
                return (v19 as i64);
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=317 | chunks=8
#[allow(dead_code)]
struct LocalsE34460 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    ptr: i64,
    v10: i64,
    v100: i64,
    v101: i128,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i32,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i128,
    v111: i64,
    v112: i64,
    v113: i32,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i128,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i64,
    v129: i64,
    v13: u64,
    v130: i64,
    v131: i64,
    v132: i64,
    v134: i64,
    v135: i128,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: u64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i8,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i32,
    v23: i64,
    v24: i128,
    v25: i128,
    v26: i64,
    v27: i8,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i8,
    v35: u64,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: u64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: i8,
    v44: u64,
    v45: u64,
    v46: i8,
    v47: i64,
    v48: u32,
    v49: u32,
    v50: i64,
    v51: i128,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i8,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v70: i32,
    v71: i64,
    v72: i128,
    v73: i128,
    v74: i64,
    v75: i128,
    v76: i128,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i128,
    v87: i128,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i128,
    v99: i128,
}

// split-helper 1/8 | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e34460_part0(l: &mut LocalsE34460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, (0_i64.wrapping_add(48288235_i64)), 0_i64, l.a6]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 1 } else { 3 });
        }
        1 => {
            l.v12 = (l.v107 as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v107.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v12 as i64));
            let _ = (l.a1, 1_i64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v111 = l.a1;
            let _ = ((l.v112.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v112.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v112.wrapping_add(2_i64)), 0_i64);
            l.v13 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v14 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v14 as i64) >= (l.v13 as i64)) { 4 } else { 6 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if (2_i64 != 0_i64) { 8 } else { 316 });
        }
        8 => {
            l.v15 = ((l.a2.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v14 as i64)))));
            return Some(if (sub_e33a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 9 } else { 23 });
        }
        9 => {
            l.v110 = ((l.v15.wrapping_add(32_i64)) as i128);
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v14 as i64) < ((l.v13 as i64).wrapping_sub(1_i64))) { 10 } else { 11 });
        }
        10 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v14 as i64).wrapping_add(1_i64)));
            return Some(11);
        }
        11 => {
            return Some(if ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) { 12 } else { 16 });
        }
        12 => {
            l.v95 = l.v111;
            return Some(if ((l.v107.wrapping_add(1_i64)) == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(21);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(20);
        }
        16 => {
            l.v95 = l.v111;
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) != 43_i64) && ((((l.v107.wrapping_add(0_i64)) as u8) as i64) != 61_i64)) || ((l.v107.wrapping_add(1_i64)) == 0_i64)) { 17 } else { 19 });
        }
        17 => {
            return Some(21);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(21);
        }
        21 => {
            let _ = qmemcpy(&[(l.v95.wrapping_add(8_i64)), l.v112, 24_i64]);
            let _ = _mm_storel_ps(&[(l.v95.wrapping_add(32_i64)), (l.v110 as i64)]);
            let _ = (l.v95, 0_i64);
            return None;
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if (sub_e33a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 24 } else { 30 });
        }
        24 => {
            let _ = ((l.v120.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v120.wrapping_add(1_i64)), 3_i64);
            let _ = sub_e36530(&[0_i64, 0_i64]);
            let _ = ((l.v107.wrapping_add(0_i64)), l.v108);
            let _ = ((l.v107.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v107.wrapping_add(2_i64)), l.v120);
            let _ = ((l.v107.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v108.wrapping_add(0_i64)) != 0_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(26);
        }
        26 => {
            l.v96 = l.v111;
            l.v97 = (l.v15.wrapping_add(32_i64));
            let _ = ((l.v107.wrapping_add(0_i64)), l.v109);
            let _ = ((l.v107.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = ((l.v96.wrapping_add(4_i64)), l.v97);
            let _ = (l.v96, 1_i64);
            return Some(if ((l.v109.wrapping_add(0_i64)) != 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(28);
        }
        28 => {
            return Some(191);
        }
        29 => {
            return Some(30);
        }
        30 => {
            let _ = sub_e59e80(&[0_i64, l.a2]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 31 } else { 33 });
        }
        31 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            return Some(190);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v13 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v14 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v14 as i64) >= (l.v13 as i64)) { 34 } else { 35 });
        }
        34 => {
            let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(35);
        }
        35 => {
            l.v20 = (l.a2.wrapping_add(1_i64));
            l.v21 = (l.v20.wrapping_add((40_i64.wrapping_mul((l.v14 as i64)))));
            l.v106 = ((l.v21.wrapping_add(32_i64)) as i32);
            let _ = (((l.v110 as i64).wrapping_add(0_i64)), (l.v21.wrapping_add(36_i64)));
            let _ = sub_e34110(&[0_i64, 0_i64]);
            l.v22 = ((l.v114.wrapping_add(0_i64)) as i32);
            return Some(match (l.v114.wrapping_add(0_i64)) {
                0_i64 => 37, /* unrecovered variant at 0xe34460 */
                _ => 286, /* unrecovered default arm at 0xe34460 */
            });
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v14 as i64) < ((l.v13 as i64).wrapping_sub(1_i64))) { 38 } else { 39 });
        }
        38 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v14 as i64).wrapping_add(1_i64)));
            return Some(39);
        }
        39 => {
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((l.v107.wrapping_add(1_i64)) != 0_i64)) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e34460_part1(l: &mut LocalsE34460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(41);
        }
        41 => {
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(205);
        }
        43 => {
            return Some(44);
        }
        44 => {
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 8_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            l.v27 = (8_i64 as i8);
            return Some(74);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v14 as i64) < ((l.v13 as i64).wrapping_sub(1_i64))) { 47 } else { 48 });
        }
        47 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v14 as i64).wrapping_add(1_i64)));
            return Some(48);
        }
        48 => {
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((l.v107.wrapping_add(1_i64)) != 0_i64)) { 49 } else { 50 });
        }
        49 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(50);
        }
        50 => {
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(205);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 7_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            l.v27 = (7_i64 as i8);
            return Some(74);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((l.v14 as i64)))))]);
            return Some(if ((l.v14 as i64) < ((l.v13 as i64).wrapping_sub(1_i64))) { 56 } else { 57 });
        }
        56 => {
            let _ = ((l.a2.wrapping_add(3_i64)), 0_i64);
            return Some(57);
        }
        57 => {
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((l.v107.wrapping_add(1_i64)) != 0_i64)) { 58 } else { 59 });
        }
        58 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(59);
        }
        59 => {
            return Some(if ((l.v14 as i64) >= (l.v13 as i64)) { 60 } else { 62 });
        }
        60 => {
            return Some(5);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v64 = (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((l.v14 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            return Some(if ((l.v64 as i64) != 0_i64) { 63 } else { 76 });
        }
        63 => {
            let _ = ((((l.v122.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(64);
        }
        64 => {
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 65 } else { 73 });
        }
        65 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(if ((l.v64 as i64) != 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(189);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = sub_e369f0(&[0_i64]);
            l.v27 = ((l.v108.wrapping_add(0_i64)) as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v27 as i64) == -1_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(190);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(133);
        }
        72 => {
            return Some(73);
        }
        73 => {
            let _ = qmemcpy(&[(l.v107.wrapping_add(4_i64)), l.v122, 48_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 9_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            let _ = (((((l.v108.wrapping_add(7_i64)) as u64) >> 32) as i64), ((((l.v122.wrapping_add(5_i64)) as u64) >> 32) as i64));
            let _ = (((l.v108.wrapping_add(5_i64)).wrapping_add(4_i64)), ((l.v122.wrapping_add(3_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(3_i64)).wrapping_add(4_i64)), ((l.v122.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v107);
            l.v27 = (9_i64 as i8);
            return Some(74);
        }
        74 => {
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(133);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v139.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 77 } else { 79 });
        }
        77 => {
            let _ = qmemcpy(&[l.v122, l.v139, 0_i64]);
            return Some(64);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v100 = (l.v139.wrapping_add(1_i64));
            return Some(185);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e34460_part2(l: &mut LocalsE34460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5bdb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_e5bdb0(&[0_i64, l.a2]);
            l.v27 = ((l.v144 as i64) as i8);
            return Some(if ((l.v144 as i64) != -1_i64) { 82 } else { 84 });
        }
        82 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v145, 119_i64]);
            let _ = sub_e33a70(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), (l.v27 as i64));
            return Some(74);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v100 = l.v145;
            return Some(185);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((l.v14 as i64)))))]);
            return Some(if ((l.v14 as i64) < ((l.v13 as i64).wrapping_sub(1_i64))) { 87 } else { 88 });
        }
        87 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v14 as i64).wrapping_add(1_i64)));
            return Some(88);
        }
        88 => {
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((l.v107.wrapping_add(1_i64)) != 0_i64)) { 89 } else { 90 });
        }
        89 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(90);
        }
        90 => {
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(205);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v13 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v14 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v14 as i64) >= (l.v13 as i64)) { 94 } else { 96 });
        }
        94 => {
            return Some(5);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v29 = (l.a2.wrapping_add(1_i64));
            return Some(if (((l.v29.wrapping_add((40_i64.wrapping_mul((l.v14 as i64))))) & 60_i64) != 52_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(142);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = sub_e33b20(&[0_i64, l.a2]);
            l.v34 = ((((((l.v107.wrapping_add(1_i64)) as u64) >> 32) as u8) as i64) as i8);
            return Some(if ((l.v107.wrapping_add(0_i64)) == -1_i64) { 100 } else { 187 });
        }
        100 => {
            l.v113 = ((l.v107.wrapping_add(1_i64)) as i32);
            l.v13 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v35 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v35 as i64) >= (l.v13 as i64)) { 101 } else { 102 });
        }
        101 => {
            let _ = sub_172658(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(102);
        }
        102 => {
            l.v29 = (l.a2.wrapping_add(1_i64));
            return Some(if ((l.v29.wrapping_add((40_i64.wrapping_mul((l.v35 as i64))))) == 61_i64) { 103 } else { 141 });
        }
        103 => {
            l.v36 = (((l.v35 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v13 as i64).wrapping_sub(1_i64)) < (l.v36 as i64)) { 104 } else { 105 });
        }
        104 => {
            l.v36 = (((l.v13 as i64).wrapping_sub(1_i64)) as u64);
            return Some(105);
        }
        105 => {
            return Some(if ((l.v36 as i64) >= (l.v13 as i64)) { 106 } else { 107 });
        }
        106 => {
            let _ = sub_172658(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(107);
        }
        107 => {
            return Some(if (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((l.v36 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 108 } else { 140 });
        }
        108 => {
            let _ = sub_e33f60(&[0_i64, l.a2]);
            l.v37 = (l.v107.wrapping_add(1_i64));
            l.v38 = (l.v107.wrapping_add(2_i64));
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 109 } else { 111 });
        }
        109 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            return Some(188);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v117 = (l.v107.wrapping_add(3_i64));
            l.v39 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v40 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v40 as i64) >= (l.v39 as i64)) { 112 } else { 113 });
        }
        112 => {
            let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(113);
        }
        113 => {
            let _ = sub_e34110(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v40 as i64)))))]);
            return Some(if ((l.v40 as i64) < ((l.v39 as i64).wrapping_sub(1_i64))) { 114 } else { 115 });
        }
        114 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v40 as i64).wrapping_add(1_i64)));
            return Some(115);
        }
        115 => {
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((l.v107.wrapping_add(1_i64)) != 0_i64)) { 116 } else { 117 });
        }
        116 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(117);
        }
        117 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v137.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 118 } else { 119 });
        }
        118 => {
            let _ = ((l.v108.wrapping_add(3_i64)), (l.v137.wrapping_add(3_i64)));
            let _ = ((l.v108.wrapping_add(1_i64)), (l.v137.wrapping_add(1_i64)));
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(126);
        }
        119 => {
            let _ = qmemcpy(&[l.v129, l.v137, 0_i64]);
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) == -1_i64) { 120 } else { 124 });
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e34460_part3(l: &mut LocalsE34460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_e34460(&[0_i64, l.a2]);
            let _ = qmemcpy(&[l.v109, (l.v107.wrapping_add(1_i64)), 24_i64]);
            return Some(if ((((l.v107.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 121 } else { 123 });
        }
        121 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(12_i64)), l.v109, 24_i64]);
            let _ = sub_e33a70(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
            let _ = qmemcpy(&[(l.v107.wrapping_add(4_i64)), l.v129, 48_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 6_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            let _ = (((((l.v108.wrapping_add(7_i64)) as u64) >> 32) as i64), ((((l.v129.wrapping_add(5_i64)) as u64) >> 32) as i64));
            let _ = (((l.v108.wrapping_add(5_i64)).wrapping_add(4_i64)), ((l.v129.wrapping_add(3_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(3_i64)).wrapping_add(4_i64)), ((l.v129.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v107);
            let _ = ((((l.v108.wrapping_add(8_i64)) as u32) as i64), (l.v113 as i64));
            let _ = ((((((l.v108.wrapping_add(8_i64)) as u64) >> 32) as u8) as i64), (l.v34 as i64));
            let _ = ((l.v108.wrapping_add(9_i64)), l.v37);
            let _ = ((l.v108.wrapping_add(10_i64)), l.v38);
            let _ = ((l.v108.wrapping_add(11_i64)), l.v117);
            l.v27 = (6_i64 as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(133);
        }
        122 => {
            return Some(123);
        }
        123 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v109, 24_i64]);
            let _ = ((l.v108.wrapping_add(4_i64)), (l.v107.wrapping_add(4_i64)));
            return Some(125);
        }
        124 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            return Some(125);
        }
        125 => {
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = sub_e369f0(&[0_i64]);
            return Some(126);
        }
        126 => {
            return Some(if (l.v37 == 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(158);
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = free(&[0_i64]);
            l.v27 = ((l.v108.wrapping_add(0_i64)) as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v27 as i64) == -1_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(190);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = qmemcpy(&[l.v119, (l.v108.wrapping_add(1_i64)), 39_i64]);
            l.v123 = ((l.v108.wrapping_add(5_i64)) as i128);
            l.v124 = ((l.v108.wrapping_add(7_i64)) as i128);
            l.v125 = ((l.v108.wrapping_add(9_i64)) as i128);
            l.v126 = ((l.v108.wrapping_add(11_i64)) as i128);
            l.v127 = ((l.v108.wrapping_add(13_i64)) as i128);
            l.v84 = (l.v112.wrapping_add(2_i64));
            return Some(if ((l.v112.wrapping_add(2_i64)) == (l.v112.wrapping_add(0_i64))) { 134 } else { 135 });
        }
        134 => {
            let _ = sub_1c22b0(&[0_i64]);
            return Some(135);
        }
        135 => {
            l.v85 = (l.v112.wrapping_add(1_i64));
            l.v9 = (120_i64.wrapping_mul(l.v84));
            let _ = (((l.v112.wrapping_add(1_i64)).wrapping_add(l.v9)), (l.v27 as i64));
            l.v8 = (l.v119.wrapping_add(31_i64));
            let _ = ((l.v85.wrapping_add((l.v9.wrapping_add(32_i64)))), (l.v119.wrapping_add(31_i64)));
            l.v86 = (l.v119 as i128);
            let _ = ((l.v85.wrapping_add((l.v9.wrapping_add(17_i64)))), (l.v119.wrapping_add(16_i64)));
            let _ = ((l.v85.wrapping_add((l.v9.wrapping_add(1_i64)))), (l.v86 as i64));
            l.v87 = ((l.v124 as i64) as i128);
            l.v88 = ((l.v125 as i64) as i128);
            l.v89 = ((l.v126 as i64) as i128);
            let _ = ((l.v85.wrapping_add((l.v9.wrapping_add(40_i64)))), (l.v123 as i64));
            let _ = ((l.v85.wrapping_add((l.v9.wrapping_add(56_i64)))), (l.v87 as i64));
            let _ = ((l.v85.wrapping_add((l.v9.wrapping_add(72_i64)))), (l.v88 as i64));
            let _ = ((l.v85.wrapping_add((l.v9.wrapping_add(88_i64)))), (l.v89 as i64));
            let _ = ((l.v85.wrapping_add((l.v9.wrapping_add(104_i64)))), (l.v127 as i64));
            let _ = ((l.v112.wrapping_add(2_i64)), (l.v84.wrapping_add(1_i64)));
            l.v13 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v14 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v14 as i64) >= (l.v13 as i64)) { 136 } else { 138 });
        }
        136 => {
            return Some(5);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(7);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            let _ = ((l.a2.wrapping_add(3_i64)), (l.v14 as i64));
            return Some(142);
        }
        142 => {
            return Some(if ((l.v14 as i64) >= (l.v13 as i64)) { 143 } else { 145 });
        }
        143 => {
            return Some(5);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v70 = ((l.v29.wrapping_add((40_i64.wrapping_mul((l.v14 as i64))))) as i32);
            return Some(if ((((l.v70 as i64).wrapping_sub(52_i64)) < 4_i64) || ((l.v70 as i64) == 58_i64)) { 146 } else { 152 });
        }
        146 => {
            let _ = sub_e36360(&[0_i64, l.a2]);
            let _ = qmemcpy(&[l.v109, (l.v107.wrapping_add(1_i64)), 32_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 147 } else { 149 });
        }
        147 => {
            let _ = ((l.v132.wrapping_add(96_i64)), (l.v107.wrapping_add(11_i64)));
            let _ = ((l.v132.wrapping_add(80_i64)), (l.v107.wrapping_add(9_i64)));
            let _ = ((l.v132.wrapping_add(64_i64)), (l.v107.wrapping_add(7_i64)));
            let _ = ((l.v132.wrapping_add(48_i64)), (l.v107.wrapping_add(5_i64)));
            let _ = qmemcpy(&[(l.v132.wrapping_add(16_i64)), l.v109, 32_i64]);
            let _ = ((l.v132.wrapping_add(8_i64)), (l.v107.wrapping_add(0_i64)));
            let _ = ((l.v132.wrapping_add(0_i64)), 0_i64);
            return Some(154);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v98 = (l.v109 as i128);
            l.v99 = ((l.v109.wrapping_add(2_i64)) as i128);
            return Some(150);
        }
        150 => {
            let _ = ((l.v108.wrapping_add(3_i64)), (l.v99 as i64));
            let _ = ((l.v108.wrapping_add(1_i64)), (l.v98 as i64));
            return Some(188);
        }
        151 => {
            return Some(152);
        }
        152 => {
            let _ = sub_e5b720(&[0_i64, l.a2, 0_i64]);
            return Some(if ((l.v146.wrapping_add(0_i64)) != 255_i64) { 153 } else { 184 });
        }
        153 => {
            let _ = qmemcpy(&[l.v132, l.v146, 0_i64]);
            return Some(154);
        }
        154 => {
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 155 } else { 163 });
        }
        155 => {
            l.v72 = (l.v107 as i128);
            l.v73 = ((l.v107.wrapping_add(2_i64)) as i128);
            return Some(156);
        }
        156 => {
            let _ = ((l.v108.wrapping_add(3_i64)), (l.v73 as i64));
            let _ = ((l.v108.wrapping_add(1_i64)), (l.v72 as i64));
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(157);
        }
        157 => {
            let _ = sub_e59310(&[0_i64]);
            return Some(158);
        }
        158 => {
            l.v27 = ((l.v108.wrapping_add(0_i64)) as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v27 as i64) == -1_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(190);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e34460_part4(l: &mut LocalsE34460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4ce80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5c180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(133);
        }
        162 => {
            return Some(163);
        }
        163 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v138.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 164 } else { 166 });
        }
        164 => {
            l.v72 = ((l.v138.wrapping_add(1_i64)) as i128);
            l.v73 = ((l.v138.wrapping_add(3_i64)) as i128);
            return Some(156);
        }
        165 => {
            return Some(166);
        }
        166 => {
            let _ = qmemcpy(&[l.v130, l.v138, 0_i64]);
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) == -1_i64) { 167 } else { 180 });
        }
        167 => {
            let _ = sub_e5b720(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v147.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 168 } else { 179 });
        }
        168 => {
            let _ = qmemcpy(&[l.v143, l.v147, 0_i64]);
            return Some(if ((((l.v147.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 169 } else { 176 });
        }
        169 => {
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) == -1_i64) { 170 } else { 174 });
        }
        170 => {
            let _ = sub_e34460(&[0_i64, l.a2]);
            let _ = qmemcpy(&[l.v109, (l.v107.wrapping_add(1_i64)), 24_i64]);
            return Some(if ((((l.v107.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 171 } else { 173 });
        }
        171 => {
            let _ = qmemcpy(&[l.v107, l.v109, 24_i64]);
            let _ = sub_e33a70(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
            l.v90 = sub_e4ce80(&[0_i64]);
            let _ = qmemcpy(&[l.v90, l.v132, 120_i64]);
            l.v91 = sub_e4ce80(&[0_i64]);
            let _ = ((l.v91.wrapping_add(14_i64)), (l.v143.wrapping_add(14_i64)));
            let _ = ((l.v91.wrapping_add(6_i64)), (l.v143.wrapping_add(12_i64)));
            let _ = ((l.v91.wrapping_add(5_i64)), (l.v143.wrapping_add(10_i64)));
            let _ = ((l.v91.wrapping_add(4_i64)), (l.v143.wrapping_add(8_i64)));
            l.v92 = (l.v143 as i128);
            l.v93 = ((l.v143.wrapping_add(2_i64)) as i128);
            l.v94 = ((l.v143.wrapping_add(4_i64)) as i128);
            let _ = ((l.v91.wrapping_add(3_i64)), (l.v143.wrapping_add(6_i64)));
            let _ = ((l.v91.wrapping_add(2_i64)), (l.v94 as i64));
            let _ = ((l.v91.wrapping_add(1_i64)), (l.v93 as i64));
            let _ = (l.v91, (l.v92 as i64));
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            let _ = ((l.v108.wrapping_add(2_i64)), l.v90);
            let _ = ((l.v108.wrapping_add(3_i64)), l.v91);
            let _ = qmemcpy(&[(l.v108.wrapping_add(4_i64)), l.v130, 48_i64]);
            let _ = qmemcpy(&[(l.v108.wrapping_add(10_i64)), l.v107, 24_i64]);
            l.v27 = (5_i64 as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(133);
        }
        172 => {
            return Some(173);
        }
        173 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v109, 24_i64]);
            let _ = ((l.v108.wrapping_add(4_i64)), (l.v107.wrapping_add(4_i64)));
            return Some(175);
        }
        174 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            return Some(175);
        }
        175 => {
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(177);
        }
        176 => {
            let _ = sub_e5c180(&[0_i64, l.a2, 0_i64, 0_i64]);
            return Some(177);
        }
        177 => {
            let _ = sub_e59310(&[0_i64]);
            return Some(182);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v75 = ((l.v147.wrapping_add(1_i64)) as i128);
            l.v76 = ((l.v147.wrapping_add(3_i64)) as i128);
            return Some(181);
        }
        180 => {
            l.v75 = (l.v107 as i128);
            l.v76 = ((l.v107.wrapping_add(2_i64)) as i128);
            return Some(181);
        }
        181 => {
            let _ = ((l.v108.wrapping_add(3_i64)), (l.v76 as i64));
            let _ = ((l.v108.wrapping_add(1_i64)), (l.v75 as i64));
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(182);
        }
        182 => {
            let _ = sub_e369f0(&[0_i64]);
            return Some(157);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v100 = (l.v146.wrapping_add(1_i64));
            return Some(185);
        }
        185 => {
            l.v98 = ((l.v100.wrapping_add(7_i64)) as i128);
            l.v99 = ((l.v100.wrapping_add(23_i64)) as i128);
            return Some(150);
        }
        186 => {
            return Some(187);
        }
        187 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            return Some(188);
        }
        188 => {
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(189);
        }
        189 => {
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(190);
        }
        190 => {
            l.v101 = ((l.v108.wrapping_add(1_i64)) as i128);
            let _ = ((l.v119.wrapping_add(23_i64)), (l.v108.wrapping_add(3_i64)));
            let _ = ((l.v119.wrapping_add(7_i64)), (l.v108.wrapping_add(1_i64)));
            l.v102 = l.v111;
            let _ = ((l.v111.wrapping_add(24_i64)), (l.v108.wrapping_add(3_i64)));
            let _ = ((l.v102.wrapping_add(8_i64)), (l.v101 as i64));
            let _ = (l.v102, 1_i64);
            return Some(191);
        }
        191 => {
            l.v103 = (l.v112.wrapping_add(1_i64));
            l.v104 = (l.v112.wrapping_add(2_i64));
            return Some(if ((l.v112.wrapping_add(2_i64)) != 0_i64) { 192 } else { 195 });
        }
        192 => {
            l.v105 = (l.v112.wrapping_add(1_i64));
            return Some(193);
        }
        193 => {
            let _ = sub_e59310(&[0_i64]);
            l.v105 = (l.v105 as i64).wrapping_add(120_i64);
            l.v104 = (l.v104 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v104 != 0_i64) { 193 } else { 194 });
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(if ((l.v112.wrapping_add(0_i64)) != 0_i64) { 196 } else { 197 });
        }
        196 => {
            let _ = free(&[0_i64]);
            return Some(197);
        }
        197 => {
            return None;
        }
        198 => {
            return Some(199);
        }
        199 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v14 as i64) < ((l.v13 as i64).wrapping_sub(1_i64))) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e34460_part5(l: &mut LocalsE34460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v14 as i64).wrapping_add(1_i64)));
            return Some(201);
        }
        201 => {
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((l.v107.wrapping_add(1_i64)) != 0_i64)) { 202 } else { 203 });
        }
        202 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(203);
        }
        203 => {
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 204 } else { 207 });
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v98 = (l.v107 as i128);
            l.v99 = ((l.v107.wrapping_add(2_i64)) as i128);
            return Some(150);
        }
        206 => {
            return Some(207);
        }
        207 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v136.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 208 } else { 219 });
        }
        208 => {
            let _ = qmemcpy(&[l.v128, l.v136, 0_i64]);
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) == -1_i64) { 209 } else { 213 });
        }
        209 => {
            let _ = sub_e34460(&[0_i64, l.a2]);
            let _ = qmemcpy(&[l.v109, (l.v107.wrapping_add(1_i64)), 24_i64]);
            return Some(if ((((l.v107.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 210 } else { 212 });
        }
        210 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(8_i64)), l.v109, 24_i64]);
            let _ = sub_e33a70(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
            let _ = qmemcpy(&[(l.v107.wrapping_add(4_i64)), l.v128, 48_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 4_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            let _ = (((((l.v108.wrapping_add(7_i64)) as u64) >> 32) as i64), ((((l.v128.wrapping_add(5_i64)) as u64) >> 32) as i64));
            let _ = (((l.v108.wrapping_add(5_i64)).wrapping_add(4_i64)), ((l.v128.wrapping_add(3_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(3_i64)).wrapping_add(4_i64)), ((l.v128.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v107);
            l.v27 = (4_i64 as i8);
            return Some(74);
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v109, 24_i64]);
            let _ = ((l.v108.wrapping_add(4_i64)), (l.v107.wrapping_add(4_i64)));
            return Some(214);
        }
        213 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            return Some(214);
        }
        214 => {
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = sub_e369f0(&[0_i64]);
            l.v27 = ((l.v108.wrapping_add(0_i64)) as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v27 as i64) == -1_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(190);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(133);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v100 = (l.v136.wrapping_add(1_i64));
            return Some(185);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            let _ = sub_e36360(&[0_i64, l.a2]);
            l.v23 = (l.v107.wrapping_add(0_i64));
            let _ = qmemcpy(&[l.v109, (l.v107.wrapping_add(1_i64)), 32_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) == -1_i64) { 226 } else { 228 });
        }
        226 => {
            l.v24 = (l.v109 as i128);
            l.v25 = ((l.v109.wrapping_add(2_i64)) as i128);
            return Some(288);
        }
        227 => {
            return Some(228);
        }
        228 => {
            let _ = ((l.ptr.wrapping_add(11_i64)), (l.v107.wrapping_add(11_i64)));
            let _ = ((l.ptr.wrapping_add(9_i64)), (l.v107.wrapping_add(9_i64)));
            let _ = ((l.ptr.wrapping_add(7_i64)), (l.v107.wrapping_add(7_i64)));
            let _ = ((l.ptr.wrapping_add(5_i64)), (l.v107.wrapping_add(5_i64)));
            let _ = qmemcpy(&[(l.ptr.wrapping_add(1_i64)), l.v109, 32_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v107.wrapping_add(0_i64)));
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) == -1_i64) { 229 } else { 233 });
        }
        229 => {
            let _ = qmemcpy(&[(l.v107.wrapping_add(7_i64)), l.ptr, 96_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = ((l.v108.wrapping_add(12_i64)), (l.ptr.wrapping_add(11_i64)));
            let _ = (((l.v108.wrapping_add(10_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(9_i64)).wrapping_add(1_i64)));
            let _ = (((l.v108.wrapping_add(8_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(7_i64)).wrapping_add(1_i64)));
            let _ = (((l.v108.wrapping_add(6_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(5_i64)).wrapping_add(1_i64)));
            let _ = (((l.v108.wrapping_add(4_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(3_i64)).wrapping_add(1_i64)));
            let _ = (((l.v108.wrapping_add(2_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((l.v108.wrapping_add(1_i64)), l.v107);
            return Some(if ((l.v22 as i64) != 42_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(303);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(239);
        }
        233 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(if (l.v23 != 0_i64) { 234 } else { 235 });
        }
        234 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(235);
        }
        235 => {
            let _ = sub_e369f0(&[(0_i64.wrapping_add(4_i64))]);
            return Some(if ((l.v22 as i64) != 42_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(303);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(307);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e34460_part6(l: &mut LocalsE34460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5c270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((l.v14 as i64)))))]);
            return Some(if ((l.v14 as i64) < ((l.v13 as i64).wrapping_sub(1_i64))) { 242 } else { 243 });
        }
        242 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v14 as i64).wrapping_add(1_i64)));
            return Some(243);
        }
        243 => {
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((l.v107.wrapping_add(1_i64)) != 0_i64)) { 244 } else { 245 });
        }
        244 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(245);
        }
        245 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            l.v43 = ((l.v140.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v140.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 246 } else { 248 });
        }
        246 => {
            l.v100 = (l.v140.wrapping_add(1_i64));
            return Some(185);
        }
        247 => {
            return Some(248);
        }
        248 => {
            let _ = qmemcpy(&[l.v118, l.v140, 0_i64]);
            l.v44 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v45 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v45 as i64) >= (l.v44 as i64)) { 249 } else { 250 });
        }
        249 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(250);
        }
        250 => {
            l.v46 = (sub_e33a20(&[((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v45 as i64))))), 0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(4_i64)), 0_i64, 0_i64]) as i8);
            return Some(if (((l.v43 as i64) == 0_i64) && (((l.v46 as i64) != 0_i64) && ((l.v118.wrapping_add(4_i64)) == 1_i64))) { 251 } else { 258 });
        }
        251 => {
            l.v47 = (l.v118.wrapping_add(3_i64));
            let _ = sub_e5c270(&[0_i64, (0_i64.wrapping_add(3_i64))]);
            l.v48 = ((l.v47.wrapping_add(40_i64)) as u32);
            l.v49 = ((l.v47.wrapping_add(44_i64)) as u32);
            l.v50 = malloc(&[0_i64]);
            return Some(if (l.v50 == 0_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(253);
        }
        253 => {
            let _ = ((l.v50.wrapping_add(4_i64)), l.v121);
            l.v51 = (l.v120 as i128);
            let _ = ((l.v50.wrapping_add(1_i64)), (l.v120.wrapping_add(2_i64)));
            let _ = (l.v50, (l.v51 as i64));
            let _ = ((l.v50.wrapping_add(10_i64)), (l.v48 as i64));
            let _ = ((l.v50.wrapping_add(11_i64)), (l.v49 as i64));
            let _ = ((((l.v109.wrapping_add(0_i64)) as u8) as i64), 13_i64);
            let _ = ((l.v109.wrapping_add(1_i64)), l.v50);
            let _ = ((l.v109.wrapping_add(5_i64)), __PAIR64__(&[(l.v49 as i64), (l.v48 as i64)]));
            l.v52 = (l.v118.wrapping_add(1_i64));
            let _ = sub_e5c270(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = (((l.v135 as i64).wrapping_add(1_i64)), (l.v52.wrapping_add(40_i64)));
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 254 } else { 257 });
        }
        254 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = sub_e369f0(&[0_i64]);
            return Some(255);
        }
        255 => {
            let _ = sub_e369f0(&[0_i64]);
            return Some(266);
        }
        256 => {
            return Some(257);
        }
        257 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(8_i64)), l.v109, 48_i64]);
            let _ = (((l.v107.wrapping_add(4_i64)).wrapping_add(4_i64)), (l.v135 as i64));
            let _ = qmemcpy(&[(l.v107.wrapping_add(4_i64)), l.v134, 32_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 10_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            let _ = (((((l.v108.wrapping_add(7_i64)) as u64) >> 32) as i64), ((((l.v135 as i64) as u64) >> 32) as i64));
            let _ = (((l.v108.wrapping_add(5_i64)).wrapping_add(4_i64)), (l.v107.wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(3_i64)).wrapping_add(4_i64)), ((l.v134.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v107);
            return Some(265);
        }
        258 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v141.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 259 } else { 264 });
        }
        259 => {
            let _ = qmemcpy(&[l.v109, l.v141, 0_i64]);
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) == -1_i64) { 260 } else { 262 });
        }
        260 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(8_i64)), l.v109, 48_i64]);
            let _ = qmemcpy(&[(l.v107.wrapping_add(4_i64)), l.v118, 48_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 10_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            let _ = (((((l.v108.wrapping_add(7_i64)) as u64) >> 32) as i64), ((((l.v118.wrapping_add(5_i64)) as u64) >> 32) as i64));
            let _ = (((l.v108.wrapping_add(5_i64)).wrapping_add(4_i64)), ((l.v118.wrapping_add(3_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(3_i64)).wrapping_add(4_i64)), ((l.v118.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v107);
            l.v27 = (10_i64 as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(133);
        }
        261 => {
            return Some(262);
        }
        262 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(255);
        }
        263 => {
            return Some(264);
        }
        264 => {
            let _ = ((l.v108.wrapping_add(3_i64)), (l.v141.wrapping_add(3_i64)));
            let _ = ((l.v108.wrapping_add(1_i64)), (l.v141.wrapping_add(1_i64)));
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            let _ = sub_e369f0(&[0_i64]);
            l.v27 = ((l.v108.wrapping_add(0_i64)) as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v27 as i64) == -1_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(190);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(133);
        }
        270 => {
            return Some(271);
        }
        271 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v14 as i64) < ((l.v13 as i64).wrapping_sub(1_i64))) { 272 } else { 273 });
        }
        272 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v14 as i64).wrapping_add(1_i64)));
            return Some(273);
        }
        273 => {
            return Some(if ((((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 42_i64) || (((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 43_i64) || ((((l.v107.wrapping_add(0_i64)) as u8) as i64) == 61_i64))) && ((l.v107.wrapping_add(1_i64)) != 0_i64)) { 274 } else { 275 });
        }
        274 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(275);
        }
        275 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v142.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 276 } else { 284 });
        }
        276 => {
            let _ = qmemcpy(&[l.v131, l.v142, 0_i64]);
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != -1_i64) { 277 } else { 282 });
        }
        277 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v107, 32_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = sub_e369f0(&[0_i64]);
            l.v27 = ((l.v108.wrapping_add(0_i64)) as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v27 as i64) == -1_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(190);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xe34460 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=280..317
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e34460_part7(l: &mut LocalsE34460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(133);
        }
        281 => {
            return Some(282);
        }
        282 => {
            let _ = qmemcpy(&[(l.v107.wrapping_add(4_i64)), l.v131, 48_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), 11_i64);
            let _ = (((((l.v108.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v106 as i64));
            let _ = ((((l.v108.wrapping_add(1_i64)) as u32) as i64), ((l.v110 as i64).wrapping_add(0_i64)));
            let _ = (((((l.v108.wrapping_add(7_i64)) as u64) >> 32) as i64), ((((l.v131.wrapping_add(5_i64)) as u64) >> 32) as i64));
            let _ = (((l.v108.wrapping_add(5_i64)).wrapping_add(4_i64)), ((l.v131.wrapping_add(3_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(3_i64)).wrapping_add(4_i64)), ((l.v131.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = (((l.v108.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v107);
            l.v27 = (11_i64 as i8);
            return Some(74);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v100 = (l.v142.wrapping_add(1_i64));
            return Some(185);
        }
        285 => {
            return Some(286);
        }
        286 => {
            let _ = sub_e5b720(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v148.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 287 } else { 292 });
        }
        287 => {
            l.v24 = ((l.v148.wrapping_add(1_i64)) as i128);
            l.v25 = ((l.v148.wrapping_add(3_i64)) as i128);
            return Some(288);
        }
        288 => {
            let _ = ((l.v108.wrapping_add(3_i64)), (l.v25 as i64));
            let _ = ((l.v108.wrapping_add(1_i64)), (l.v24 as i64));
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(if ((l.v22 as i64) == 42_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(307);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(302);
        }
        292 => {
            let _ = qmemcpy(&[l.v107, l.v148, 120_i64]);
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v109.wrapping_add(0_i64)) == -1_i64) { 293 } else { 297 });
        }
        293 => {
            let _ = qmemcpy(&[l.v108, l.v107, 120_i64]);
            return Some(if ((l.v22 as i64) == 42_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(307);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(301);
        }
        297 => {
            let _ = qmemcpy(&[(l.v108.wrapping_add(1_i64)), l.v109, 32_i64]);
            let _ = ((((l.v108.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = sub_e59310(&[0_i64]);
            return Some(if ((l.v22 as i64) == 42_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(307);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(if (((l.v22 as i64) != 43_i64) && ((l.v22 as i64) != 61_i64)) { 304 } else { 306 });
        }
        304 => {
            return Some(158);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(if (l.v115 == 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(158);
        }
        309 => {
            return Some(310);
        }
        310 => {
            let _ = free(&[0_i64]);
            l.v27 = ((l.v108.wrapping_add(0_i64)) as i8);
            let _ = (((l.a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v27 as i64) == -1_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(190);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(133);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(7);
        }
        316 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe34460 | size=7931B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e34460(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut l = LocalsE34460 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i32,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i32,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i128,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v134: 0_i64,
        v135: 0_i128,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i8,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i32,
        v23: 0_i64,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0_i64,
        v27: 0_i8,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i8,
        v35: 0_u64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i8,
        v44: 0_u64,
        v45: 0_u64,
        v46: 0_i8,
        v47: 0_i64,
        v48: 0_u32,
        v49: 0_u32,
        v50: 0_i64,
        v51: 0_i128,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i8,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i32,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i128,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e34460_part0(&mut l, _pc),
            1 => sub_e34460_part1(&mut l, _pc),
            2 => sub_e34460_part2(&mut l, _pc),
            3 => sub_e34460_part3(&mut l, _pc),
            4 => sub_e34460_part4(&mut l, _pc),
            5 => sub_e34460_part5(&mut l, _pc),
            6 => sub_e34460_part6(&mut l, _pc),
            7 => sub_e34460_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xe59670 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=203 | chunks=6
#[allow(dead_code)]
struct LocalsE59670 {
    a1: i64,
    a2: i64,
    a3: i32,
    ptr: i64,
    result: i64,
    v10: u64,
    v11: i128,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i8,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i128,
    v27: i128,
    v28: i64,
    v29: i64,
    v30: i128,
    v31: i128,
    v32: i64,
    v33: i128,
    v34: i32,
    v35: u8,
    v36: i64,
    v37: u64,
    v38: i8,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i128,
    v44: i128,
    v45: i64,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i64,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: i32,
    v55: i8,
    v56: i64,
    v57: i128,
    v59: i64,
    v6: i64,
    v60: i32,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i32,
    v65: i32,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v70: i64,
    v71: i8,
    v72: i8,
    v73: i128,
    v74: i128,
    v75: i64,
    v76: i8,
    v77: i8,
    v78: i128,
    v79: i128,
    v8: i128,
    v80: i64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/6 | addr=0xe59670 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59670_part0(l: &mut LocalsE59670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v6 = (l.a2.wrapping_add(4_i64));
            l.result = sub_e59e80(&[0_i64, l.a2]);
            return Some(if ((l.v57 as i64) != -1_i64) { 1 } else { 3 });
        }
        1 => {
            l.v8 = ((l.v57 as i64) as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), l.ptr);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v8 as i64));
            let _ = (l.a1, -1_i64);
            l._ret = l.result;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v56 = l.a1;
            l.v59 = l.v6;
            let _ = sub_e59f50(&[0_i64, l.a2]);
            return Some(if ((((l.v68.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 4 } else { 6 });
        }
        4 => {
            l.v46 = ((l.v68.wrapping_add(1_i64)) as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v68.wrapping_add(3_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v46 as i64));
            let _ = (l.a1, -1_i64);
            let _ = ((l.a2.wrapping_add(4_i64)), l.v59);
            l._ret = l.a1;
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            let _ = qmemcpy(&[l.v66, l.v68, 0_i64]);
            l.v9 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v10 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v10 as i64) >= (l.v9 as i64)) { 7 } else { 9 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(9);
        }
        9 => {
            l.v60 = ((l.a3 as i64) as i32);
            return Some(10);
        }
        10 => {
            return Some(if true { 11 } else { 144 });
        }
        11 => {
            l.v12 = (l.a2.wrapping_add(1_i64));
            l.v13 = (l.v12.wrapping_add((40_i64.wrapping_mul((l.v10 as i64)))));
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if (sub_e33a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(144);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v34 = (((l.v61.wrapping_add(0_i64)).wrapping_sub(21_i64)) as i32);
            l.v55 = ((l.v61.wrapping_add(0_i64)) as i8);
            l.v35 = (70_i64 as u8);
            return Some(match (l.v61.wrapping_add(0_i64)) {
                21_i64 => 16, /* unrecovered variant at 0xe59670 */
                22_i64 => 21, /* unrecovered variant at 0xe59670 */
                23_i64 => 26, /* unrecovered variant at 0xe59670 */
                24_i64 => 31, /* unrecovered variant at 0xe59670 */
                25_i64 => 36, /* unrecovered variant at 0xe59670 */
                26_i64 => 38, /* unrecovered variant at 0xe59670 */
                27_i64 => 44, /* unrecovered variant at 0xe59670 */
                28_i64 => 46, /* unrecovered variant at 0xe59670 */
                29_i64 => 48, /* unrecovered variant at 0xe59670 */
                30_i64 => 54, /* unrecovered variant at 0xe59670 */
                31_i64 => 56, /* unrecovered variant at 0xe59670 */
                32_i64 => 58, /* unrecovered variant at 0xe59670 */
                33_i64 => 60, /* unrecovered variant at 0xe59670 */
                34_i64 => 66, /* unrecovered variant at 0xe59670 */
                35_i64 => 68, /* unrecovered variant at 0xe59670 */
                36_i64 => 74, /* unrecovered variant at 0xe59670 */
                37_i64 => 79, /* unrecovered variant at 0xe59670 */
                38_i64 => 84, /* unrecovered variant at 0xe59670 */
                39_i64 => 89, /* unrecovered variant at 0xe59670 */
                40_i64 => 94, /* unrecovered variant at 0xe59670 */
                _ => 141, /* unrecovered default arm at 0xe59670 */
            });
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v18 = (((((l.v18 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v35 = (80_i64 as u8);
            l.v34 = (0_i64 as i32);
            return Some(if ((l.v60 as i64) > 80_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(146);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(98);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 70_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(146);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(98);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as i32);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 70_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(146);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(98);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((3_i64 as u8) as i64))) as i32);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 70_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(146);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(98);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((4_i64 as u8) as i64))) as i32);
            return Some(39);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((5_i64 as u8) as i64))) as i32);
            return Some(39);
        }
        39 => {
            l.v35 = (60_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 60_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xe59670 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59670_part1(l: &mut LocalsE59670, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(146);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(98);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((6_i64 as u8) as i64))) as i32);
            return Some(49);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((7_i64 as u8) as i64))) as i32);
            return Some(49);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((8_i64 as u8) as i64))) as i32);
            return Some(49);
        }
        49 => {
            l.v35 = (55_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 55_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(146);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(98);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((9_i64 as u8) as i64))) as i32);
            return Some(61);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((10_i64 as u8) as i64))) as i32);
            return Some(61);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((11_i64 as u8) as i64))) as i32);
            return Some(61);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((12_i64 as u8) as i64))) as i32);
            return Some(61);
        }
        61 => {
            l.v35 = (50_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 50_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(146);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(98);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((13_i64 as u8) as i64))) as i32);
            return Some(69);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((14_i64 as u8) as i64))) as i32);
            return Some(69);
        }
        69 => {
            l.v35 = (45_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 45_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(146);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(98);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((15_i64 as u8) as i64))) as i32);
            l.v35 = (40_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 40_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(146);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(98);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((16_i64 as u8) as i64))) as i32);
            l.v35 = (35_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 35_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xe59670 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59670_part2(l: &mut LocalsE59670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(146);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(98);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((17_i64 as u8) as i64))) as i32);
            l.v35 = (30_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 30_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(146);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(98);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((18_i64 as u8) as i64))) as i32);
            l.v35 = (25_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 25_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(146);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(98);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v34 = ((((((l.v34 as i64) >> 8) << 8) | ((19_i64 as u8) as i64))) as i32);
            l.v35 = (20_i64 as u8);
            l.v18 = 0_i64;
            return Some(if ((l.v60 as i64) > 20_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(146);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v65 = (l.v18 as i32);
            l.v64 = ((l.v34 as i64) as i32);
            return Some(if ((l.v61.wrapping_add(0_i64)) <= 40_i64) { 99 } else { 109 });
        }
        99 => {
            l.v36 = 2131375423488_i64;
            return Some(if (_bittest64(&[l.v36, (l.v61.wrapping_add(0_i64))]) != 0_i64) { 100 } else { 108 });
        }
        100 => {
            l.v37 = (((l.v10 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v9 as i64).wrapping_sub(1_i64)) < ((l.v10 as i64).wrapping_add(1_i64))) { 101 } else { 102 });
        }
        101 => {
            l.v37 = (((l.v9 as i64).wrapping_sub(1_i64)) as u64);
            return Some(102);
        }
        102 => {
            return Some(if ((l.v37 as i64) >= (l.v9 as i64)) { 103 } else { 104 });
        }
        103 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(104);
        }
        104 => {
            return Some(if (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((l.v37 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(146);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if ((l.v10 as i64) >= (l.v9 as i64)) { 110 } else { 112 });
        }
        110 => {
            return Some(160);
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v10 as i64) < ((l.v9 as i64).wrapping_sub(1_i64))) { 113 } else { 114 });
        }
        113 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v10 as i64).wrapping_add(1_i64)));
            return Some(114);
        }
        114 => {
            return Some(if ((((l.v57 as i64) == 42_i64) || (((l.v57 as i64) == 43_i64) || ((l.v57 as i64) == 61_i64))) && (((l.v57 as i64).wrapping_add(1_i64)) != 0_i64)) { 115 } else { 116 });
        }
        115 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(116);
        }
        116 => {
            let _ = sub_e59e80(&[0_i64, l.a2]);
            return Some(if ((l.v57 as i64) != -1_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(167);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(if ((l.v65 as i64) != 0_i64) { 120 } else { 124 });
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xe59670 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59670_part3(l: &mut LocalsE59670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            l.v38 = ((l.v71 as i64) as i8);
            return Some(if ((l.v71 as i64) == -1_i64) { 121 } else { 123 });
        }
        121 => {
            l.v47 = ((l.v73 as i64) as i128);
            l.v48 = ((l.v74 as i64) as i128);
            return Some(126);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v39 = l.v75;
            l.v40 = (l.v72 as i64);
            return Some(132);
        }
        124 => {
            let _ = sub_e59670(&[0_i64, l.a2, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v35 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v38 = ((l.v76 as i64) as i8);
            return Some(if ((l.v76 as i64) == -1_i64) { 125 } else { 131 });
        }
        125 => {
            l.v47 = ((l.v78 as i64) as i128);
            l.v48 = ((l.v79 as i64) as i128);
            return Some(126);
        }
        126 => {
            let _ = ((l.v56.wrapping_add(24_i64)), (l.v48 as i64));
            let _ = ((l.v56.wrapping_add(8_i64)), (l.v47 as i64));
            let _ = (l.v56, -1_i64);
            l.v54 = ((l.v61.wrapping_add(0_i64)) as i32);
            return Some(if ((l.v61.wrapping_add(0_i64)) == 42_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(192);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(197);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v39 = l.v80;
            l.v40 = (l.v77 as i64);
            return Some(132);
        }
        132 => {
            l.v41 = malloc(&[0_i64]);
            return Some(if ((l.v41 == 0_i64) || ({ let _ = ({ l.v42 = l.v41; (l.v42 as i64) }); ({ let _ = ({ l.v43 = (l.v66 as i128); (l.v43 as i64) }); ({ let _ = ({ l.v44 = ((l.v66.wrapping_add(2_i64)) as i128); (l.v44 as i64) }); ({ let _ = ({ let _ = (l.v41.wrapping_add(2_i64)); (l.v66.wrapping_add(4_i64)) }); ({ let _ = ({ let _ = (l.v41.wrapping_add(1_i64)); (l.v44 as i64) }); ({ let _ = ({ let _ = l.v41; (l.v43 as i64) }); (({ l.v45 = malloc(&[0_i64]); (l.v45 as i64) }) == 0_i64) }) }) }) }) }) })) { 133 } else { 135 });
        }
        133 => {
            return Some(134);
        }
        134 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(135);
        }
        135 => {
            let _ = (l.v45, (l.v38 as i64));
            l.v11 = ((l.v40.wrapping_add(1_i64)) as i128);
            let _ = ((l.v45.wrapping_add(1_i64)), l.v40);
            let _ = ((l.v45.wrapping_add(17_i64)), (l.v11 as i64));
            let _ = ((l.v45.wrapping_add(4_i64)), (l.v40.wrapping_add(31_i64)));
            let _ = ((l.v45.wrapping_add(5_i64)), l.v39);
            let _ = ((((l.v66.wrapping_add(0_i64)) as u8) as i64), 6_i64);
            let _ = ((((((l.v66.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), (l.v64 as i64));
            let _ = ((l.v66.wrapping_add(1_i64)), l.v42);
            let _ = ((l.v66.wrapping_add(2_i64)), l.v45);
            return Some(136);
        }
        136 => {
            l.v9 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v10 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v10 as i64) >= (l.v9 as i64)) { 137 } else { 139 });
        }
        137 => {
            return Some(8);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(143);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(146);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(10);
        }
        144 => {
            return Some(if ((l.v60 as i64) >= 11_i64) { 145 } else { 158 });
        }
        145 => {
            l.v55 = ((l.v61.wrapping_add(0_i64)) as i8);
            return Some(146);
        }
        146 => {
            return Some(if ((l.v55 as i64) == 42_i64) { 147 } else { 151 });
        }
        147 => {
            l.v49 = l.v59;
            return Some(if (l.v62 == 0_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(156);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(155);
        }
        151 => {
            l.v49 = l.v59;
            return Some(if ((((l.v55 as i64) != 43_i64) && ((l.v55 as i64) != 61_i64)) || (l.v62 == 0_i64)) { 152 } else { 154 });
        }
        152 => {
            return Some(156);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            let _ = free(&[0_i64]);
            l.v49 = l.v59;
            return Some(156);
        }
        156 => {
            l.v50 = (l.v66 as i128);
            l.v51 = ((l.v66.wrapping_add(2_i64)) as i128);
            let _ = ((l.v56.wrapping_add(32_i64)), (l.v66.wrapping_add(4_i64)));
            let _ = ((l.v56.wrapping_add(16_i64)), (l.v51 as i64));
            let _ = (l.v56, (l.v50 as i64));
            let _ = ((l.a2.wrapping_add(4_i64)), l.v49);
            l._ret = l.v56;
            return None;
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(if ((l.v10 as i64) >= (l.v9 as i64)) { 159 } else { 161 });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xe59670 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59670_part4(l: &mut LocalsE59670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(161);
        }
        161 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v10 as i64) < ((l.v9 as i64).wrapping_sub(1_i64))) { 162 } else { 163 });
        }
        162 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v10 as i64).wrapping_add(1_i64)));
            return Some(163);
        }
        163 => {
            return Some(if ((((l.v57 as i64) == 42_i64) || (((l.v57 as i64) == 43_i64) || ((l.v57 as i64) == 61_i64))) && (((l.v57 as i64).wrapping_add(1_i64)) != 0_i64)) { 164 } else { 165 });
        }
        164 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(165);
        }
        165 => {
            let _ = sub_e59e80(&[0_i64, l.a2]);
            return Some(if ((l.v57 as i64) != -1_i64) { 166 } else { 169 });
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v47 = ((l.v57 as i64) as i128);
            l.v48 = (l.ptr as i128);
            return Some(126);
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            return Some(if ((((l.v69.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 170 } else { 172 });
        }
        170 => {
            l.v47 = ((l.v69.wrapping_add(1_i64)) as i128);
            l.v48 = ((l.v69.wrapping_add(3_i64)) as i128);
            return Some(126);
        }
        171 => {
            return Some(172);
        }
        172 => {
            let _ = qmemcpy(&[l.v67, l.v69, 0_i64]);
            let _ = sub_e33e00(&[0_i64, l.a2, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v57 as i64) != -1_i64) { 173 } else { 175 });
        }
        173 => {
            l.v52 = ((l.v57 as i64) as i128);
            l.v53 = (l.ptr as i128);
            return Some(190);
        }
        174 => {
            return Some(175);
        }
        175 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            l.v22 = ((l.v70.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v70.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 176 } else { 189 });
        }
        176 => {
            l.v23 = (l.v70.wrapping_add(5_i64));
            l.v24 = malloc(&[0_i64]);
            return Some(if (l.v24 == 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(134);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v25 = l.v24;
            l.v26 = (l.v66 as i128);
            l.v27 = ((l.v66.wrapping_add(2_i64)) as i128);
            let _ = ((l.v24.wrapping_add(2_i64)), (l.v66.wrapping_add(4_i64)));
            let _ = ((l.v24.wrapping_add(1_i64)), (l.v27 as i64));
            let _ = (l.v24, (l.v26 as i64));
            l.v28 = malloc(&[0_i64]);
            return Some(if (l.v28 == 0_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(134);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v29 = l.v28;
            l.v30 = (l.v67 as i128);
            l.v31 = ((l.v67.wrapping_add(2_i64)) as i128);
            let _ = ((l.v28.wrapping_add(2_i64)), (l.v67.wrapping_add(4_i64)));
            let _ = ((l.v28.wrapping_add(1_i64)), (l.v31 as i64));
            let _ = (l.v28, (l.v30 as i64));
            l.v32 = malloc(&[0_i64]);
            return Some(if (l.v32 == 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(134);
        }
        184 => {
            return Some(185);
        }
        185 => {
            let _ = (l.v32, (l.v22 as i64));
            l.v33 = (((l.v70.wrapping_add(2_i64)).wrapping_add(1_i64)) as i128);
            let _ = ((l.v32.wrapping_add(1_i64)), (l.v70.wrapping_add(1_i64)));
            let _ = ((l.v32.wrapping_add(17_i64)), (l.v33 as i64));
            let _ = ((l.v32.wrapping_add(4_i64)), (l.v70.wrapping_add(4_i64)));
            let _ = ((l.v32.wrapping_add(5_i64)), l.v23);
            let _ = ((((l.v66.wrapping_add(0_i64)) as u8) as i64), 7_i64);
            let _ = ((l.v66.wrapping_add(1_i64)), l.v25);
            let _ = ((l.v66.wrapping_add(2_i64)), l.v29);
            let _ = ((l.v66.wrapping_add(3_i64)), l.v32);
            return Some(if ((((l.v61.wrapping_add(0_i64)) == 42_i64) || (((l.v61.wrapping_add(0_i64)) == 43_i64) || ((l.v61.wrapping_add(0_i64)) == 61_i64))) && (l.v62 != 0_i64)) { 186 } else { 187 });
        }
        186 => {
            let _ = free(&[0_i64]);
            return Some(187);
        }
        187 => {
            return Some(136);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v52 = ((l.v70.wrapping_add(1_i64)) as i128);
            l.v53 = ((l.v70.wrapping_add(3_i64)) as i128);
            return Some(190);
        }
        190 => {
            let _ = ((l.v56.wrapping_add(24_i64)), (l.v53 as i64));
            let _ = ((l.v56.wrapping_add(8_i64)), (l.v52 as i64));
            let _ = (l.v56, -1_i64);
            let _ = sub_e369f0(&[0_i64]);
            l.v54 = ((l.v61.wrapping_add(0_i64)) as i32);
            return Some(if ((l.v61.wrapping_add(0_i64)) == 42_i64) { 191 } else { 196 });
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(if (l.v62 != 0_i64) { 193 } else { 194 });
        }
        193 => {
            let _ = free(&[0_i64]);
            return Some(194);
        }
        194 => {
            return Some(201);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(if (((l.v54 as i64) == 43_i64) || ((l.v54 as i64) == 61_i64)) { 198 } else { 200 });
        }
        198 => {
            return Some(192);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xe59670 | source=crates/kr-script/src/ks/parse.rs:146 | blocks=200..203
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59670_part5(l: &mut LocalsE59670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.result = sub_e369f0(&[0_i64]);
            let _ = ((l.a2.wrapping_add(4_i64)), l.v59);
            l._ret = l.result;
            return None;
        }
        202 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe59670 | size=2063B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e59670(mut a1: i64, mut a2: i64, mut a3: i32) -> i64 {
    let mut l = LocalsE59670 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        result: 0_i64,
        v10: 0_u64,
        v11: 0_i128,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i8,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i32,
        v35: 0_u8,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i8,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i32,
        v55: 0_i8,
        v56: 0_i64,
        v57: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i32,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i32,
        v65: 0_i32,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i8,
        v72: 0_i8,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_i8,
        v77: 0_i8,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i128,
        v80: 0_i64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e59670_part0(&mut l, _pc),
            1 => sub_e59670_part1(&mut l, _pc),
            2 => sub_e59670_part2(&mut l, _pc),
            3 => sub_e59670_part3(&mut l, _pc),
            4 => sub_e59670_part4(&mut l, _pc),
            5 => sub_e59670_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xe5b490 | size=274B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e5b490(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: u64 = 0_u64;
    let mut v16: u64 = 0_u64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = ((a1.wrapping_add(2_i64)) as u64);
                v7 = ((a1.wrapping_add(3_i64)) as u64);
                _pc = if ((v7 as i64) >= (v6 as i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
                _pc = 2;
            }
            2 => {
                v8 = (a1.wrapping_add(1_i64));
                _pc = if (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((v7 as i64))))), 0_i64, a3, a4, a5, a6]) == 0_i64) { 3 } else { 5 };
            }
            3 => {
                return 0_i64;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v13 = (((v7 as i64).wrapping_add(1_i64)) as u64);
                v14 = (((v6 as i64).wrapping_sub(1_i64)) as u64);
                _pc = if ((v14 as i64) < ((v7 as i64).wrapping_add(1_i64))) { 6 } else { 7 };
            }
            6 => {
                v13 = ((v14 as i64) as u64);
                _pc = 7;
            }
            7 => {
                _pc = if (((v8.wrapping_add((40_i64.wrapping_mul((v13 as i64))))) & 60_i64) != 52_i64) { 8 } else { 10 };
            }
            8 => {
                return 0_i64;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v15 = (((v7 as i64).wrapping_add(3_i64)) as u64);
                _pc = 11;
            }
            11 => {
                v16 = (((v15 as i64).wrapping_sub(1_i64)) as u64);
                _pc = if ((v14 as i64) < ((v15 as i64).wrapping_sub(1_i64))) { 12 } else { 13 };
            }
            12 => {
                v16 = ((v14 as i64) as u64);
                _pc = 13;
            }
            13 => {
                v17 = (v8.wrapping_add((40_i64.wrapping_mul((v16 as i64)))));
                _pc = if (sub_e33a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 19;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v18 = ((v15 as i64) as u64);
                _pc = if ((v14 as i64) < (v15 as i64)) { 17 } else { 18 };
            }
            17 => {
                v18 = ((v14 as i64) as u64);
                _pc = 18;
            }
            18 => {
                v15 = ((v15 as i64).wrapping_add(2_i64) as u64);
                _pc = if (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((v18 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 11 } else { 19 };
            }
            19 => {
                return sub_e33a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            }
            20 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xe5b5b0 | size=240B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e5b5b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    let _ = ((v12.wrapping_add(0_i64)), a3);
    let _ = ((v12.wrapping_add(1_i64)), a4);
    v5 = ((a2.wrapping_add(3_i64)) as u64);
    if ((v5 as i64) >= (a2.wrapping_add(2_i64))) {
        let _ = sub_172658(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64]);
    }
    v6 = ((a2.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v5 as i64)))));
    let _ = sub_e36530(&[0_i64, 0_i64]);
    v8 = v14;
    let _ = (0_i64, 0_i64);
    v10 = v12;
    let _ = (0_i64, 0_i64);
    let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
    if ((v14.wrapping_add(0_i64)) != 0_i64) {
        let _ = free(&[(0_i64.wrapping_add(1_i64))]);
    }
    v7 = (v6.wrapping_add(32_i64));
    v8 = v13;
    let _ = (0_i64, 0_i64);
    let _ = sub_30d440(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
    let _ = ((a1.wrapping_add(32_i64)), v7);
    let _ = (a1, -1_i64);
    if ((v13.wrapping_add(0_i64)) != 0_i64) {
        let _ = free(&[(0_i64.wrapping_add(1_i64))]);
    }
}

// evidence=ida-playable | addr=0xe5c180 | size=240B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e5c180(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e36530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    let _ = ((v12.wrapping_add(0_i64)), a3);
    let _ = ((v12.wrapping_add(1_i64)), a4);
    v5 = ((a2.wrapping_add(3_i64)) as u64);
    if ((v5 as i64) >= (a2.wrapping_add(2_i64))) {
        let _ = sub_172658(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64]);
    }
    v6 = ((a2.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v5 as i64)))));
    let _ = sub_e36530(&[0_i64, 0_i64]);
    v8 = v14;
    let _ = (0_i64, 0_i64);
    v10 = v12;
    let _ = (0_i64, 0_i64);
    let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
    if ((v14.wrapping_add(0_i64)) != 0_i64) {
        let _ = free(&[(0_i64.wrapping_add(1_i64))]);
    }
    v7 = (v6.wrapping_add(32_i64));
    v8 = v13;
    let _ = (0_i64, 0_i64);
    let _ = sub_30d440(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
    let _ = ((a1.wrapping_add(32_i64)), v7);
    let _ = (a1, -1_i64);
    if ((v13.wrapping_add(0_i64)) != 0_i64) {
        let _ = free(&[(0_i64.wrapping_add(1_i64))]);
    }
}

// evidence=ida-playable | addr=0xe5c990 | size=450B | source=crates/kr-script/src/ks/parse.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e5c990(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c2030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e341b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_e33e00(&[0_i64, a2, 0_i64, 0_i64, 0_i64, a6]);
                _pc = if (v32 != -1_i64) { 1 } else { 3 };
            }
            1 => {
                v12 = (v32 as i128);
                let _ = ((a1.wrapping_add(1_i64)), (v32.wrapping_add(16_i64)));
                let _ = (a1, (v12 as i64));
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v29 = a1;
                let _ = ((v30 as i64), 0_i64);
                let _ = (((v30 as i64).wrapping_add(1_i64)), 8_i64);
                v31 = 0_i64;
                v13 = ((a2.wrapping_add(2_i64)) as u64);
                v14 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v14 as i64) >= (v13 as i64)) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 5;
            }
            5 => {
                _pc = if (sub_e33a20(&[((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v14 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 6 } else { 11 };
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = sub_e33e00(&[0_i64, a2, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if (v32 == -1_i64) { 8 } else { 10 };
            }
            8 => {
                let _ = ((v29.wrapping_add(3_i64)), v31);
                let _ = ((v29.wrapping_add(8_i64)), (v30 as i64));
                let _ = (v29, -1_i64);
                return;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v19 = (v32 as i128);
                v20 = ((v32.wrapping_add(16_i64)) as i128);
                _pc = 23;
            }
            11 => {
                v21 = 8_i64;
                v22 = 0_i64;
                v23 = 0_i64;
                _pc = 12;
            }
            12 => {
                _pc = if true { 13 } else { 22 };
            }
            13 => {
                let _ = sub_e341b0(&[0_i64, a2, 0_i64, 0_i64, 0_i64, 0_i64]);
                v33 = ((v32.wrapping_add(8_i64)) as i128);
                v34 = ((v32.wrapping_add(24_i64)) as i128);
                _pc = if (v32 == 1_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 22;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if (v23 == (v30 as i64)) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_1c2030(&[0_i64]);
                v21 = ((v30 as i64).wrapping_add(1_i64));
                _pc = 18;
            }
            18 => {
                v28 = ((v33 as i64) as i128);
                let _ = ((v21.wrapping_add((v22.wrapping_add(16_i64)))), (v34 as i64));
                let _ = ((v21.wrapping_add(v22)), (v28 as i64));
                v31 = 0_i64;
                v22 = (v22 as i64).wrapping_add(32_i64);
                _pc = if (sub_e33a70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 7;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 12;
            }
            22 => {
                v19 = ((v33 as i64) as i128);
                v20 = ((v34 as i64) as i128);
                _pc = 23;
            }
            23 => {
                let _ = ((v29.wrapping_add(1_i64)), (v20 as i64));
                let _ = (v29, (v19 as i64));
                let _ = sub_e34400(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe36360 | size=458B | source=crates/kr-script/src/ks/parse.rs:154
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e36360(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v12: i32 = 0_i32;
    let mut v13: i8 = 0_i8;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i8 = 0_i8;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i8 = 0_i8;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i128 = 0_i128;
    let mut v8: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v22;
                v8 = ((a2.wrapping_add(2_i64)) as u64);
                v9 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v9 as i64) >= (v8 as i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 2;
            }
            2 => {
                v27 = (((a2.wrapping_add(1_i64)).wrapping_add(((40_i64.wrapping_mul((v9 as i64))).wrapping_add(32_i64)))) as i128);
                v10 = (sub_e33a70(&[0_i64, 0_i64, a3, (0_i64.wrapping_mul((v9 as i64))), a5, a6]) as i8);
                let _ = sub_e33b20(&[0_i64, a2]);
                v11 = (0_i64.wrapping_add(0_i64));
                v12 = ((0_i64.wrapping_add(2_i64)) as i32);
                v13 = ((0_i64.wrapping_add(12_i64)) as i8);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 3 } else { 6 };
            }
            3 => {
                let _ = ((a1.wrapping_add(36_i64)), (0_i64.wrapping_add(7_i64)));
                let _ = ((a1.wrapping_add(21_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(5_i64)));
                let _ = ((a1.wrapping_add(8_i64)), v11);
                let _ = ((a1.wrapping_add(16_i64)), (v12 as i64));
                let _ = ((a1.wrapping_add(20_i64)), (v13 as i64));
                _pc = 4;
            }
            4 => {
                let _ = (a1, -1_i64);
                return;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                let _ = sub_e33f60(&[0_i64, a2]);
                v15 = ((0_i64.wrapping_add(2_i64)) as i128);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 7 } else { 9 };
            }
            7 => {
                let _ = ((a1.wrapping_add(8_i64)), 0_i64);
                let _ = ((a1.wrapping_add(24_i64)), (v15 as i64));
                _pc = 4;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                ptr = (0_i64.wrapping_add(2_i64));
                v23 = (0_i64.wrapping_add(1_i64));
                let _ = sub_e33e00(&[0_i64, a2, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 10 } else { 14 };
            }
            10 => {
                let _ = sub_e59670(&[0_i64, a2, 0_i64]);
                v18 = ((v24 as i64) as i8);
                _pc = if ((v24 as i64) != -1_i64) { 11 } else { 13 };
            }
            11 => {
                v19 = v26;
                let _ = ((a1.wrapping_add(64_i64)), (v25.wrapping_add(31_i64)));
                v20 = (v25 as i128);
                let _ = ((a1.wrapping_add(49_i64)), (v25.wrapping_add(16_i64)));
                let _ = ((a1.wrapping_add(33_i64)), (v20 as i64));
                let _ = (a1, v23);
                let _ = ((a1.wrapping_add(8_i64)), ptr);
                let _ = ((a1.wrapping_add(16_i64)), ((v15 as i64).wrapping_add(1_i64)));
                let _ = ((a1.wrapping_add(24_i64)), (v12 as i64));
                let _ = ((a1.wrapping_add(28_i64)), (v13 as i64));
                let _ = ((a1.wrapping_add(32_i64)), (v18 as i64));
                let _ = ((a1.wrapping_add(72_i64)), v19);
                let _ = _mm_storel_ps(&[(a1.wrapping_add(80_i64)), (v27 as i64)]);
                let _ = ((a1.wrapping_add(88_i64)), (v10 as i64));
                return;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v16 = ((v25.wrapping_add(7_i64)) as i128);
                v17 = ((v25.wrapping_add(23_i64)) as i128);
                _pc = 15;
            }
            14 => {
                v16 = (0_i64 as i128);
                v17 = ((0_i64.wrapping_add(2_i64)) as i128);
                _pc = 15;
            }
            15 => {
                let _ = ((a1.wrapping_add(24_i64)), (v17 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v16 as i64));
                let _ = (a1, -1_i64);
                _pc = if (v23 != 0_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = free(&[ptr]);
                _pc = 17;
            }
            17 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe59e80 | size=204B | source=crates/kr-script/src/ks/parse.rs:154
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e59e80(mut a1: i64, mut a2: i64) {
    let mut v10: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    v3 = (((a2.wrapping_add(4_i64)).wrapping_add(1_i64)) as u64);
    let _ = ((a2.wrapping_add(4_i64)), (v3 as i64));
    if ((v3 as i64) <= 256_i64) {
        let _ = (a1, -1_i64);
    } else {
        v8 = 0_i64;
        let _ = (0_i64, 0_i64);
        let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
        v5 = ((a2.wrapping_add(2_i64)) as u64);
        v6 = ((a2.wrapping_add(3_i64)) as u64);
        if ((v6 as i64) >= (v5 as i64)) {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
        }
        v7 = ((a2.wrapping_add(1_i64)).wrapping_add(((40_i64.wrapping_mul((v6 as i64))).wrapping_add(32_i64))));
        v8 = v10;
        let _ = (0_i64, 0_i64);
        let _ = sub_30d440(&[a1, 0_i64, 0_i64]);
        let _ = ((a1.wrapping_add(3_i64)), v7);
        if ((v10.wrapping_add(0_i64)) != 0_i64) {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
        }
    }
}

// split-locals | addr=0xe5b720 | source=crates/kr-script/src/ks/parse.rs:154 | blocks=90 | chunks=3
#[allow(dead_code)]
struct LocalsE5B720 {
    a1: i64,
    a2: i64,
    a3: i32,
    v10: i32,
    v11: i8,
    v12: u64,
    v13: u64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i32,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i8,
    v23: i32,
    v24: i32,
    v25: i128,
    v26: i32,
    v27: i32,
    v28: i8,
    v29: i64,
    v30: i128,
    v31: i64,
    v32: u8,
    v33: i32,
    v34: u64,
    v35: i8,
    v36: i32,
    v37: i32,
    v38: i8,
    v39: i64,
    v40: i128,
    v41: i64,
    v42: i64,
    v43: i32,
    v44: i128,
    v45: i128,
    v46: i32,
    v47: i32,
    v48: i8,
    v49: i64,
    v5: u64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i32,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: i8,
    v58: i64,
    v59: i64,
    v6: u64,
    v60: i8,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v8: i64,
    v9: i32,
}

// split-helper 1/3 | addr=0xe5b720 | source=crates/kr-script/src/ks/parse.rs:154 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e5b720_part0(l: &mut LocalsE5B720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v5 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v6 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v6 as i64) >= (l.v5 as i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(2);
        }
        2 => {
            l.v8 = (l.a2.wrapping_add(1_i64));
            l.v9 = ((l.v8.wrapping_add(((40_i64.wrapping_mul((l.v6 as i64))).wrapping_add(32_i64)))) as i32);
            l.v10 = ((l.v8.wrapping_add(((40_i64.wrapping_mul((l.v6 as i64))).wrapping_add(36_i64)))) as i32);
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            l.v11 = ((l.v63.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v63.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 3 } else { 5 });
        }
        3 => {
            l.v25 = ((l.v63.wrapping_add(1_i64)) as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v63.wrapping_add(3_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v25 as i64));
            let _ = (l.a1, -1_i64);
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v53 = ((l.a3 as i64) as i32);
            l.v46 = ((l.v9 as i64) as i32);
            l.v47 = ((l.v10 as i64) as i32);
            let _ = qmemcpy(&[l.v54, l.v63, 0_i64]);
            l.v12 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v13 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v13 as i64) >= (l.v12 as i64)) { 6 } else { 7 });
        }
        6 => {
            let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(7);
        }
        7 => {
            l.v55 = (l.a2.wrapping_add(1_i64));
            l.v14 = (l.v55.wrapping_add((40_i64.wrapping_mul((l.v13 as i64)))));
            let _ = sub_e34110(&[0_i64, 0_i64]);
            l.v17 = ((l.v64.wrapping_add(0_i64)) as i32);
            return Some(if (((l.v64.wrapping_add(0_i64)).wrapping_sub(14_i64)) < 2_i64) { 8 } else { 22 });
        }
        8 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v13 as i64) < ((l.v12 as i64).wrapping_sub(1_i64))) { 9 } else { 10 });
        }
        9 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v13 as i64).wrapping_add(1_i64)));
            return Some(10);
        }
        10 => {
            l.v22 = (sub_e33a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            return Some(if ((l.v49.wrapping_add(0_i64)) == 42_i64) { 11 } else { 15 });
        }
        11 => {
            l.v23 = ((l.v47 as i64) as i32);
            l.v24 = ((l.v46 as i64) as i32);
            return Some(if ((l.v49.wrapping_add(8_i64)) == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(20);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(19);
        }
        15 => {
            l.v23 = ((l.v47 as i64) as i32);
            l.v24 = ((l.v46 as i64) as i32);
            return Some(if ((((l.v49.wrapping_add(0_i64)) != 43_i64) && ((l.v49.wrapping_add(0_i64)) != 61_i64)) || ((l.v49.wrapping_add(8_i64)) == 0_i64)) { 16 } else { 18 });
        }
        16 => {
            return Some(20);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(20);
        }
        20 => {
            let _ = qmemcpy(&[(l.v49.wrapping_add(4_i64)), l.v54, 48_i64]);
            let _ = (l.a1, 2_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v22 as i64));
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v24 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v23 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(12_i64)), l.v49, 52_i64]);
            return None;
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if ((l.v64.wrapping_add(0_i64)) == 8_i64) { 23 } else { 40 });
        }
        23 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v13 as i64) < ((l.v12 as i64).wrapping_sub(1_i64))) { 24 } else { 25 });
        }
        24 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v13 as i64).wrapping_add(1_i64)));
            return Some(25);
        }
        25 => {
            return Some(if ((l.v49.wrapping_add(0_i64)) == 42_i64) { 26 } else { 30 });
        }
        26 => {
            l.v26 = ((l.v47 as i64) as i32);
            l.v27 = ((l.v46 as i64) as i32);
            return Some(if ((l.v49.wrapping_add(8_i64)) == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(35);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(34);
        }
        30 => {
            l.v26 = ((l.v47 as i64) as i32);
            l.v27 = ((l.v46 as i64) as i32);
            return Some(if ((((l.v49.wrapping_add(0_i64)) != 43_i64) && ((l.v49.wrapping_add(0_i64)) != 61_i64)) || ((l.v49.wrapping_add(8_i64)) == 0_i64)) { 31 } else { 33 });
        }
        31 => {
            return Some(35);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(35);
        }
        35 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            l.v28 = ((l.v57 as i64) as i8);
            return Some(if ((l.v57 as i64) != -1_i64) { 36 } else { 38 });
        }
        36 => {
            l.v29 = l.v59;
            let _ = ((l.a1.wrapping_add(96_i64)), (l.v58.wrapping_add(31_i64)));
            l.v30 = (l.v58 as i128);
            let _ = ((l.a1.wrapping_add(81_i64)), (l.v58.wrapping_add(16_i64)));
            let _ = ((l.a1.wrapping_add(65_i64)), (l.v30 as i64));
            let _ = qmemcpy(&[(l.v49.wrapping_add(4_i64)), l.v54, 48_i64]);
            let _ = (l.a1, -255_i64);
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v27 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v26 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(12_i64)), l.v49, 52_i64]);
            let _ = ((l.a1.wrapping_add(64_i64)), (l.v28 as i64));
            let _ = ((l.a1.wrapping_add(104_i64)), l.v29);
            return None;
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v44 = ((l.v58.wrapping_add(7_i64)) as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v58.wrapping_add(23_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v44 as i64));
            let _ = (l.a1, -1_i64);
            return Some(76);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xe5b720 | source=crates/kr-script/src/ks/parse.rs:154 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e5b720_part1(l: &mut LocalsE5B720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v31 = l.v65;
            l.v52 = l.v66;
            l.v32 = (((l.v64.wrapping_add(0_i64)).wrapping_sub(21_i64)) as u8);
            return Some(if (((l.v64.wrapping_add(0_i64)).wrapping_sub(21_i64)) < 20_i64) { 41 } else { 80 });
        }
        41 => {
            l.v33 = (1016319_i64 as i32);
            return Some(if (_bittest(&[(l.v33 as i64), (l.v32 as i64)]) != 0_i64) { 42 } else { 79 });
        }
        42 => {
            l.v48 = ((0_i64.wrapping_add((l.v32 as i64))) as i8);
            l.v34 = (((l.v13 as i64).wrapping_add(1_i64)) as u64);
            l.v56 = (((l.v13 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v12 as i64).wrapping_sub(1_i64)) < ((l.v13 as i64).wrapping_add(1_i64))) { 43 } else { 44 });
        }
        43 => {
            l.v34 = (((l.v12 as i64).wrapping_sub(1_i64)) as u64);
            return Some(44);
        }
        44 => {
            l.v51 = (l.v64.wrapping_add(0_i64));
            l.v50 = l.v65;
            l.v35 = (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((l.v34 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            l.v17 = (l.v51 as i32);
            l.v31 = l.v50;
            return Some(if ((l.v35 as i64) != 0_i64) { 45 } else { 78 });
        }
        45 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v13 as i64) < ((l.v12 as i64).wrapping_sub(1_i64))) { 46 } else { 47 });
        }
        46 => {
            l.v13 = ((l.v56 as i64) as u64);
            let _ = ((l.a2.wrapping_add(3_i64)), (l.v56 as i64));
            return Some(47);
        }
        47 => {
            return Some(if ((((l.v49.wrapping_add(0_i64)) == 42_i64) || (((l.v49.wrapping_add(0_i64)) == 43_i64) || ((l.v49.wrapping_add(0_i64)) == 61_i64))) && ((l.v49.wrapping_add(8_i64)) != 0_i64)) { 48 } else { 49 });
        }
        48 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(49);
        }
        49 => {
            return Some(if ((l.v13 as i64) >= (l.v12 as i64)) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(51);
        }
        51 => {
            let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((l.v13 as i64)))))]);
            return Some(if ((l.v13 as i64) < ((l.v12 as i64).wrapping_sub(1_i64))) { 52 } else { 53 });
        }
        52 => {
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.v13 as i64).wrapping_add(1_i64)));
            return Some(53);
        }
        53 => {
            return Some(if ((l.v49.wrapping_add(0_i64)) == 42_i64) { 54 } else { 58 });
        }
        54 => {
            l.v36 = ((l.v47 as i64) as i32);
            l.v37 = ((l.v46 as i64) as i32);
            return Some(if ((l.v49.wrapping_add(8_i64)) != 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(57);
        }
        57 => {
            return Some(62);
        }
        58 => {
            l.v36 = ((l.v47 as i64) as i32);
            l.v37 = ((l.v46 as i64) as i32);
            return Some(if ((((l.v49.wrapping_add(0_i64)) == 43_i64) || ((l.v49.wrapping_add(0_i64)) == 61_i64)) && ((l.v49.wrapping_add(8_i64)) != 0_i64)) { 59 } else { 61 });
        }
        59 => {
            return Some(56);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = sub_e59670(&[0_i64, l.a2, 0_i64]);
            l.v38 = ((l.v60 as i64) as i8);
            return Some(if ((l.v60 as i64) != -1_i64) { 63 } else { 65 });
        }
        63 => {
            l.v39 = l.v62;
            let _ = ((l.a1.wrapping_add(96_i64)), (l.v61.wrapping_add(31_i64)));
            l.v40 = (l.v61 as i128);
            let _ = ((l.a1.wrapping_add(81_i64)), (l.v61.wrapping_add(16_i64)));
            let _ = ((l.a1.wrapping_add(65_i64)), (l.v40 as i64));
            let _ = qmemcpy(&[(l.v49.wrapping_add(4_i64)), l.v54, 48_i64]);
            let _ = (l.a1, 1_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v48 as i64));
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v37 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v36 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(12_i64)), l.v49, 52_i64]);
            let _ = ((l.a1.wrapping_add(64_i64)), (l.v38 as i64));
            let _ = ((l.a1.wrapping_add(104_i64)), l.v39);
            l.v31 = l.v50;
            l.v17 = (l.v51 as i32);
            return Some(87);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v45 = ((l.v61.wrapping_add(7_i64)) as i128);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v61.wrapping_add(23_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v45 as i64));
            let _ = (l.a1, -1_i64);
            return Some(if (l.v51 == 42_i64) { 66 } else { 70 });
        }
        66 => {
            return Some(if (l.v50 == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(76);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(74);
        }
        70 => {
            return Some(if (((l.v51 != 43_i64) && (l.v51 != 61_i64)) || (l.v50 == 0_i64)) { 71 } else { 73 });
        }
        71 => {
            return Some(76);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            let _ = free(&[0_i64]);
            return Some(76);
        }
        76 => {
            let _ = sub_e369f0(&[0_i64]);
            return None;
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xe5b720 | source=crates/kr-script/src/ks/parse.rs:154 | blocks=80..90
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e5b720_part2(l: &mut LocalsE5B720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5c180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (((if ((l.v11 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) & (l.v53 as i64)) == 0_i64) { 81 } else { 86 });
        }
        81 => {
            l.v41 = l.v31;
            l.v42 = l.a1;
            l.v43 = ((l.v17 as i64) as i32);
            let _ = sub_e5c180(&[0_i64, l.a2, 0_i64, 0_i64]);
            return Some(if ((((l.v43 as i64) != 42_i64) && (((l.v43 as i64) != 43_i64) && ((l.v43 as i64) != 61_i64))) || (l.v41 == 0_i64)) { 82 } else { 84 });
        }
        82 => {
            return Some(76);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(75);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = qmemcpy(&[(l.v49.wrapping_add(4_i64)), l.v54, 48_i64]);
            let _ = (l.a1, 12_i64);
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v46 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v47 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(12_i64)), l.v49, 52_i64]);
            return Some(87);
        }
        87 => {
            return Some(if ((((l.v17 as i64) == 42_i64) || (((l.v17 as i64) == 43_i64) || ((l.v17 as i64) == 61_i64))) && (l.v31 != 0_i64)) { 88 } else { 89 });
        }
        88 => {
            let _ = free(&[0_i64]);
            return Some(89);
        }
        89 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe5b720 | size=1678B | source=crates/kr-script/src/ks/parse.rs:154
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e5b720(mut a1: i64, mut a2: i64, mut a3: i32) {
    let mut l = LocalsE5B720 {
        a1,
        a2,
        a3,
        v10: 0_i32,
        v11: 0_i8,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i32,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i8,
        v23: 0_i32,
        v24: 0_i32,
        v25: 0_i128,
        v26: 0_i32,
        v27: 0_i32,
        v28: 0_i8,
        v29: 0_i64,
        v30: 0_i128,
        v31: 0_i64,
        v32: 0_u8,
        v33: 0_i32,
        v34: 0_u64,
        v35: 0_i8,
        v36: 0_i32,
        v37: 0_i32,
        v38: 0_i8,
        v39: 0_i64,
        v40: 0_i128,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i32,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i32,
        v47: 0_i32,
        v48: 0_i8,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i32,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i8,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i8,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v8: 0_i64,
        v9: 0_i32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e5b720_part0(&mut l, _pc),
            1 => sub_e5b720_part1(&mut l, _pc),
            2 => sub_e5b720_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe5bdb0 | size=967B | source=crates/kr-script/src/ks/parse.rs:154
// attributed_module=kr_script::ks::parse | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/parse.rs:146 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e5bdb0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: u64 = 0_u64;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i64 = 0_i64;
    let mut v38: i8 = 0_i8;
    let mut v39: i128 = 0_i128;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v42: i64 = 0_i64;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i64 = 0_i64;
    let mut v46: i128 = 0_i128;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i128 = 0_i128;
    let mut v52: i128 = 0_i128;
    let mut v53: i128 = 0_i128;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v8: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4ce80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5bdb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v8 = ((a2.wrapping_add(2_i64)) as u64);
                v9 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v9 as i64) >= (v8 as i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 2;
            }
            2 => {
                v43 = (((a2.wrapping_add(1_i64)).wrapping_add(((40_i64.wrapping_mul((v9 as i64))).wrapping_add(32_i64)))) as i128);
                let _ = sub_e33e00(&[0_i64, a2, 0_i64, 0_i64, 0_i64, a6]);
                _pc = if ((v42 != -1_i64) || ({ let _ = sub_e33e00(&[0_i64, a2, 0_i64, 0_i64, 0_i64, 0_i64]); (v42 != -1_i64) })) { 3 } else { 6 };
            }
            3 => {
                v11 = (v42 as i128);
                v12 = ((v42.wrapping_add(16_i64)) as i128);
                _pc = 4;
            }
            4 => {
                let _ = ((a1.wrapping_add(24_i64)), (v12 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v11 as i64));
                let _ = (a1, -1_i64);
                return;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                let _ = sub_e59670(&[0_i64, a2, 0_i64]);
                _pc = if ((((v49.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 7 } else { 9 };
            }
            7 => {
                v11 = ((v49.wrapping_add(1_i64)) as i128);
                v12 = ((v49.wrapping_add(3_i64)) as i128);
                _pc = 4;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = qmemcpy(&[v48, v49, 0_i64]);
                let _ = sub_e33e00(&[0_i64, a2, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if (v42 != -1_i64) { 10 } else { 14 };
            }
            10 => {
                v18 = (v42 as i128);
                let _ = ((a1.wrapping_add(24_i64)), (v42.wrapping_add(16_i64)));
                let _ = ((a1.wrapping_add(8_i64)), (v18 as i64));
                _pc = 11;
            }
            11 => {
                let _ = (a1, -1_i64);
                _pc = 12;
            }
            12 => {
                let _ = sub_e369f0(&[0_i64]);
                return;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                let _ = sub_e34460(&[0_i64, a2, 0_i64, 0_i64, 0_i64, 0_i64]);
                v44 = ((v42.wrapping_add(8_i64)) as i128);
                v45 = (v42.wrapping_add(24_i64));
                _pc = if (v42 == 1_i64) { 15 } else { 17 };
            }
            15 => {
                v22 = (v42.wrapping_add(32_i64));
                let _ = ((a1.wrapping_add(24_i64)), v45);
                let _ = ((a1.wrapping_add(8_i64)), (v44 as i64));
                let _ = ((a1.wrapping_add(32_i64)), v22);
                _pc = 11;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v47 = v45;
                v46 = ((v44 as i64) as i128);
                let _ = ((v23 as i64), sub_e33a70(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(24_i64)), 0_i64, 0_i64]));
                _pc = if ((v23 as i64) != 0_i64) { 18 } else { 35 };
            }
            18 => {
                v27 = ((a2.wrapping_add(2_i64)) as u64);
                v28 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v28 as i64) >= (v27 as i64)) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                _pc = if (sub_e33a20(&[((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((v28 as i64))))), 0_i64, ({ let _ = (0_i64, [((v23 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]) != 0_i64) { 21 } else { 30 };
            }
            21 => {
                let _ = sub_e59e80(&[0_i64, a2]);
                _pc = if (v42 != -1_i64) { 22 } else { 26 };
            }
            22 => {
                v33 = (v42 as i128);
                v34 = ((v42.wrapping_add(16_i64)) as i128);
                _pc = 23;
            }
            23 => {
                let _ = ((a1.wrapping_add(24_i64)), (v34 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v33 as i64));
                _pc = 24;
            }
            24 => {
                let _ = (a1, -1_i64);
                let _ = sub_e59530(&[0_i64]);
                _pc = 12;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                let _ = sub_e5bdb0(&[0_i64, a2]);
                let _ = (((a2.wrapping_add(4_i64)).wrapping_neg()).wrapping_neg());
                v38 = ((v50.wrapping_add(0_i64)) as i8);
                _pc = if ((((v50.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 27 } else { 29 };
            }
            27 => {
                v33 = ((v50.wrapping_add(1_i64)) as i128);
                v34 = ((v50.wrapping_add(3_i64)) as i128);
                _pc = 23;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = ((v23 as i64), sub_e4ce80(&[0_i64]));
                let _ = ((v23 as i64), (v38 as i64));
                let _ = qmemcpy(&[((v23 as i64).wrapping_add(1_i64)), (v50.wrapping_add(1_i64)), 39_i64]);
                let _ = (((v23 as i64).wrapping_add(104_i64)), (v55 as i64));
                v39 = ((v51 as i64) as i128);
                v40 = ((v52 as i64) as i128);
                v41 = ((v53 as i64) as i128);
                let _ = (((v23 as i64).wrapping_add(88_i64)), (v54 as i64));
                let _ = (((v23 as i64).wrapping_add(72_i64)), (v41 as i64));
                let _ = (((v23 as i64).wrapping_add(56_i64)), (v40 as i64));
                let _ = (((v23 as i64).wrapping_add(40_i64)), (v39 as i64));
                v35 = -1_i64;
                _pc = 34;
            }
            30 => {
                let _ = sub_e34460(&[0_i64, a2, 0_i64, 0_i64, 0_i64, 0_i64]);
                v35 = (v42.wrapping_add(8_i64));
                v23 = ((v42.wrapping_add(16_i64)) as i128);
                _pc = if ((v42.wrapping_add(0_i64)) != 0_i64) { 31 } else { 33 };
            }
            31 => {
                v37 = (v42.wrapping_add(32_i64));
                let _ = ((a1.wrapping_add(8_i64)), (v42.wrapping_add(8_i64)));
                let _ = ((a1.wrapping_add(16_i64)), (v23 as i64));
                let _ = ((a1.wrapping_add(32_i64)), v37);
                _pc = 24;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 36;
            }
            35 => {
                v35 = -2_i64;
                _pc = 36;
            }
            36 => {
                v36 = ((v43 as i64) as i128);
                let _ = ((a1.wrapping_add(104_i64)), v47);
                let _ = ((a1.wrapping_add(88_i64)), (v46 as i64));
                let _ = qmemcpy(&[(v42.wrapping_add(4_i64)), v48, 48_i64]);
                let _ = (a1, 3_i64);
                let _ = _mm_storel_ps(&[(a1.wrapping_add(4_i64)), (v36 as i64)]);
                let _ = qmemcpy(&[(a1.wrapping_add(12_i64)), v42, 52_i64]);
                let _ = ((a1.wrapping_add(64_i64)), v35);
                let _ = ((a1.wrapping_add(72_i64)), (v23 as i64));
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xe5b6a0 | size=77B | source=crates/kr-script/src/ks/parse.rs:159
// attributed_module=kr_script::ks::parse | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/parse.rs:159 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_e5b6a0(mut a1: i64, mut a2: i64) -> i8 {
    use crate::ks::parse::parse_panic_bounds_check as sub_172658;
    unsafe {
        let a2_ptr = a2 as *mut u64;
        let v2 = *a2_ptr.add(2);
        let v3 = *a2_ptr.add(3);
        if v3 >= v2 {
            sub_172658(*a2_ptr.add(3) as usize, *a2_ptr.add(2) as usize, 0);
        }
        let result = sub_e34110(a1, (*a2_ptr.add(1)).wrapping_add(40 * v3) as i64);
        if v3 < v2.wrapping_sub(1) {
            *a2_ptr.add(3) = v3.wrapping_add(1);
        }
        result
    }
}

// split-locals | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=281 | chunks=8
#[allow(dead_code)]
struct LocalsE59F50 {
    a1: i64,
    a2: i64,
    result: i64,
    v10: i64,
    v100: i64,
    v101: i32,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i128,
    v106: i128,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i128,
    v111: i128,
    v112: i64,
    v113: i128,
    v114: i128,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i8,
    v129: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i128,
    v135: i128,
    v136: i128,
    v137: i128,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i128,
    v141: i64,
    v142: i64,
    v143: i128,
    v144: i64,
    v145: u32,
    v146: u8,
    v147: i64,
    v148: i64,
    v149: i32,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i8,
    v154: i8,
    v155: i16,
    v156: i32,
    v157: i64,
    v158: i64,
    v159: u32,
    v16: i32,
    v160: i64,
    v161: i32,
    v162: i64,
    v163: i64,
    v164: i128,
    v165: i64,
    v166: i128,
    v167: i128,
    v168: i64,
    v169: i64,
    v17: i8,
    v170: i128,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i8,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v19: i64,
    v2: u64,
    v20: i32,
    v21: i32,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: u64,
    v27: u64,
    v28: i64,
    v29: u64,
    v3: u64,
    v30: i32,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: i64,
    v38: i32,
    v39: i128,
    v4: i64,
    v40: i128,
    v41: u32,
    v42: i8,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i8,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i32,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: u8,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: u64,
    v68: i64,
    v69: i64,
    v7: i32,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i8,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i128,
    v8: i8,
    v80: i128,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i8,
    v9: i8,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i64,
    v94: i128,
    v95: i128,
    v96: i32,
    v97: i64,
    v98: u64,
    v99: u64,
    _ret: i64,
}

// split-helper 1/8 | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59f50_part0(l: &mut LocalsE59F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e33b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e4ce80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b6f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v3 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v3 as i64) >= (l.v2 as i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(2);
        }
        2 => {
            l.v4 = l.a2;
            l.v150 = l.a1;
            l.v5 = ((l.a2.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v3 as i64)))));
            l.v145 = ((l.v5.wrapping_add(32_i64)) as u32);
            l.v159 = ((l.v5.wrapping_add(36_i64)) as u32);
            l.v6 = ((l.v5.wrapping_sub(12_i64)) as u8);
            l.v151 = l.a2;
            return Some(if ((l.v6 as i64) < 15_i64) { 3 } else { 17 });
        }
        3 => {
            l.v7 = (25075_i64 as i32);
            return Some(if (_bittest(&[(l.v7 as i64), (l.v6 as i64)]) != 0_i64) { 4 } else { 16 });
        }
        4 => {
            l.v8 = ((0_i64.wrapping_add((l.v6 as i64))) as i8);
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v3 as i64) < ((l.v2 as i64).wrapping_sub(1_i64))) { 5 } else { 6 });
        }
        5 => {
            let _ = ((l.v151.wrapping_add(3_i64)), ((l.v3 as i64).wrapping_add(1_i64)));
            return Some(6);
        }
        6 => {
            return Some(if ((((l.v147.wrapping_add(0_i64)) == 42_i64) || (((l.v147.wrapping_add(0_i64)) == 43_i64) || ((l.v147.wrapping_add(0_i64)) == 61_i64))) && ((l.v147.wrapping_add(8_i64)) != 0_i64)) { 7 } else { 8 });
        }
        7 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(8);
        }
        8 => {
            let _ = sub_e59670(&[0_i64, 0_i64, 0_i64]);
            l.v9 = ((l.v172.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v172.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 9 } else { 14 });
        }
        9 => {
            l.v10 = (l.v172.wrapping_add(5_i64));
            l.v11 = malloc(&[0_i64]);
            return Some(if (l.v11 == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(12);
        }
        12 => {
            let _ = (l.v11, (l.v9 as i64));
            let _ = qmemcpy(&[(l.v11.wrapping_add(1_i64)), (l.v172.wrapping_add(1_i64)), 39_i64]);
            let _ = ((l.v11.wrapping_add(5_i64)), l.v10);
            l.v12 = l.v150;
            let _ = (l.v150, 5_i64);
            let _ = ((l.v12.wrapping_add(1_i64)), (l.v8 as i64));
            let _ = ((l.v12.wrapping_add(8_i64)), l.v11);
            let _ = ((l.v12.wrapping_add(40_i64)), (l.v145 as i64));
            return Some(28);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v39 = ((l.v172.wrapping_add(1_i64)) as i128);
            l.v40 = ((l.v172.wrapping_add(3_i64)) as i128);
            return Some(33);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if (sub_e5b490(&[0_i64]) != 0_i64) { 18 } else { 35 });
        }
        18 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v3 as i64) < ((l.v2 as i64).wrapping_sub(1_i64))) { 19 } else { 20 });
        }
        19 => {
            let _ = ((l.v4.wrapping_add(3_i64)), ((l.v3 as i64).wrapping_add(1_i64)));
            return Some(20);
        }
        20 => {
            return Some(if ((((l.v147.wrapping_add(0_i64)) == 42_i64) || (((l.v147.wrapping_add(0_i64)) == 43_i64) || ((l.v147.wrapping_add(0_i64)) == 61_i64))) && ((l.v147.wrapping_add(8_i64)) != 0_i64)) { 21 } else { 22 });
        }
        21 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(22);
        }
        22 => {
            let _ = sub_e33b20(&[0_i64, 0_i64]);
            l.result = l.v147;
            l.v15 = l.v4;
            l.v16 = ((l.v147.wrapping_add(8_i64)) as i32);
            l.v17 = ((l.v147.wrapping_add(12_i64)) as i8);
            return Some(if (l.v147 != -1_i64) { 23 } else { 25 });
        }
        23 => {
            l.v18 = l.v150;
            let _ = ((l.v150.wrapping_add(36_i64)), (l.v147.wrapping_add(28_i64)));
            let _ = ((l.v18.wrapping_add(21_i64)), (l.v147.wrapping_add(13_i64)));
            let _ = ((l.v18.wrapping_add(8_i64)), l.result);
            let _ = ((l.v18.wrapping_add(16_i64)), (l.v16 as i64));
            let _ = ((l.v18.wrapping_add(20_i64)), (l.v17 as i64));
            let _ = (l.v18, -1_i64);
            l._ret = l.result;
            return None;
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v147 == -1_i64) { 26 } else { 31 });
        }
        26 => {
            let _ = sub_e59670(&[0_i64, 0_i64, 0_i64]);
            l.v50 = ((l.v173.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v173.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 27 } else { 30 });
        }
        27 => {
            l.v51 = (l.v173.wrapping_add(5_i64));
            l.v52 = sub_e4ce80(&[0_i64]);
            let _ = (l.v52, (l.v50 as i64));
            let _ = qmemcpy(&[(l.v52.wrapping_add(1_i64)), (l.v173.wrapping_add(1_i64)), 39_i64]);
            let _ = ((l.v52.wrapping_add(40_i64)), l.v51);
            l.v12 = l.v150;
            let _ = (l.v150, 4_i64);
            let _ = ((l.v12.wrapping_add(8_i64)), l.v52);
            let _ = ((l.v12.wrapping_add(16_i64)), (l.v16 as i64));
            let _ = ((l.v12.wrapping_add(20_i64)), (l.v17 as i64));
            let _ = ((l.v12.wrapping_add(40_i64)), (l.v145 as i64));
            return Some(28);
        }
        28 => {
            l.result = (l.v159 as i64);
            let _ = ((l.v12.wrapping_add(44_i64)), (l.v159 as i64));
            l._ret = l.result;
            return None;
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v39 = ((l.v173.wrapping_add(1_i64)) as i128);
            l.v40 = ((l.v173.wrapping_add(3_i64)) as i128);
            return Some(32);
        }
        31 => {
            l.v39 = (l.v147 as i128);
            l.v40 = ((l.v147.wrapping_add(16_i64)) as i128);
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.result = l.v150;
            let _ = ((l.v150.wrapping_add(24_i64)), (l.v40 as i64));
            let _ = ((l.result.wrapping_add(8_i64)), (l.v39 as i64));
            let _ = (l.result, -1_i64);
            l._ret = l.result;
            return None;
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v19 = (l.v4.wrapping_add(4_i64));
            l.v20 = ((l.v5.wrapping_add(32_i64)) as i32);
            l.v21 = ((l.v5.wrapping_add(36_i64)) as i32);
            let _ = sub_e34110(&[0_i64, 0_i64]);
            l.v168 = l.v19;
            l.v161 = ((l.v20 as i64) as i32);
            return Some(match (l.v166 as i64) {
                0_i64 => 37, /* unrecovered variant at 0xe59f50 */
                4_i64 => 45, /* unrecovered variant at 0xe59f50 */
                41_i64 => 83, /* unrecovered variant at 0xe59f50 */
                42_i64 => 85, /* unrecovered variant at 0xe59f50 */
                43_i64 => 87, /* unrecovered variant at 0xe59f50 */
                52_i64 => 89, /* unrecovered variant at 0xe59f50 */
                53_i64 => 90, /* unrecovered variant at 0xe59f50 */
                54_i64 => 91, /* unrecovered variant at 0xe59f50 */
                55_i64 => 92, /* unrecovered variant at 0xe59f50 */
                61_i64 => 175, /* unrecovered variant at 0xe59f50 */
                _ => 177, /* unrecovered default arm at 0xe59f50 */
            });
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = sub_e5b6a0(&[0_i64, 0_i64]);
            let _ = sub_e5b6f0(&[0_i64]);
            let _ = sub_e59670(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.v176.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 38 } else { 43 });
        }
        38 => {
            let _ = qmemcpy(&[l.v174, l.v176, 0_i64]);
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v147 == -1_i64) { 39 } else { 41 });
        }
        39 => {
            l.v149 = ((l.v21 as i64) as i32);
            l.v54 = sub_e4ce80(&[0_i64]);
            let _ = qmemcpy(&[l.v54, l.v174, 48_i64]);
            l.v42 = (13_i64 as i8);
            return Some(70);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59f50_part1(l: &mut LocalsE59F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e595f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b6f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = qmemcpy(&[l.v157, l.v147, 32_i64]);
            let _ = sub_e369f0(&[0_i64]);
            return Some(135);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v48 = ((l.v176.wrapping_add(1_i64)) as i128);
            l.v49 = ((l.v176.wrapping_add(3_i64)) as i128);
            return Some(134);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v149 = ((l.v21 as i64) as i32);
            let _ = sub_e5b6a0(&[0_i64, 0_i64]);
            let _ = sub_e5b6f0(&[0_i64]);
            let _ = ((l.v152.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v152.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v152.wrapping_add(2_i64)), 0_i64);
            l.v63 = 0_i64;
            l.v64 = 0_i64;
            l.v65 = 0_i64;
            return Some(46);
        }
        46 => {
            return Some(if true { 47 } else { 74 });
        }
        47 => {
            l.v66 = ((l.v4.wrapping_add(2_i64)) as u64);
            l.v67 = ((l.v4.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v67 as i64) >= (l.v66 as i64)) { 48 } else { 50 });
        }
        48 => {
            return Some(159);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if (sub_e33a20(&[((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v67 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(66);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = sub_e33f60(&[0_i64, 0_i64]);
            l.v69 = (l.v147.wrapping_add(16_i64));
            l.v70 = l.v4;
            l.v71 = (l.v147.wrapping_add(24_i64));
            return Some(if (l.v147 != -1_i64) { 54 } else { 56 });
        }
        54 => {
            let _ = qmemcpy(&[l.v157, l.v147, 32_i64]);
            l.v153 = (-1_i64 as i8);
            l.v41 = ((l.v145 as i64) as u32);
            l.v4 = l.v70;
            return Some(78);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v158 = (l.v147.wrapping_add(8_i64));
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v147 != -1_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(74);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = sub_e59670(&[0_i64, 0_i64, 0_i64]);
            l.v74 = ((l.v179 as i64) as i8);
            return Some(if ((l.v179 as i64) == -1_i64) { 60 } else { 62 });
        }
        60 => {
            l.v91 = ((l.v180.wrapping_add(7_i64)) as i128);
            l.v92 = ((l.v180.wrapping_add(23_i64)) as i128);
            return Some(75);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v75 = l.v181;
            l.v76 = l.v180;
            let _ = qmemcpy(&[l.v147, l.v180, 39_i64]);
            return Some(if (l.v65 == (l.v152.wrapping_add(0_i64))) { 63 } else { 64 });
        }
        63 => {
            l.v77 = l.v181;
            let _ = sub_1c2440(&[0_i64]);
            l.v75 = l.v77;
            l.v63 = (l.v152.wrapping_add(1_i64));
            return Some(64);
        }
        64 => {
            let _ = ((l.v63.wrapping_add(l.v64)), l.v158);
            let _ = ((l.v63.wrapping_add((l.v64.wrapping_add(8_i64)))), l.v69);
            let _ = ((l.v63.wrapping_add((l.v64.wrapping_add(16_i64)))), l.v71);
            let _ = ((l.v63.wrapping_add((l.v64.wrapping_add(24_i64)))), (l.v74 as i64));
            let _ = qmemcpy(&[(l.v63.wrapping_add((l.v64.wrapping_add(25_i64)))), l.v147, 39_i64]);
            let _ = ((l.v63.wrapping_add((l.v64.wrapping_add(64_i64)))), l.v75);
            let _ = ((l.v152.wrapping_add(2_i64)), 0_i64);
            l.v4 = l.v151;
            l.v64 = (l.v64 as i64).wrapping_add(72_i64);
            return Some(if (sub_e33a70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 65 } else { 73 });
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v147 != -1_i64) { 67 } else { 69 });
        }
        67 => {
            let _ = qmemcpy(&[l.v157, l.v147, 32_i64]);
            l.v153 = (-1_i64 as i8);
            l.v41 = ((l.v145 as i64) as u32);
            return Some(78);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v54 = (l.v152.wrapping_add(0_i64));
            let _ = (l.v160, (l.v152.wrapping_add(1_i64)));
            l.v42 = (12_i64 as i8);
            return Some(70);
        }
        70 => {
            l.v41 = ((l.v145 as i64) as u32);
            return Some(71);
        }
        71 => {
            let _ = qmemcpy(&[(l.v157.wrapping_add(8_i64)), l.v160, 24_i64]);
            l.v153 = ((l.v42 as i64) as i8);
            l.v154 = (l.v4 as i8);
            l.v156 = ((l.v55 as i64) as i32);
            let _ = (l.v157, l.v54);
            let _ = ((l.v157.wrapping_add(32_i64)), (l.v161 as i64));
            let _ = ((l.v157.wrapping_add(36_i64)), (l.v149 as i64));
            l.v4 = l.v151;
            return Some(170);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(46);
        }
        74 => {
            l.v91 = (l.v147 as i128);
            l.v92 = ((l.v147.wrapping_add(16_i64)) as i128);
            return Some(75);
        }
        75 => {
            let _ = ((l.v157.wrapping_add(16_i64)), (l.v92 as i64));
            let _ = (l.v157, (l.v91 as i64));
            l.v153 = (-1_i64 as i8);
            l.v41 = ((l.v145 as i64) as u32);
            l.v4 = l.v151;
            return Some(if (l.v158 != 0_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = free(&[0_i64]);
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = sub_e595f0(&[0_i64]);
            l.v42 = ((l.v153 as i64) as i8);
            return Some(if ((l.v153 as i64) != -1_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(170);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59f50_part2(l: &mut LocalsE59F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b6f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(135);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v149 = ((l.v21 as i64) as i32);
            l.v53 = l.v4;
            l.v4 = (((((l.v4 as i64) >> 8) << 8) | (((((((l.v166 as i64) as u64) >> 8) as u8) as i64) as u8) as i64)));
            l.v54 = l.v147;
            let _ = sub_e5b6a0(&[0_i64, 0_i64]);
            let _ = sub_e5b6f0(&[0_i64]);
            l.v42 = (10_i64 as i8);
            return Some(70);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v149 = ((l.v21 as i64) as i32);
            l.v54 = ((l.v166 as i64).wrapping_add(1_i64));
            let _ = (l.v160, (l.v167 as i64));
            let _ = sub_e5b6a0(&[0_i64, 0_i64]);
            let _ = sub_e5b6f0(&[0_i64]);
            l.v42 = (8_i64 as i8);
            return Some(70);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v149 = ((l.v21 as i64) as i32);
            l.v54 = ((l.v166 as i64).wrapping_add(1_i64));
            let _ = (l.v160, (l.v167 as i64));
            let _ = sub_e5b6a0(&[0_i64, 0_i64]);
            let _ = sub_e5b6f0(&[0_i64]);
            l.v42 = (9_i64 as i8);
            return Some(70);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v146 = ((l.v5.wrapping_sub(52_i64)) as u8);
            return Some(if ((l.v146 as i64) >= 4_i64) { 93 } else { 94 });
        }
        93 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(94);
        }
        94 => {
            l.v149 = ((l.v21 as i64) as i32);
            let _ = sub_e5b6a0(&[0_i64, 0_i64]);
            let _ = sub_e5b6f0(&[0_i64]);
            l.v26 = ((l.v4.wrapping_add(2_i64)) as u64);
            l.v27 = ((l.v4.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v27 as i64) >= (l.v26 as i64)) { 95 } else { 97 });
        }
        95 => {
            return Some(125);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v28 = (l.v4.wrapping_add(1_i64));
            l.v29 = (((l.v26 as i64).wrapping_sub(1_i64)) as u64);
            l.v30 = (0_i64 as i32);
            return Some(98);
        }
        98 => {
            return Some(if (2_i64 != 0_i64) { 99 } else { 162 });
        }
        99 => {
            l.v4 = (((((l.v4 as i64) >> 8) << 8) | (((l.v28.wrapping_add((40_i64.wrapping_mul((l.v27 as i64))))) as u8) as i64)));
            return Some(if (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((l.v27 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 100 } else { 160 });
        }
        100 => {
            l.v158 = (((((l.v158 as i64) >> 32) << 32) | (((l.v30 as i64) as u32) as i64)));
            l.v35 = (((l.v27 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v29 as i64) < ((l.v27 as i64).wrapping_add(1_i64))) { 101 } else { 102 });
        }
        101 => {
            l.v35 = (((l.v26 as i64).wrapping_sub(1_i64)) as u64);
            return Some(102);
        }
        102 => {
            return Some(if (sub_e33a20(&[(0_i64.wrapping_add((40_i64.wrapping_mul((l.v35 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 103 } else { 132 });
        }
        103 => {
            let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((l.v27 as i64)))))]);
            l.v37 = l.v151;
            return Some(if ((l.v27 as i64) < (l.v29 as i64)) { 104 } else { 105 });
        }
        104 => {
            let _ = ((l.v151.wrapping_add(3_i64)), 0_i64);
            return Some(105);
        }
        105 => {
            return Some(if ((l.v147.wrapping_add(0_i64)) == 42_i64) { 106 } else { 110 });
        }
        106 => {
            l.v38 = (l.v158 as i32);
            return Some(if ((l.v147.wrapping_add(8_i64)) == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(117);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(130);
        }
        110 => {
            return Some(if ((l.v147.wrapping_add(0_i64)) == 43_i64) { 111 } else { 115 });
        }
        111 => {
            l.v38 = (l.v158 as i32);
            return Some(if ((l.v147.wrapping_add(8_i64)) == 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(117);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(129);
        }
        115 => {
            l.v38 = (l.v158 as i32);
            return Some(if (((l.v147.wrapping_add(0_i64)) != 61_i64) || ((l.v147.wrapping_add(8_i64)) == 0_i64)) { 116 } else { 128 });
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(if ((l.v27 as i64) >= (l.v26 as i64)) { 118 } else { 119 });
        }
        118 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(119);
        }
        119 => {
            let _ = sub_e34110(&[0_i64, (0_i64.wrapping_add((40_i64.wrapping_mul((l.v27 as i64)))))]);
            return Some(if ((l.v27 as i64) < (l.v29 as i64)) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59f50_part3(l: &mut LocalsE59F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = ((l.v37.wrapping_add(3_i64)), 0_i64);
            return Some(121);
        }
        121 => {
            return Some(if ((((l.v147.wrapping_add(0_i64)) == 42_i64) || (((l.v147.wrapping_add(0_i64)) == 43_i64) || ((l.v147.wrapping_add(0_i64)) == 61_i64))) && ((l.v147.wrapping_add(8_i64)) != 0_i64)) { 122 } else { 123 });
        }
        122 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(123);
        }
        123 => {
            l.v30 = (((l.v38 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v27 as i64) >= (l.v26 as i64)) { 124 } else { 126 });
        }
        124 => {
            return Some(125);
        }
        125 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(126);
        }
        126 => {
            return Some(98);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(117);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v43 = l.v151;
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v147 != -1_i64) { 133 } else { 137 });
        }
        133 => {
            l.v48 = (l.v147 as i128);
            l.v49 = ((l.v147.wrapping_add(16_i64)) as i128);
            return Some(134);
        }
        134 => {
            let _ = ((l.v157.wrapping_add(16_i64)), (l.v49 as i64));
            let _ = (l.v157, (l.v48 as i64));
            return Some(135);
        }
        135 => {
            l.v39 = (l.v157 as i128);
            l.v40 = ((l.v157.wrapping_add(16_i64)) as i128);
            return Some(33);
        }
        136 => {
            return Some(137);
        }
        137 => {
            let _ = ((l.v152.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v152.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v152.wrapping_add(2_i64)), 0_i64);
            l.v66 = ((l.v43.wrapping_add(2_i64)) as u64);
            l.v67 = ((l.v43.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v67 as i64) < (l.v66 as i64)) { 138 } else { 158 });
        }
        138 => {
            return Some(if (sub_e33a20(&[((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v67 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 139 } else { 144 });
        }
        139 => {
            return Some(140);
        }
        140 => {
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v147 == -1_i64) { 141 } else { 143 });
        }
        141 => {
            let _ = qmemcpy(&[l.v160, l.v152, 24_i64]);
            l.v54 = (l.v146 as i64);
            l.v42 = (11_i64 as i8);
            l.v41 = ((l.v145 as i64) as u32);
            l.v55 = (l.v158 as i32);
            return Some(71);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v79 = (l.v147 as i128);
            l.v80 = ((l.v147.wrapping_add(16_i64)) as i128);
            return Some(156);
        }
        144 => {
            l.v81 = 0_i64;
            l.v82 = 0_i64;
            l.v83 = 0_i64;
            return Some(145);
        }
        145 => {
            return Some(if true { 146 } else { 155 });
        }
        146 => {
            let _ = sub_e59670(&[0_i64, 0_i64, 0_i64]);
            l.v89 = ((l.v178.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v178.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(155);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v4 = (l.v178.wrapping_add(5_i64));
            l.v164 = ((l.v178.wrapping_add(1_i64)) as i128);
            let _ = (l.v165, ((l.v178.wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = (((l.v165.wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v178.wrapping_add(4_i64)));
            return Some(if (l.v83 == (l.v152.wrapping_add(0_i64))) { 150 } else { 151 });
        }
        150 => {
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            l.v81 = (l.v152.wrapping_add(1_i64));
            return Some(151);
        }
        151 => {
            let _ = ((l.v81.wrapping_add(l.v82)), (l.v89 as i64));
            l.v90 = (l.v165 as i128);
            let _ = ((l.v81.wrapping_add((l.v82.wrapping_add(1_i64)))), (l.v164 as i64));
            let _ = ((l.v81.wrapping_add((l.v82.wrapping_add(17_i64)))), (l.v90 as i64));
            let _ = ((l.v81.wrapping_add((l.v82.wrapping_add(32_i64)))), ((l.v165.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v81.wrapping_add((l.v82.wrapping_add(40_i64)))), l.v4);
            let _ = ((l.v152.wrapping_add(2_i64)), 0_i64);
            l.v43 = l.v151;
            l.v82 = (l.v82 as i64).wrapping_add(48_i64);
            return Some(if (sub_e33a70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(140);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(145);
        }
        155 => {
            l.v79 = ((l.v178.wrapping_add(1_i64)) as i128);
            l.v80 = ((l.v178.wrapping_add(3_i64)) as i128);
            return Some(156);
        }
        156 => {
            let _ = ((l.v157.wrapping_add(16_i64)), (l.v80 as i64));
            let _ = (l.v157, (l.v79 as i64));
            let _ = sub_e59590(&[0_i64]);
            return Some(135);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59f50_part4(l: &mut LocalsE59F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b5b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5b6f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(162);
        }
        161 => {
            return Some(98);
        }
        162 => {
            return Some(if ((l.v30 as i64) != 0_i64) { 163 } else { 165 });
        }
        163 => {
            l.v153 = (11_i64 as i8);
            l.v156 = (((l.v30 as i64).wrapping_sub(1_i64)) as i32);
            let _ = ((l.v157.wrapping_add(0_i64)), (l.v146 as i64));
            let _ = ((l.v157.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v157.wrapping_add(16_i64)), 8_i64);
            let _ = ((l.v157.wrapping_add(32_i64)), (l.v161 as i64));
            let _ = ((l.v157.wrapping_add(36_i64)), (l.v149 as i64));
            l.v41 = ((l.v145 as i64) as u32);
            l.v4 = l.v151;
            l.v42 = (11_i64 as i8);
            return Some(170);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v56 = 0_i64;
            l.v57 = 3_i64;
            l.v4 = l.v151;
            return Some(166);
        }
        166 => {
            let _ = sub_e5b5b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v41 = ((l.v145 as i64) as u32);
            l.v42 = ((l.v153 as i64) as i8);
            return Some(if ((l.v153 as i64) == -1_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(135);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = qmemcpy(&[(l.v162.wrapping_add(8_i64)), l.v157, 40_i64]);
            let _ = ((l.v162.wrapping_add(1_i64)), (l.v154 as i64));
            let _ = ((l.v162.wrapping_add(2_i64)), (l.v155 as i64));
            let _ = ((l.v162.wrapping_add(4_i64)), (l.v156 as i64));
            let _ = ((l.v162.wrapping_add(0_i64)), (l.v42 as i64));
            l.v66 = ((l.v4.wrapping_add(2_i64)) as u64);
            l.v67 = ((l.v4.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v67 as i64) >= (l.v66 as i64)) { 171 } else { 173 });
        }
        171 => {
            return Some(159);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(179);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v149 = ((l.v21 as i64) as i32);
            l.v54 = ((l.v166 as i64).wrapping_add(1_i64));
            let _ = (l.v160, (l.v167 as i64));
            let _ = sub_e5b6a0(&[0_i64, 0_i64]);
            let _ = sub_e5b6f0(&[0_i64]);
            l.v42 = (1_i64 as i8);
            return Some(70);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v56 = 0_i64;
            l.v57 = 10_i64;
            return Some(166);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if true { 181 } else { 236 });
        }
        181 => {
            l.v96 = (((l.v4.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v67 as i64))))) as i32);
            return Some(if (((l.v4.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v67 as i64))))) != 0_i64) { 182 } else { 187 });
        }
        182 => {
            return Some(if (((l.v96 as i64) != 2_i64) && ((l.v96 as i64) != 11_i64)) { 183 } else { 186 });
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v136 = (l.v162 as i128);
            l.v137 = ((l.v162.wrapping_add(16_i64)) as i128);
            l.v138 = l.v150;
            let _ = ((l.v150.wrapping_add(32_i64)), (l.v162.wrapping_add(32_i64)));
            let _ = ((l.v138.wrapping_add(1_i64)), (l.v137 as i64));
            let _ = (l.v138, (l.v136 as i64));
            l.result = l.v168;
            let _ = ((l.v4.wrapping_add(4_i64)), l.v168);
            l._ret = l.result;
            return None;
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(191);
        }
        187 => {
            return Some(if (sub_e5b490(&[0_i64]) != 0_i64) { 188 } else { 190 });
        }
        188 => {
            return Some(184);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            let _ = sub_e59e80(&[0_i64, 0_i64]);
            return Some(if (l.v147 != -1_i64) { 192 } else { 195 });
        }
        192 => {
            l.v134 = (l.v147 as i128);
            l.v135 = ((l.v147.wrapping_add(16_i64)) as i128);
            return Some(193);
        }
        193 => {
            l.v139 = l.v150;
            let _ = ((l.v150.wrapping_add(24_i64)), (l.v135 as i64));
            let _ = ((l.v139.wrapping_add(8_i64)), (l.v134 as i64));
            let _ = (l.v139, -1_i64);
            l._ret = sub_e369f0(&[0_i64]);
            return None;
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v98 = ((l.v4.wrapping_add(2_i64)) as u64);
            l.v99 = ((l.v4.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v99 as i64) >= (l.v98 as i64)) { 196 } else { 197 });
        }
        196 => {
            let _ = sub_172658(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(197);
        }
        197 => {
            l.v100 = (l.v4.wrapping_add(1_i64));
            l.v101 = ((l.v100.wrapping_add((40_i64.wrapping_mul((l.v99 as i64))))) as i32);
            return Some(if ((l.v100.wrapping_add((40_i64.wrapping_mul((l.v99 as i64))))) == 0_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(236);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59f50_part5(l: &mut LocalsE59F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e34110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v102 = (l.v100.wrapping_add((40_i64.wrapping_mul((l.v99 as i64)))));
            return Some(if ((l.v101 as i64) == 2_i64) { 201 } else { 218 });
        }
        201 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v99 as i64) < ((l.v98 as i64).wrapping_sub(1_i64))) { 202 } else { 203 });
        }
        202 => {
            let _ = ((l.v4.wrapping_add(3_i64)), ((l.v99 as i64).wrapping_add(1_i64)));
            return Some(203);
        }
        203 => {
            return Some(if ((((l.v147.wrapping_add(0_i64)) == 42_i64) || (((l.v147.wrapping_add(0_i64)) == 43_i64) || ((l.v147.wrapping_add(0_i64)) == 61_i64))) && ((l.v147.wrapping_add(8_i64)) != 0_i64)) { 204 } else { 205 });
        }
        204 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(205);
        }
        205 => {
            let _ = sub_e59670(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.v177.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 206 } else { 208 });
        }
        206 => {
            l.v134 = ((l.v177.wrapping_add(1_i64)) as i128);
            l.v135 = ((l.v177.wrapping_add(3_i64)) as i128);
            return Some(193);
        }
        207 => {
            return Some(208);
        }
        208 => {
            let _ = qmemcpy(&[l.v175, l.v177, 0_i64]);
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v147 != -1_i64) { 209 } else { 211 });
        }
        209 => {
            l.v143 = (l.v147 as i128);
            l.v144 = l.v150;
            let _ = ((l.v150.wrapping_add(24_i64)), (l.v147.wrapping_add(16_i64)));
            let _ = ((l.v144.wrapping_add(8_i64)), (l.v143 as i64));
            let _ = (l.v144, -1_i64);
            let _ = sub_e369f0(&[0_i64]);
            l._ret = sub_e369f0(&[0_i64]);
            return None;
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v108 = malloc(&[0_i64]);
            return Some(if (l.v108 == 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(11);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v109 = l.v108;
            l.v110 = (l.v162 as i128);
            l.v111 = ((l.v162.wrapping_add(16_i64)) as i128);
            let _ = ((l.v108.wrapping_add(2_i64)), (l.v162.wrapping_add(32_i64)));
            let _ = ((l.v108.wrapping_add(1_i64)), (l.v111 as i64));
            let _ = (l.v108, (l.v110 as i64));
            l.v112 = malloc(&[0_i64]);
            return Some(if (l.v112 == 0_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(11);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v113 = (l.v175 as i128);
            l.v114 = ((l.v175.wrapping_add(2_i64)) as i128);
            let _ = ((l.v112.wrapping_add(2_i64)), (l.v175.wrapping_add(4_i64)));
            let _ = ((l.v112.wrapping_add(1_i64)), (l.v114 as i64));
            let _ = (l.v112, (l.v113 as i64));
            let _ = ((l.v162.wrapping_add(0_i64)), 2_i64);
            let _ = ((l.v162.wrapping_add(8_i64)), l.v109);
            let _ = ((l.v162.wrapping_add(16_i64)), l.v112);
            return Some(231);
        }
        218 => {
            return Some(if ((l.v101 as i64) != 11_i64) { 219 } else { 220 });
        }
        219 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(220);
        }
        220 => {
            let _ = sub_e34110(&[0_i64, 0_i64]);
            return Some(if ((l.v99 as i64) < ((l.v98 as i64).wrapping_sub(1_i64))) { 221 } else { 222 });
        }
        221 => {
            let _ = ((l.v4.wrapping_add(3_i64)), ((l.v99 as i64).wrapping_add(1_i64)));
            return Some(222);
        }
        222 => {
            return Some(if ((((l.v147.wrapping_add(0_i64)) == 42_i64) || (((l.v147.wrapping_add(0_i64)) == 43_i64) || ((l.v147.wrapping_add(0_i64)) == 61_i64))) && ((l.v147.wrapping_add(8_i64)) != 0_i64)) { 223 } else { 224 });
        }
        223 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(224);
        }
        224 => {
            let _ = sub_e33f60(&[0_i64, 0_i64]);
            l.v103 = l.v147;
            l.v164 = ((l.v147.wrapping_add(8_i64)) as i128);
            let _ = ((l.v165.wrapping_add(0_i64)), (l.v147.wrapping_add(24_i64)));
            return Some(if (l.v147 != -1_i64) { 225 } else { 227 });
        }
        225 => {
            l.v142 = l.v150;
            let _ = ((l.v150.wrapping_add(32_i64)), (l.v165.wrapping_add(0_i64)));
            let _ = ((l.v142.wrapping_add(16_i64)), (l.v164 as i64));
            let _ = ((l.v142.wrapping_add(8_i64)), l.v103);
            let _ = (l.v142, -1_i64);
            l._ret = sub_e369f0(&[0_i64]);
            return None;
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v171 = (l.v165.wrapping_add(0_i64));
            l.v170 = ((l.v164 as i64) as i128);
            l.v104 = malloc(&[0_i64]);
            return Some(if (l.v104 == 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(11);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v105 = (l.v162 as i128);
            l.v106 = ((l.v162.wrapping_add(16_i64)) as i128);
            let _ = ((l.v104.wrapping_add(2_i64)), (l.v162.wrapping_add(32_i64)));
            let _ = ((l.v104.wrapping_add(1_i64)), (l.v106 as i64));
            let _ = (l.v104, (l.v105 as i64));
            let _ = ((l.v162.wrapping_add(32_i64)), l.v171);
            let _ = ((l.v162.wrapping_add(16_i64)), (l.v170 as i64));
            let _ = ((l.v162.wrapping_add(0_i64)), 3_i64);
            let _ = ((l.v162.wrapping_add(8_i64)), l.v104);
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            let _ = ((l.v162.wrapping_add(40_i64)), __PAIR64__(&[(l.v159 as i64), (l.v41 as i64)]));
            l.v66 = ((l.v4.wrapping_add(2_i64)) as u64);
            l.v67 = ((l.v4.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v67 as i64) >= (l.v66 as i64)) { 233 } else { 235 });
        }
        233 => {
            return Some(159);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(180);
        }
        236 => {
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v119 = l.v147;
            return Some(if (l.v147 == -1_i64) { 237 } else { 278 });
        }
        237 => {
            let _ = ((l.v152.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v152.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v152.wrapping_add(2_i64)), 0_i64);
            l.v66 = ((l.v4.wrapping_add(2_i64)) as u64);
            l.v67 = ((l.v4.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v67 as i64) >= (l.v66 as i64)) { 238 } else { 240 });
        }
        238 => {
            return Some(159);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59f50_part6(l: &mut LocalsE59F50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e33e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e59670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (sub_e33a20(&[((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((l.v67 as i64))))), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 241 } else { 259 });
        }
        241 => {
            l.v121 = 0_i64;
            return Some(242);
        }
        242 => {
            let _ = sub_e33e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v119 = l.v147;
            return Some(if (l.v147 == -1_i64) { 243 } else { 249 });
        }
        243 => {
            let _ = qmemcpy(&[l.v160, l.v152, 24_i64]);
            return Some(244);
        }
        244 => {
            let _ = qmemcpy(&[l.v169, l.v160, 24_i64]);
            l.v93 = malloc(&[0_i64]);
            return Some(if (l.v93 == 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(11);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v94 = (l.v162 as i128);
            l.v95 = ((l.v162.wrapping_add(16_i64)) as i128);
            let _ = ((l.v93.wrapping_add(2_i64)), (l.v162.wrapping_add(32_i64)));
            let _ = ((l.v93.wrapping_add(1_i64)), (l.v95 as i64));
            let _ = (l.v93, (l.v94 as i64));
            let _ = qmemcpy(&[(l.v162.wrapping_add(16_i64)), l.v169, 24_i64]);
            let _ = ((l.v162.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v162.wrapping_add(8_i64)), l.v93);
            l.v41 = ((l.v145 as i64) as u32);
            return Some(232);
        }
        248 => {
            return Some(249);
        }
        249 => {
            let _ = qmemcpy(&[l.v160, (l.v147.wrapping_add(8_i64)), 24_i64]);
            l.v122 = (l.v152.wrapping_add(1_i64));
            return Some(if (l.v121 == 0_i64) { 250 } else { 258 });
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(if ((l.v152.wrapping_add(0_i64)) != 0_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = free(&[0_i64]);
            return Some(253);
        }
        253 => {
            return Some(if (l.v119 != -1_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(279);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(244);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(274);
        }
        259 => {
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            l.v121 = 0_i64;
            return Some(260);
        }
        260 => {
            return Some(if true { 261 } else { 270 });
        }
        261 => {
            let _ = sub_e59670(&[0_i64, 0_i64, 0_i64]);
            l.v128 = ((l.v147.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v147.wrapping_add(0_i64)) == 255_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(270);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v129 = (l.v147.wrapping_add(8_i64));
            let _ = ((l.v163.wrapping_add(3_i64)), (l.v147.wrapping_add(4_i64)));
            let _ = (l.v163, (l.v147.wrapping_add(1_i64)));
            l.v130 = (l.v147.wrapping_add(8_i64));
            l.v131 = l.v148;
            l.v166 = ((l.v147.wrapping_add(16_i64)) as i128);
            let _ = ((l.v167 as i64), (l.v147.wrapping_add(32_i64)));
            let _ = ((l.v165.wrapping_add(0_i64)), (l.v147.wrapping_add(32_i64)));
            l.v164 = ((l.v147.wrapping_add(16_i64)) as i128);
            return Some(if (l.v121 == (l.v152.wrapping_add(0_i64))) { 265 } else { 266 });
        }
        265 => {
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            l.v123 = (l.v152.wrapping_add(1_i64));
            return Some(266);
        }
        266 => {
            let _ = ((l.v123.wrapping_add(l.v124)), (l.v128 as i64));
            l.v132 = (l.v163.wrapping_add(3_i64));
            let _ = ((l.v123.wrapping_add((l.v124.wrapping_add(1_i64)))), l.v163);
            let _ = ((l.v123.wrapping_add((l.v124.wrapping_add(4_i64)))), l.v132);
            let _ = ((l.v123.wrapping_add((l.v124.wrapping_add(8_i64)))), l.v130);
            let _ = ((l.v123.wrapping_add((l.v124.wrapping_add(16_i64)))), (l.v164 as i64));
            let _ = ((l.v123.wrapping_add((l.v124.wrapping_add(32_i64)))), (l.v165.wrapping_add(0_i64)));
            let _ = ((l.v123.wrapping_add((l.v124.wrapping_add(40_i64)))), l.v131);
            let _ = ((l.v152.wrapping_add(2_i64)), 0_i64);
            l.v4 = l.v151;
            l.v124 = (l.v124 as i64).wrapping_add(48_i64);
            return Some(if (sub_e33a70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(242);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(260);
        }
        270 => {
            l.v119 = (l.v147.wrapping_add(8_i64));
            let _ = qmemcpy(&[l.v160, (l.v147.wrapping_add(16_i64)), 24_i64]);
            l.v122 = (l.v152.wrapping_add(1_i64));
            return Some(if (l.v121 == 0_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(251);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v133 = l.v122;
            return Some(275);
        }
        275 => {
            let _ = sub_e369f0(&[0_i64]);
            l.v133 = (l.v133 as i64).wrapping_add(48_i64);
            l.v121 = (l.v121 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v121 != 0_i64) { 275 } else { 276 });
        }
        276 => {
            return Some(251);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = qmemcpy(&[l.v160, (l.v147.wrapping_add(8_i64)), 24_i64]);
            return Some(279);
        }
        279 => {
            let _ = qmemcpy(&[l.v182, l.v160, 24_i64]);
            l.v140 = (l.v160 as i128);
            l.v141 = l.v150;
            let _ = ((l.v150.wrapping_add(32_i64)), (l.v160.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(16_i64)), (l.v140 as i64));
            let _ = ((l.v141.wrapping_add(8_i64)), l.v119);
            let _ = (l.v141, -1_i64);
            l._ret = sub_e369f0(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xe59f50 | source=crates/kr-script/src/ks/parse.rs:603 | blocks=280..281
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e59f50_part7(l: &mut LocalsE59F50, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe59f50 | size=5439B | source=crates/kr-script/src/ks/parse.rs:603
// attributed_module=kr_script::ks::parse | attr_crate=kr-script | attr_source=crates/kr-script/src/ks/parse.rs:603 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e59f50(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsE59F50 {
        a1,
        a2,
        result: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i32,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i64,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i8,
        v129: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_u32,
        v146: 0_u8,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i32,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i8,
        v154: 0_i8,
        v155: 0_i16,
        v156: 0_i32,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_u32,
        v16: 0_i32,
        v160: 0_i64,
        v161: 0_i32,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i128,
        v165: 0_i64,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i8,
        v170: 0_i128,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i8,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v19: 0_i64,
        v2: 0_u64,
        v20: 0_i32,
        v21: 0_i32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_u64,
        v3: 0_u64,
        v30: 0_i32,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i32,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_u32,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i8,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u8,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i32,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i8,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i128,
        v8: 0_i8,
        v80: 0_i128,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i8,
        v9: 0_i8,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i64,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i32,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e59f50_part0(&mut l, _pc),
            1 => sub_e59f50_part1(&mut l, _pc),
            2 => sub_e59f50_part2(&mut l, _pc),
            3 => sub_e59f50_part3(&mut l, _pc),
            4 => sub_e59f50_part4(&mut l, _pc),
            5 => sub_e59f50_part5(&mut l, _pc),
            6 => sub_e59f50_part6(&mut l, _pc),
            7 => sub_e59f50_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xe34110 | size=145B | source=crates/kr-script/src/ks/parse.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_e34110(mut a1: i64, mut a2: i64) -> i8 {
    use crate::ks::parse::parse_clone_raw_string as sub_30da80;
    unsafe {
        let dst = a1 as *mut u8;
        let src = a2 as *const u8;
        let mut result: i8 = *src as i8;
        match *src {
            0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 0xA | 0xB | 0xC | 0xD | 0xE | 0xF
            | 0x10 | 0x11 | 0x12 | 0x13 | 0x14 | 0x15 | 0x16 | 0x17 | 0x18 | 0x19 | 0x1A
            | 0x1B | 0x1C | 0x1D | 0x1E | 0x1F | 0x20 | 0x21 | 0x22 | 0x23 | 0x24 | 0x25
            | 0x26 | 0x27 | 0x28 | 0x2C | 0x2D | 0x2E | 0x2F | 0x30 | 0x31 | 0x32 | 0x33
            | 0x34 | 0x35 | 0x36 | 0x37 | 0x38 | 0x39 | 0x3A | 0x3B | 0x3C | 0x3E => {
                *dst = result as u8;
            }
            0x29 => {
                *dst.add(1) = *src.add(1);
                *dst = 41;
                result = 41;
            }
            0x2A => {
                sub_30da80(
                    dst.add(8) as *mut u64,
                    *(src.add(16) as *const *const u8),
                    *(src.add(24) as *const usize),
                );
                *dst = 42;
                result = 42;
            }
            0x2B => {
                sub_30da80(
                    dst.add(8) as *mut u64,
                    *(src.add(16) as *const *const u8),
                    *(src.add(24) as *const usize),
                );
                *dst = 43;
                result = 43;
            }
            0x3D => {
                sub_30da80(
                    dst.add(8) as *mut u64,
                    *(src.add(16) as *const *const u8),
                    *(src.add(24) as *const usize),
                );
                *dst = 61;
                result = 61;
            }
            _ => {}
        }
        result
    }
}

// evidence=ida-playable | addr=0xe34400 | size=95B | source=crates/kr-script/src/ks/parse.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_e34400(mut a1: i64) {
    use crate::ks::parse::parse_libc_free as free;
    unsafe {
        let a1_ptr = a1 as *const u64;
        let v2 = *a1_ptr.add(1) as *mut core::ffi::c_void;
        let mut v3 = *a1_ptr.add(2) as i64;
        if v3 != 0 {
            let mut v4 = *a1_ptr.add(1) as *mut i64;
            loop {
                if *v4 != -1 {
                    sub_e34400(v4 as i64);
                }
                v4 = v4.add(4);
                v3 -= 1;
                if v3 == 0 {
                    break;
                }
            }
        }
        if *a1_ptr != 0 {
            free(v2);
        }
    }
}

// evidence=ida-playable | addr=0xe5b6f0 | size=36B | source=crates/kr-script/src/ks/parse.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_e5b6f0(mut a1: i64) {
    use crate::ks::parse::parse_libc_free as free;
    unsafe {
        let a1_ptr = a1 as *const *mut core::ffi::c_void;
        let v1 = *(a1_ptr as *const u8) as i32;
        if (v1 == 42 || v1 == 43 || v1 == 61) && !(*a1_ptr.add(1)).is_null() {
            free(*a1_ptr.add(2));
        }
    }
}

// split-locals | addr=0xe5c270 | source=crates/kr-script/src/ks/parse.rs:? | blocks=128 | chunks=4
#[allow(dead_code)]
struct LocalsE5C270 {
    a1: i64,
    a2: i64,
    a3: i64,
    result: i64,
    v10: i64,
    v11: u8,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i128,
    v19: i8,
    v21: i32,
    v22: u8,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i8,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i128,
    v56: u8,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v63: u8,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: u64,
    v78: i64,
    v79: f64,
    v8: u64,
    v80: i8,
    v81: i8,
    v83: i64,
    v85: u8,
    v86: i64,
    v87: i64,
    v88: u32,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: u64,
    v92: u64,
    v93: i128,
    v94: i128,
    v95: i64,
    v96: i128,
    v97: i64,
    v98: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0xe5c270 | source=crates/kr-script/src/ks/parse.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e5c270_part0(l: &mut LocalsE5C270, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5c270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = l.a1;
            l.v5 = (l.a2 as i8);
            l.result = l.a2;
            return Some(match l.a2 {
                0_i64 => 2, /* unrecovered variant at 0xe5c270 */
                1_i64 => 18, /* unrecovered variant at 0xe5c270 */
                8_i64 => 19, /* unrecovered variant at 0xe5c270 */
                9_i64 => 20, /* unrecovered variant at 0xe5c270 */
                2_i64 => 28, /* unrecovered variant at 0xe5c270 */
                3_i64 => 36, /* unrecovered variant at 0xe5c270 */
                4_i64 => 48, /* unrecovered variant at 0xe5c270 */
                5_i64 => 53, /* unrecovered variant at 0xe5c270 */
                6_i64 => 58, /* unrecovered variant at 0xe5c270 */
                7_i64 => 66, /* unrecovered variant at 0xe5c270 */
                10_i64 => 77, /* unrecovered variant at 0xe5c270 */
                11_i64 => 79, /* unrecovered variant at 0xe5c270 */
                12_i64 => 92, /* unrecovered variant at 0xe5c270 */
                13_i64 => 122, /* unrecovered variant at 0xe5c270 */
                _ => 127, /* unrecovered default arm at 0xe5c270 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v47 = malloc(&[48_i64]);
            return Some(if (l.v47 == 0_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(124);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v7 = (l.v47 as u64);
            l.v48 = (l.a2.wrapping_add(1_i64));
            let _ = sub_e5c270(&[l.v47, l.v48]);
            l.result = (l.v48.wrapping_add(40_i64));
            let _ = (((l.v7 as i64).wrapping_add(40_i64)), l.result);
            l.v49 = (l.a2.wrapping_add(4_i64));
            return Some(if (l.v49 != 0_i64) { 6 } else { 15 });
        }
        6 => {
            l.v89 = ((l.v7 as i64) as u64);
            l.v83 = l.v4;
            l.v50 = (l.a2.wrapping_add(3_i64));
            l.v51 = (l.a2.wrapping_add(4_i64));
            l.v8 = ((48_i64.wrapping_mul(l.v49)) as u64);
            l.result = malloc(&[(48_i64.wrapping_mul(l.v49))]);
            return Some(if (l.result == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(105);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v52 = l.result;
            l.v53 = 0_i64;
            l.v86 = l.v51;
            return Some(10);
        }
        10 => {
            return Some(if ((l.v8 as i64) == l.v53) { 11 } else { 13 });
        }
        11 => {
            return Some(14);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = sub_e5c270(&[(l.v93 as i64), l.v50]);
            l.result = (l.v50.wrapping_add(40_i64));
            let _ = ((l.v52.wrapping_add((l.v53.wrapping_add(32_i64)))), l.v95);
            l.v54 = ((l.v93 as i64) as i128);
            let _ = ((l.v52.wrapping_add((l.v53.wrapping_add(16_i64)))), (l.v94 as i64));
            let _ = ((l.v52.wrapping_add(l.v53)), (l.v54 as i64));
            let _ = ((l.v52.wrapping_add((l.v53.wrapping_add(40_i64)))), l.result);
            l.v53 = (l.v53 as i64).wrapping_add(48_i64);
            l.v50 = (l.v50 as i64).wrapping_add(48_i64);
            l.v51 = (l.v51 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v51 != 0_i64) { 10 } else { 14 });
        }
        14 => {
            l.v4 = l.v83;
            l.v7 = ((l.v89 as i64) as u64);
            l.v49 = l.v86;
            return Some(16);
        }
        15 => {
            l.v52 = 8_i64;
            return Some(16);
        }
        16 => {
            let _ = ((l.v4.wrapping_add(16_i64)), l.v49);
            let _ = ((l.v4.wrapping_add(24_i64)), l.v52);
            let _ = ((l.v4.wrapping_add(32_i64)), l.v49);
            return Some(46);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v7 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 21 } else { 25 });
        }
        21 => {
            l.v8 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v9 = malloc(&[(l.a2.wrapping_add(3_i64))]);
            return Some(if (l.v9 == 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(104);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v10 = l.v9;
            l.result = memcpy(&[l.v9, (l.v8 as i64), (l.v7 as i64)]);
            return Some(26);
        }
        25 => {
            l.v10 = 1_i64;
            return Some(26);
        }
        26 => {
            let _ = ((l.v4.wrapping_add(8_i64)), (l.v7 as i64));
            let _ = ((l.v4.wrapping_add(16_i64)), l.v10);
            let _ = ((l.v4.wrapping_add(24_i64)), (l.v7 as i64));
            return Some(120);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v27 = malloc(&[48_i64]);
            return Some(if (l.v27 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(124);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v28 = l.v27;
            l.v29 = (l.a2.wrapping_add(1_i64));
            let _ = sub_e5c270(&[l.v27, l.v29]);
            let _ = ((l.v28.wrapping_add(5_i64)), (l.v29.wrapping_add(40_i64)));
            l.v30 = malloc(&[48_i64]);
            return Some(if (l.v30 == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(124);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v31 = l.v30;
            l.v32 = (l.a2.wrapping_add(2_i64));
            let _ = sub_e5c270(&[l.v30, l.v32]);
            l.result = (l.v32.wrapping_add(40_i64));
            let _ = ((l.v31.wrapping_add(5_i64)), l.result);
            let _ = ((l.v4.wrapping_add(8_i64)), l.v28);
            let _ = ((l.v4.wrapping_add(16_i64)), l.v31);
            return Some(120);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v33 = malloc(&[48_i64]);
            return Some(if (l.v33 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(124);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v7 = (l.v33 as u64);
            l.v34 = (l.a2.wrapping_add(1_i64));
            let _ = sub_e5c270(&[l.v33, l.v34]);
            l.result = (l.v34.wrapping_add(40_i64));
            let _ = (((l.v7 as i64).wrapping_add(40_i64)), l.result);
            l.v8 = ((l.a2.wrapping_add(4_i64)) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 40 } else { 44 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xe5c270 | source=crates/kr-script/src/ks/parse.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e5c270_part1(l: &mut LocalsE5C270, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5c270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v35 = (l.a2.wrapping_add(3_i64));
            l.v36 = malloc(&[(l.a2.wrapping_add(4_i64))]);
            return Some(if (l.v36 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(107);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v37 = l.v36;
            l.result = memcpy(&[l.v36, l.v35, (l.v8 as i64)]);
            return Some(45);
        }
        44 => {
            l.v37 = 1_i64;
            return Some(45);
        }
        45 => {
            let _ = ((l.v4.wrapping_add(16_i64)), (l.v8 as i64));
            let _ = ((l.v4.wrapping_add(24_i64)), l.v37);
            let _ = ((l.v4.wrapping_add(32_i64)), (l.v8 as i64));
            return Some(46);
        }
        46 => {
            let _ = ((l.v4.wrapping_add(8_i64)), (l.v7 as i64));
            return Some(120);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v19 = (l.a2 as i8);
            l.v21 = ((l.a2.wrapping_add(4_i64)) as i32);
            l.v22 = ((l.a2.wrapping_add(20_i64)) as u8);
            l.v23 = malloc(&[48_i64]);
            return Some(if (l.v23 == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(124);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v24 = l.v23;
            l.v25 = (l.a2.wrapping_add(1_i64));
            let _ = sub_e5c270(&[l.v23, l.v25]);
            l.result = (l.v25.wrapping_add(40_i64));
            let _ = ((l.v24.wrapping_add(5_i64)), l.result);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v21 as i64));
            l.v4 = l.a1;
            let _ = ((l.a1.wrapping_add(20_i64)), (l.v22 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), l.v24);
            l.v5 = ((l.v19 as i64) as i8);
            return Some(120);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v56 = ((l.a2.wrapping_add(1_i64)) as u8);
            l.v57 = malloc(&[48_i64]);
            return Some(if (l.v57 == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(124);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v58 = l.v57;
            l.v59 = (l.a2.wrapping_add(1_i64));
            let _ = sub_e5c270(&[l.v57, l.v59]);
            l.result = (l.v59.wrapping_add(40_i64));
            let _ = ((l.v58.wrapping_add(5_i64)), l.result);
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v56 as i64));
            l.v4 = l.a1;
            let _ = ((l.a1.wrapping_add(8_i64)), l.v58);
            return Some(120);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v63 = ((l.a2.wrapping_add(1_i64)) as u8);
            l.v64 = malloc(&[48_i64]);
            return Some(if (l.v64 == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(124);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v65 = l.v64;
            l.v66 = (l.a2.wrapping_add(1_i64));
            let _ = sub_e5c270(&[l.v64, l.v66]);
            let _ = ((l.v65.wrapping_add(5_i64)), (l.v66.wrapping_add(40_i64)));
            l.v67 = malloc(&[48_i64]);
            return Some(if (l.v67 == 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(124);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v68 = l.v67;
            l.v69 = (l.a2.wrapping_add(2_i64));
            let _ = sub_e5c270(&[l.v67, l.v69]);
            l.result = (l.v69.wrapping_add(40_i64));
            let _ = ((l.v68.wrapping_add(5_i64)), l.result);
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v63 as i64));
            l.v4 = l.a1;
            let _ = ((l.a1.wrapping_add(8_i64)), l.v65);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v68);
            return Some(120);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v38 = malloc(&[48_i64]);
            return Some(if (l.v38 == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(124);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v39 = l.v38;
            l.v40 = (l.a2.wrapping_add(1_i64));
            let _ = sub_e5c270(&[l.v38, l.v40]);
            let _ = ((l.v39.wrapping_add(5_i64)), (l.v40.wrapping_add(40_i64)));
            l.v41 = malloc(&[48_i64]);
            return Some(if (l.v41 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(124);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v42 = l.v41;
            l.v43 = (l.a2.wrapping_add(2_i64));
            let _ = sub_e5c270(&[l.v41, l.v43]);
            let _ = ((l.v42.wrapping_add(5_i64)), (l.v43.wrapping_add(40_i64)));
            l.v44 = malloc(&[48_i64]);
            return Some(if (l.v44 == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(124);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v45 = l.v44;
            l.v46 = (l.a2.wrapping_add(3_i64));
            let _ = sub_e5c270(&[l.v44, l.v46]);
            l.result = (l.v46.wrapping_add(40_i64));
            let _ = ((l.v45.wrapping_add(5_i64)), l.result);
            let _ = ((l.v4.wrapping_add(8_i64)), l.v39);
            let _ = ((l.v4.wrapping_add(16_i64)), l.v42);
            let _ = ((l.v4.wrapping_add(24_i64)), l.v45);
            return Some(120);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.result = (l.a2.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(1_i64)), l.result);
            return Some(120);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.result = (l.a2.wrapping_add(1_i64));
            l.v11 = ((l.a2.wrapping_add(8_i64)) as u8);
            l.v12 = (l.a2.wrapping_add(4_i64));
            return Some(if (l.v12 != 0_i64) { 80 } else { 89 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xe5c270 | source=crates/kr-script/src/ks/parse.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e5c270_part2(l: &mut LocalsE5C270, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_e5c270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e5c990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v85 = ((l.a2.wrapping_add(8_i64)) as u8);
            l.v88 = ((l.a2.wrapping_add(1_i64)) as u32);
            l.v80 = (l.a2 as i8);
            l.v8 = ((l.a2.wrapping_add(3_i64)) as u64);
            l.v13 = (l.a2.wrapping_add(4_i64));
            l.v7 = ((48_i64.wrapping_mul(l.v12)) as u64);
            l.v14 = malloc(&[(48_i64.wrapping_mul(l.v12))]);
            return Some(if (l.v14 == 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(106);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v15 = l.v14;
            l.v16 = 0_i64;
            l.v90 = l.v13;
            return Some(84);
        }
        84 => {
            return Some(if ((l.v7 as i64) == l.v16) { 85 } else { 87 });
        }
        85 => {
            return Some(88);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = sub_e5c270(&[(l.v93 as i64), (l.v8 as i64)]);
            l.v17 = ((l.v8 as i64).wrapping_add(40_i64));
            let _ = ((l.v15.wrapping_add((l.v16.wrapping_add(32_i64)))), l.v95);
            l.v18 = ((l.v93 as i64) as i128);
            let _ = ((l.v15.wrapping_add((l.v16.wrapping_add(16_i64)))), (l.v94 as i64));
            let _ = ((l.v15.wrapping_add(l.v16)), (l.v18 as i64));
            let _ = ((l.v15.wrapping_add((l.v16.wrapping_add(40_i64)))), l.v17);
            l.v16 = (l.v16 as i64).wrapping_add(48_i64);
            l.v8 = ((l.v8 as i64).wrapping_add(48_i64) as u64);
            l.v13 = (l.v13 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v13 != 0_i64) { 84 } else { 88 });
        }
        88 => {
            l.v4 = l.a1;
            l.v5 = ((l.v80 as i64) as i8);
            l.result = (l.v88 as i64);
            l.v11 = ((l.v85 as i64) as u8);
            l.v12 = l.v90;
            return Some(90);
        }
        89 => {
            l.v15 = 8_i64;
            return Some(90);
        }
        90 => {
            let _ = ((l.v4.wrapping_add(16_i64)), l.v12);
            let _ = ((l.v4.wrapping_add(24_i64)), l.v15);
            let _ = ((l.v4.wrapping_add(32_i64)), l.v12);
            let _ = ((l.v4.wrapping_add(4_i64)), l.result);
            let _ = ((l.v4.wrapping_add(8_i64)), (l.v11 as i64));
            return Some(120);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v26 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v26 as i64) >= 128102389400760776_i64) { 93 } else { 94 });
        }
        93 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, l.a3]);
            return Some(94);
        }
        94 => {
            l.v8 = ((72_i64.wrapping_mul((l.v26 as i64))) as u64);
            return Some(if ((72_i64.wrapping_mul((l.v26 as i64))) != 0_i64) { 95 } else { 118 });
        }
        95 => {
            l.v92 = ((l.a2.wrapping_add(3_i64)) as u64);
            l.v81 = (l.a2 as i8);
            l.v7 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.result = malloc(&[(72_i64.wrapping_mul((l.v26 as i64)))]);
            return Some(if (l.result == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(105);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v26 = ((l.v92 as i64) as u64);
            return Some(if ((l.v92 as i64) != 0_i64) { 99 } else { 116 });
        }
        99 => {
            l.v87 = l.result;
            l.v70 = 0_i64;
            l.v71 = ((l.v92 as i64) as u64);
            l.v91 = ((l.v8 as i64) as u64);
            return Some(100);
        }
        100 => {
            return Some(if ((l.v8 as i64) != l.v70) { 101 } else { 115 });
        }
        101 => {
            l.v77 = (((l.v7 as i64).wrapping_add(16_i64)) as u64);
            return Some(if ((l.v77 as i64) != 0_i64) { 102 } else { 110 });
        }
        102 => {
            l.v8 = (((l.v7 as i64).wrapping_add(8_i64)) as u64);
            l.v78 = malloc(&[((l.v7 as i64).wrapping_add(16_i64))]);
            return Some(if (l.v78 == 0_i64) { 103 } else { 109 });
        }
        103 => {
            let _ = sub_16c973(&[1_i64, (l.v77 as i64)]);
            return Some(104);
        }
        104 => {
            let _ = sub_16c973(&[1_i64, (l.v7 as i64)]);
            return Some(105);
        }
        105 => {
            let _ = sub_16c973(&[8_i64, (l.v8 as i64)]);
            return Some(106);
        }
        106 => {
            let _ = sub_16c973(&[8_i64, (l.v7 as i64)]);
            return Some(107);
        }
        107 => {
            l.v79 = (sub_16c973(&[1_i64, (l.v8 as i64)]) as f64);
            l._ret = sub_e5c990(&[(l.v79 as i64)]);
            return None;
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v72 = l.v78;
            let _ = memcpy(&[l.v78, (l.v8 as i64), (l.v77 as i64)]);
            return Some(111);
        }
        110 => {
            l.v72 = 1_i64;
            return Some(111);
        }
        111 => {
            l.v71 = (l.v71 as i64).wrapping_sub(1_i64) as u64;
            l.v73 = (l.v87.wrapping_add(l.v70));
            let _ = ((l.v96 as i64), (l.v77 as i64));
            let _ = (((l.v96 as i64).wrapping_add(1_i64)), l.v72);
            let _ = ((l.v97.wrapping_add(0_i64)), (l.v77 as i64));
            let _ = sub_e5c270(&[(l.v97.wrapping_add(1_i64)), ((l.v7 as i64).wrapping_add(24_i64))]);
            l.v98 = ((l.v7 as i64).wrapping_add(64_i64));
            let _ = ((l.v73.wrapping_add(64_i64)), l.v98);
            l.v74 = ((l.v96 as i64) as i128);
            l.v75 = (l.v97 as i128);
            l.v76 = ((l.v97.wrapping_add(2_i64)) as i128);
            let _ = ((l.v73.wrapping_add(48_i64)), (l.v97.wrapping_add(4_i64)));
            let _ = ((l.v73.wrapping_add(32_i64)), (l.v76 as i64));
            let _ = ((l.v73.wrapping_add(16_i64)), (l.v75 as i64));
            let _ = (l.v73, (l.v74 as i64));
            l.v70 = (l.v70 as i64).wrapping_add(72_i64);
            l.v7 = ((l.v7 as i64).wrapping_add(72_i64) as u64);
            l.v8 = ((l.v91 as i64) as u64);
            return Some(if ((l.v71 as i64) == 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(115);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(100);
        }
        115 => {
            l.v4 = l.a1;
            l.v5 = ((l.v81 as i64) as i8);
            l.v26 = ((l.v92 as i64) as u64);
            l.result = l.v87;
            return Some(117);
        }
        116 => {
            l.v4 = l.a1;
            return Some(117);
        }
        117 => {
            return Some(119);
        }
        118 => {
            l.result = 8_i64;
            return Some(119);
        }
        119 => {
            let _ = ((l.v4.wrapping_add(8_i64)), (l.v26 as i64));
            let _ = ((l.v4.wrapping_add(16_i64)), l.result);
            let _ = ((l.v4.wrapping_add(24_i64)), (l.v26 as i64));
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xe5c270 | source=crates/kr-script/src/ks/parse.rs:? | blocks=120..128
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e5c270_part3(l: &mut LocalsE5C270, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e5c270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = (l.v4, (l.v5 as i64));
            l._ret = l.result;
            return None;
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v60 = malloc(&[48_i64]);
            return Some(if (l.v60 == 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(125);
        }
        125 => {
            l.v7 = (l.v60 as u64);
            l.v61 = (l.a2.wrapping_add(1_i64));
            let _ = sub_e5c270(&[l.v60, l.v61]);
            l.result = (l.v61.wrapping_add(40_i64));
            let _ = (((l.v7 as i64).wrapping_add(40_i64)), l.result);
            return Some(46);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe5c270 | size=1811B | source=crates/kr-script/src/ks/parse.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e5c270(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = LocalsE5C270 {
        a1,
        a2,
        a3,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_u8,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i8,
        v21: 0_i32,
        v22: 0_u8,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i8,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i128,
        v56: 0_u8,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v63: 0_u8,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_u64,
        v78: 0_i64,
        v79: 0.0_f64,
        v8: 0_u64,
        v80: 0_i8,
        v81: 0_i8,
        v83: 0_i64,
        v85: 0_u8,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_u32,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_u64,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i64,
        v96: 0_i128,
        v97: 0_i64,
        v98: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_e5c270_part0(&mut l, _pc),
            1 => sub_e5c270_part1(&mut l, _pc),
            2 => sub_e5c270_part2(&mut l, _pc),
            3 => sub_e5c270_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

#[cfg(not(target_arch = "wasm32"))]
unsafe fn parse_libc_free(ptr: *mut core::ffi::c_void) {
    extern "C" {
        fn free(ptr: *mut core::ffi::c_void);
    }
    free(ptr);
}

#[cfg(target_arch = "wasm32")]
unsafe fn parse_libc_free(_ptr: *mut core::ffi::c_void) {}

#[inline(never)]
fn parse_panic_bounds_check(index: usize, len: usize, _loc: usize) -> ! {
    panic!("index out of bounds: the len is {len} but the index is {index}");
}

#[cfg(not(target_arch = "wasm32"))]
unsafe fn parse_clone_raw_string(dst_vec: *mut u64, src_ptr: *const u8, len: usize) {
    extern "C" {
        fn malloc(size: usize) -> *mut core::ffi::c_void;
    }
    if len == 0 {
        *dst_vec = 0;
        *dst_vec.add(1) = core::ptr::NonNull::<u8>::dangling().as_ptr() as u64;
        *dst_vec.add(2) = 0;
        return;
    }
    let buf = malloc(len) as *mut u8;
    if buf.is_null() {
        panic!("parse_clone_raw_string allocation failed");
    }
    core::ptr::copy_nonoverlapping(src_ptr, buf, len);
    *dst_vec = len as u64;
    *dst_vec.add(1) = buf as u64;
    *dst_vec.add(2) = len as u64;
}

#[cfg(target_arch = "wasm32")]
unsafe fn parse_clone_raw_string(dst_vec: *mut u64, _src_ptr: *const u8, _len: usize) {
    *dst_vec = 0;
    *dst_vec.add(1) = core::ptr::NonNull::<u8>::dangling().as_ptr() as u64;
    *dst_vec.add(2) = 0;
}

#[cfg(test)]
mod lifted_parse_tests {
    use super::{sub_e34110, sub_e34400, sub_e5b6a0, sub_e5b6f0};

    extern "C" {
        fn calloc(nmemb: usize, size: usize) -> *mut core::ffi::c_void;
    }

    #[test]
    fn test_e5b6f0_frees_string_tags_only() {
        for tag in [42u8, 43u8, 61u8] {
            let buf = unsafe { calloc(1, 16) };
            assert!(!buf.is_null());
            let mut slot = [0usize; 3];
            slot[0] = tag as usize;
            slot[1] = 16; // cap != 0
            slot[2] = buf as usize;
            sub_e5b6f0(slot.as_mut_ptr() as i64);
        }
        // Non-string tag (e.g. 10) must not free even if cap != 0
        let mut non_str = [10usize, 16, 0x1000];
        sub_e5b6f0(non_str.as_mut_ptr() as i64);
    }

    #[test]
    fn test_e34400_drops_recursive_tree_nodes() {
        unsafe {
            // Allocate child array of 2 nodes (each 32 bytes = 4 u64s)
            let children = calloc(2, 32) as *mut i64;
            assert!(!children.is_null());
            // Node 0: leaf sentinel (*v4 == -1)
            *children = -1;
            // Node 1: nested vec with cap=1, ptr=leaf_buf, len=1 (where leaf has -1)
            let leaf_buf = calloc(1, 32) as *mut i64;
            assert!(!leaf_buf.is_null());
            *leaf_buf = -1;
            *children.add(4) = 1; // cap
            *children.add(5) = leaf_buf as i64; // ptr
            *children.add(6) = 1; // len

            let mut root = [2i64, children as i64, 2i64];
            sub_e34400(root.as_mut_ptr() as i64);
        }
    }

    #[test]
    fn test_e34110_clones_unit_bool_and_string_tokens() {
        unsafe {
            // Unit tag 7
            let src_unit = [7u8; 40];
            let mut dst_unit = [0u8; 40];
            assert_eq!(sub_e34110(dst_unit.as_mut_ptr() as i64, src_unit.as_ptr() as i64), 7);
            assert_eq!(dst_unit[0], 7);

            // Tag 41 (bool payload at +1)
            let mut src_bool = [0u8; 40];
            src_bool[0] = 41;
            src_bool[1] = 1;
            let mut dst_bool = [0u8; 40];
            assert_eq!(sub_e34110(dst_bool.as_mut_ptr() as i64, src_bool.as_ptr() as i64), 41);
            assert_eq!(dst_bool[0], 41);
            assert_eq!(dst_bool[1], 1);

            // Tag 42 (string payload: ptr at +16, len at +24) -> cloned via malloc, freed via sub_e5b6f0
            let text = b"krunk";
            let mut src_str = [0u64; 5];
            *(src_str.as_mut_ptr() as *mut u8) = 42;
            src_str[2] = text.as_ptr() as u64;
            src_str[3] = text.len() as u64;
            let mut dst_str = [0u64; 5];
            assert_eq!(sub_e34110(dst_str.as_mut_ptr() as i64, src_str.as_ptr() as i64), 42);
            assert_eq!(*(dst_str.as_ptr() as *const u8), 42);
            assert_eq!(dst_str[1], 5);
            assert_eq!(dst_str[3], 5);
            let cloned_slice = core::slice::from_raw_parts(dst_str[2] as *const u8, dst_str[3] as usize);
            assert_eq!(cloned_slice, b"krunk");
            sub_e5b6f0(dst_str.as_mut_ptr() as i64);
        }
    }

    #[test]
    fn test_e5b6a0_advances_cursor_and_clones_token() {
        let mut tokens = [0u8; 80];
        tokens[0] = 5;
        tokens[40] = 41;
        tokens[41] = 1;
        // Parser cursor layout: [cap, ptr, len, pos]
        let mut parser = [2u64, tokens.as_ptr() as u64, 2, 0];
        let mut out = [0u8; 40];
        assert_eq!(sub_e5b6a0(out.as_mut_ptr() as i64, parser.as_mut_ptr() as i64), 5);
        assert_eq!(out[0], 5);
        assert_eq!(parser[3], 1);
        // At last token (pos == len - 1), pos does not advance past len - 1
        assert_eq!(sub_e5b6a0(out.as_mut_ptr() as i64, parser.as_mut_ptr() as i64), 41);
        assert_eq!(out[0], 41);
        assert_eq!(out[1], 1);
        assert_eq!(parser[3], 1);
    }
}
