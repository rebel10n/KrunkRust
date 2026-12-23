// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-audio/src/binaural.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x9b3d20 | size=1073B | source=crates/kr-audio/src/binaural.rs:172
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9b3d20(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: u64 = 0_u64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: f32 = 0.0_f32;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: u64 = 0_u64;
    let mut v24: u64 = 0_u64;
    let mut v25: u64 = 0_u64;
    let mut v26: u64 = 0_u64;
    let mut v27: i128 = 0_i128;
    let mut v28: u64 = 0_u64;
    let mut v29: u64 = 0_u64;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: f32 = 0.0_f32;
    let mut v32: u64 = 0_u64;
    let mut v33: i128 = 0_i128;
    let mut v34: u64 = 0_u64;
    let mut v35: u64 = 0_u64;
    let mut v36: u64 = 0_u64;
    let mut v37: i128 = 0_i128;
    let mut v38: u64 = 0_u64;
    let mut v39: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: u64 = 0_u64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i128 = 0_i128;
    let mut v46: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v5: u64 = 0_u64;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i128 = 0_i128;
    let mut v53: i128 = 0_i128;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa2410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a3 != 0_i64) { 1 } else { 39 };
            }
            1 => {
                v3 = a2;
                v44 = (a2.wrapping_add((8_i64.wrapping_mul(a3))));
                v4 = (a1.wrapping_add(8_i64));
                v5 = ((a1.wrapping_add(16_i64)) as u64);
                v6 = ((a1.wrapping_add(40_i64)) as u64);
                v7 = (a1.wrapping_add(32_i64));
                v8 = ((a1.wrapping_add(132_i64)) as i128);
                v9 = (1065353216_i64 as i128);
                let _ = (((v9 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((v8 as i64).wrapping_add(0_i64)))));
                v49 = ((a1.wrapping_add(120_i64)) as i128);
                v53 = ((a1.wrapping_add(64_i64)) as i128);
                v10 = ((a1.wrapping_add(56_i64)) as i128);
                v11 = ((a1.wrapping_add(48_i64)) as u64);
                v12 = ((a1.wrapping_add(88_i64)) as i128);
                v13 = ((a1.wrapping_add(72_i64)) as i128);
                v14 = ((a1.wrapping_add(104_i64)) as i128);
                v15 = ((a1.wrapping_add(112_i64)) as i128);
                v16 = (_mm_unpacklo_ps(&[_mm_shuffle_ps(&[(v13 as i64), (v13 as i64), 255_i64]), (v14 as i64)]) as i128);
                v17 = (_mm_shuffle_ps(&[_mm_shuffle_ps(&[(v14 as i64), (v12 as i64), 1_i64]), (v12 as i64), 226_i64]) as i128);
                v51 = (_mm_shuffle_ps(&[(v9 as i64), (v9 as i64), 0_i64]) as i128);
                v47 = (_mm_shuffle_ps(&[_mm_shuffle_ps(&[(v12 as i64), (v13 as i64), 1_i64]), (v13 as i64), 226_i64]) as i128);
                v52 = (_mm_shuffle_ps(&[(v8 as i64), (v8 as i64), 0_i64]) as i128);
                v46 = (_mm_shuffle_ps(&[_mm_shuffle_ps(&[(v12 as i64), (v13 as i64), 18_i64]), (v13 as i64), 226_i64]) as i128);
                v48 = (_mm_shuffle_ps(&[_mm_shuffle_ps(&[(v12 as i64), (v13 as i64), 35_i64]), (v13 as i64), 226_i64]) as i128);
                v50 = (_mm_shuffle_ps(&[(a1.wrapping_add(136_i64)), (a1.wrapping_add(136_i64)), 0_i64]) as i128);
                v43 = v7;
                _pc = 2;
            }
            2 => {
                v18 = (((v3.wrapping_add((v3.wrapping_add(4_i64)))).wrapping_mul(((0.5_f64).to_bits() as i64))) as f32);
                v19 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_sub_ps(&[(v53 as i64), (v10 as i64)]), 0_i64]), (v10 as i64)]) as i128);
                _pc = if ((v11 as i64) >= (v5 as i64)) { 3 } else { 5 };
            }
            3 => {
                _pc = 7;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v55 = ((v15 as i64) as i128);
                v56 = ((v17 as i64) as i128);
                v57 = ((v16 as i64) as i128);
                let _ = ((v4.wrapping_add((4_i64.wrapping_mul((v11 as i64))))), (v18 as i64));
                _pc = if ((v11 as i64) >= (v6 as i64)) { 6 } else { 8 };
            }
            6 => {
                v5 = ((v6 as i64) as u64);
                _pc = 7;
            }
            7 => {
                let _ = ((a1.wrapping_add(56_i64)), ((v19 as i64).wrapping_add(0_i64)));
                let _ = ((a1.wrapping_add(60_i64)), (_mm_shuffle_ps(&[(v19 as i64), (v19 as i64), 85_i64]).wrapping_add(0_i64)));
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                v20 = v4;
                let _ = ((v7.wrapping_add((4_i64.wrapping_mul((v11 as i64))))), (v18 as i64));
                v45 = ((v19 as i64) as i128);
                let _ = ((v21 as i64), 0_i64);
                v54 = ((v21 as i64) as i128);
                let _ = sub_1fa2410(&[({ let _ = (0_i64, [(v45 as i64), (v45 as i64), 85_i64]); 0_i64 })]);
                v23 = (((v54 as i64).wrapping_add(0_i64)) as u64);
                _pc = if (((v54 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 9 } else { 10 };
            }
            9 => {
                v23 = (0_i64 as u64);
                _pc = 10;
            }
            10 => {
                _pc = if (((v54 as i64).wrapping_add(0_i64)) > ((1.8446743e19_f64).to_bits() as i64)) { 11 } else { 12 };
            }
            11 => {
                v23 = (-1_i64 as u64);
                _pc = 12;
            }
            12 => {
                _pc = if ((((v5 as i64) | (v23 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                v24 = (({ let _d = (v5 as i64); if _d == 0 { 0_i64 } else { (v23 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 15;
            }
            14 => {
                v24 = (({ let _d = (v5 as i64); if _d == 0 { 0_i64 } else { (v23 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 15;
            }
            15 => {
                v25 = (((v5 as i64).wrapping_add(((v11 as i64).wrapping_sub((v24 as i64))))) as u64);
                v4 = v20;
                v10 = ((v45 as i64) as i128);
                _pc = if ((((v5 as i64) | (v25 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 16 } else { 17 };
            }
            16 => {
                v26 = (({ let _d = (v5 as i64); if _d == 0 { 0_i64 } else { (v25 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 18;
            }
            17 => {
                v26 = (({ let _d = (v5 as i64); if _d == 0 { 0_i64 } else { (v25 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 18;
            }
            18 => {
                v27 = ((v20.wrapping_add((4_i64.wrapping_mul((v26 as i64))))) as i128);
                v28 = ((((v5 as i64).wrapping_sub(1_i64)).wrapping_add((v26 as i64))) as u64);
                _pc = if ((((v5 as i64) | (v28 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 19 } else { 20 };
            }
            19 => {
                v29 = (({ let _d = (v5 as i64); if _d == 0 { 0_i64 } else { (v28 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 21;
            }
            20 => {
                v29 = (({ let _d = (v5 as i64); if _d == 0 { 0_i64 } else { (v28 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 21;
            }
            21 => {
                v30 = (_mm_unpacklo_ps(&[(v54 as i64), (v22 as i64)]) as i128);
                v31 = ((_mm_shuffle_ps(&[(v30 as i64), (v30 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
                v32 = (0_i64 as u64);
                _pc = if ((v31 as i64) >= ((0.0_f64).to_bits() as i64)) { 22 } else { 23 };
            }
            22 => {
                v32 = ((v31 as i64) as u64);
                _pc = 23;
            }
            23 => {
                _pc = if ((v31 as i64) > ((1.8446743e19_f64).to_bits() as i64)) { 24 } else { 25 };
            }
            24 => {
                v32 = (-1_i64 as u64);
                _pc = 25;
            }
            25 => {
                v33 = ((v20.wrapping_add((4_i64.wrapping_mul((v29 as i64))))) as i128);
                _pc = if ((((v6 as i64) | (v32 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 26 } else { 27 };
            }
            26 => {
                v34 = (({ let _d = (v6 as i64); if _d == 0 { 0_i64 } else { (v32 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 28;
            }
            27 => {
                v34 = (({ let _d = (v6 as i64); if _d == 0 { 0_i64 } else { (v32 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 28;
            }
            28 => {
                v7 = v43;
                v35 = (((v11 as i64).wrapping_add(((v6 as i64).wrapping_sub((v34 as i64))))) as u64);
                _pc = if ((((v6 as i64) | (v35 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 29 } else { 30 };
            }
            29 => {
                v36 = (({ let _d = (v6 as i64); if _d == 0 { 0_i64 } else { (v35 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 31;
            }
            30 => {
                v36 = (({ let _d = (v6 as i64); if _d == 0 { 0_i64 } else { (v35 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 31;
            }
            31 => {
                v37 = ((v43.wrapping_add((4_i64.wrapping_mul((v36 as i64))))) as i128);
                v38 = ((((v6 as i64).wrapping_sub(1_i64)).wrapping_add((v36 as i64))) as u64);
                _pc = if ((((v6 as i64) | (v38 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 32 } else { 33 };
            }
            32 => {
                v39 = (({ let _d = (v6 as i64); if _d == 0 { 0_i64 } else { (v38 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 34;
            }
            33 => {
                v39 = (({ let _d = (v6 as i64); if _d == 0 { 0_i64 } else { (v38 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 34;
            }
            34 => {
                v40 = (_mm_sub_ps(&[(v45 as i64), (v30 as i64)]) as i128);
                v16 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_unpacklo_ps(&[(v33 as i64), (v43.wrapping_add((4_i64.wrapping_mul((v39 as i64)))))]), (v40 as i64)]), _mm_mul_ps(&[_mm_unpacklo_ps(&[(v27 as i64), (v37 as i64)]), _mm_sub_ps(&[0_i64, (v40 as i64)])])]) as i128);
                let _ = ((a1.wrapping_add(84_i64)), ((v16 as i64).wrapping_add(0_i64)));
                v17 = (_mm_sub_ps(&[_mm_add_ps(&[_mm_mul_ps(&[(v47 as i64), (v16 as i64)]), _mm_mul_ps(&[(v57 as i64), (v46 as i64)])]), _mm_mul_ps(&[(v56 as i64), (v48 as i64)])]) as i128);
                let _ = ((a1.wrapping_add(88_i64)), ((v17 as i64).wrapping_add(0_i64)));
                let _ = ((a1.wrapping_add(104_i64)), (_mm_shuffle_ps(&[(v16 as i64), (v16 as i64), 85_i64]).wrapping_add(0_i64)));
                let _ = ((a1.wrapping_add(108_i64)), (_mm_shuffle_ps(&[(v17 as i64), (v17 as i64), 85_i64]).wrapping_add(0_i64)));
                v15 = (_mm_add_ps(&[_mm_mul_ps(&[(v51 as i64), (v17 as i64)]), _mm_mul_ps(&[(v55 as i64), (v52 as i64)])]) as i128);
                let _ = _mm_storel_ps(&[(a1.wrapping_add(112_i64)), (v15 as i64)]);
                v41 = (((v11 as i64).wrapping_add(1_i64)) as u64);
                _pc = if ((((v5 as i64) | (v41 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 35 } else { 36 };
            }
            35 => {
                v11 = (({ let _d = (v5 as i64); if _d == 0 { 0_i64 } else { (v41 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 37;
            }
            36 => {
                v11 = (({ let _d = (v5 as i64); if _d == 0 { 0_i64 } else { (v41 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 37;
            }
            37 => {
                let _ = ((a1.wrapping_add(48_i64)), (v11 as i64));
                let _ = _mm_storel_ps(&[v3, _mm_mul_ps(&[_mm_mul_ps(&[(v15 as i64), (v50 as i64)]), (v49 as i64)])]);
                v3 = (v3 as i64).wrapping_add(8_i64);
                _pc = if (v3 != v44) { 2 } else { 38 };
            }
            38 => {
                let _ = _mm_storel_ps(&[(a1.wrapping_add(56_i64)), (v45 as i64)]);
                _pc = 39;
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
