// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/api/actions.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xec7df4 | size=564B | source=crates/kr-net/src/api/actions.rs:37
// attributed_module=kr_net::api::actions | attr_crate=kr-net | attr_source=crates/kr-net/src/api/actions.rs:37 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ec7df4(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i8 = 0_i8;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i8 = 0_i8;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i8 = 0_i8;
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_162a2e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b3f4f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4d320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4d3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ed20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec7de1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec805d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v16;
                _pc = if ((a2.wrapping_add(2088_i64)) != 0_i64) { 1 } else { 4 };
            }
            1 => {
                _pc = if ((a2.wrapping_add(2088_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 8;
            }
            4 => {
                v6 = sub_b4d320(&[]);
                v8 = v7;
                v9 = ((v6.wrapping_add(((((v7.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))) as i8);
                let _ = sub_162a2e2(&[v6, v8]);
                _pc = if ((v9 as i64) == 0_i64) { 5 } else { 7 };
            }
            5 => {
                v12 = (6_i64 as i8);
                v13 = 0_i64;
                _pc = 23;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = (a2, sub_b4ed20(&[]));
                let _ = ((a2.wrapping_add(8_i64)), a2);
                let _ = ((a2.wrapping_add(16_i64)), 0_i64);
                let _ = ((a2.wrapping_add(24_i64)), 14_i64);
                let _ = ((a2.wrapping_add(2080_i64)), 0_i64);
                _pc = 8;
            }
            8 => {
                let _ = sub_ec805d(&[v21, (a2.wrapping_add(8_i64)), a3]);
                v10 = v21;
                _pc = if (v21 != -2_i64) { 9 } else { 25 };
            }
            9 => {
                v12 = ((v22 as i64) as i8);
                let _ = qmemcpy(&[v14, v23, 0_i64]);
                v18 = ((v24 as i64) as i128);
                let _ = sub_ec7de1(&[(a2.wrapping_add(8_i64))]);
                _pc = if (v10 == -1_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = qmemcpy(&[v20, v14, 0_i64]);
                let _ = sub_cd2c1e(&[a2]);
                _pc = 22;
            }
            11 => {
                v17 = ((v18 as i64) as i128);
                let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), v14, 31_i64]);
                v15 = v10;
                let _ = ((0_i64.wrapping_add(0_i64)), (v12 as i64));
                let _ = sub_cd2c1e(&[a2]);
                _pc = if (WORD4(&[(v18 as i64)]) != 200_i64) { 12 } else { 17 };
            }
            12 => {
                _pc = if (WORD4(&[(v18 as i64)]) == 404_i64) { 13 } else { 14 };
            }
            13 => {
                v13 = 0_i64;
                v12 = (7_i64 as i8);
                _pc = 15;
            }
            14 => {
                let _ = sub_b3f4f0(&[(v19 as i64)]);
                v13 = 1_i64;
                v12 = ((v19 as i64) as i8);
                _pc = 15;
            }
            15 => {
                _pc = 19;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_b4d3d0(&[v25, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                v12 = ((v25.wrapping_add(8_i64)) as i8);
                let _ = qmemcpy(&[v20, v26, 0_i64]);
                _pc = if (v25 != 1_i64) { 18 } else { 21 };
            }
            18 => {
                v13 = 0_i64;
                _pc = 19;
            }
            19 => {
                let _ = sub_cd2e37(&[v15]);
                _pc = 23;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = sub_cd2e37(&[v15]);
                _pc = 22;
            }
            22 => {
                v13 = 1_i64;
                _pc = 23;
            }
            23 => {
                let _ = (a1, v13);
                let _ = ((a1.wrapping_add(8_i64)), (v12 as i64));
                let _ = qmemcpy(&[(a1.wrapping_add(9_i64)), v20, 31_i64]);
                result = (1_i64 as i8);
                _pc = 26;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = (a1, 2_i64);
                result = (3_i64 as i8);
                _pc = 26;
            }
            26 => {
                let _ = ((a2.wrapping_add(2088_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            27 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-playable | addr=0xce9774 | size=639B | source=crates/kr-net/src/api/actions.rs:58
// attributed_module=kr_net::api::actions | attr_crate=kr-net | attr_source=crates/kr-net/src/api/actions.rs:58 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ce9774(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4d3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ed20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fe50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce1406 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb974c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a2.wrapping_add(2064_i64)) != 0_i64) { 1 } else { 4 };
            }
            1 => {
                _pc = if ((a2.wrapping_add(2064_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 5;
            }
            4 => {
                v6 = a2;
                v7 = (a2.wrapping_add(1_i64));
                let _ = ((a2.wrapping_add(1_i64)), sub_b4ed20(&[]));
                let _ = sub_eb974c(&[v27, v6]);
                let _ = memset(&[(v27.wrapping_add(24_i64)), 8_i64, 24_i64]);
                let _ = qmemcpy(&[(a2.wrapping_add(2_i64)), v27, 48_i64]);
                let _ = ((a2.wrapping_add(8_i64)), v7);
                let _ = ((a2.wrapping_add(9_i64)), 0_i64);
                let _ = ((a2.wrapping_add(10_i64)), 14_i64);
                let _ = ((a2.wrapping_add(2056_i64)), 0_i64);
                _pc = 5;
            }
            5 => {
                let _ = sub_cd3bfe(&[v23, (a2.wrapping_add(2_i64)), a3]);
                v8 = (v23.wrapping_add(0_i64));
                _pc = if ((v23.wrapping_add(0_i64)) != -2_i64) { 6 } else { 21 };
            }
            6 => {
                v10 = (v23.wrapping_add(1_i64));
                v13 = ((v24 as i64) as i128);
                v14 = v25;
                v15 = ((v26 as i64) as i128);
                let _ = sub_cd2c41(&[(a2.wrapping_add(2_i64))]);
                _pc = if (v8 == -1_i64) { 7 } else { 8 };
            }
            7 => {
                v12 = v14;
                v11 = ((v13 as i64) as i128);
                let _ = sub_cd2c1e(&[(a2.wrapping_add(1_i64))]);
                _pc = 19;
            }
            8 => {
                v19 = ((v15 as i64) as i128);
                v17 = ((v13 as i64) as i128);
                v18 = v14;
                let _ = ((v16.wrapping_add(0_i64)), v8);
                let _ = ((v16.wrapping_add(1_i64)), v10);
                let _ = sub_cd2c1e(&[(a2.wrapping_add(1_i64))]);
                _pc = if (WORD4(&[(v15 as i64)]) == 200_i64) { 9 } else { 12 };
            }
            9 => {
                v12 = v14;
                v11 = ((v13 as i64) as i128);
                v20 = ((v15 as i64) as i128);
                _pc = 10;
            }
            10 => {
                let _ = (a1, v8);
                let _ = ((a1.wrapping_add(8_i64)), v10);
                let _ = ((a1.wrapping_add(16_i64)), (v11 as i64));
                let _ = ((a1.wrapping_add(32_i64)), v12);
                let _ = ((a1.wrapping_add(40_i64)), (v20 as i64));
                result = (1_i64 as i8);
                _pc = 22;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = sub_b4d3d0(&[v21, v10, (v17 as i64)]);
                _pc = if ((v21.wrapping_add(0_i64)) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_cd54fd(&[(v11 as i64), 0_i64, 16_i64]);
                let _ = sub_ce1406(&[v21]);
                _pc = 18;
            }
            14 => {
                _pc = if ((v22.wrapping_add(0_i64)) != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = sub_b4fe50(&[(v11 as i64), v22]);
                _pc = 17;
            }
            16 => {
                let _ = sub_cd54fd(&[(v11 as i64), 0_i64, 16_i64]);
                _pc = 17;
            }
            17 => {
                let _ = sub_cd6a26(&[v22]);
                _pc = 18;
            }
            18 => {
                let _ = sub_cd2e37(&[v16]);
                v10 = 1_i64;
                _pc = 19;
            }
            19 => {
                v8 = -1_i64;
                _pc = 10;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = (a1, -2_i64);
                result = (3_i64 as i8);
                _pc = 22;
            }
            22 => {
                let _ = ((a2.wrapping_add(2064_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            23 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-playable | addr=0x8b4b70 | size=657B | source=crates/kr-net/src/api/actions.rs:70
// attributed_module=kr_net::api::actions | attr_crate=kr-net | attr_source=crates/kr-net/src/api/actions.rs:70 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8b4b70(mut a1: i64, mut a2: i64) -> bool {
    let mut ptr: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v6: i64 = 0_i64;
    let mut v7: i8 = 0_i8;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7115e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_711b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_756910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8b4e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b3f1a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ed20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
                let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
                _pc = if ((a1.wrapping_add(4152_i64)) != 0_i64) { 1 } else { 9 };
            }
            1 => {
                _pc = if ((a1.wrapping_add(4152_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                v4 = (a1.wrapping_add(2088_i64));
                v5 = ((a1.wrapping_add(4144_i64)) as i32);
                _pc = if ((a1.wrapping_add(4144_i64)) != 0_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 13;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = ((a1.wrapping_add(2088_i64)), sub_b4ed20(&[]));
                let _ = ((a1.wrapping_add(2096_i64)), -1_i64);
                let _ = ((a1.wrapping_add(2120_i64)), 0_i64);
                let _ = ((a1.wrapping_add(2136_i64)), 144680345676153346_i64);
                let _ = ((a1.wrapping_add(2144_i64)), v4);
                let _ = ((a1.wrapping_add(2152_i64)), 0_i64);
                let _ = ((a1.wrapping_add(2160_i64)), 21_i64);
                let _ = ((a1.wrapping_add(4136_i64)), 0_i64);
                _pc = 16;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = memcpy(&[(a1.wrapping_add(2088_i64)), (a1.wrapping_add(16_i64)), 2064_i64]);
                v4 = (a1.wrapping_add(2088_i64));
                v5 = ((a1.wrapping_add(4144_i64)) as i32);
                _pc = if ((a1.wrapping_add(4144_i64)) == 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 7;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if ((v5 as i64) != 3_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                let _ = sub_711b70(&[(v15 as i64), (a1.wrapping_add(2096_i64)), a2]);
                v6 = (v15 as i64);
                _pc = if ((v15 as i64) == -2_i64) { 17 } else { 19 };
            }
            17 => {
                let _ = ((a1.wrapping_add(4144_i64)), 3_i64);
                v7 = (3_i64 as i8);
                _pc = 44;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if ((a1.wrapping_add(4136_i64)) == 3_i64) { 20 } else { 24 };
            }
            20 => {
                let _ = sub_7115e0(&[(a1.wrapping_add(2168_i64))]);
                _pc = if (_InterlockedDecrement64(&[v4]) != 0_i64) { 21 } else { 23 };
            }
            21 => {
                _pc = 35;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 34;
            }
            24 => {
                _pc = if ((a1.wrapping_add(4136_i64)) == 0_i64) { 25 } else { 30 };
            }
            25 => {
                _pc = if (((a1.wrapping_add(2120_i64)) >= 11_i64) && ((a1.wrapping_add(2136_i64)) != 0_i64)) { 26 } else { 27 };
            }
            26 => {
                let _ = free(&[(a1.wrapping_add(2128_i64))]);
                _pc = 27;
            }
            27 => {
                _pc = if ((a1.wrapping_add(2096_i64)) > 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[(a1.wrapping_add(2104_i64))]);
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                _pc = if (_InterlockedDecrement64(&[v4]) != 0_i64) { 31 } else { 33 };
            }
            31 => {
                _pc = 35;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                let _ = sub_b3f1a0(&[v4]);
                _pc = 35;
            }
            35 => {
                let _ = ((a1.wrapping_add(4144_i64)), 1_i64);
                v22 = v18;
                v21 = ((v17 as i64) as i128);
                v20 = ((v16 as i64) as i128);
                v19 = ((v15 as i64) as i128);
                v8 = (a1.wrapping_add(2080_i64));
                v9 = malloc(&[56_i64]);
                _pc = if (v9 == 0_i64) { 36 } else { 37 };
            }
            36 => {
                let _ = sub_16c986(&[8_i64, 56_i64]);
                _pc = 37;
            }
            37 => {
                let _ = ((v9.wrapping_add(6_i64)), v22);
                v10 = ((v19 as i64) as i128);
                v11 = ((v20 as i64) as i128);
                let _ = ((v9.wrapping_add(2_i64)), (v21 as i64));
                let _ = ((v9.wrapping_add(1_i64)), (v11 as i64));
                let _ = (v9, (v10 as i64));
                let _ = ((v15 as i64), v8);
                let _ = (((v15 as i64).wrapping_add(1_i64)), v9);
                let _ = ((v16 as i64), 0_i64);
                let _ = sub_8b4e10(&[v23, a1, (a1.wrapping_add(8_i64)), (v15 as i64)]);
                v12 = ptr;
                _pc = if (ptr != 0_i64) { 38 } else { 43 };
            }
            38 => {
                let _ = (0_i64, v25);
                _pc = if (v25 != 0_i64) { 39 } else { 40 };
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 41 } else { 42 };
            }
            41 => {
                let _ = free(&[v12]);
                _pc = 42;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                let _ = sub_756910(&[a1, (a1.wrapping_add(8_i64))]);
                v7 = (1_i64 as i8);
                _pc = 44;
            }
            44 => {
                let _ = ((a1.wrapping_add(4152_i64)), (v7 as i64));
                return ((if (v6 == -2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            }
            45 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    false
}

// split-locals | addr=0xce815a | source=crates/kr-net/src/api/actions.rs:85 | blocks=74 | chunks=2
#[allow(dead_code)]
struct LocalsCE815A {
    a1: i64,
    a2: i64,
    v1: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i8,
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
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: bool,
    v49: i64,
    v5: bool,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i64,
    v57: i64,
    v58: i128,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i128,
    v62: i128,
    v63: i64,
    v64: i64,
    v65: i128,
    v66: i64,
    v67: i128,
    v68: i128,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i128,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i128,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v9: i8,
    _ret: i64,
}

// split-helper 1/2 | addr=0xce815a | source=crates/kr-net/src/api/actions.rs:85 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ce815a_part0(l: &mut LocalsCE815A, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = 0_i64;
            l.v2 = l.a2;
            return Some(match 0_i64 {
                _ => 8, /* unrecovered default arm at 0xce815a */
            });
        }
        1 => {
            return Some(9);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(11);
        }
        4 => {
            return Some(5);
        }
        5 => {
            panic!("runtime panic");
            return Some(9);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v4 = 0_i64;
            // __asm_rep_movsb_memcpy((char *)v4, (char *)(a1 + 16), (int64_t)&g282);
            l.v6 = 0_i64;
            l.v7 = 0_i64;
            l.v2 = (l.v6.wrapping_add(l.v4));
            return Some(11);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v8 = 0_i64;
            l.v9 = (0_i64 as i8);
            return Some(if ((l.v9 as i64) == 0_i64) { 12 } else { 14 });
        }
        12 => {
            l.v10 = 0_i64;
            l.v12 = 0_i64;
            return Some(34);
        }
        13 => {
            return Some(33);
        }
        14 => {
            return Some(if ((l.v9 as i64) != 3_i64) { 15 } else { 17 });
        }
        15 => {
            panic!("runtime panic");
            panic!("runtime panic");
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v29 = 0_i64;
            l.v30 = l.v29;
            l.v31 = (0_i64 as i8);
            l.v32 = 0_i64;
            return Some(if ((l.v31 as i64) == 0_i64) { 18 } else { 20 });
        }
        18 => {
            l.v13 = l.v30;
            l.v23 = l.v32;
            l.v16 = 0_i64;
            l.v18 = 0_i64;
            return Some(36);
        }
        19 => {
            return Some(32);
        }
        20 => {
            return Some(if ((l.v31 as i64) != 3_i64) { 21 } else { 23 });
        }
        21 => {
            panic!("runtime panic");
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v33 = 0_i64;
            l.v34 = 0_i64;
            return Some(match 0_i64 {
                _ => 31, /* unrecovered default arm at 0xce815a */
            });
        }
        24 => {
            l.v26 = l.v30;
            l.v21 = l.v34;
            l.v24 = l.v32;
            l.v17 = 0_i64;
            l.v19 = 0_i64;
            l.v14 = l.v33;
            return Some(38);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v11 = 0_i64;
            l.v27 = l.v30;
            l.v22 = l.v34;
            l.v25 = l.v32;
            l.v20 = l.v34;
            l.v15 = l.v33;
            return Some(40);
        }
        27 => {
            return Some(28);
        }
        28 => {
            panic!("runtime panic");
            l.v10 = l.v30;
            l.v12 = l.v32;
            return Some(34);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v35 = 0_i64;
            l.v36 = 0_i64;
            // *(int64_t *)v12 = v35;
            // *(int64_t *)(a1 + (int64_t)&g290) = v36;
            // *v10 = 0;
            l.v13 = l.v10;
            l.v23 = l.v12;
            l.v16 = l.v35;
            l.v18 = l.v36;
            return Some(36);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v37 = 0_i64;
            // *(int64_t *)v37 = v16;
            // *(int64_t *)(a1 + (int64_t)&g297) = v18;
            l.v38 = 0_i64;
            // *(char *)v38 = 0;
            l.v26 = l.v13;
            l.v21 = l.v37;
            l.v24 = l.v23;
            l.v17 = l.v16;
            l.v19 = l.v18;
            l.v14 = l.v38;
            return Some(38);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v39 = 0_i64;
            // *(int64_t *)v39 = v17;
            // *(int64_t *)(a1 + (int64_t)&g299) = v19;
            l.v40 = 0_i64;
            // *(int64_t *)v40 = function_b4ed20();
            l.v41 = l.v39;
            // function_cd549c((int64_t *)&v42, &g79, (int64_t *)&v41);
            // __asm_movups(*(int128_t *)(a1 + (int64_t)&g301), __asm_movups_96(0));
            l.v43 = 0_i64;
            l.v44 = 0_i64;
            l.v45 = 0_i64;
            // *(int64_t *)v45 = v40;
            // *(int64_t *)(a1 + (int64_t)&g305) = v43;
            // *(int64_t *)(a1 + (int64_t)"q\f") = v44;
            // *(char *)(a1 + (int64_t)&g17) = 0;
            l.v11 = l.v45;
            l.v27 = l.v26;
            l.v22 = l.v21;
            l.v25 = l.v24;
            l.v20 = l.v44;
            l.v15 = l.v14;
            return Some(40);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xce815a | source=crates/kr-net/src/api/actions.rs:85 | blocks=40..74
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ce815a_part1(l: &mut LocalsCE815A, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v46 = 0_i64;
            // function_cdd740(v46, v11, a2);
            l.v47 = (l.v42 as i64);
            return Some(if (l.v47 != -2_i64) { 41 } else { 51 });
        }
        41 => {
            l.v51 = (0_i64 as i128);
            l.v52 = (0_i64 as i128);
            l.v53 = (0_i64 as i128);
            l.v54 = (0_i64 as i128);
            l.v55 = (0_i64 as i128);
            l.v56 = 0_i64;
            // function_cdd495(v11);
            return Some(if (l.v47 == -1_i64) { 42 } else { 44 });
        }
        42 => {
            l.v58 = (0_i64 as i128);
            // __asm_movups(v50, __asm_movaps(v54));
            // __asm_movups(0, v58);
            l.v57 = 1_i64;
            l.v59 = 0_i64;
            l.v60 = 0_i64;
            // function_3f795d(v59, v60, a2, v20);
            // function_cd2c1e(*(int64_t *)(a1 + (int64_t)&g300));
            // *(char *)(a1 + (int64_t)&g18) = 1;
            l.v48 = (0_i64 != 0_i64);
            return Some(54);
        }
        43 => {
            return Some(50);
        }
        44 => {
            // __asm_movups(v50, __asm_movaps((int128_t)v56));
            l.v61 = (0_i64 as i128);
            l.v62 = (0_i64 as i128);
            // __asm_movups(v50, v61);
            // __asm_movups(v50, v62);
            l.v49 = l.v47;
            l.v63 = 0_i64;
            l.v64 = 0_i64;
            // function_3f795d(v63, v64, a2, v20);
            // function_cd2c1e(*(int64_t *)(a1 + (int64_t)&g300));
            // function_b4f3e0((int128_t *)&v57, &v49);
            // function_cd2e37(&v49);
            // *(char *)(a1 + (int64_t)&g18) = 1;
            return Some(if (l.v57 != 2_i64) { 45 } else { 47 });
        }
        45 => {
            l.v48 = (0_i64 != 0_i64);
            return Some(54);
        }
        46 => {
            return Some(49);
        }
        47 => {
            // *v27 = 3;
            return Some(68);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(53);
        }
        51 => {
            // *(char *)v15 = 3;
            // *v27 = 3;
            return Some(68);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v65 = (0_i64 as i128);
            l.v66 = 0_i64;
            l.v67 = (0_i64 as i128);
            l.v68 = ((l.v67 as i64) as i128);
            // function_ce812c(v22);
            return Some(if ((l.v48 as i64) != 0_i64) { 55 } else { 65 });
        }
        55 => {
            l.v73 = 0_i64;
            // function_b19020(v46, &v68);
            // function_cd6a26(v73, v73, a2, v20);
            return Some(if ((l.v42 as i64) != 2_i64) { 56 } else { 62 });
        }
        56 => {
            // __asm_rep_movsb_memcpy((char *)&v72, (char *)&v42, 328);
            // *v27 = 1;
            l.v70 = 0_i64;
            l.v69 = l.v72;
            return Some(if (l.v72 == -1_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(68);
        }
        58 => {
            return Some(61);
        }
        59 => {
            return Some(72);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(64);
        }
        62 => {
            l.v49 = (l.v50 as i64);
            // function_cdd7c8(&v74, &v49);
            // function_cd7b0d(&v49);
            l.v71 = (2_i64 as i128);
            return Some(70);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(67);
        }
        65 => {
            l.v75 = (0_i64 as i128);
            // __asm_movups(v50, __asm_movaps((int128_t)v66));
            // __asm_movups(0, v75);
            return Some(70);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            // *v8 = 3;
            // *v1 = 3;
            l._ret = 0_i64;
            return None;
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v72 = 2_i64;
            // *v27 = 1;
            l.v70 = l.v20;
            l.v69 = 2_i64;
            return Some(72);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v76 = 0_i64;
            // function_ce8119(v25);
            l.v77 = 0_i64;
            // function_3f795d(*(int64_t *)v76, v77, a2, v70);
            // *v8 = 1;
            // function_ce80ed(v76);
            l.v78 = 0_i64;
            // *(int64_t *)v78 = v69;
            l.v79 = (l.v78.wrapping_add(8_i64));
            // __asm_rep_movsb_memcpy((char *)v79, (char *)&v71, 320);
            l.v42 = (0_i64 as i128);
            l.v80 = (l.a1.wrapping_add(8_i64));
            // function_eaa6d3(&v49, v79 + (v5 ? -320 : 320), *v80, v46);
            l.v81 = (l.v50 as i64);
            // function_d15f72(v81, v3);
            // function_ea95bb(v81, *v80);
            // *v1 = (char)(int64_t)&v82;
            l._ret = 0_i64;
            return None;
        }
        73 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xce815a | size=1260B | source=crates/kr-net/src/api/actions.rs:85
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_ce815a(a1: i64, a2: i64) -> i64 {
    let mut l = LocalsCE815A {
        a1,
        a2,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i8,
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
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: false,
        v49: 0_i64,
        v5: false,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i128,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v9: 0_i8,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_ce815a_part0(&mut l, _pc),
            1 => sub_ce815a_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xec995c | size=1321B | source=crates/kr-net/src/api/actions.rs:85
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_ec995c(a1: i64, a2: i64) -> i64 {
    let mut v1: i64 = 0_i64;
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
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i128 = 0_i128;
    let mut v36: i64 = 0_i64;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v4: i8 = 0_i8;
    let mut v40: i64 = 0_i64;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i128 = 0_i128;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i128 = 0_i128;
    let mut v63: i128 = 0_i128;
    let mut v64: i128 = 0_i128;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = 0_i64;
                _pc = match 0_i64 {
                    _ => 8, /* unrecovered default arm at 0xec995c */
                };
            }
            1 => {
                // __asm_rep_movsb_memcpy((char *)(a1 + (int64_t)&g361), (char *)(a1 + 16), (int64_t)&g358);
                v2 = 0_i64;
                _pc = 9;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                _pc = 9;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                panic!("runtime panic");
                // __asm_rep_movsb_memcpy((char *)(a1 + (int64_t)&g361), (char *)(a1 + 16), (int64_t)&g358);
                v2 = 0_i64;
                _pc = 9;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v3 = 0_i64;
                v4 = (0_i64 as i8);
                _pc = if ((v4 as i64) == 0_i64) { 10 } else { 12 };
            }
            10 => {
                v6 = 0_i64;
                v7 = 0_i64;
                _pc = 25;
            }
            11 => {
                _pc = 24;
            }
            12 => {
                _pc = if ((v4 as i64) != 3_i64) { 13 } else { 15 };
            }
            13 => {
                panic!("runtime panic");
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v17 = 0_i64;
                v18 = 0_i64;
                _pc = match 0_i64 {
                    _ => 23, /* unrecovered default arm at 0xec995c */
                };
            }
            16 => {
                v11 = 0_i64;
                v12 = 0_i64;
                v15 = 0_i64;
                v16 = 0_i64;
                v14 = 0_i64;
                v10 = 0_i64;
                v8 = v18;
                _pc = 27;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v5 = 0_i64;
                v13 = v2;
                v9 = v18;
                _pc = 38;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                panic!("runtime panic");
                v6 = v17;
                v7 = v18;
                _pc = 25;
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
                _pc = 25;
            }
            25 => {
                v19 = 0_i64;
                v20 = 0_i64;
                v21 = 0_i64;
                v22 = 0_i64;
                v23 = 0_i64;
                v24 = 0_i64;
                // *(int64_t *)v7 = v19;
                // *(int64_t *)(a1 + (int64_t)&g372) = v20;
                // *(int64_t *)(a1 + (int64_t)&g373) = v21;
                // *(int64_t *)(a1 + (int64_t)&g374) = v22;
                // *(int64_t *)(a1 + (int64_t)&g375) = v23;
                // *(int64_t *)(a1 + (int64_t)&g376) = v24;
                // *v6 = 0;
                v11 = v19;
                v12 = v20;
                v15 = v21;
                v16 = v22;
                v14 = v23;
                v10 = v24;
                v8 = v7;
                _pc = 27;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v25 = 0_i64;
                // *v25 = v11;
                v26 = 0_i64;
                // *v26 = v12;
                v27 = 0_i64;
                // *v27 = v15;
                v28 = 0_i64;
                // *v28 = v16;
                v29 = 0_i64;
                // *v29 = v14;
                v30 = 0_i64;
                // *v30 = v10;
                v31 = 0_i64;
                v32 = 0_i64;
                // *(int64_t *)v32 = v31;
                v33 = (0_i64 as i128);
                // function_ea90c1(&v34, "namebitstypebodyAUTHDATAipv4ipv6dir=UnixIbusarg0argsDictAuthDatafromTaskFileNoneSomeDBusPingZBustcp:Ipv4Ipv6UnitBo...
                // function_eba294((int64_t *)&v35, (int64_t *)*v25, *v26);
                _pc = if ((v35 as i64) == -1_i64) { 28 } else { 30 };
            }
            28 => {
                panic!("runtime panic");
                panic!("runtime panic");
            }
            29 => {
                _pc = 30;
            }
            30 => {
                v37 = (0_i64 as i128);
                v39 = (0_i64 as i128);
                v40 = 0_i64;
                // __asm_movaps(v39);
                v36 = 0_i64;
                // function_eadb57((int64_t *)&v35, (int64_t *)&v33, &v34, v40);
                // function_cd7806((int64_t *)&v35);
                // function_ea90c1(&v34, (char *)&g188, 6);
                // function_eba294((int64_t *)&v35, (int64_t *)*v27, *v28);
                _pc = if ((v35 as i64) == -1_i64) { 31 } else { 33 };
            }
            31 => {
                panic!("runtime panic");
                panic!("runtime panic");
            }
            32 => {
                _pc = 33;
            }
            33 => {
                v41 = (0_i64 as i128);
                // __asm_movaps(__asm_movups(v38));
                v36 = 0_i64;
                // function_eadb57((int64_t *)&v35, (int64_t *)&v33, &v34, v40);
                // function_cd7806((int64_t *)&v35);
                // function_ea90c1(&v34, (char *)&g77, 4);
                // function_eba294((int64_t *)&v35, (int64_t *)*v29, *v30);
                _pc = if ((v35 as i64) == -1_i64) { 34 } else { 36 };
            }
            34 => {
                panic!("runtime panic");
                panic!("runtime panic");
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v42 = (0_i64 as i128);
                // __asm_movaps(__asm_movups(v38));
                v36 = 0_i64;
                // function_eadb57((int64_t *)&v35, (int64_t *)&v33, &v34, v40);
                // function_cd7806((int64_t *)&v35);
                v43 = (0_i64 as i128);
                v35 = (0_i64 as i128);
                // *(int64_t *)(a1 + (int64_t)&g387) = 0;
                // __asm_movups_92(*(int128_t *)(a1 + (int64_t)&g385), v43);
                // *(char *)(a1 + (int64_t)&g384) = 5;
                // function_eb974c((int64_t *)&v44);
                // __asm_movups_92(v38, __asm_movaps_98(g66));
                v45 = (0_i64 as i128);
                v46 = 0_i64;
                // __asm_movups_92(*(int128_t *)v46, v45);
                // *(int64_t *)(a1 + (int64_t)&g392) = 0x202020202020202;
                // __asm_movups_92(*(int128_t *)(a1 + (int64_t)"H\r"), __asm_movups(v38));
                // *(int64_t *)(a1 + (int64_t)&g393) = v32;
                // *(int64_t *)(a1 + (int64_t)&g394) = (int64_t)&g169;
                // *(int64_t *)(a1 + (int64_t)&g395) = 11;
                // *(char *)(a1 + (int64_t)&g22) = 0;
                v5 = v46;
                v13 = v40;
                v9 = v8;
                _pc = 38;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                v48 = 0_i64;
                _pc = if ((v47 as i64) != -2_i64) { 39 } else { 43 };
            }
            39 => {
                // function_ea9a89(v5);
                // function_cd6a26((int64_t *)(a1 + (int64_t)&g384), v5, a2, v13);
                // function_cd2c1e(*(int64_t *)(a1 + (int64_t)&g383));
                // *(char *)(a1 + (int64_t)&g23) = 1;
                // function_ec992f(v9);
                v50 = 0_i64;
                v51 = 0_i64;
                // function_3f795d(v50, v51, a2, v13);
                v52 = 0_i64;
                v53 = 0_i64;
                // function_3f795d(v52, v53, a2, v13);
                v54 = 0_i64;
                // function_3f795d(v54, *(int64_t *)(a1 + (int64_t)"q\f"), a2, v13);
                v55 = (v47 as i64);
                // *v3 = 1;
                v49 = v55;
                _pc = if (v55 != -2_i64) { 40 } else { 42 };
            }
            40 => {
                v56 = (0_i64 as i128);
                v57 = (0_i64 as i128);
                v58 = 0_i64;
                v59 = 0_i64;
                v60 = 0_i64;
                // function_ec98e9();
                v61 = 0_i64;
                v62 = (0_i64 as i128);
                v63 = (0_i64 as i128);
                v64 = (0_i64 as i128);
                // __asm_movups_92(*(int128_t *)v61, v62);
                // __asm_movups_92(*(int128_t *)(v61 + 16), v63);
                // field: EntrypointRequest::payload_arg (u64 @ +32) | __asm_movups_92(*(int128_t *)(v61 + 32), v64);
                v47 = (0_i64 as i128);
                v65 = (a1.wrapping_add(8_i64));
                // function_eaa6d3((int64_t *)&v44, 8, *v65, (int64_t *)&v47);
                v66 = (v38 as i64);
                // function_d15f72((int128_t)v66, (int64_t)v38);
                // function_ea95bb(v66, *v65);
                // *v1 = 1;
                return 0_i64;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                _pc = 44;
            }
            43 => {
                // *(char *)(a1 + (int64_t)&g23) = 3;
                // *v3 = 3;
                v49 = 0_i64;
                _pc = 44;
            }
            44 => {
                // *v1 = 3;
                return 0_i64;
            }
            45 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xce1c4c | size=877B | source=crates/kr-net/src/api/actions.rs:97
// attributed_module=kr_net::api::actions | attr_crate=kr-net | attr_source=crates/kr-net/src/api/actions.rs:97 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ce1c4c(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: f64 = 0.0_f64;
    let mut v22: i64 = 0_i64;
    let mut v23: i8 = 0_i8;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i64 = 0_i64;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ed20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ffa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce1fb9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce1fd5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce2028 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce203b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = a3;
                _pc = if ((a2.wrapping_add(2120_i64)) != 0_i64) { 1 } else { 5 };
            }
            1 => {
                _pc = if ((a2.wrapping_add(2120_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 21;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v6 = a2;
                v7 = (a2.wrapping_add(1_i64));
                v8 = (a2.wrapping_add(2_i64));
                v9 = (a2.wrapping_add(3_i64));
                let _ = ((a2.wrapping_add(4_i64)), sub_b4ed20(&[]));
                let _ = ((a2.wrapping_add(5_i64)), v6);
                let _ = ((a2.wrapping_add(6_i64)), v7);
                let _ = ((a2.wrapping_add(7_i64)), v8);
                v30 = v9;
                let _ = ((a2.wrapping_add(8_i64)), v9);
                v10 = malloc(&[128_i64]);
                _pc = if (v10 == 0_i64) { 6 } else { 8 };
            }
            6 => {
                v20 = (sub_16c973(&[1_i64, 128_i64]) as f64);
                return (sub_ce1fb9(&[(v20 as i64)]) as i8);
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v26 = 128_i64;
                v27 = (v10 as i128);
                v38 = v26;
                let _ = sub_ce1fd5(&[(v23 as i64), v38, ((if (v8 != 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(((if (v6 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))), v26]);
                _pc = if ((v23 as i64) == 2_i64) { 9 } else { 12 };
            }
            9 => {
                v11 = v25;
                _pc = 10;
            }
            10 => {
                v3 = a3;
                v13 = (a2.wrapping_add(4_i64));
                let _ = sub_3f795d(&[v26, (v27 as i64)]);
                _pc = 19;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = (((((v22.wrapping_add(0_i64)) as u64) >> 32) as i64), (v24.wrapping_add(3_i64)));
                let _ = ((v22.wrapping_add(1_i64)), v24);
                let _ = ((((v22.wrapping_add(0_i64)) as u8) as i64), (v23 as i64));
                let _ = ((v22.wrapping_add(1_i64)), v25);
                _pc = if (((v6 != 0_i64) && (({ v12 = sub_ce2028(&[v22, 0_i64, 6_i64, v6, v7]); (v12 as i64) }) != 0_i64)) || ((v8 != 0_i64) && (({ v12 = sub_ce2028(&[v22, 0_i64, 13_i64, v8, v30]); (v12 as i64) }) != 0_i64))) { 13 } else { 15 };
            }
            13 => {
                v11 = v12;
                _pc = 10;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                let _ = sub_ce203b(&[v22]);
                v15 = v26;
                v11 = (v27 as i64);
                v3 = a3;
                _pc = if (v26 != -1_i64) { 16 } else { 18 };
            }
            16 => {
                v31 = ((v27 as i64) as i128);
                v13 = (a2.wrapping_add(4_i64));
                _pc = 20;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v13 = (a2.wrapping_add(4_i64));
                _pc = 19;
            }
            19 => {
                let _ = ((v27 as i64), v11);
                v26 = -1_i64;
                let _ = sub_ce1fb9(&[(v14 as i64)]);
                v15 = -1_i64;
                _pc = 20;
            }
            20 => {
                v32 = (0_i64 as i128);
                v33 = 144680345676153346_i64;
                let _ = ((a2.wrapping_add(9_i64)), v15);
                v16 = ((v32 as i64) as i128);
                let _ = ((a2.wrapping_add(5_i64)), (v31 as i64));
                let _ = ((a2.wrapping_add(6_i64)), (v16 as i64));
                let _ = ((a2.wrapping_add(14_i64)), v33);
                let _ = ((a2.wrapping_add(15_i64)), v13);
                let _ = ((a2.wrapping_add(16_i64)), 0_i64);
                let _ = ((a2.wrapping_add(17_i64)), 15_i64);
                let _ = ((a2.wrapping_add(2112_i64)), 0_i64);
                _pc = 21;
            }
            21 => {
                let _ = sub_cd3bfe(&[v26, (a2.wrapping_add(9_i64)), v3]);
                v17 = v26;
                _pc = if (v26 == -2_i64) { 22 } else { 23 };
            }
            22 => {
                let _ = (a1, 2_i64);
                result = (3_i64 as i8);
                _pc = 27;
            }
            23 => {
                v35 = ((v28 as i64) as i128);
                v34 = ((v27 as i64) as i128);
                v37 = ((v29 as i64) as i128);
                let _ = sub_cd2c41(&[(a2.wrapping_add(9_i64))]);
                _pc = if (v17 == -1_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = ((v36.wrapping_add(24_i64)), (v35 as i64));
                let _ = ((v36.wrapping_add(8_i64)), (v34 as i64));
                let _ = (v36, 1_i64);
                let _ = sub_cd2c1e(&[(a2.wrapping_add(4_i64))]);
                _pc = 26;
            }
            25 => {
                let _ = ((v39.wrapping_add(5_i64)), (v37 as i64));
                let _ = ((v39.wrapping_add(1_i64)), (v34 as i64));
                let _ = ((v39.wrapping_add(3_i64)), (v35 as i64));
                let _ = ((v39.wrapping_add(0_i64)), v17);
                let _ = sub_cd2c1e(&[(a2.wrapping_add(4_i64))]);
                let _ = sub_b4ffa0(&[v36, v39]);
                let _ = sub_cd2e37(&[v39]);
                _pc = 26;
            }
            26 => {
                let _ = ((a1.wrapping_add(32_i64)), (v36.wrapping_add(32_i64)));
                v19 = (v36 as i128);
                let _ = ((a1.wrapping_add(16_i64)), (v36.wrapping_add(16_i64)));
                let _ = (a1, (v19 as i64));
                result = (1_i64 as i8);
                _pc = 27;
            }
            27 => {
                let _ = ((a2.wrapping_add(2120_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            28 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-playable | addr=0xcdd4a8 | size=591B | source=crates/kr-net/src/api/actions.rs:139
// attributed_module=kr_net::api::actions | attr_crate=kr-net | attr_source=crates/kr-net/src/api/actions.rs:135 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cdd4a8(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b127f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ed20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ffa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7b0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdd475 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdd495 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdd740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdd7c8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v13;
                // __m256i v14;
                // __m256i v19;
                // __m256i v21;
                _pc = if ((a2.wrapping_add(2096_i64)) == 0_i64) { 1 } else { 4 };
            }
            1 => {
                v6 = (a2.wrapping_add(2088_i64));
                let _ = ((a2.wrapping_add(2088_i64)), 0_i64);
                _pc = 2;
            }
            2 => {
                let _ = (a2, sub_b4ed20(&[]));
                let _ = ((a2.wrapping_add(8_i64)), a2);
                let _ = ((a2.wrapping_add(16_i64)), 0_i64);
                let _ = ((a2.wrapping_add(24_i64)), 20_i64);
                let _ = ((a2.wrapping_add(2080_i64)), 0_i64);
                _pc = 12;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if ((a2.wrapping_add(2096_i64)) != 3_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 6;
            }
            6 => {
                v6 = (a2.wrapping_add(2088_i64));
                _pc = if ((a2.wrapping_add(2088_i64)) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 2;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((a2.wrapping_add(2088_i64)) != 3_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = sub_cdd740(&[v15, (a2.wrapping_add(8_i64)), a3]);
                v7 = v15;
                _pc = if (v15 == -2_i64) { 13 } else { 16 };
            }
            13 => {
                let _ = (v6, 3_i64);
                _pc = 14;
            }
            14 => {
                let _ = (a1, -2_i64);
                result = (3_i64 as i8);
                _pc = 29;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                let _ = (0_i64, (v15.wrapping_add(8_i64)));
                v17 = ((v16 as i64) as i128);
                let _ = sub_cdd495(&[(a2.wrapping_add(8_i64))]);
                _pc = if (v7 == -1_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = (0_i64, 0_i64);
                v18 = 1_i64;
                let _ = sub_cd2c1e(&[a2]);
                let _ = ((a2.wrapping_add(2088_i64)), 1_i64);
                v8 = 1_i64;
                _pc = 22;
            }
            18 => {
                v22 = ((v17 as i64) as i128);
                let _ = (0_i64, 0_i64);
                v20 = v7;
                let _ = sub_cd2c1e(&[a2]);
                let _ = sub_b4ffa0(&[v18, v20]);
                let _ = sub_cd2e37(&[v20]);
                v8 = v18;
                let _ = ((a2.wrapping_add(2088_i64)), 1_i64);
                _pc = if (v8 == 2_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 14;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                let _ = sub_cdd475(&[a2]);
                _pc = if (v8 == 1_i64) { 23 } else { 24 };
            }
            23 => {
                let _ = (0_i64, 0_i64);
                _pc = 28;
            }
            24 => {
                let _ = sub_b127f0(&[v15, 0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                _pc = if (v15 == -1_i64) { 25 } else { 26 };
            }
            25 => {
                v20 = (v15.wrapping_add(8_i64));
                let _ = sub_cdd7c8(&[(0_i64.wrapping_add(1_i64)), v20]);
                let _ = sub_cd7b0d(&[v20]);
                v12 = 2_i64;
                _pc = 27;
            }
            26 => {
                let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), v15, 24_i64]);
                v12 = -1_i64;
                _pc = 27;
            }
            27 => {
                let _ = ((0_i64.wrapping_add(0_i64)), v12);
                _pc = 28;
            }
            28 => {
                v11 = (0_i64.wrapping_add(1_i64));
                v10 = (0_i64.wrapping_add(0_i64));
                let _ = ((a1.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
                let _ = (a1, __PAIR128__(&[v11, v10]));
                result = (1_i64 as i8);
                _pc = 29;
            }
            29 => {
                let _ = ((a2.wrapping_add(2096_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            30 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}
