// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/metrics.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x736800 | size=914B | source=crates/kr-app/src/metrics.rs:181
// attributed_module=kr_app::metrics | attr_crate=kr-app | attr_source=crates/kr-app/src/metrics.rs:181 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_736800(mut a1: i64, mut a2: i64, mut a3: u64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: u64 = 0_u64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: i64 = 0_i64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v5: i64 = 0_i64;
    let mut v7: f64 = 0.0_f64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5bef70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63dc60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a3 as i64) == 0_i64) { 1 } else { 6 };
            }
            1 => {
                result = malloc(&[4_i64]);
                _pc = if (result != 0_i64) { 2 } else { 4 };
            }
            2 => {
                let _ = (result, 1819047278_i64);
                let _ = (a1, 4_i64);
                let _ = ((a1.wrapping_add(1_i64)), result);
                let _ = ((a1.wrapping_add(2_i64)), 4_i64);
                return result;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                let _ = sub_16c973(&[1_i64, 4_i64]);
                _pc = 20;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v4 = ((a3 as i64) as u64);
                v5 = a2;
                _pc = if ((a3 as i64) != 1_i64) { 7 } else { 22 };
            }
            7 => {
                v3 = ((a3 as i64) & 7_i64);
                v17 = a2;
                v18 = ((a3 as i64) as u64);
                _pc = if ((a3 as i64) < 21_i64) { 8 } else { 19 };
            }
            8 => {
                let _ = sub_63dc60(&[v17, (a3 as i64)]);
                v20 = (v4 as i64);
                _pc = if ((v4 as i64) < 8_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 23;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v7 = (((-0.0_f64).to_bits() as i64) as f64);
                v8 = 0_i64;
                _pc = 13;
            }
            13 => {
                v7 = (((v7 as i64).wrapping_add(((v5.wrapping_add((8_i64.wrapping_mul(v8)))).wrapping_add(((v5.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(8_i64)))).wrapping_add(((v5.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(16_i64)))).wrapping_add(((v5.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(24_i64)))).wrapping_add(((v5.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(32_i64)))).wrapping_add(((v5.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(40_i64)))).wrapping_add(((v5.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(48_i64)))).wrapping_add((v5.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(56_i64)))))))))))))))))))) as f64);
                v8 = (v8 as i64).wrapping_add(8_i64);
                _pc = if (((v4 as i64) & 1152921504606846968_i64) != v8) { 13 } else { 14 };
            }
            14 => {
                _pc = if (v3 == 0_i64) { 15 } else { 17 };
            }
            15 => {
                _pc = 27;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 24;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                let _ = sub_5bef70(&[v17, (v18 as i64)]);
                v20 = (v4 as i64);
                _pc = 12;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v20 = 1_i64;
                v3 = 1_i64;
                _pc = 23;
            }
            23 => {
                v7 = (((-0.0_f64).to_bits() as i64) as f64);
                v8 = 0_i64;
                _pc = 24;
            }
            24 => {
                v9 = (v5.wrapping_add((8_i64.wrapping_mul(v8))));
                v10 = 0_i64;
                _pc = 25;
            }
            25 => {
                v7 = (((v7 as i64).wrapping_add((v9.wrapping_add((8_i64.wrapping_mul(0_i64)))))) as f64);
                _pc = if (v3 != v10) { 25 } else { 26 };
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v21 = (({ let _d = (v4 as i64); if _d == 0 { 0_i64 } else { (v7 as i64).wrapping_div(_d) } }) as f64);
                v19 = (((v4 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
                v11 = (sub_1fa1e30(&[(((0.5_f64).to_bits() as i64).wrapping_mul((v19 as i64)))]) as f64);
                v12 = (0_i64 as u64);
                _pc = if ((v11 as i64) >= ((0.0_f64).to_bits() as i64)) { 28 } else { 29 };
            }
            28 => {
                v12 = ((v11 as i64) as u64);
                _pc = 29;
            }
            29 => {
                _pc = if ((v11 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 30 } else { 31 };
            }
            30 => {
                v12 = (-1_i64 as u64);
                _pc = 31;
            }
            31 => {
                _pc = if ((v12 as i64) < (v4 as i64)) { 32 } else { 52 };
            }
            32 => {
                v22 = (v5.wrapping_add((8_i64.wrapping_mul((v12 as i64)))));
                v13 = (sub_1fa1e30(&[(((0.95_f64).to_bits() as i64).wrapping_mul((v19 as i64)))]) as f64);
                v12 = (0_i64 as u64);
                _pc = if ((v13 as i64) >= ((0.0_f64).to_bits() as i64)) { 33 } else { 34 };
            }
            33 => {
                v12 = ((v13 as i64) as u64);
                _pc = 34;
            }
            34 => {
                _pc = if ((v13 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 35 } else { 36 };
            }
            35 => {
                v12 = (-1_i64 as u64);
                _pc = 36;
            }
            36 => {
                _pc = if ((v12 as i64) < (v4 as i64)) { 37 } else { 51 };
            }
            37 => {
                v23 = (v5.wrapping_add((8_i64.wrapping_mul((v12 as i64)))));
                v14 = (sub_1fa1e30(&[(((0.99_f64).to_bits() as i64).wrapping_mul((v19 as i64)))]) as f64);
                v12 = (0_i64 as u64);
                _pc = if ((v14 as i64) >= ((0.0_f64).to_bits() as i64)) { 38 } else { 39 };
            }
            38 => {
                v12 = ((v14 as i64) as u64);
                _pc = 39;
            }
            39 => {
                _pc = if ((v14 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 40 } else { 41 };
            }
            40 => {
                v12 = (-1_i64 as u64);
                _pc = 41;
            }
            41 => {
                _pc = if ((v12 as i64) < (v4 as i64)) { 42 } else { 50 };
            }
            42 => {
                v24 = (v5.wrapping_add((8_i64.wrapping_mul((v12 as i64)))));
                v15 = (sub_1fa1e30(&[(v19 as i64)]) as f64);
                v12 = (0_i64 as u64);
                _pc = if ((v15 as i64) >= ((0.0_f64).to_bits() as i64)) { 43 } else { 44 };
            }
            43 => {
                v12 = ((v15 as i64) as u64);
                _pc = 44;
            }
            44 => {
                _pc = if ((v15 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 45 } else { 46 };
            }
            45 => {
                v12 = (-1_i64 as u64);
                _pc = 46;
            }
            46 => {
                _pc = if ((v12 as i64) < (v4 as i64)) { 47 } else { 49 };
            }
            47 => {
                v25 = (v5.wrapping_add((8_i64.wrapping_mul((v12 as i64)))));
                let _ = ((v26.wrapping_add(0_i64)), v20);
                let _ = ((v26.wrapping_add(1_i64)), 0_i64);
                let _ = ((v26.wrapping_add(2_i64)), (v21 as i64));
                let _ = ((v26.wrapping_add(3_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4_i64)), v22);
                let _ = ((v26.wrapping_add(5_i64)), 0_i64);
                let _ = ((v26.wrapping_add(6_i64)), v23);
                let _ = ((v26.wrapping_add(7_i64)), 0_i64);
                let _ = ((v26.wrapping_add(8_i64)), v24);
                let _ = ((v26.wrapping_add(9_i64)), 0_i64);
                let _ = ((v26.wrapping_add(10_i64)), v25);
                let _ = ((v26.wrapping_add(11_i64)), 0_i64);
                return sub_30d440(&[a1, 0_i64, v26]);
            }
            48 => {
                _pc = 49;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                _pc = 52;
            }
            52 => {
                let _ = sub_172658(&[(v12 as i64), (v4 as i64), 0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x735c70 | size=519B | source=crates/kr-app/src/metrics.rs:242
// attributed_module=kr_app::metrics | attr_crate=kr-app | attr_source=crates/kr-app/src/metrics.rs:242 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_735c70(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: bool = false;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: i128 = 0_i128;
    let mut v28: i64 = 0_i64;
    let mut v29: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: u8 = 0_u8;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i128 = 0_i128;
    let mut v7: u64 = 0_u64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = 1;
            }
            1 => {
                _pc = if ((a1.wrapping_add(6_i64)) != 0_i64) { 2 } else { 35 };
            }
            2 => {
                v7 = ((a1.wrapping_add(5_i64)) as u64);
                v8 = ((a1.wrapping_add(3_i64)) as u64);
                v9 = (a1.wrapping_add(4_i64));
                _pc = if ((v7 as i64) < (v8 as i64)) { 3 } else { 4 };
            }
            3 => {
                v8 = (0_i64 as u64);
                _pc = 4;
            }
            4 => {
                v10 = (((v7 as i64).wrapping_sub((v8 as i64))).wrapping_shl((6_i64 as u32)));
                v11 = (v9.wrapping_add((v10.wrapping_add(24_i64))));
                v12 = (v11.wrapping_add(16_i64));
                _pc = if (v12 == 0_i64) { 5 } else { 7 };
            }
            5 => {
                return;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v13 = (v10.wrapping_add(v9));
                v14 = (v11.wrapping_add(24_i64));
                v15 = ((if (v14 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v16 = ((v13.wrapping_add(32_i64)).wrapping_add(16_i64));
                _pc = if (v16 == 0_i64) { 8 } else { 10 };
            }
            8 => {
                return;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v17 = (a1.wrapping_add(6_i64));
                _pc = if (v17 == 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 17;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v18 = (a1.wrapping_add(5_i64));
                v19 = (a1.wrapping_add(4_i64));
                v20 = 0_i64;
                _pc = if ((v18.wrapping_add(1_i64)) >= (a1.wrapping_add(3_i64))) { 14 } else { 15 };
            }
            14 => {
                v20 = (a1.wrapping_add(3_i64));
                _pc = 15;
            }
            15 => {
                let _ = ((a1.wrapping_add(5_i64)), ((v18.wrapping_sub(v20)).wrapping_add(1_i64)));
                let _ = ((a1.wrapping_add(6_i64)), (v17.wrapping_sub(1_i64)));
                v14 = (v18.wrapping_shl((6_i64 as u32)));
                v21 = (v19.wrapping_add(v14));
                _pc = if (v21 == -1_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_172730(&[0_i64, 5_i64, 0_i64, v14, a5, a6]);
                _pc = 18;
            }
            18 => {
                v22 = (v14.wrapping_add(v19));
                v23 = (v22.wrapping_add(8_i64));
                v24 = (v22.wrapping_add(24_i64));
                v25 = (v22.wrapping_add(32_i64));
                v26 = ((a1.wrapping_add(9_i64)) as u64);
                _pc = if ((v26 as i64) >= 200000_i64) { 19 } else { 22 };
            }
            19 => {
                _pc = if (v21 != 0_i64) { 20 } else { 21 };
            }
            20 => {
                v30 = (v22.wrapping_add(32_i64));
                v31 = (v22.wrapping_add(24_i64));
                let _ = free(&[v23]);
                v24 = v31;
                v25 = v30;
                _pc = 21;
            }
            21 => {
                _pc = 25;
            }
            22 => {
                a6 = (v22.wrapping_add(16_i64));
                v27 = ((v22.wrapping_add(40_i64)) as i128);
                a5 = (v22.wrapping_add(56_i64));
                _pc = if ((v26 as i64) == (a1.wrapping_add(7_i64))) { 23 } else { 24 };
            }
            23 => {
                v37 = (v22.wrapping_add(8_i64));
                v36 = (v22.wrapping_add(32_i64));
                v35 = (v22.wrapping_add(24_i64));
                v33 = ((v22.wrapping_add(56_i64)) as u8);
                v34 = (v22.wrapping_add(16_i64));
                v38 = ((v22.wrapping_add(40_i64)) as i128);
                let _ = sub_18c310(&[(a1.wrapping_add(7_i64))]);
                v27 = ((v38 as i64) as i128);
                a6 = v34;
                a5 = (v33 as i64);
                v24 = v35;
                v25 = v36;
                v23 = v37;
                _pc = 24;
            }
            24 => {
                v28 = (a1.wrapping_add(8_i64));
                v29 = (((v26 as i64).wrapping_shl((6_i64 as u32))) as u64);
                let _ = ((v28.wrapping_add((v29 as i64))), v21);
                let _ = ((v28.wrapping_add(((v29 as i64).wrapping_add(8_i64)))), v23);
                let _ = ((v28.wrapping_add(((v29 as i64).wrapping_add(16_i64)))), a6);
                let _ = ((v28.wrapping_add(((v29 as i64).wrapping_add(24_i64)))), (v27 as i64));
                let _ = ((v28.wrapping_add(((v29 as i64).wrapping_add(40_i64)))), v12);
                let _ = ((v28.wrapping_add(((v29 as i64).wrapping_add(48_i64)))), v16);
                let _ = ((v28.wrapping_add(((v29 as i64).wrapping_add(56_i64)))), (v15 as i64));
                let _ = ((v28.wrapping_add(((v29 as i64).wrapping_add(57_i64)))), a5);
                let _ = ((a1.wrapping_add(9_i64)), ((v26 as i64).wrapping_add(1_i64)));
                _pc = 25;
            }
            25 => {
                _pc = if (_InterlockedDecrement64(&[v24]) != 0_i64) { 26 } else { 30 };
            }
            26 => {
                _pc = if (_InterlockedDecrement64(&[v25]) == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 32;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 34;
            }
            30 => {
                v32 = v25;
                let _ = sub_1cf6440(&[v24]);
                v25 = v32;
                _pc = if (_InterlockedDecrement64(&[v32]) == 0_i64) { 31 } else { 33 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                let _ = sub_1cf6440(&[v25]);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 1;
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x735e80 | source=crates/kr-app/src/metrics.rs:? | blocks=76 | chunks=2
#[allow(dead_code)]
struct Locals735E80 {
    a1: i64,
    a2: i64,
    a3: f64,
    a4: f64,
    v10: i64,
    v100: i64,
    v101: i64,
    v11: i64,
    v12: f64,
    v13: f64,
    v14: f64,
    v15: i64,
    v16: i64,
    v17: f64,
    v18: i64,
    v19: bool,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: f64,
    v27: f64,
    v28: f64,
    v29: i64,
    v30: f64,
    v31: i64,
    v32: f64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: f64,
    v38: i64,
    v39: f64,
    v4: i64,
    v40: i128,
    v41: f64,
    v42: i64,
    v43: f64,
    v44: f64,
    v45: f64,
    v46: f64,
    v47: f64,
    v48: i64,
    v49: f64,
    v5: i64,
    v50: i64,
    v51: f64,
    v52: f64,
    v53: f64,
    v54: f64,
    v55: f64,
    v56: i64,
    v57: f64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: u64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: u64,
    v84: i64,
    v85: i64,
    v86: u64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: i64,
    v92: f64,
    v93: f64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/2 | addr=0x735e80 | source=crates/kr-app/src/metrics.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_735e80_part0(l: &mut Locals735E80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_22c210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v91 = l.a1;
            l.v59 = 0_i64;
            l.v60 = 0_i64;
            l.v61 = 0_i64;
            l.v62 = 0_i64;
            l.v63 = 0_i64;
            l.v64 = 0_i64;
            l.v65 = 0_i64;
            l.v66 = 0_i64;
            l.v67 = 0_i64;
            l.v71 = 0_i64;
            l.v72 = 8_i64;
            l.v73 = 0_i64;
            l.v74 = 0_i64;
            l.v75 = 8_i64;
            l.v76 = (0_i64 as u64);
            l.v68 = 0_i64;
            l.v69 = 0_i64;
            l.v70 = 0_i64;
            l.v77 = 0_i64;
            l.v78 = 0_i64;
            l.v79 = 0_i64;
            l.v83 = (0_i64 as u64);
            l.v84 = 0_i64;
            l.v85 = 0_i64;
            l.v4 = (l.a2.wrapping_add(72_i64));
            return Some(if (l.v4 != 0_i64) { 1 } else { 44 });
        }
        1 => {
            l.v5 = (l.a2.wrapping_add(64_i64));
            l.v6 = (l.v5.wrapping_add((l.v4.wrapping_shl((6_i64 as u32)))));
            l.v7 = 8_i64;
            l.v8 = 0_i64;
            l.v82 = 8_i64;
            l.v9 = (0_i64 as u64);
            l.v10 = 0_i64;
            l.v80 = 0_i64;
            l.v49 = ((l.a4 as i64) as f64);
            l.v55 = ((l.a3 as i64) as f64);
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 43 });
        }
        3 => {
            l.v11 = l.v5;
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 12 });
        }
        5 => {
            l.v5 = (l.v11.wrapping_add(64_i64));
            l.v12 = ((l.v11.wrapping_add(24_i64)) as f64);
            return Some(if (((l.v12 as i64) >= (l.a3 as i64)) && ((l.a4 as i64) >= (l.v12 as i64))) { 6 } else { 8 });
        }
        6 => {
            return Some(12);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v11 = (l.v11 as i64).wrapping_add(64_i64);
            return Some(if (l.v5 == l.v6) { 9 } else { 11 });
        }
        9 => {
            return Some(45);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(4);
        }
        12 => {
            l.v87 = l.v6;
            l.v83 = (((l.v9 as i64).wrapping_add(1_i64)) as u64);
            l.v13 = ((l.v11.wrapping_add(32_i64)) as f64);
            return Some(if ((l.v9 as i64) == l.v74) { 13 } else { 14 });
        }
        13 => {
            l.v34 = l.a2;
            l.v45 = ((l.v12 as i64) as f64);
            l.v57 = ((l.v11.wrapping_add(32_i64)) as f64);
            let _ = sub_22c210(&[l.v74]);
            l.v13 = ((l.v57 as i64) as f64);
            l.v12 = ((l.v45 as i64) as f64);
            l.a3 = ((l.v55 as i64) as f64);
            l.a4 = ((l.v49 as i64) as f64);
            l.a2 = l.v34;
            l.v82 = l.v75;
            return Some(14);
        }
        14 => {
            let _ = ((l.v82.wrapping_add((8_i64.wrapping_mul((l.v9 as i64))))), ((l.v13 as i64).wrapping_sub((l.v12 as i64))));
            l.v86 = (((l.v9 as i64).wrapping_add(1_i64)) as u64);
            l.v76 = (((l.v9 as i64).wrapping_add(1_i64)) as u64);
            l.v14 = (((l.v11.wrapping_add(48_i64)).wrapping_sub((l.v11.wrapping_add(24_i64)))) as f64);
            l.v15 = l.v79;
            return Some(if (l.v79 == l.v77) { 15 } else { 16 });
        }
        15 => {
            l.v35 = l.a2;
            l.v46 = (((l.v11.wrapping_add(48_i64)).wrapping_sub((l.v11.wrapping_add(24_i64)))) as f64);
            let _ = sub_22c210(&[l.v77]);
            l.v14 = ((l.v46 as i64) as f64);
            l.a3 = ((l.v55 as i64) as f64);
            l.a4 = ((l.v49 as i64) as f64);
            l.a2 = l.v35;
            return Some(16);
        }
        16 => {
            l.v88 = l.v78;
            let _ = ((l.v78.wrapping_add(l.v15)), (l.v14 as i64));
            l.v16 = (l.v15.wrapping_add(1_i64));
            l.v79 = l.v16;
            return Some(if ((l.v11.wrapping_add(56_i64)) != 0_i64) { 17 } else { 20 });
        }
        17 => {
            l.v84 = 0_i64;
            l.v17 = (((l.v11.wrapping_add(40_i64)).wrapping_sub((l.v11.wrapping_add(24_i64)))) as f64);
            l.v18 = l.v73;
            return Some(if (l.v73 == l.v71) { 18 } else { 19 });
        }
        18 => {
            l.v36 = l.a2;
            l.v47 = (((l.v11.wrapping_add(40_i64)).wrapping_sub((l.v11.wrapping_add(24_i64)))) as f64);
            let _ = sub_22c210(&[l.v71]);
            l.v17 = ((l.v47 as i64) as f64);
            l.a3 = ((l.v55 as i64) as f64);
            l.a4 = ((l.v49 as i64) as f64);
            l.a2 = l.v36;
            return Some(19);
        }
        19 => {
            let _ = ((l.v72.wrapping_add((8_i64.wrapping_mul(l.v18)))), (l.v17 as i64));
            l.v73 = (l.v18.wrapping_add(1_i64));
            return Some(20);
        }
        20 => {
            l.v19 = ((if ((l.v11.wrapping_add(57_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v90 = l.a2;
            l.v89 = l.v16;
            return Some(if ((l.v19 as i64) != 0_i64) { 21 } else { 35 });
        }
        21 => {
            l.v81 = l.v10;
            l.v20 = (l.v11.wrapping_add(16_i64));
            return Some(if (l.v20 != 0_i64) { 22 } else { 34 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v21 = (l.v11.wrapping_add(8_i64));
            l.v22 = (8_i64.wrapping_mul(l.v20));
            l.v23 = l.v59;
            l.v24 = l.v61;
            l.v25 = 0_i64;
            l.v56 = l.v22;
            l.v58 = l.v21;
            return Some(24);
        }
        24 => {
            l.v26 = ((l.v21.wrapping_add(l.v25)) as f64);
            l.v27 = ((l.v11.wrapping_add(24_i64)) as f64);
            return Some(if (l.v24 == l.v23) { 25 } else { 26 });
        }
        25 => {
            l.v42 = (l.v21.wrapping_add(l.v25));
            l.v52 = ((l.v11.wrapping_add(24_i64)) as f64);
            let _ = sub_22c210(&[l.v59]);
            l.v27 = ((l.v52 as i64) as f64);
            l.v26 = (l.v42 as f64);
            l.v21 = l.v58;
            l.v22 = l.v56;
            l.a3 = ((l.v55 as i64) as f64);
            l.a4 = ((l.v49 as i64) as f64);
            l.v23 = l.v59;
            return Some(26);
        }
        26 => {
            let _ = ((l.v60.wrapping_add(0_i64)), ((l.v27 as i64).wrapping_sub((l.v26 as i64))));
            l.v61 = l.v24;
            l.v28 = ((l.v11.wrapping_add(32_i64)) as f64);
            l.v29 = l.v64;
            return Some(if (l.v64 == l.v62) { 27 } else { 28 });
        }
        27 => {
            l.v43 = ((l.v26 as i64) as f64);
            l.v53 = ((l.v11.wrapping_add(32_i64)) as f64);
            let _ = sub_22c210(&[l.v62]);
            l.v28 = ((l.v53 as i64) as f64);
            l.v26 = ((l.v43 as i64) as f64);
            l.v21 = l.v58;
            l.v22 = l.v56;
            l.a3 = ((l.v55 as i64) as f64);
            l.a4 = ((l.v49 as i64) as f64);
            return Some(28);
        }
        28 => {
            let _ = ((l.v63.wrapping_add(l.v29)), ((l.v28 as i64).wrapping_sub((l.v26 as i64))));
            l.v64 = (l.v29.wrapping_add(1_i64));
            l.v30 = ((l.v11.wrapping_add(40_i64)) as f64);
            l.v31 = l.v67;
            return Some(if (l.v67 == l.v65) { 29 } else { 30 });
        }
        29 => {
            l.v44 = ((l.v26 as i64) as f64);
            l.v54 = ((l.v11.wrapping_add(40_i64)) as f64);
            let _ = sub_22c210(&[l.v65]);
            l.v30 = ((l.v54 as i64) as f64);
            l.v26 = ((l.v44 as i64) as f64);
            l.v21 = l.v58;
            l.v22 = l.v56;
            l.a3 = ((l.v55 as i64) as f64);
            l.a4 = ((l.v49 as i64) as f64);
            return Some(30);
        }
        30 => {
            let _ = ((l.v66.wrapping_add(l.v31)), ((l.v30 as i64).wrapping_sub((l.v26 as i64))));
            l.v67 = (l.v31.wrapping_add(1_i64));
            l.v32 = ((l.v11.wrapping_add(48_i64)) as f64);
            l.v33 = l.v70;
            return Some(if (l.v70 == l.v68) { 31 } else { 32 });
        }
        31 => {
            l.v41 = ((l.v26 as i64) as f64);
            l.v51 = ((l.v11.wrapping_add(48_i64)) as f64);
            let _ = sub_22c210(&[l.v68]);
            l.v32 = ((l.v51 as i64) as f64);
            l.v26 = ((l.v41 as i64) as f64);
            l.v21 = l.v58;
            l.v22 = l.v56;
            l.a3 = ((l.v55 as i64) as f64);
            l.a4 = ((l.v49 as i64) as f64);
            return Some(32);
        }
        32 => {
            let _ = ((l.v69.wrapping_add(l.v33)), ((l.v32 as i64).wrapping_sub((l.v26 as i64))));
            l.v70 = (l.v33.wrapping_add(1_i64));
            l.v25 = (l.v25 as i64).wrapping_add(8_i64);
            return Some(if (l.v22 != l.v25) { 24 } else { 33 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(39);
        }
        35 => {
            l.v81 = (l.v10.wrapping_add(1_i64));
            l.v85 = (l.v10.wrapping_add(1_i64));
            l.v20 = (l.v11.wrapping_add(16_i64));
            return Some(if (l.v20 != 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(23);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v6 = l.v87;
            l.a2 = l.v90;
            l.v8 = l.v89;
            l.v7 = l.v88;
            l.v10 = l.v81;
            l.v9 = ((l.v86 as i64) as u64);
            return Some(if (l.v5 == l.v87) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x735e80 | source=crates/kr-app/src/metrics.rs:? | blocks=40..76
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_735e80_part1(l: &mut Locals735E80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_736800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(45);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(2);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v7 = 8_i64;
            l.v8 = 0_i64;
            l.v9 = (0_i64 as u64);
            return Some(45);
        }
        45 => {
            l.v37 = (((l.a4 as i64).wrapping_sub((l.a3 as i64))) as f64);
            l.v92 = ((l.v37 as i64) as f64);
            l.v38 = (l.a2.wrapping_add(80_i64));
            l.v39 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v37 as i64) > ((0.0_f64).to_bits() as i64)) { 46 } else { 47 });
        }
        46 => {
            l.v40 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v9 as i64), 0_i64]), 0_i64]) as i128);
            l.v39 = ((((_mm_unpackhi_pd(&[(l.v40 as i64), (l.v40 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v40 as i64).wrapping_add(0_i64)))).wrapping_mul(({ let _d = (l.v37 as i64); if _d == 0 { 0_i64 } else { ((1000.0_f64).to_bits() as i64).wrapping_div(_d) } }))) as f64);
            return Some(47);
        }
        47 => {
            l.v93 = ((l.v39 as i64) as f64);
            let _ = sub_736800(&[l.v94, l.v60, l.v61]);
            let _ = sub_736800(&[l.v95, l.v63, l.v64]);
            let _ = sub_736800(&[l.v97, l.v69, l.v70]);
            let _ = sub_736800(&[l.v98, l.v66, l.v67]);
            let _ = sub_736800(&[l.v99, l.v7, l.v8]);
            l.v48 = l.v72;
            let _ = sub_736800(&[l.v100, l.v72, l.v73]);
            l.v50 = l.v75;
            let _ = sub_736800(&[l.v101, l.v75, (l.v76 as i64)]);
            let _ = ((l.v96.wrapping_add(0_i64)), l.v38);
            let _ = ((l.v96.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(2_i64)), (l.v92 as i64));
            let _ = ((l.v96.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(4_i64)), (l.v83 as i64));
            let _ = ((l.v96.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(6_i64)), l.v84);
            let _ = ((l.v96.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(8_i64)), l.v85);
            let _ = ((l.v96.wrapping_add(9_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(10_i64)), (l.v93 as i64));
            let _ = ((l.v96.wrapping_add(11_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(12_i64)), l.v94);
            let _ = ((l.v96.wrapping_add(13_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(14_i64)), l.v95);
            let _ = ((l.v96.wrapping_add(15_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(16_i64)), l.v97);
            let _ = ((l.v96.wrapping_add(17_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(18_i64)), l.v98);
            let _ = ((l.v96.wrapping_add(19_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(20_i64)), l.v99);
            let _ = ((l.v96.wrapping_add(21_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(22_i64)), l.v100);
            let _ = ((l.v96.wrapping_add(23_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(24_i64)), l.v101);
            let _ = ((l.v96.wrapping_add(25_i64)), 0_i64);
            let _ = sub_30d440(&[l.v91, 0_i64, l.v96]);
            return Some(if ((l.v101.wrapping_add(0_i64)) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = free(&[(l.v101.wrapping_add(1_i64))]);
            return Some(49);
        }
        49 => {
            return Some(if ((l.v100.wrapping_add(0_i64)) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = free(&[(l.v100.wrapping_add(1_i64))]);
            return Some(51);
        }
        51 => {
            return Some(if ((l.v99.wrapping_add(0_i64)) != 0_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = free(&[(l.v99.wrapping_add(1_i64))]);
            return Some(53);
        }
        53 => {
            return Some(if ((l.v98.wrapping_add(0_i64)) != 0_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = free(&[(l.v98.wrapping_add(1_i64))]);
            return Some(55);
        }
        55 => {
            return Some(if ((l.v97.wrapping_add(0_i64)) != 0_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = free(&[(l.v97.wrapping_add(1_i64))]);
            return Some(57);
        }
        57 => {
            return Some(if ((l.v95.wrapping_add(0_i64)) != 0_i64) { 58 } else { 59 });
        }
        58 => {
            let _ = free(&[(l.v95.wrapping_add(1_i64))]);
            return Some(59);
        }
        59 => {
            return Some(if ((l.v94.wrapping_add(0_i64)) != 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = free(&[(l.v94.wrapping_add(1_i64))]);
            return Some(61);
        }
        61 => {
            return Some(if (l.v77 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = free(&[l.v78]);
            return Some(63);
        }
        63 => {
            return Some(if (l.v68 != 0_i64) { 64 } else { 65 });
        }
        64 => {
            let _ = free(&[l.v69]);
            return Some(65);
        }
        65 => {
            return Some(if (l.v74 != 0_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = free(&[l.v50]);
            return Some(67);
        }
        67 => {
            return Some(if (l.v71 != 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = free(&[l.v48]);
            return Some(69);
        }
        69 => {
            return Some(if (l.v65 != 0_i64) { 70 } else { 71 });
        }
        70 => {
            let _ = free(&[l.v66]);
            return Some(71);
        }
        71 => {
            return Some(if (l.v62 != 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = free(&[l.v63]);
            return Some(73);
        }
        73 => {
            return Some(if (l.v59 != 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = free(&[l.v60]);
            return Some(75);
        }
        75 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x735e80 | size=2418B | source=crates/kr-app/src/metrics.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_735e80(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64) {
    let mut l = Locals735E80 {
        a1,
        a2,
        a3,
        a4,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v11: 0_i64,
        v12: 0.0_f64,
        v13: 0.0_f64,
        v14: 0.0_f64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0.0_f64,
        v18: 0_i64,
        v19: false,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0.0_f64,
        v27: 0.0_f64,
        v28: 0.0_f64,
        v29: 0_i64,
        v30: 0.0_f64,
        v31: 0_i64,
        v32: 0.0_f64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0.0_f64,
        v38: 0_i64,
        v39: 0.0_f64,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0.0_f64,
        v42: 0_i64,
        v43: 0.0_f64,
        v44: 0.0_f64,
        v45: 0.0_f64,
        v46: 0.0_f64,
        v47: 0.0_f64,
        v48: 0_i64,
        v49: 0.0_f64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0_i64,
        v57: 0.0_f64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_u64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0.0_f64,
        v93: 0.0_f64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_735e80_part0(&mut l, _pc),
            1 => sub_735e80_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
