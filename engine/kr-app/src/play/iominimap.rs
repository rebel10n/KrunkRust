// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/iominimap.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x62acd0 | size=1194B | source=crates/kr-app/src/play/iominimap.rs:502
// attributed_module=kr_app::play::iominimap | attr_crate=kr-app | attr_source=crates/kr-app/src/play/iominimap.rs:499 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_62acd0(mut a1: i64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: f64, mut a9: i128, mut a10: i128) -> u64 {
    let mut result: u64 = 0_u64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: i128 = 0_i128;
    let mut v26: f64 = 0.0_f64;
    let mut v27: u64 = 0_u64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: f64 = 0.0_f64;
    let mut v34: u64 = 0_u64;
    let mut v35: f64 = 0.0_f64;
    let mut v36: u64 = 0_u64;
    let mut v37: f64 = 0.0_f64;
    let mut v38: i128 = 0_i128;
    let mut v39: u64 = 0_u64;
    let mut v41: f32 = 0.0_f32;
    let mut v42: f32 = 0.0_f32;
    let mut v43: f32 = 0.0_f32;
    let mut v44: f32 = 0.0_f32;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v50: f64 = 0.0_f64;
    let mut v51: u64 = 0_u64;
    let mut v52: u64 = 0_u64;
    let mut v53: i128 = 0_i128;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v56: f32 = 0.0_f32;
    let mut v57: f32 = 0.0_f32;
    let mut v60: f64 = 0.0_f64;
    let mut v61: f64 = 0.0_f64;
    let mut v62: f64 = 0.0_f64;
    let mut v63: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa25a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v14 = ((_mm_cmpunord_sd(&[(a9 as i64), (a9 as i64)]).wrapping_add(0_i64)) as f64);
                let _ = ((v15 as i64), (((!(v14 as i64)) & fmin(&[(a7 as i64), ((a9 as i64).wrapping_add(0_i64))])) | ((v14 as i64) & (a7 as i64))));
                v16 = (fmax(&[(a7 as i64), ((a9 as i64).wrapping_add(0_i64))]) as f64);
                v17 = (fmax(&[(v15 as i64), ((0.0_f64).to_bits() as i64)]) as f64);
                v18 = (_mm_loadl_epi64(&[0_i64]) as i128);
                v19 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(a3 as i64), (v18 as i64)]), 0_i64]) as i128);
                v20 = (fmin(&[(v16 as i64), ((_mm_unpackhi_pd(&[(v19 as i64), (v19 as i64)]).wrapping_add(0_i64)).wrapping_add(((v19 as i64).wrapping_add(0_i64))))]) as f64);
                v21 = (fmax(&[(a8 as i64), ((a10 as i64).wrapping_add(0_i64))]) as f64);
                _pc = if ((v20 as i64) > (v17 as i64)) { 1 } else { 40 };
            }
            1 => {
                v22 = (fmin(&[(a8 as i64), ((a10 as i64).wrapping_add(0_i64))]) as f64);
                v23 = ((_mm_cmpunord_sd(&[(a10 as i64), (a10 as i64)]).wrapping_add(0_i64)) as f64);
                v24 = (fmax(&[(((!(v23 as i64)) & (v22 as i64)) | ((a8 as i64) & (v23 as i64))), ((0.0_f64).to_bits() as i64)]) as f64);
                v25 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(a4 as i64), (v18 as i64)]), 0_i64]) as i128);
                v62 = (fmin(&[(v21 as i64), ((_mm_unpackhi_pd(&[(v25 as i64), (v25 as i64)]).wrapping_add(0_i64)).wrapping_add(((v25 as i64).wrapping_add(0_i64))))]) as f64);
                _pc = if ((v62 as i64) > (v24 as i64)) { 2 } else { 39 };
            }
            2 => {
                v61 = ((v24 as i64) as f64);
                v60 = ((v20 as i64) as f64);
                v63 = ((v17 as i64) as f64);
                v26 = (sub_1fa22b0(&[a1, (a2 as i64), (a3 as i64), (a4 as i64), a5, a6, (v17 as i64)]) as f64);
                v27 = ((v26 as i64) as u64);
                _pc = if ((v26 as i64) < ((0.0_f64).to_bits() as i64)) { 3 } else { 4 };
            }
            3 => {
                v27 = (0_i64 as u64);
                _pc = 4;
            }
            4 => {
                _pc = if ((v26 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 5 } else { 6 };
            }
            5 => {
                v27 = (-1_i64 as u64);
                _pc = 6;
            }
            6 => {
                v33 = (sub_1fa25a0(&[(v60 as i64)]) as f64);
                v34 = ((v33 as i64) as u64);
                _pc = if ((v33 as i64) < ((0.0_f64).to_bits() as i64)) { 7 } else { 8 };
            }
            7 => {
                v34 = (0_i64 as u64);
                _pc = 8;
            }
            8 => {
                _pc = if ((v33 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 9 } else { 10 };
            }
            9 => {
                v34 = (-1_i64 as u64);
                _pc = 10;
            }
            10 => {
                _pc = if ((a3 as i64) < (v34 as i64)) { 11 } else { 12 };
            }
            11 => {
                v34 = ((a3 as i64) as u64);
                _pc = 12;
            }
            12 => {
                v35 = (sub_1fa22b0(&[v29, v30, v28, 0_i64, v31, v32, (v61 as i64)]) as f64);
                v36 = ((v35 as i64) as u64);
                _pc = if ((v35 as i64) < ((0.0_f64).to_bits() as i64)) { 13 } else { 14 };
            }
            13 => {
                v36 = (0_i64 as u64);
                _pc = 14;
            }
            14 => {
                _pc = if ((v35 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 15 } else { 16 };
            }
            15 => {
                v36 = (-1_i64 as u64);
                _pc = 16;
            }
            16 => {
                v37 = (sub_1fa25a0(&[(v62 as i64)]) as f64);
                v38 = (_mm_loadl_epi64(&[0_i64]) as i128);
                v39 = ((v37 as i64) as u64);
                _pc = if ((v37 as i64) < ((0.0_f64).to_bits() as i64)) { 17 } else { 18 };
            }
            17 => {
                v39 = (0_i64 as u64);
                _pc = 18;
            }
            18 => {
                _pc = if ((v37 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 19 } else { 20 };
            }
            19 => {
                v39 = (-1_i64 as u64);
                _pc = 20;
            }
            20 => {
                result = ((a4 as i64) as u64);
                _pc = if ((a4 as i64) < (v39 as i64)) { 21 } else { 22 };
            }
            21 => {
                v39 = ((a4 as i64) as u64);
                _pc = 22;
            }
            22 => {
                _pc = if (((v36 as i64) < (v39 as i64)) && ((v27 as i64) < (v34 as i64))) { 23 } else { 38 };
            }
            23 => {
                v41 = ((a5.wrapping_add(3_i64)) as f32);
                v42 = (a5 as f32);
                v43 = ((a5.wrapping_add(1_i64)) as f32);
                v44 = ((a5.wrapping_add(2_i64)) as f32);
                v45 = (4_i64.wrapping_mul(((v27 as i64).wrapping_add(((a3 as i64).wrapping_mul((v36 as i64)))))));
                v46 = (4_i64.wrapping_mul((a3 as i64)));
                _pc = 24;
            }
            24 => {
                v47 = (0_i64 as i128);
                v48 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(v36 as i64), (v38 as i64)]), 0_i64]) as i128);
                v49 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(v47 as i64), (v38 as i64)]), 0_i64]) as i128);
                v50 = ((fmin(&[((_mm_unpackhi_pd(&[(v48 as i64), (v48 as i64)]).wrapping_add(0_i64)).wrapping_add(((v48 as i64).wrapping_add(0_i64)))), (v62 as i64)]).wrapping_sub(fmax(&[((_mm_unpackhi_pd(&[(v49 as i64), (v49 as i64)]).wrapping_add(0_i64)).wrapping_add(((v49 as i64).wrapping_add(0_i64)))), (v61 as i64)]))) as f64);
                v51 = (v45 as u64);
                v52 = ((v27 as i64) as u64);
                _pc = 25;
            }
            25 => {
                v53 = (0_i64 as i128);
                v54 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(v52 as i64), (v38 as i64)]), 0_i64]) as i128);
                v55 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(v53 as i64), (v38 as i64)]), 0_i64]) as i128);
                let _ = ((v55 as i64), ((fmin(&[((_mm_unpackhi_pd(&[(v54 as i64), (v54 as i64)]).wrapping_add(0_i64)).wrapping_add(((v54 as i64).wrapping_add(0_i64)))), (v60 as i64)]).wrapping_sub(fmax(&[((_mm_unpackhi_pd(&[(v55 as i64), (v55 as i64)]).wrapping_add(0_i64)).wrapping_add(((v55 as i64).wrapping_add(0_i64)))), (v63 as i64)]))).wrapping_mul((v50 as i64))));
                v56 = (((v55 as i64).wrapping_mul((v41 as i64))) as f32);
                _pc = if ((v56 as i64) > ((0.0_f64).to_bits() as i64)) { 26 } else { 35 };
            }
            26 => {
                _pc = if ((v51 as i64) >= (a2 as i64)) { 27 } else { 28 };
            }
            27 => {
                let _ = sub_172658(&[(v51 as i64), (a2 as i64), 0_i64]);
                _pc = 28;
            }
            28 => {
                v57 = ((((1.0_f64).to_bits() as i64).wrapping_sub((v56 as i64))) as f32);
                let _ = ((a1.wrapping_add((4_i64.wrapping_mul((v51 as i64))))), (((a1.wrapping_add((4_i64.wrapping_mul((v51 as i64))))).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub((v56 as i64))))).wrapping_add(((v56 as i64).wrapping_mul((v42 as i64))))));
                _pc = if (((v51 as i64).wrapping_add(1_i64)) >= (a2 as i64)) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_172658(&[((v51 as i64).wrapping_add(1_i64)), (a2 as i64), 0_i64]);
                _pc = 30;
            }
            30 => {
                let _ = ((a1.wrapping_add(((4_i64.wrapping_mul((v51 as i64))).wrapping_add(4_i64)))), (((a1.wrapping_add(((4_i64.wrapping_mul((v51 as i64))).wrapping_add(4_i64)))).wrapping_mul((v57 as i64))).wrapping_add(((v56 as i64).wrapping_mul((v43 as i64))))));
                _pc = if (((v51 as i64).wrapping_add(2_i64)) >= (a2 as i64)) { 31 } else { 32 };
            }
            31 => {
                let _ = sub_172658(&[((v51 as i64).wrapping_add(2_i64)), (a2 as i64), 0_i64]);
                _pc = 32;
            }
            32 => {
                let _ = ((a1.wrapping_add(((4_i64.wrapping_mul((v51 as i64))).wrapping_add(8_i64)))), (((a1.wrapping_add(((4_i64.wrapping_mul((v51 as i64))).wrapping_add(8_i64)))).wrapping_mul((v57 as i64))).wrapping_add(((v56 as i64).wrapping_mul((v44 as i64))))));
                result = (((v51 as i64).wrapping_add(3_i64)) as u64);
                _pc = if (((v51 as i64).wrapping_add(3_i64)) >= (a2 as i64)) { 33 } else { 34 };
            }
            33 => {
                let _ = sub_172658(&[((v51 as i64).wrapping_add(3_i64)), (a2 as i64), 0_i64]);
                _pc = 34;
            }
            34 => {
                let _ = ((a1.wrapping_add(((4_i64.wrapping_mul((v51 as i64))).wrapping_add(12_i64)))), ((v56 as i64).wrapping_add(((v57 as i64).wrapping_mul((a1.wrapping_add(((4_i64.wrapping_mul((v51 as i64))).wrapping_add(12_i64)))))))));
                _pc = 35;
            }
            35 => {
                v51 = ((v51 as i64).wrapping_add(4_i64) as u64);
                _pc = if ((v34 as i64) != (v52 as i64)) { 25 } else { 36 };
            }
            36 => {
                v45 = (v45 as i64).wrapping_add(v46);
                _pc = if ((v36 as i64) != (v39 as i64)) { 24 } else { 37 };
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                return ((result as i64) as u64);
            }
            41 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_u64
}
