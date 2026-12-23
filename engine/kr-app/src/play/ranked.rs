// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/ranked.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x61b6a0 | size=699B | source=crates/kr-app/src/play/ranked.rs:39
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_61b6a0(mut a1: i64, mut a2: i64) -> bool {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i8 = 0_i8;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: bool = false;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61b5f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v31;
                _pc = if ((a1.wrapping_add(64_i64)) != 0_i64) { 1 } else { 4 };
            }
            1 => {
                _pc = if ((a1.wrapping_add(64_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                v4 = (a1.wrapping_add(48_i64));
                v5 = (a1.wrapping_add(56_i64));
                _pc = 13;
            }
            4 => {
                _pc = if (0_i64 != 2_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_1a8e10(&[]);
                _pc = 6;
            }
            6 => {
                _pc = if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || ({ let _ = ({ v8 = 0_i64; (v8 as i64) }); ({ let _ = ({ v7 = _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64]); (v7 as i64) }); ({ let _ = ({ v6 = (__OFSUB__(&[v8, v7]) != 0_i64); (v6 as i64) }); (v8 != v7) }) }) }))) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_1a1370(&[0_i64]);
                _pc = 8;
            }
            8 => {
                v9 = _InterlockedIncrement64(&[0_i64]);
                _pc = if ((((if (v9 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (v6 as i64)) | (if (v9 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = BUG(&[]);
                _pc = 10;
            }
            10 => {
                v10 = 0_i64;
                v11 = 0_i64;
                _pc = if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_1a1100(&[0_i64]);
                _pc = 12;
            }
            12 => {
                let _ = ((a1.wrapping_add(32_i64)), v10);
                let _ = ((a1.wrapping_add(40_i64)), v11);
                v4 = (v10.wrapping_add(((((v11.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64))));
                v5 = v12;
                let _ = ((a1.wrapping_add(48_i64)), v4);
                let _ = ((a1.wrapping_add(56_i64)), v12);
                _pc = 13;
            }
            13 => {
                let _ = ({ let _ = (v28 as i64); ({ let _ = v4; a2 }) });
                v13 = (v28 as i64);
                _pc = if ((v28 as i64) != -2_i64) { 14 } else { 51 };
            }
            14 => {
                v27 = v29;
                v26 = ((v28 as i64) as i128);
                v15 = (a1.wrapping_add(48_i64));
                v16 = (a1.wrapping_add(56_i64));
                _pc = if (v16 != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = (a1.wrapping_add(48_i64));
                _pc = 16;
            }
            16 => {
                _pc = if ((v16.wrapping_add(8_i64)) != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = free(&[v15]);
                _pc = 18;
            }
            18 => {
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(32_i64))]) == 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_19bff20(&[(a1.wrapping_add(32_i64))]);
                _pc = 20;
            }
            20 => {
                let _ = ((0_i64.wrapping_add(3_i64)), (a1.wrapping_add(16_i64)));
                let _ = ((0_i64.wrapping_add(1_i64)), a1);
                v30 = ((v26 as i64) as i128);
                let _ = ((0_i64.wrapping_add(0_i64)), v27);
                v17 = (a1.wrapping_add(24_i64));
                _pc = if (_InterlockedCompareExchange8(&[(v17.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 21 } else { 25 };
            }
            21 => {
                let _ = sub_209230(&[(v17.wrapping_add(16_i64))]);
                v18 = (v17.wrapping_add(24_i64));
                v19 = (v17.wrapping_add(48_i64));
                _pc = if (v19 == -1_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 40;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 29;
            }
            25 => {
                v18 = (v17.wrapping_add(24_i64));
                v19 = (v17.wrapping_add(48_i64));
                _pc = if (v19 == -1_i64) { 26 } else { 28 };
            }
            26 => {
                _pc = 40;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = if (v18 > 0_i64) { 30 } else { 31 };
            }
            30 => {
                let _ = free(&[(v17.wrapping_add(32_i64))]);
                _pc = 31;
            }
            31 => {
                ptr = (v17.wrapping_add(56_i64));
                v20 = (v17.wrapping_add(64_i64));
                _pc = if (v20 != 0_i64) { 32 } else { 37 };
            }
            32 => {
                v21 = (ptr.wrapping_add(1_i64));
                _pc = 33;
            }
            33 => {
                _pc = if ((v21.wrapping_sub(1_i64)) != 0_i64) { 34 } else { 35 };
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v21 = (v21 as i64).wrapping_add(3_i64);
                v20 = (v20 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v20 != 0_i64) { 33 } else { 36 };
            }
            36 => {
                _pc = 37;
            }
            37 => {
                v18 = (v17.wrapping_add(24_i64));
                _pc = if (v19 != 0_i64) { 38 } else { 39 };
            }
            38 => {
                let _ = free(&[ptr]);
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                v22 = ((v30 as i64) as i128);
                v23 = (0_i64 as i128);
                let _ = ((v18.wrapping_add(32_i64)), (0_i64.wrapping_add(2_i64)));
                let _ = ((v18.wrapping_add(16_i64)), (v23 as i64));
                let _ = (v18, (v22 as i64));
                _pc = if ((_InterlockedExchangeAdd8(&[(v17.wrapping_add(16_i64)), 255_i64]) & 2_i64) != 0_i64) { 41 } else { 45 };
            }
            41 => {
                let _ = sub_208fc0(&[(v17.wrapping_add(16_i64))]);
                v14 = (1_i64 as i8);
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(24_i64))]) != 0_i64) { 42 } else { 44 };
            }
            42 => {
                _pc = 52;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                _pc = 49;
            }
            45 => {
                v14 = (1_i64 as i8);
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(24_i64))]) != 0_i64) { 46 } else { 48 };
            }
            46 => {
                _pc = 52;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                let _ = sub_61b5f0(&[(a1.wrapping_add(24_i64))]);
                _pc = 52;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                v14 = (3_i64 as i8);
                _pc = 52;
            }
            52 => {
                let _ = ((a1.wrapping_add(64_i64)), (v14 as i64));
                return ((if (v13 == -2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            }
            53 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    false
}

// evidence=ida-playable | addr=0x8d3b50 | size=369B | source=crates/kr-app/src/play/ranked.rs:81
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8d3b50(mut a1: i64, mut a2: i64) -> bool {
    let mut dest: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v3: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61c5e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61c630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61d4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61d710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a1.wrapping_add(280_i64)) != 0_i64) { 1 } else { 4 };
            }
            1 => {
                _pc = if ((a1.wrapping_add(280_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 5;
            }
            4 => {
                v3 = ((a1.wrapping_add(8_i64)) as i128);
                let _ = ((a1.wrapping_add(56_i64)), (a1.wrapping_add(24_i64)));
                let _ = ((a1.wrapping_add(72_i64)), (a1.wrapping_add(40_i64)));
                let _ = ((a1.wrapping_add(80_i64)), -1_i64);
                let _ = ((a1.wrapping_add(104_i64)), (v3 as i64));
                let _ = ((a1.wrapping_add(272_i64)), 0_i64);
                _pc = 5;
            }
            5 => {
                let _ = sub_61d710(&[v10, (a1.wrapping_add(56_i64)), a2]);
                v4 = (v10.wrapping_add(0_i64));
                _pc = if ((v10.wrapping_add(0_i64)) == -1_i64) { 6 } else { 8 };
            }
            6 => {
                v8 = (3_i64 as i8);
                _pc = 36;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                let _ = memcpy(&[dest, v10, 168_i64]);
                let _ = sub_61d4a0(&[(a1.wrapping_add(56_i64))]);
                v5 = (a1.wrapping_add(48_i64));
                _pc = if (_InterlockedCompareExchange8(&[(v5.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 9 } else { 13 };
            }
            9 => {
                let _ = sub_209230(&[(v5.wrapping_add(16_i64))]);
                v6 = (v5.wrapping_add(24_i64));
                v7 = (v5.wrapping_add(24_i64));
                _pc = if (v7 == -2_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 23;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 17;
            }
            13 => {
                v6 = (v5.wrapping_add(24_i64));
                v7 = (v5.wrapping_add(24_i64));
                _pc = if (v7 == -2_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 23;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = if (v7 == -1_i64) { 18 } else { 21 };
            }
            18 => {
                _pc = if ((v5.wrapping_add(32_i64)) != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = free(&[(v5.wrapping_add(40_i64))]);
                _pc = 20;
            }
            20 => {
                _pc = 22;
            }
            21 => {
                let _ = sub_61c630(&[v6]);
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = memcpy(&[v6, dest, 168_i64]);
                _pc = if ((_InterlockedExchangeAdd8(&[(v5.wrapping_add(16_i64)), 255_i64]) & 2_i64) == 0_i64) { 24 } else { 29 };
            }
            24 => {
                _pc = if (a1 == 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 33;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 31;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = sub_208fc0(&[(v5.wrapping_add(16_i64))]);
                _pc = if (a1 != 0_i64) { 30 } else { 32 };
            }
            30 => {
                _pc = 31;
            }
            31 => {
                let _ = free(&[(a1.wrapping_add(8_i64))]);
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                v8 = (1_i64 as i8);
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(48_i64))]) == 0_i64) { 34 } else { 35 };
            }
            34 => {
                let _ = sub_61c5e0(&[(a1.wrapping_add(48_i64))]);
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                let _ = ((a1.wrapping_add(280_i64)), (v8 as i64));
                return ((if (v4 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            }
            37 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    false
}

// evidence=ida-playable | addr=0x61d5a0 | size=361B | source=crates/kr-app/src/play/ranked.rs:98
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_61d5a0(mut a1: i64, mut a2: i64) -> bool {
    let mut dest: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v3: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61c5e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61c630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61d4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61d710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a1.wrapping_add(256_i64)) != 0_i64) { 1 } else { 4 };
            }
            1 => {
                _pc = if ((a1.wrapping_add(256_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 5;
            }
            4 => {
                v3 = ((a1.wrapping_add(8_i64)) as i128);
                let _ = ((a1.wrapping_add(32_i64)), -1_i64);
                let _ = ((a1.wrapping_add(56_i64)), -1_i64);
                let _ = ((a1.wrapping_add(80_i64)), (v3 as i64));
                let _ = ((a1.wrapping_add(248_i64)), 0_i64);
                _pc = 5;
            }
            5 => {
                let _ = sub_61d710(&[v10, (a1.wrapping_add(32_i64)), a2]);
                v4 = (v10.wrapping_add(0_i64));
                _pc = if ((v10.wrapping_add(0_i64)) == -1_i64) { 6 } else { 8 };
            }
            6 => {
                v8 = (3_i64 as i8);
                _pc = 36;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                let _ = memcpy(&[dest, v10, 168_i64]);
                let _ = sub_61d4a0(&[(a1.wrapping_add(32_i64))]);
                v5 = (a1.wrapping_add(24_i64));
                _pc = if (_InterlockedCompareExchange8(&[(v5.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 9 } else { 13 };
            }
            9 => {
                let _ = sub_209230(&[(v5.wrapping_add(16_i64))]);
                v6 = (v5.wrapping_add(24_i64));
                v7 = (v5.wrapping_add(24_i64));
                _pc = if (v7 == -2_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 23;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 17;
            }
            13 => {
                v6 = (v5.wrapping_add(24_i64));
                v7 = (v5.wrapping_add(24_i64));
                _pc = if (v7 == -2_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 23;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = if (v7 == -1_i64) { 18 } else { 21 };
            }
            18 => {
                _pc = if ((v5.wrapping_add(32_i64)) != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = free(&[(v5.wrapping_add(40_i64))]);
                _pc = 20;
            }
            20 => {
                _pc = 22;
            }
            21 => {
                let _ = sub_61c630(&[v6]);
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = memcpy(&[v6, dest, 168_i64]);
                _pc = if ((_InterlockedExchangeAdd8(&[(v5.wrapping_add(16_i64)), 255_i64]) & 2_i64) == 0_i64) { 24 } else { 29 };
            }
            24 => {
                _pc = if (a1 == 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 33;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 31;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = sub_208fc0(&[(v5.wrapping_add(16_i64))]);
                _pc = if (a1 != 0_i64) { 30 } else { 32 };
            }
            30 => {
                _pc = 31;
            }
            31 => {
                let _ = free(&[(a1.wrapping_add(8_i64))]);
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                v8 = (1_i64 as i8);
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(24_i64))]) == 0_i64) { 34 } else { 35 };
            }
            34 => {
                let _ = sub_61c5e0(&[(a1.wrapping_add(24_i64))]);
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                let _ = ((a1.wrapping_add(256_i64)), (v8 as i64));
                return ((if (v4 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            }
            37 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    false
}
