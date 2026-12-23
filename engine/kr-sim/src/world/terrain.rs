// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/terrain.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xfc4070 | size=2266B | source=crates/kr-sim/src/world/terrain.rs:426
// attributed_module=kr_sim::world::terrain | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/terrain.rs:426 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc4070(mut a1: i64, mut a2: u64) -> f32 {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: u64 = 0_u64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: u64 = 0_u64;
    let mut v30: i128 = 0_i128;
    let mut v31: u32 = 0_u32;
    let mut v32: f64 = 0.0_f64;
    let mut v33: f64 = 0.0_f64;
    let mut v34: f64 = 0.0_f64;
    let mut v35: f64 = 0.0_f64;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v4: u64 = 0_u64;
    let mut v40: f64 = 0.0_f64;
    let mut v41: f64 = 0.0_f64;
    let mut v42: f64 = 0.0_f64;
    let mut v43: f64 = 0.0_f64;
    let mut v44: f64 = 0.0_f64;
    let mut v45: f64 = 0.0_f64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: f64 = 0.0_f64;
    let mut v48: f64 = 0.0_f64;
    let mut v49: f64 = 0.0_f64;
    let mut v5: i128 = 0_i128;
    let mut v50: f64 = 0.0_f64;
    let mut v51: f64 = 0.0_f64;
    let mut v54: i128 = 0_i128;
    let mut v55: i64 = 0_i64;
    let mut v56: i128 = 0_i128;
    let mut v57: f64 = 0.0_f64;
    let mut v58: i128 = 0_i128;
    let mut v59: f64 = 0.0_f64;
    let mut v6: i128 = 0_i128;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: f64 = 0.0_f64;
    let mut v63: f64 = 0.0_f64;
    let mut v64: i128 = 0_i128;
    let mut v65: i128 = 0_i128;
    let mut v66: f64 = 0.0_f64;
    let mut v67: i128 = 0_i128;
    let mut v68: i128 = 0_i128;
    let mut v69: f64 = 0.0_f64;
    let mut v7: i128 = 0_i128;
    let mut v70: f64 = 0.0_f64;
    let mut v71: f64 = 0.0_f64;
    let mut v72: f64 = 0.0_f64;
    let mut v73: i64 = 0_i64;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: f64 = 0.0_f64;
    let mut v77: f64 = 0.0_f64;
    let mut v78: f64 = 0.0_f64;
    let mut v79: f64 = 0.0_f64;
    let mut v8: i64 = 0_i64;
    let mut v80: f64 = 0.0_f64;
    let mut v81: f64 = 0.0_f64;
    let mut v82: f64 = 0.0_f64;
    let mut v83: i128 = 0_i128;
    let mut v84: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movehl_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srli_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc51b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc61a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a1 as u64);
                _pc = if ((v2 as i64) == 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172890(&[0_i64]);
                _pc = 2;
            }
            2 => {
                _pc = if ((((v2 as i64) | (a2 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 3 } else { 4 };
            }
            3 => {
                v3 = (({ let _d = (v2 as i64); if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_div(_d) } }) as u64);
                v4 = (({ let _d = (v2 as i64); if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_rem(_d) } }) as u64);
                _pc = 5;
            }
            4 => {
                v4 = (({ let _d = (v2 as i64); if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_rem(_d) } }) as u64);
                v3 = (({ let _d = (v2 as i64); if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_div(_d) } }) as u64);
                _pc = 5;
            }
            5 => {
                v5 = (_mm_unpacklo_epi64(&[(v4 as i64), (v3 as i64)]) as i128);
                let _ = (((v6 as i64).wrapping_add(0_i64)), (a1.wrapping_add(1_i64)));
                let _ = (((v6 as i64).wrapping_add(1_i64)), (a1.wrapping_add(3_i64)));
                let _ = (((v7 as i64).wrapping_add(0_i64)), (a1.wrapping_add(2_i64)));
                let _ = (((v7 as i64).wrapping_add(1_i64)), (a1.wrapping_add(4_i64)));
                v58 = (_mm_sub_pd(&[_mm_mul_pd(&[(v6 as i64), _mm_add_pd(&[_mm_sub_pd(&[_mm_or_si128(&[_mm_srli_epi64(&[(v5 as i64), 32_i64]), 0_i64]), 0_i64]), _mm_or_si128(&[_mm_and_si128(&[_mm_load_si128(&[0_i64]), (v5 as i64)]), 0_i64])])]), _mm_mul_pd(&[(v7 as i64), 0_i64])]) as i128);
                v8 = (a1.wrapping_add(5_i64));
                v9 = v8;
                v54 = (_mm_div_pd(&[(v58 as i64), 0_i64]) as i128);
                v70 = ((_mm_unpackhi_pd(&[(v54 as i64), (v54 as i64)]).wrapping_add(0_i64)) as f64);
                let _ = (((v10 as i64).wrapping_add(0_i64)), sub_fc51b0(&[v8, ((v54 as i64).wrapping_add(0_i64)), (v70 as i64), ((10000.0_f64).to_bits() as i64)]));
                v60 = ((v10 as i64) as i128);
                v11 = (_mm_div_pd(&[(v58 as i64), 0_i64]) as i128);
                let _ = (((v12 as i64).wrapping_add(0_i64)), sub_fc51b0(&[v9, ((v11 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(v11 as i64), (v11 as i64)]).wrapping_add(0_i64)), ((20000.0_f64).to_bits() as i64)]));
                v64 = ((v12 as i64) as i128);
                v13 = (_mm_div_pd(&[(v58 as i64), 0_i64]) as i128);
                let _ = (((v14 as i64).wrapping_add(0_i64)), sub_fc51b0(&[v9, ((v13 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(v13 as i64), (v13 as i64)]).wrapping_add(0_i64)), ((30000.0_f64).to_bits() as i64)]));
                v67 = ((v14 as i64) as i128);
                let _ = (((v15 as i64).wrapping_add(0_i64)), sub_fc51b0(&[v9, ((v54 as i64).wrapping_add(0_i64)), (v70 as i64), ((40000.0_f64).to_bits() as i64)]));
                v16 = (_mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(v67 as i64), (v15 as i64)]), 0_i64]), 0_i64]) as i128);
                v17 = (_mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(v64 as i64), (v60 as i64)]), 0_i64]), 0_i64]) as i128);
                v18 = (_mm_unpackhi_pd(&[(v17 as i64), (v17 as i64)]) as i128);
                let _ = (((v18 as i64).wrapping_add(0_i64)), (((v18 as i64).wrapping_add(0_i64)).wrapping_add((((v17 as i64).wrapping_add(0_i64)).wrapping_add(((v16 as i64).wrapping_add(0_i64)))))));
                v19 = (_mm_add_pd(&[_mm_unpackhi_pd(&[(v16 as i64), (v16 as i64)]), _mm_unpacklo_pd(&[(v18 as i64), (v18 as i64)])]) as i128);
                v20 = (_mm_div_pd(&[(v17 as i64), (v19 as i64)]) as i128);
                v21 = (_mm_unpackhi_pd(&[(v20 as i64), (v20 as i64)]) as i128);
                v22 = (_mm_div_pd(&[(v16 as i64), (v19 as i64)]) as i128);
                _pc = if (((v20 as i64).wrapping_add(0_i64)) > ((v21 as i64).wrapping_add(0_i64))) { 6 } else { 22 };
            }
            6 => {
                v23 = 1_i64;
                v24 = 0_i64;
                v25 = ((v21 as i64) as i128);
                v21 = ((v20 as i64) as i128);
                _pc = if (((v22 as i64).wrapping_add(0_i64)) <= ((v25 as i64).wrapping_add(0_i64))) { 7 } else { 9 };
            }
            7 => {
                _pc = 26;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if (((v22 as i64).wrapping_add(0_i64)) <= ((v21 as i64).wrapping_add(0_i64))) { 11 } else { 15 };
            }
            11 => {
                v26 = v24;
                v27 = ((v25 as i64) as i128);
                v24 = 2_i64;
                v25 = ((v22 as i64) as i128);
                v28 = (_mm_unpackhi_pd(&[(v22 as i64), (v22 as i64)]) as i128);
                _pc = if (((v28 as i64).wrapping_add(0_i64)) > ((v27 as i64).wrapping_add(0_i64))) { 12 } else { 14 };
            }
            12 => {
                _pc = 30;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 19;
            }
            15 => {
                let _ = (((v20 as i64).wrapping_add(0_i64)), ((v22 as i64).wrapping_add(0_i64)));
                v26 = v24;
                v27 = ((v25 as i64) as i128);
                v24 = v23;
                v25 = ((v21 as i64) as i128);
                v23 = 2_i64;
                v21 = ((v22 as i64) as i128);
                v28 = (_mm_unpackhi_pd(&[(v22 as i64), (v22 as i64)]) as i128);
                _pc = if (((v28 as i64).wrapping_add(0_i64)) > ((v27 as i64).wrapping_add(0_i64))) { 16 } else { 18 };
            }
            16 => {
                _pc = 30;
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
                v20 = (_mm_shuffle_pd(&[(v20 as i64), (v22 as i64), 2_i64]) as i128);
                v55 = 3_i64;
                _pc = 37;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v23 = 0_i64;
                v25 = ((v20 as i64) as i128);
                v20 = (_mm_shuffle_pd(&[(v20 as i64), (v20 as i64), 1_i64]) as i128);
                v24 = 1_i64;
                _pc = if (((v22 as i64).wrapping_add(0_i64)) > ((v25 as i64).wrapping_add(0_i64))) { 23 } else { 25 };
            }
            23 => {
                _pc = 10;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v20 = (_mm_unpacklo_pd(&[(v20 as i64), (v22 as i64)]) as i128);
                v26 = 2_i64;
                v27 = ((v22 as i64) as i128);
                v28 = (_mm_unpackhi_pd(&[(v22 as i64), (v22 as i64)]) as i128);
                _pc = if (((v28 as i64).wrapping_add(0_i64)) <= ((v22 as i64).wrapping_add(0_i64))) { 27 } else { 29 };
            }
            27 => {
                _pc = 20;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                _pc = if (((v28 as i64).wrapping_add(0_i64)) <= ((v25 as i64).wrapping_add(0_i64))) { 31 } else { 32 };
            }
            31 => {
                v55 = v26;
                v26 = 3_i64;
                v27 = ((v28 as i64) as i128);
                _pc = 36;
            }
            32 => {
                _pc = if (((v28 as i64).wrapping_add(0_i64)) <= ((v21 as i64).wrapping_add(0_i64))) { 33 } else { 34 };
            }
            33 => {
                v55 = v26;
                v26 = v24;
                v27 = ((v25 as i64) as i128);
                v24 = 3_i64;
                v25 = ((v28 as i64) as i128);
                _pc = 35;
            }
            34 => {
                v20 = (_mm_movehl_ps(&[(v20 as i64), (v22 as i64)]) as i128);
                v55 = v26;
                v26 = v24;
                v27 = ((v25 as i64) as i128);
                v24 = v23;
                v25 = ((v21 as i64) as i128);
                v23 = 3_i64;
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                let _ = (v73, 0_i64);
                v74 = (0_i64 as i128);
                v29 = (_mm_shuffle_pd(&[(v27 as i64), (v20 as i64), 2_i64]) as i128);
                let _ = (((v30 as i64).wrapping_add(1_i64)), ((v20 as i64).wrapping_add(1_i64)));
                let _ = (((v30 as i64).wrapping_add(0_i64)), (((v20 as i64).wrapping_add(0_i64)).wrapping_add(((v25 as i64).wrapping_add(0_i64)))));
                v65 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(v20 as i64), (v25 as i64)]), _mm_unpacklo_pd(&[(v30 as i64), (v30 as i64)])]) as i128);
                v61 = (_mm_div_pd(&[(v29 as i64), _mm_add_pd(&[_mm_movelh_ps(&[(v20 as i64), (v20 as i64)]), (v29 as i64)])]) as i128);
                v31 = ((v8.wrapping_add(12_i64)) as u32);
                let _ = sub_fc61a0(&[(v31 as i64), (v65 as i64)]);
                let _ = ((v73.wrapping_add(v23)), sub_fc61a0(&[(v31 as i64), (v32 as i64)]));
                v33 = (sub_fc61a0(&[(v31 as i64), _mm_movehl_ps(&[(v65 as i64), (v65 as i64)])]) as f64);
                let _ = ((v73.wrapping_add(v24)), sub_fc61a0(&[(v31 as i64), (v33 as i64)]));
                v34 = (sub_fc61a0(&[(v31 as i64), (v61 as i64)]) as f64);
                let _ = ((v73.wrapping_add(v26)), sub_fc61a0(&[(v31 as i64), (v34 as i64)]));
                v35 = (sub_fc61a0(&[(v31 as i64), _mm_movehl_ps(&[(v61 as i64), (v61 as i64)])]) as f64);
                let _ = ((v73.wrapping_add(v55)), sub_fc61a0(&[(v31 as i64), (v35 as i64)]));
                v56 = (_mm_div_pd(&[(v58 as i64), 0_i64]) as i128);
                v71 = ((_mm_unpackhi_pd(&[(v56 as i64), (v56 as i64)]).wrapping_add(0_i64)) as f64);
                v63 = (sub_fc51b0(&[v9, ((v56 as i64).wrapping_add(0_i64)), (v71 as i64), ((50000.0_f64).to_bits() as i64)]) as f64);
                v66 = (v73 as f64);
                v82 = ((v8.wrapping_add(1_i64)) as f64);
                v36 = (_mm_div_pd(&[(v58 as i64), 0_i64]) as i128);
                let _ = ((v37 as i64), sub_fc51b0(&[v9, ((v36 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(v36 as i64), (v36 as i64)]).wrapping_add(0_i64)), ((60000.0_f64).to_bits() as i64)]));
                v83 = ((v37 as i64) as i128);
                v38 = (_mm_div_pd(&[(v58 as i64), 0_i64]) as i128);
                v79 = (sub_fc51b0(&[v9, ((v38 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(v38 as i64), (v38 as i64)]).wrapping_add(0_i64)), ((70000.0_f64).to_bits() as i64)]) as f64);
                v68 = (_mm_div_pd(&[(v58 as i64), 0_i64]) as i128);
                v75 = (_mm_unpackhi_pd(&[(v68 as i64), (v68 as i64)]) as i128);
                v80 = (sub_fc51b0(&[v9, ((v68 as i64).wrapping_add(0_i64)), ((v75 as i64).wrapping_add(0_i64)), ((80000.0_f64).to_bits() as i64)]) as f64);
                let _ = (v84, (v8.wrapping_add(4_i64)));
                v62 = ((v73.wrapping_add(1_i64)) as f64);
                v72 = (sub_fc51b0(&[v9, ((v56 as i64).wrapping_add(0_i64)), (v71 as i64), ((90000.0_f64).to_bits() as i64)]) as f64);
                v57 = ((v74 as i64) as f64);
                v39 = (_mm_div_pd(&[(v58 as i64), 0_i64]) as i128);
                v81 = (sub_fc51b0(&[v9, ((v39 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(v39 as i64), (v39 as i64)]).wrapping_add(0_i64)), ((100000.0_f64).to_bits() as i64)]) as f64);
                v40 = (sub_fc51b0(&[v9, ((v68 as i64).wrapping_add(0_i64)), ((v75 as i64).wrapping_add(0_i64)), ((110000.0_f64).to_bits() as i64)]) as f64);
                v41 = ((v8.wrapping_add(5_i64)) as f64);
                v42 = (fabs(&[((v58 as i64).wrapping_add(0_i64))]) as f64);
                v43 = (((v8.wrapping_add(2_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
                v44 = (((0.0_f64).to_bits() as i64) as f64);
                v45 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = if ((v42 as i64) < (v43 as i64)) { 38 } else { 39 };
            }
            38 => {
                v46 = (((((1.0_f64).to_bits() as i64).wrapping_sub(fmax(&[({ let _d = (v41 as i64); if _d == 0 { 0_i64 } else { (((v42 as i64).wrapping_sub((v43 as i64))).wrapping_add((v41 as i64))).wrapping_div(_d) } }), ((0.0_f64).to_bits() as i64)]))).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
                v45 = ((((v46 as i64).wrapping_mul(((v46 as i64).wrapping_mul(((v46 as i64).wrapping_mul(((v46 as i64).wrapping_mul((v46 as i64))))))))).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
                _pc = 39;
            }
            39 => {
                v47 = (fabs(&[(_mm_unpackhi_pd(&[(v58 as i64), (v58 as i64)]).wrapping_add(0_i64))]) as f64);
                v48 = (((v8.wrapping_add(3_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
                _pc = if ((v47 as i64) < (v48 as i64)) { 40 } else { 41 };
            }
            40 => {
                v49 = (fmax(&[({ let _d = (v41 as i64); if _d == 0 { 0_i64 } else { (((v47 as i64).wrapping_sub((v48 as i64))).wrapping_add((v41 as i64))).wrapping_div(_d) } }), ((0.0_f64).to_bits() as i64)]) as f64);
                v44 = (((((((1.0_f64).to_bits() as i64).wrapping_sub((v49 as i64))).wrapping_add(((-1.0_f64).to_bits() as i64))).wrapping_mul((((((1.0_f64).to_bits() as i64).wrapping_sub((v49 as i64))).wrapping_add(((-1.0_f64).to_bits() as i64))).wrapping_mul((((((1.0_f64).to_bits() as i64).wrapping_sub((v49 as i64))).wrapping_add(((-1.0_f64).to_bits() as i64))).wrapping_mul((((((1.0_f64).to_bits() as i64).wrapping_sub((v49 as i64))).wrapping_add(((-1.0_f64).to_bits() as i64))).wrapping_mul(((((1.0_f64).to_bits() as i64).wrapping_sub((v49 as i64))).wrapping_add(((-1.0_f64).to_bits() as i64))))))))))).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
                _pc = 41;
            }
            41 => {
                _pc = if ((v42 as i64) >= (v43 as i64)) { 42 } else { 44 };
            }
            42 => {
                return (((-1000.0_f64).to_bits() as i64) as f32);
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v59 = ((v47 as i64) as f64);
                v69 = ((v45 as i64) as f64);
                let _ = (((v75 as i64).wrapping_add(0_i64)), (v40 as i64));
                v78 = (((v74 as i64).wrapping_add(1_i64)) as f64);
                v77 = ((v48 as i64) as f64);
                v76 = (sub_1fa22b0(&[((((v63 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64))).wrapping_mul(((4.0_f64).to_bits() as i64)))]) as f64);
                v50 = (sub_1fa22b0(&[((((v72 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64))).wrapping_mul(((3.0_f64).to_bits() as i64)))]) as f64);
                _pc = if ((v59 as i64) >= (v77 as i64)) { 45 } else { 47 };
            }
            45 => {
                return (((-1000.0_f64).to_bits() as i64) as f32);
            }
            46 => {
                _pc = 49;
            }
            47 => {
                v51 = (fabs(&[(((((v83 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64))).wrapping_mul(((0.3_f64).to_bits() as i64))).wrapping_add((((0.4_f64).to_bits() as i64).wrapping_sub((((v79 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64)))))))]) as f64);
                return ((((((v69 as i64).wrapping_mul((v44 as i64))).wrapping_add(((-1.0_f64).to_bits() as i64))).wrapping_mul(((2000.0_f64).to_bits() as i64))).wrapping_add((((fabs(&[((v84.wrapping_add(0_i64)).wrapping_mul((((-100.0_f64).to_bits() as i64).wrapping_mul(((((((((v75 as i64).wrapping_add(0_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64))).wrapping_mul(((0.4_f64).to_bits() as i64))).wrapping_add(((0.4_f64).to_bits() as i64))).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub((((v81 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add((((0.5_f64).to_bits() as i64).wrapping_add((((v81 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64))))))))))).wrapping_mul((v78 as i64)))))))]).wrapping_mul((v82 as i64))).wrapping_add(((((90.0_f64).to_bits() as i64).wrapping_mul((v57 as i64))).wrapping_add(((({ let _d = ((3.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (v50 as i64).wrapping_div(_d) } }).wrapping_mul((((15.0_f64).to_bits() as i64).wrapping_mul(((v57 as i64).wrapping_mul((v82 as i64))))))).wrapping_add(((fabs(&[(((220.0_f64).to_bits() as i64).wrapping_mul(((v84.wrapping_add(0_i64)).wrapping_mul((((((((v80 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64))).wrapping_mul(((1.4_f64).to_bits() as i64))).wrapping_add(((0.4_f64).to_bits() as i64))).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub(((v51 as i64).wrapping_add((v51 as i64))))))).wrapping_mul((v62 as i64)))))))]).wrapping_mul((v82 as i64))).wrapping_add((((v76 as i64).wrapping_mul((((0.25_f64).to_bits() as i64).wrapping_mul((((18.0_f64).to_bits() as i64).wrapping_mul(((v66 as i64).wrapping_mul((v82 as i64))))))))).wrapping_add(((v66 as i64).wrapping_add(((0.0_f64).to_bits() as i64))))))))))))).wrapping_mul(((v69 as i64).wrapping_mul((v44 as i64))))))) as f32);
            }
            48 => {
                _pc = 49;
            }
            49 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0.0_f32
}

// split-locals | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=791 | chunks=20
#[allow(dead_code)]
struct LocalsF75D50 {
    a1: i64,
    a2: u64,
    dest: i64,
    i: i64,
    memptr: i64,
    p_m64_u64: i64,
    s2: i64,
    s2a: u64,
    s2b: f64,
    s2c: f64,
    s2d: i64,
    s2e: f64,
    s2f: f64,
    s2g: i64,
    s2h: u64,
    s2i: f64,
    s2j: f64,
    s2k: i64,
    s2l: f64,
    s2m: i64,
    si128: i128,
    src: i64,
    v10: f64,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: f32,
    v104: f64,
    v105: i32,
    v106: f32,
    v107: f64,
    v108: i32,
    v109: f32,
    v11: u64,
    v110: f64,
    v111: i32,
    v112: i64,
    v113: f32,
    v114: f64,
    v115: i32,
    v116: f32,
    v117: f64,
    v118: i32,
    v119: f32,
    v12: i64,
    v120: f64,
    v121: i32,
    v122: i64,
    v123: i64,
    v124: f32,
    v125: f64,
    v126: i32,
    v127: f32,
    v128: f64,
    v129: i32,
    v13: i32,
    v130: f32,
    v131: f64,
    v132: i32,
    v133: i64,
    v134: i64,
    v135: u64,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i64,
    v14: i128,
    v140: i64,
    v141: i128,
    v142: u64,
    v143: i128,
    v144: u64,
    v145: i64,
    v146: u64,
    v147: i128,
    v148: u64,
    v149: i128,
    v15: i8,
    v150: u64,
    v151: i128,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: f32,
    v156: i64,
    v157: f32,
    v158: f32,
    v159: i64,
    v16: f64,
    v160: f32,
    v161: f32,
    v162: i64,
    v163: u64,
    v164: i64,
    v165: f32,
    v166: i64,
    v167: u64,
    v168: i64,
    v169: u64,
    v17: i128,
    v170: u64,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: i128,
    v178: i128,
    v179: i128,
    v18: u64,
    v180: i128,
    v181: i128,
    v182: i128,
    v183: u8,
    v184: i32,
    v185: i64,
    v186: f64,
    v187: i128,
    v188: i128,
    v189: i128,
    v19: i64,
    v190: i128,
    v191: i64,
    v192: i64,
    v193: u64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: u64,
    v20: i64,
    v200: i32,
    v201: i128,
    v202: f64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i32,
    v207: i64,
    v208: i64,
    v209: f64,
    v21: i64,
    v210: i64,
    v211: f64,
    v212: u64,
    v213: f64,
    v214: u64,
    v215: f64,
    v216: i128,
    v217: i128,
    v218: i128,
    v219: i64,
    v22: u64,
    v220: u64,
    v221: i64,
    v222: f64,
    v223: i64,
    v224: f64,
    v225: i64,
    v226: u64,
    v227: f64,
    v228: i128,
    v229: f64,
    v23: i64,
    v230: f64,
    v231: i128,
    v232: i128,
    v233: i128,
    v234: i128,
    v235: i128,
    v236: i128,
    v237: f64,
    v238: i64,
    v239: u64,
    v24: i64,
    v240: i64,
    v241: f64,
    v242: f64,
    v243: f64,
    v244: f64,
    v245: u64,
    v246: f64,
    v247: i128,
    v248: i128,
    v249: i128,
    v25: i64,
    v250: u64,
    v251: i64,
    v252: f64,
    v253: f64,
    v254: f64,
    v255: i64,
    v256: u64,
    v257: f64,
    v258: i128,
    v259: i128,
    v26: u32,
    v260: i128,
    v261: i128,
    v262: i128,
    v263: i128,
    v264: i128,
    v265: f64,
    v266: f64,
    v267: i64,
    v268: f64,
    v269: i64,
    v27: i64,
    v270: f64,
    v271: u64,
    v272: f64,
    v273: i128,
    v274: i128,
    v275: i128,
    v276: f64,
    v277: f64,
    v278: i32,
    v279: f64,
    v28: u64,
    v280: i64,
    v281: i64,
    v282: f64,
    v283: i128,
    v284: f64,
    v285: f64,
    v286: i128,
    v287: i128,
    v288: i128,
    v289: i128,
    v29: u64,
    v290: i128,
    v291: i128,
    v292: f64,
    v293: f64,
    v294: u64,
    v295: f64,
    v296: i64,
    v297: f64,
    v298: u64,
    v299: f64,
    v3: u64,
    v30: bool,
    v300: i128,
    v301: i128,
    v302: i128,
    v303: f64,
    v304: f64,
    v305: f64,
    v306: i64,
    v307: f64,
    v308: i128,
    v309: i128,
    v31: i64,
    v310: i128,
    v311: i128,
    v312: i128,
    v313: i128,
    v314: i128,
    v315: f64,
    v316: i64,
    v317: i64,
    v318: u64,
    v319: i128,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: u64,
    v328: u64,
    v329: u64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: f64,
    v334: i64,
    v335: f64,
    v336: i64,
    v337: f64,
    v338: i64,
    v339: f64,
    v34: i64,
    v340: i64,
    v341: i128,
    v342: i64,
    v343: f64,
    v344: i64,
    v345: i64,
    v347: i64,
    v348: f64,
    v349: u64,
    v35: i64,
    v350: i128,
    v351: i128,
    v352: i64,
    v353: i64,
    v354: i64,
    v357: u64,
    v358: i64,
    v359: i64,
    v36: bool,
    v360: i128,
    v361: i128,
    v362: u64,
    v363: i32,
    v364: i64,
    v365: i64,
    v366: f64,
    v367: i32,
    v368: i32,
    v369: i64,
    v37: i64,
    v370: i32,
    v371: i64,
    v373: i64,
    v374: i64,
    v377: i8,
    v378: i64,
    v379: i128,
    v38: i64,
    v381: u64,
    v382: i64,
    v383: u64,
    v384: i64,
    v385: i64,
    v386: u64,
    v387: u64,
    v388: u64,
    v389: i64,
    v39: i64,
    v390: i128,
    v391: i64,
    v392: i64,
    v393: i128,
    v394: f64,
    v395: i128,
    v396: i128,
    v397: i128,
    v398: f64,
    v399: f64,
    v4: u64,
    v40: u64,
    v400: u64,
    v401: i64,
    v402: f32,
    v403: i64,
    v404: f32,
    v405: i64,
    v406: u64,
    v408: i64,
    v409: i128,
    v41: i64,
    v410: i128,
    v411: i128,
    v412: i128,
    v413: i128,
    v414: i128,
    v415: i128,
    v416: i128,
    v417: i128,
    v418: i128,
    v419: i64,
    v42: i64,
    v420: i128,
    v421: f64,
    v422: i128,
    v423: i128,
    v424: i128,
    v425: f64,
    v426: u64,
    v427: u64,
    v428: u64,
    v429: u64,
    v43: i64,
    v430: u64,
    v431: u64,
    v432: bool,
    v433: bool,
    v44: f64,
    v448: f64,
    v449: i128,
    v45: bool,
    v450: f64,
    v451: f64,
    v452: i128,
    v453: f64,
    v454: f64,
    v455: u64,
    v456: u64,
    v457: f64,
    v458: i128,
    v459: f64,
    v46: i128,
    v460: i128,
    v461: f64,
    v462: i128,
    v463: f64,
    v464: i128,
    v465: f64,
    v466: i128,
    v467: i8,
    v47: i32,
    v48: i128,
    v480: i32,
    v481: u64,
    v482: i64,
    v483: i16,
    v484: i128,
    v485: f64,
    v486: f64,
    v487: f64,
    v488: i128,
    v489: i128,
    v49: f64,
    v490: i128,
    v491: i64,
    v492: i128,
    v493: i128,
    v494: i128,
    v495: i128,
    v496: i64,
    v498: i128,
    v499: u64,
    v5: u64,
    v50: i64,
    v500: i128,
    v501: i64,
    v502: f64,
    v503: u64,
    v504: i32,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i128,
    v509: i128,
    v51: i64,
    v510: u64,
    v511: i64,
    v512: i128,
    v513: i128,
    v514: i128,
    v515: i64,
    v516: u64,
    v517: i128,
    v518: i64,
    v519: i128,
    v52: i128,
    v520: i128,
    v521: u64,
    v522: i64,
    v523: i64,
    v524: f64,
    v525: u64,
    v526: i64,
    v527: u64,
    v528: i128,
    v529: i128,
    v53: u64,
    v530: i64,
    v531: u64,
    v532: u64,
    v533: f64,
    v534: f64,
    v535: f64,
    v536: f64,
    v537: f64,
    v538: f64,
    v539: u64,
    v54: i64,
    v540: i64,
    v541: u64,
    v542: i64,
    v543: i64,
    v544: i128,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: f64,
    v549: i64,
    v55: i64,
    v550: i64,
    v551: u64,
    v552: i64,
    v553: i64,
    v554: u64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: f64,
    v560: i128,
    v561: u64,
    v562: i128,
    v563: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i64,
    v569: i64,
    v57: f64,
    v570: i128,
    v571: u64,
    v572: u64,
    v573: i64,
    v574: u64,
    v575: i64,
    v576: i64,
    v577: i128,
    v578: i128,
    v579: f64,
    v58: f64,
    v580: f64,
    v581: i64,
    v582: f64,
    v583: i64,
    v584: i64,
    v585: i64,
    v586: i128,
    v588: i8,
    v589: i8,
    v59: f64,
    v590: i128,
    v591: i64,
    v592: i64,
    v593: i8,
    v594: i128,
    v595: i128,
    v596: i128,
    v597: i128,
    v598: i128,
    v6: i128,
    v60: f64,
    v600: i64,
    v601: i64,
    v602: i64,
    v603: i64,
    v604: i64,
    v605: i64,
    v606: i64,
    v607: i64,
    v608: i64,
    v61: f64,
    v62: f64,
    v63: f64,
    v64: i64,
    v65: i32,
    v67: i128,
    v68: i8,
    v69: i64,
    v7: f64,
    v70: i64,
    v71: u64,
    v72: f64,
    v73: f64,
    v74: u64,
    v75: i128,
    v76: i8,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i32,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: u64,
    v87: u64,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: f64,
    v91: u64,
    v92: f32,
    v93: f64,
    v94: i32,
    v95: f32,
    v96: f64,
    v97: i32,
    v98: f32,
    v99: f64,
    x: i128,
    xa: u64,
    xb: f64,
    xc: f64,
    xd: f64,
    xe: f64,
    xf: i64,
    xg: i128,
    xh: f64,
    xi: i64,
    xj: u32,
    xk: f64,
}

// split-helper 1/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part0(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpnlt_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc3760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v5 = ((l.a2 as i64) as u64);
            l.v547 = l.a1;
            l.v6 = (_mm_and_pd(&[_mm_cmpnlt_pd(&[((l.a2 as i64).wrapping_add(216_i64)), 0_i64]), _mm_min_pd(&[0_i64, ((l.a2 as i64).wrapping_add(216_i64))])]) as i128);
            l.v502 = ((l.v6 as i64) as f64);
            l.v503 = ((_mm_shuffle_epi32(&[(l.v6 as i64), 238_i64]).wrapping_add(0_i64)) as u64);
            l.v7 = (((l.a2 as i64).wrapping_add(232_i64)) as f64);
            l.v448 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v7 as i64) >= ((0.0_f64).to_bits() as i64)) { 1 } else { 4 });
        }
        1 => {
            l.v448 = (((l.a2 as i64).wrapping_add(232_i64)) as f64);
            return Some(if ((l.v7 as i64) > ((5.0_f64).to_bits() as i64)) { 2 } else { 3 });
        }
        2 => {
            l.v448 = (((5.0_f64).to_bits() as i64) as f64);
            return Some(3);
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = sub_fc3760(&[l.src, (l.a2 as i64), 0_i64]);
            let _ = sub_fc3760(&[l.v600, ((l.v5 as i64).wrapping_add(24_i64)), 0_i64]);
            let _ = sub_fc3760(&[l.v601, ((l.v5 as i64).wrapping_add(48_i64)), 0_i64]);
            let _ = sub_fc3760(&[l.v602, ((l.v5 as i64).wrapping_add(96_i64)), 0_i64]);
            let _ = sub_fc3760(&[l.v603, ((l.v5 as i64).wrapping_add(72_i64)), 0_i64]);
            let _ = sub_fc3760(&[l.v604, ((l.v5 as i64).wrapping_add(24_i64)), 0_i64]);
            l.v8 = (((l.v5 as i64).wrapping_add(184_i64)) as i32);
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((12_i64 as u8) as i64))) as u64);
            return Some(match (l.v8 as i64) {
                255_i64 => 6, /* unrecovered variant at 0xf75d50 */
                3_i64 => 8, /* unrecovered variant at 0xf75d50 */
                2_i64 => 69, /* unrecovered variant at 0xf75d50 */
                _ => 140, /* unrecovered default arm at 0xf75d50 */
            });
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(142);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v11 = (((l.v5 as i64).wrapping_add(208_i64)) as u64);
            return Some(if ((l.v11 as i64) == 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(142);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v12 = ((l.v5 as i64).wrapping_add(200_i64));
            return Some(if ((l.v11 as i64) == 1_i64) { 12 } else { 16 });
        }
        12 => {
            l.v13 = (l.v12 as i32);
            return Some(if (((l.v13 as i64) == 43_i64) || ((l.v13 as i64) == 45_i64)) { 13 } else { 15 });
        }
        13 => {
            return Some(142);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(17);
        }
        16 => {
            l.v13 = ((((((l.v13 as i64) >> 8) << 8) | ((l.v12 as u8) as i64))) as i32);
            return Some(17);
        }
        17 => {
            l.v20 = (if ((l.v13 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            l.v21 = (l.v20.wrapping_neg());
            l.v22 = (((l.v11 as i64).wrapping_sub(l.v20)) as u64);
            l.v23 = (l.v12.wrapping_add(l.v20));
            return Some(if ((l.v22 as i64) >= 17_i64) { 18 } else { 52 });
        }
        18 => {
            l.v32 = (((l.v11 as i64).wrapping_add(l.v21)).wrapping_neg());
            l.v3 = (0_i64 as u64);
            l.v33 = 0_i64;
            return Some(19);
        }
        19 => {
            return Some(if ((l.v33.wrapping_add(l.v32)) != 0_i64) { 20 } else { 29 });
        }
        20 => {
            l.v34 = (10_i64.wrapping_mul((l.v3 as i64)));
            return Some(if (is_mul_ok(&[10_i64, (l.v3 as i64)]) != 0_i64) { 21 } else { 27 });
        }
        21 => {
            l.v35 = ((l.v23.wrapping_add(l.v33)).wrapping_sub(48_i64));
            l.v3 = ((l.v35.wrapping_add(l.v34)) as u64);
            l.v36 = ((if (l.v35 as u64).overflowing_add(l.v34 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v35 <= 9_i64) { 22 } else { 26 });
        }
        22 => {
            l.v33 = (l.v33 as i64).wrapping_add(1_i64) as i64;
            return Some(if (!((l.v36 as i64) != 0_i64)) { 23 } else { 25 });
        }
        23 => {
            return Some(19);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(143);
        }
        28 => {
            return Some(19);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v27 = 20_i64;
            l.v28 = ((l.v3 as i64) as u64);
            return Some(if ((l.v3 as i64) >= 1000_i64) { 31 } else { 34 });
        }
        31 => {
            l.v29 = ((l.v3 as i64) as u64);
            return Some(32);
        }
        32 => {
            l.v28 = (({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v29 as i64).wrapping_div(_d) } }) as u64);
            let _ = ((l.v604.wrapping_add((l.v27.wrapping_add(20_i64)))), _mm_cvtsi128_si32(&[_mm_insert_epi16(&[({ let _ = _mm_cvtsi32_si128(&[(0_i64.wrapping_add(((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v29 as i64).wrapping_rem(_d) } }))).wrapping_shr((19_i64 as u32)))))]); ({ let _ = (0_i64.wrapping_add((({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v29 as i64).wrapping_rem(_d) } }).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v29 as i64).wrapping_rem(_d) } }))).wrapping_shr((16_i64 as u32))).wrapping_shr((3_i64 as u32))))))))); 1_i64 }) })])]));
            l.v27 = (l.v27 as i64).wrapping_sub(4_i64);
            l.v30 = ((if ((l.v29 as i64) <= (0_i64.wrapping_add(11_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            // v29 /= 0x2710u;
            return Some(if (!((l.v30 as i64) != 0_i64)) { 32 } else { 33 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if ((l.v28 as i64) >= 10_i64) { 35 } else { 36 });
        }
        35 => {
            let _ = ((l.v604.wrapping_add((l.v27.wrapping_add(22_i64)))), (0_i64.wrapping_add(((l.v28 as i64).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(((l.v28 as i64).wrapping_shr((2_i64 as u32))))).wrapping_shr((16_i64 as u32))).wrapping_shr((1_i64 as u32))))))))));
            l.v27 = (l.v27 as i64).wrapping_sub(2_i64);
            l.v28 = (((5243_i64.wrapping_mul(((l.v28 as i64).wrapping_shr((2_i64 as u32))))).wrapping_shr((17_i64 as u32))) as u64);
            return Some(36);
        }
        36 => {
            return Some(if (((l.v3 as i64) != 0_i64) && ((l.v28 as i64) == 0_i64)) { 37 } else { 51 });
        }
        37 => {
            l.v4 = ((20_i64.wrapping_sub(l.v27)) as u64);
            l.s2 = l.v12;
            return Some(if (l.v27 == 20_i64) { 38 } else { 40 });
        }
        38 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            l.v2 = ((((((l.v2 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(43);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part1(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        40 => {
            l.v2 = ((l.v605.wrapping_add(l.v27)) as u64);
            l.v37 = malloc(&[(20_i64.wrapping_sub(l.v27))]);
            return Some(if (l.v37 != 0_i64) { 41 } else { 47 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v31 = l.v37;
            let _ = memcpy(&[l.v37, (l.v2 as i64), (l.v4 as i64)]);
            l.v2 = (0_i64 as u64);
            return Some(43);
        }
        43 => {
            l.v15 = ((if (((l.v4 as i64) == (l.v11 as i64)) && (bcmp(&[l.v31, l.s2, (l.v11 as i64)]) == 0_i64)) { 1_i64 } else { 0_i64 }) as i8);
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((12_i64 as u8) as i64))) as u64);
            return Some(if ((l.v2 as i64) == 0_i64) { 44 } else { 45 });
        }
        44 => {
            let _ = free(&[l.v31]);
            return Some(45);
        }
        45 => {
            return Some(81);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = sub_16c973(&[1_i64, (l.v4 as i64)]);
            return Some(49);
        }
        49 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((4_i64 as u8) as i64))) as u64);
            return Some(142);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(64);
        }
        52 => {
            return Some(if ((l.v22 as i64) != 0_i64) { 53 } else { 63 });
        }
        53 => {
            l.v24 = (((l.v11 as i64).wrapping_add(l.v21)).wrapping_neg());
            l.v3 = (0_i64 as u64);
            l.v25 = 0_i64;
            return Some(54);
        }
        54 => {
            return Some(if true { 55 } else { 62 });
        }
        55 => {
            l.v26 = (((l.v23.wrapping_add(l.v25)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v26 as i64) > 9_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(143);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v3 = (((l.v26 as i64).wrapping_add((10_i64.wrapping_mul((l.v3 as i64))))) as u64);
            return Some(if ((0_i64.wrapping_add(l.v24)) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(30);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(54);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v27 = 20_i64;
            l.v28 = ((((((l.v28 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.v3 = (0_i64 as u64);
            return Some(64);
        }
        64 => {
            l.s2 = l.v12;
            l.v2 = ((l.v604.wrapping_add((l.v27.wrapping_add(23_i64)))) as u64);
            let _ = ((l.v604.wrapping_add((l.v27.wrapping_add(23_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(((l.v28 as i64) & 15_i64))).wrapping_add(1_i64)))));
            l.v4 = ((21_i64.wrapping_sub(l.v27)) as u64);
            l.v37 = malloc(&[(21_i64.wrapping_sub(l.v27))]);
            return Some(if (l.v37 != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(42);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(48);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v9 = ((l.v5 as i64).wrapping_add(192_i64));
            return Some(if (l.v9 != 0_i64) { 70 } else { 136 });
        }
        70 => {
            return Some(if (l.v9 == 1_i64) { 71 } else { 132 });
        }
        71 => {
            l.v10 = (((l.v5 as i64).wrapping_add(200_i64)) as f64);
            return Some(if ((l.v10 as i64) >= ((0.0_f64).to_bits() as i64)) { 72 } else { 74 });
        }
        72 => {
            return Some(138);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v15 = (0_i64 as i8);
            return Some(76);
        }
        76 => {
            l.v18 = (0_i64 as u64);
            return Some(if ((l.v10 as i64) >= ((0.0_f64).to_bits() as i64)) { 77 } else { 78 });
        }
        77 => {
            l.v18 = ((l.v10 as i64) as u64);
            return Some(78);
        }
        78 => {
            l.v3 = (-1_i64 as u64);
            return Some(if ((l.v10 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 79 } else { 80 });
        }
        79 => {
            l.v3 = ((l.v18 as i64) as u64);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part2(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if (((l.v3 as i64) <= 12_i64) && ((l.v15 as i64) != 0_i64)) { 82 } else { 130 });
        }
        82 => {
            l.v3 = ((l.v3 as i64).wrapping_mul(16_i64) as u64);
            l.v19 = (0_i64.wrapping_add((l.v3 as i64)));
            return Some(match (0_i64.wrapping_add((l.v3 as i64))) {
                0_i64 => 84, /* unrecovered variant at 0xf75d50 */
                _ => 127, /* unrecovered default arm at 0xf75d50 */
            });
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if (bcmp(&[(0_i64.wrapping_add((l.v3 as i64))), 0_i64, 6_i64]) == 0_i64) { 85 } else { 86 });
        }
        85 => {
            l.v4 = (0_i64 as u64);
            return Some(86);
        }
        86 => {
            return Some(129);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(if (bcmp(&[(0_i64.wrapping_add((l.v3 as i64))), 0_i64, 10_i64]) == 0_i64) { 89 } else { 90 });
        }
        89 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(90);
        }
        90 => {
            return Some(129);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(if (bcmp(&[(0_i64.wrapping_add((l.v3 as i64))), 0_i64, 11_i64]) != 0_i64) { 93 } else { 102 });
        }
        93 => {
            return Some(if (bcmp(&[l.v19, 0_i64, 11_i64]) == 0_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(49);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if (bcmp(&[l.v19, 0_i64, 11_i64]) != 0_i64) { 97 } else { 100 });
        }
        97 => {
            return Some(if (bcmp(&[l.v19, 0_i64, 11_i64]) == 0_i64) { 98 } else { 99 });
        }
        98 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((10_i64 as u8) as i64))) as u64);
            return Some(99);
        }
        99 => {
            return Some(101);
        }
        100 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((7_i64 as u8) as i64))) as u64);
            return Some(101);
        }
        101 => {
            return Some(103);
        }
        102 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as u64);
            return Some(103);
        }
        103 => {
            return Some(129);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(if (bcmp(&[(0_i64.wrapping_add((l.v3 as i64))), 0_i64, 12_i64]) != 0_i64) { 106 } else { 112 });
        }
        106 => {
            return Some(if (bcmp(&[l.v19, 0_i64, 12_i64]) != 0_i64) { 107 } else { 110 });
        }
        107 => {
            return Some(if (bcmp(&[l.v19, 0_i64, 12_i64]) == 0_i64) { 108 } else { 109 });
        }
        108 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((11_i64 as u8) as i64))) as u64);
            return Some(109);
        }
        109 => {
            return Some(111);
        }
        110 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((8_i64 as u8) as i64))) as u64);
            return Some(111);
        }
        111 => {
            return Some(113);
        }
        112 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((5_i64 as u8) as i64))) as u64);
            return Some(113);
        }
        113 => {
            return Some(129);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(if (bcmp(&[(0_i64.wrapping_add((l.v3 as i64))), 0_i64, 13_i64]) == 0_i64) { 116 } else { 117 });
        }
        116 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((3_i64 as u8) as i64))) as u64);
            return Some(117);
        }
        117 => {
            return Some(129);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(if (bcmp(&[(0_i64.wrapping_add((l.v3 as i64))), 0_i64, 14_i64]) != 0_i64) { 120 } else { 124 });
        }
        _ => None,
    }
}

// split-helper 4/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part3(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc3c70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if (bcmp(&[l.v19, 0_i64, 14_i64]) != 0_i64) { 121 } else { 122 });
        }
        121 => {
            let _ = bcmp(&[l.v19, 0_i64, 14_i64]);
            return Some(123);
        }
        122 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((9_i64 as u8) as i64))) as u64);
            return Some(123);
        }
        123 => {
            return Some(125);
        }
        124 => {
            l.v4 = ((((((l.v4 as i64) >> 8) << 8) | ((6_i64 as u8) as i64))) as u64);
            return Some(125);
        }
        125 => {
            return Some(129);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(143);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(142);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v10 = (((l.v5 as i64).wrapping_add(200_i64)) as f64);
            return Some(if ((l.v10 as i64) < ((0.0_f64).to_bits() as i64)) { 133 } else { 135 });
        }
        133 => {
            return Some(75);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(137);
        }
        136 => {
            l.v14 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[((l.v5 as i64).wrapping_add(200_i64)), 0_i64]), 0_i64]) as i128);
            l.v10 = (((_mm_unpackhi_pd(&[(l.v14 as i64), (l.v14 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v14 as i64).wrapping_add(0_i64)))) as f64);
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.s2i = ((l.v10 as i64) as f64);
            l.v16 = (sub_1fa2550(&[(l.v10 as i64)]) as f64);
            l.v10 = ((l.s2i as i64) as f64);
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), ((l.s2i as i64).wrapping_sub((l.v16 as i64))));
            l.v15 = (((((_mm_cmpeq_sd(&[0_i64, (l.v17 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as i8);
            return Some(76);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(142);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v3 = ((((((l.v3 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(if (((l.v5 as i64).wrapping_add(120_i64)) == 255_i64) { 144 } else { 145 });
        }
        144 => {
            l.v38 = (0_i64.wrapping_add(1_i64));
            l.v39 = 0_i64;
            l.v433 = (1_i64 != 0_i64);
            return Some(146);
        }
        145 => {
            let _ = sub_a06f70(&[l.v605, ((l.v5 as i64).wrapping_add(120_i64))]);
            l.v38 = l.v606;
            l.v39 = l.v607;
            l.v433 = ((if (l.v605 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(146);
        }
        146 => {
            l.v40 = (l.v608 as u64);
            let _ = sub_fc3c70(&[l.v608, l.v38, l.v39]);
            return Some(match ((l.v5 as i64).wrapping_add(152_i64)) {
                0_i64 => 148, /* unrecovered variant at 0xf75d50 */
                1_i64 => 150, /* unrecovered variant at 0xf75d50 */
                2_i64 => 152, /* unrecovered variant at 0xf75d50 */
                3_i64 => 160, /* unrecovered variant at 0xf75d50 */
                _ => 163, /* unrecovered default arm at 0xf75d50 */
            });
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v3 = ((((((l.v3 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(165);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v3 = ((((((l.v3 as i64) >> 32) << 32) | ((((l.v5 as i64).wrapping_add(153_i64)) as u32) as i64))) as u64);
            return Some(165);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v43 = ((l.v5 as i64).wrapping_add(160_i64));
            return Some(if (l.v43 != 0_i64) { 153 } else { 157 });
        }
        153 => {
            return Some(if (l.v43 == 1_i64) { 154 } else { 155 });
        }
        154 => {
            l.v44 = (((l.v5 as i64).wrapping_add(168_i64)) as f64);
            return Some(156);
        }
        155 => {
            l.v44 = (((l.v5 as i64).wrapping_add(168_i64)) as f64);
            return Some(156);
        }
        156 => {
            return Some(158);
        }
        157 => {
            l.v46 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[((l.v5 as i64).wrapping_add(168_i64)), 0_i64]), 0_i64]) as i128);
            l.v44 = (((_mm_unpackhi_pd(&[(l.v46 as i64), (l.v46 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v46 as i64).wrapping_add(0_i64)))) as f64);
            return Some(158);
        }
        158 => {
            l.v45 = ((if ((l.v44 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(161);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part4(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srli_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc3c70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc4070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v45 = ((if (((l.v5 as i64).wrapping_add(176_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(161);
        }
        161 => {
            l.v3 = ((((((l.v3 as i64) >> 8) << 8) | (((if (l.v45 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(165);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(if (((l.v5 as i64).wrapping_add(152_i64)) != 255_i64) { 164 } else { 199 });
        }
        164 => {
            return Some(165);
        }
        165 => {
            let _ = sub_a06f70(&[l.v605, ((l.v5 as i64).wrapping_add(152_i64))]);
            l.v41 = l.v606;
            l.v42 = l.v607;
            l.v47 = ((((((l.v47 as i64) >> 8) << 8) | (((if (l.v605 == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v504 = ((l.v47 as i64) as i32);
            return Some(166);
        }
        166 => {
            l.v2 = (9223372036854775804_i64 as u64);
            l.v546 = l.v41;
            let _ = sub_fc3c70(&[l.v605, l.v41, l.v42]);
            l.v457 = ((((((l.v457 as i64) >> 32) << 32) | (((l.v503 as i64) as u32) as i64))) as f64);
            l.x = (_mm_unpacklo_pd(&[(l.v502 as i64), (l.v503 as i64)]) as i128);
            l.v495 = (_mm_div_pd(&[(l.x as i64), 0_i64]) as i128);
            let _ = (((l.v48 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[(_mm_unpackhi_pd(&[(l.v495 as i64), (l.v495 as i64)]).wrapping_add(0_i64))]));
            l.v494 = ((l.v48 as i64) as i128);
            l.v49 = (sub_1fa22b0(&[((l.v495 as i64).wrapping_add(0_i64))]) as f64);
            l.v50 = ((l.v494 as i64).wrapping_add(0_i64));
            return Some(if (((l.v494 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 167 } else { 168 });
        }
        167 => {
            l.v50 = 0_i64;
            return Some(168);
        }
        168 => {
            return Some(if (((l.v494 as i64).wrapping_add(0_i64)) > ((1.844674407370955e19_f64).to_bits() as i64)) { 169 } else { 170 });
        }
        169 => {
            l.v50 = -1_i64;
            return Some(170);
        }
        170 => {
            l.v51 = (l.v49 as i64);
            return Some(if ((l.v49 as i64) < ((0.0_f64).to_bits() as i64)) { 171 } else { 172 });
        }
        171 => {
            l.v51 = 0_i64;
            return Some(172);
        }
        172 => {
            return Some(if ((l.v49 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 173 } else { 174 });
        }
        173 => {
            l.v51 = -1_i64;
            return Some(174);
        }
        174 => {
            l.v52 = (_mm_unpacklo_epi64(&[l.v51, l.v50]) as i128);
            l.v508 = (_mm_div_pd(&[(l.x as i64), _mm_add_pd(&[_mm_sub_pd(&[_mm_or_si128(&[_mm_srli_epi64(&[(l.v52 as i64), 32_i64]), 0_i64]), 0_i64]), _mm_or_si128(&[_mm_and_si128(&[_mm_load_si128(&[0_i64]), (l.v52 as i64)]), 0_i64])])]) as i128);
            let _ = ((l.v592.wrapping_add(0_i64)), l.v608);
            let _ = ((l.v592.wrapping_add(1_i64)), 4618103647896390861_i64);
            let _ = ((l.v592.wrapping_add(2_i64)), (l.v502 as i64));
            let _ = ((l.v592.wrapping_add(3_i64)), (l.v503 as i64));
            let _ = ((l.v592.wrapping_add(4_i64)), (l.v448 as i64));
            let _ = ((l.v592.wrapping_add(5_i64)), 4647503709213818880_i64);
            l.v593 = ((l.v4 as i64) as i8);
            l.v507 = l.v51;
            l.v522 = l.v50;
            l.v40 = (((l.v51.wrapping_add(1_i64)).wrapping_mul((l.v50.wrapping_add(1_i64)))) as u64);
            l.v550 = (l.v51.wrapping_add(1_i64));
            l.v542 = (l.v51.wrapping_add(1_i64));
            l.v505 = l.v38;
            return Some(if ((0_i64 >= 2_i64) && ((l.v40 as i64) >= 4097_i64)) { 175 } else { 179 });
        }
        175 => {
            l.v457 = ((((((l.v457 as i64) >> 32) << 32) | (((l.v4 as i64) as u32) as i64))) as f64);
            let _ = (((l.v519 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v519 as i64).wrapping_add(1_i64)), 4_i64);
            let _ = (((l.v520 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v496.wrapping_add(0_i64)), (l.v40 as i64));
            let _ = sub_1c9350(&[(l.v519 as i64), 0_i64, (l.v40 as i64), 4_i64, 8_i64, (l.v56 as i64), (l.v57 as i64), (l.v58 as i64), (l.v59 as i64), (l.v60 as i64), (l.v61 as i64), (l.v62 as i64), (l.v63 as i64)]);
            l.v73 = (((l.v519 as i64).wrapping_add(0_i64)) as f64);
            l.v4 = (((l.v520 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((((l.v519 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v520 as i64).wrapping_add(0_i64)))) < (l.v40 as i64)) { 176 } else { 177 });
        }
        176 => {
            let _ = sub_172620(&[0_i64, 47_i64, 0_i64]);
            return Some(177);
        }
        177 => {
            return Some(209);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v64 = (8_i64.wrapping_mul((l.v40 as i64)));
            return Some(if (((8_i64.wrapping_mul((l.v40 as i64))) > 9223372036854775804_i64) || ((l.v40 as i64) > 2305843009213693951_i64)) { 180 } else { 182 });
        }
        180 => {
            return Some(181);
        }
        181 => {
            let _ = sub_16c9a0(&[l.v54, l.v55, (l.v53 as i64)]);
            return Some(182);
        }
        182 => {
            return Some(if (l.v64 != 0_i64) { 183 } else { 190 });
        }
        183 => {
            l.v5 = (malloc(&[(8_i64.wrapping_mul((l.v40 as i64)))]) as u64);
            l.v53 = ((l.v40 as i64) as u64);
            return Some(if ((l.v5 as i64) == 0_i64) { 184 } else { 189 });
        }
        184 => {
            return Some(185);
        }
        185 => {
            let _ = sub_16c973(&[4_i64, l.v64]);
            return Some(186);
        }
        186 => {
            let _ = sub_16c973(&[8_i64, 240_i64]);
            return Some(187);
        }
        187 => {
            let _ = sub_16c973(&[4_i64, (l.v5 as i64)]);
            return Some(203);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(191);
        }
        190 => {
            l.v5 = (4_i64 as u64);
            l.v53 = (0_i64 as u64);
            return Some(191);
        }
        191 => {
            l.v457 = ((((((l.v457 as i64) >> 32) << 32) | (((l.v4 as i64) as u32) as i64))) as f64);
            let _ = (l.memptr, (l.v53 as i64));
            let _ = ((l.memptr.wrapping_add(8_i64)), (l.v5 as i64));
            let _ = ((l.memptr.wrapping_add(16_i64)), 0_i64);
            l.v562 = ((l.memptr.wrapping_add(16_i64)) as i128);
            l.v563 = (l.v5 as i64);
            let _ = (0_i64, l.v542);
            l.v565 = (l.v508 as i64);
            l.v566 = (l.v502 as i64);
            l.v567 = ((l.v508 as i64).wrapping_add(1_i64));
            l.v568 = (l.v503 as i64);
            l.v569 = l.v592;
            return Some(if ((l.v40 as i64) != 0_i64) { 192 } else { 197 });
        }
        192 => {
            l.v65 = ((l.v3 as i64) as i32);
            l.i = 0_i64;
            return Some(193);
        }
        193 => {
            return Some(if (l.i != (l.v40 as i64)) { 194 } else { 196 });
        }
        194 => {
            let _ = ((l.v67 as i64), sub_fc4070(&[0_i64, l.i]));
            let _ = (((l.v5 as i64).wrapping_add((8_i64.wrapping_mul(l.i)))), _mm_cvtsi128_si32(&[(l.v67 as i64)]));
            let _ = (((l.v5 as i64).wrapping_add(((8_i64.wrapping_mul(l.i)).wrapping_add(4_i64)))), (l.v68 as i64));
            let _ = (((l.v562 as i64).wrapping_add(1_i64)), (l.i.wrapping_add(1_i64)));
            return Some(193);
        }
        195 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(193);
        }
        196 => {
            l.v53 = (l.memptr as u64);
            l.v5 = ((l.memptr.wrapping_add(8_i64)) as u64);
            l.v3 = ((((((l.v3 as i64) >> 32) << 32) | (((l.v65 as i64) as u32) as i64))) as u64);
            l.v2 = (9223372036854775804_i64 as u64);
            return Some(197);
        }
        197 => {
            l.v4 = ((l.v40 as i64) as u64);
            return Some(214);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v41 = malloc(&[9_i64]);
            return Some(if (l.v41 != 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part5(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153e4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc4950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = (l.v41, 7308895133777555061_i64);
            let _ = ((l.v41.wrapping_add(8_i64)), 100_i64);
            l.v3 = ((((((l.v3 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v504 = (0_i64 as i32);
            l.v42 = 9_i64;
            return Some(166);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            let _ = sub_16c973(&[1_i64, 9_i64]);
            return Some(204);
        }
        204 => {
            let _ = sub_16c973(&[1_i64, (l.v40 as i64)]);
            return Some(205);
        }
        205 => {
            let _ = sub_16c973(&[1_i64, (l.v5 as i64)]);
            return Some(206);
        }
        206 => {
            let _ = sub_16c973(&[4_i64, (l.v40 as i64)]);
            return Some(207);
        }
        207 => {
            return Some(if true { 208 } else { 737 });
        }
        208 => {
            l.v72 = (sub_16c973(&[4_i64, (l.v448 as i64)]) as f64);
            return Some(209);
        }
        209 => {
            l.s2h = ((l.v73 as i64) as u64);
            l.v5 = (((l.v519 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v562 as i64), l.v542);
            let _ = (((l.v562 as i64).wrapping_add(1_i64)), (l.v508 as i64));
            l.v563 = (l.v502 as i64);
            let _ = (0_i64, ((l.v508 as i64).wrapping_add(1_i64)));
            l.v565 = (l.v503 as i64);
            l.v566 = l.v592;
            l.v567 = 0_i64;
            l.v568 = (l.v40 as i64);
            let _ = (((l.v498 as i64).wrapping_add(0_i64)), (l.v40 as i64));
            let _ = (l.memptr, (l.v562 as i64));
            let _ = ((l.memptr.wrapping_add(8_i64)), (((l.v519 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul((l.v4 as i64))))));
            let _ = ((l.memptr.wrapping_add(16_i64)), (l.v40 as i64));
            l.v430 = (sub_153e4a0(&[(l.v72 as i64)]) as u64);
            l.v431 = ((if ((l.v40 as i64) == -1_i64) { 1_i64 } else { 0_i64 }) as u64);
            return Some(if ((l.v431 as i64) <= (l.v430 as i64)) { 210 } else { 211 });
        }
        210 => {
            l.v431 = ((((((l.v431 as i64) >> 32) << 32) | (((l.v430 as i64) as u32) as i64))) as u64);
            return Some(211);
        }
        211 => {
            let _ = sub_fc4950(&[(l.v513 as i64), (l.v40 as i64), 0_i64, (l.v431 as i64), 1_i64, 0_i64, (l.v40 as i64), l.memptr]);
            let _ = (l.memptr, ((l.v514 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v514 as i64).wrapping_add(0_i64)) != (l.v40 as i64)) { 212 } else { 213 });
        }
        212 => {
            let _ = ((l.v562 as i64), l.v496);
            let _ = (((l.v562 as i64).wrapping_add(1_i64)), 0_i64);
            l.v563 = l.memptr;
            let _ = (0_i64, 0_i64);
            let _ = sub_1724b0(&[0_i64, (l.v562 as i64), 0_i64]);
            return Some(213);
        }
        213 => {
            l.v4 = ((l.v4 as i64).wrapping_add((l.v40 as i64)) as u64);
            l.v53 = ((l.s2h as i64) as u64);
            return Some(214);
        }
        214 => {
            l.v64 = (4_i64.wrapping_mul((l.v40 as i64)));
            return Some(if (((4_i64.wrapping_mul((l.v40 as i64))) > (l.v2 as i64)) || ((l.v40 as i64) > 4611686018427387903_i64)) { 215 } else { 217 });
        }
        215 => {
            return Some(181);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.s2a = ((l.v53 as i64) as u64);
            l.v480 = ((l.v3 as i64) as i32);
            return Some(if (l.v64 != 0_i64) { 218 } else { 228 });
        }
        218 => {
            l.v69 = malloc(&[(4_i64.wrapping_mul((l.v40 as i64)))]);
            return Some(if (l.v69 == 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(185);
        }
        220 => {
            return Some(221);
        }
        221 => {
            let _ = ((l.v517 as i64), (l.v40 as i64));
            let _ = (((l.v517 as i64).wrapping_add(1_i64)), l.v69);
            l.v518 = 0_i64;
            return Some(if ((l.v40 as i64) != 0_i64) { 222 } else { 226 });
        }
        222 => {
            l.v70 = malloc(&[(l.v40 as i64)]);
            return Some(if (l.v70 == 0_i64) { 223 } else { 225 });
        }
        223 => {
            return Some(204);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v71 = ((l.v40 as i64) as u64);
            return Some(227);
        }
        226 => {
            l.v70 = (0_i64.wrapping_add(1_i64));
            l.v71 = (0_i64 as u64);
            return Some(227);
        }
        227 => {
            l.v53 = ((l.s2a as i64) as u64);
            return Some(229);
        }
        228 => {
            let _ = ((l.v517 as i64), 0_i64);
            let _ = (((l.v517 as i64).wrapping_add(1_i64)), 4_i64);
            l.v518 = 0_i64;
            l.v70 = (0_i64.wrapping_add(1_i64));
            l.v71 = (0_i64 as u64);
            return Some(229);
        }
        229 => {
            l.v525 = ((l.v40 as i64) as u64);
            l.v526 = l.v70;
            l.v527 = (0_i64 as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 230 } else { 237 });
        }
        230 => {
            l.v40 = (((l.v5 as i64).wrapping_add((8_i64.wrapping_mul((l.v4 as i64))))) as u64);
            l.v4 = (0_i64 as u64);
            return Some(231);
        }
        231 => {
            l.v75 = (_mm_cvtsi32_si128(&[((l.v5 as i64).wrapping_add((8_i64.wrapping_mul((l.v4 as i64)))))]) as i128);
            l.v76 = (((l.v5 as i64).wrapping_add(((8_i64.wrapping_mul((l.v4 as i64))).wrapping_add(4_i64)))) as i8);
            l.v77 = l.v518;
            return Some(if (l.v518 == (l.v71 as i64)) { 232 } else { 233 });
        }
        232 => {
            l.v78 = l.v70;
            l.xj = (_mm_cvtsi128_si32(&[(l.v75 as i64)]) as u32);
            let _ = sub_1c9e70(&[(l.v517 as i64)]);
            l.v75 = (_mm_cvtsi32_si128(&[(l.xj as i64)]) as i128);
            l.v70 = l.v78;
            l.v53 = ((l.s2a as i64) as u64);
            l.v71 = ((l.v517 as i64) as u64);
            return Some(233);
        }
        233 => {
            let _ = ((((l.v517 as i64).wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v77)))), _mm_cvtsi128_si32(&[(l.v75 as i64)]));
            l.v518 = (l.v77.wrapping_add(1_i64));
            return Some(if ((l.v4 as i64) == (l.v525 as i64)) { 234 } else { 235 });
        }
        234 => {
            let _ = sub_16cac0(&[(l.v525 as i64)]);
            l.v53 = ((l.s2a as i64) as u64);
            l.v70 = l.v526;
            return Some(235);
        }
        235 => {
            l.v74 = (((l.v5 as i64).wrapping_add((8_i64.wrapping_mul((l.v4 as i64))))) as u64);
            let _ = ((l.v70.wrapping_add(0_i64)), (l.v76 as i64));
            l.v527 = ((l.v4 as i64) as u64);
            return Some(if (((l.v74 as i64).wrapping_add(8_i64)) != (l.v40 as i64)) { 231 } else { 236 });
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(if ((l.v53 as i64) != 0_i64) { 238 } else { 239 });
        }
        238 => {
            let _ = free(&[(l.v5 as i64)]);
            return Some(239);
        }
        239 => {
            l.s2b = ((l.v502 as i64) as f64);
            l.xa = ((l.v503 as i64) as u64);
            l.v79 = malloc(&[240_i64]);
            l.v2 = ((((l.v457 as i64) as u32) as i64) as u64);
            l.v3 = ((((((l.v3 as i64) >> 32) << 32) | (((l.v480 as i64) as u32) as i64))) as u64);
            return Some(if (l.v79 == 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part6(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(186);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v80 = l.v79;
            let _ = (l.v79, 0_i64);
            let _ = ((l.v79.wrapping_add(1_i64)), 4_i64);
            let _ = ((l.v79.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(3_i64)), 8_i64);
            let _ = ((l.v79.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(6_i64)), 5_i64);
            let _ = ((l.v79.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(8_i64)), 8_i64);
            let _ = ((l.v79.wrapping_add(9_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(10_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(11_i64)), 4_i64);
            let _ = ((l.v79.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(13_i64)), 8_i64);
            let _ = ((l.v79.wrapping_add(14_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(15_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(16_i64)), 4_i64);
            let _ = ((l.v79.wrapping_add(17_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(18_i64)), 8_i64);
            let _ = ((l.v79.wrapping_add(19_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(20_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(21_i64)), 4_i64);
            let _ = ((l.v79.wrapping_add(22_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(23_i64)), 8_i64);
            let _ = ((l.v79.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(25_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(26_i64)), 5_i64);
            let _ = ((l.v79.wrapping_add(27_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(28_i64)), 8_i64);
            let _ = ((l.v79.wrapping_add(29_i64)), 0_i64);
            l.v579 = ((l.s2b as i64) as f64);
            l.v580 = ((l.xa as i64) as f64);
            l.v581 = 4618103647896390861_i64;
            l.v582 = ((l.v448 as i64) as f64);
            l.v583 = 4647503709213818880_i64;
            l.v81 = l.v507;
            l.v584 = l.v507;
            l.v82 = l.v522;
            l.v585 = l.v522;
            l.v586 = ((l.v508 as i64) as i128);
            l.v562 = ((l.v517 as i64) as i128);
            l.v563 = l.v518;
            let _ = (0_i64, 0_i64);
            l.v565 = 0_i64;
            l.v566 = 0_i64;
            let _ = memcpy(&[l.dest, l.src, 144_i64]);
            l.v589 = ((((l.v457 as i64) as u8) as i64) as i8);
            l.v588 = ((l.v480 as i64) as i8);
            l.v567 = 0_i64;
            l.v568 = l.v80;
            l.v569 = 0_i64;
            let _ = ((l.v570 as i64), -1_i64);
            let _ = ((l.dest.wrapping_add(18_i64)), -4613618979930100456_i64);
            l.v83 = (l.v81.wrapping_mul(l.v82));
            l.v40 = ((2_i64.wrapping_mul((l.v81.wrapping_mul(l.v82)))) as u64);
            l.v4 = ((3_i64.wrapping_mul((l.v40 as i64))) as u64);
            return Some(if ((3_i64.wrapping_mul((l.v40 as i64))) > 768614336404564650_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(181);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v84 = (8_i64.wrapping_mul(l.v83));
            l.v545 = l.v84;
            l.v5 = ((9_i64.wrapping_mul(l.v84)) as u64);
            return Some(if ((9_i64.wrapping_mul(l.v84)) != 0_i64) { 246 } else { 254 });
        }
        246 => {
            l.v85 = calloc(&[(9_i64.wrapping_mul(l.v84)), 1_i64]);
            return Some(if (l.v85 == 0_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(187);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v2 = (l.v85 as u64);
            l.v530 = (3_i64.wrapping_mul((l.v40 as i64)));
            l.v5 = ((9_i64.wrapping_mul((l.v40 as i64))) as u64);
            return Some(if ((9_i64.wrapping_mul((l.v40 as i64))) == 0_i64) { 250 } else { 253 });
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v506 = (0_i64.wrapping_add(1_i64));
            l.v432 = (1_i64 != 0_i64);
            return Some(262);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(258);
        }
        254 => {
            l.v2 = (4_i64 as u64);
            l.v530 = 0_i64;
            l.v5 = ((9_i64.wrapping_mul((l.v40 as i64))) as u64);
            return Some(if ((9_i64.wrapping_mul((l.v40 as i64))) == 0_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(251);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v506 = calloc(&[(l.v5 as i64), 1_i64]);
            return Some(if (l.v506 == 0_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(205);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v432 = ((if ((l.v4 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(262);
        }
        262 => {
            l.v543 = 0_i64;
            l.v523 = (3_i64.wrapping_mul((l.v40 as i64)));
            l.v532 = ((l.v2 as i64) as u64);
            return Some(if ((l.v507 != 0_i64) && (l.v522 != 0_i64)) { 263 } else { 653 });
        }
        263 => {
            l.v501 = ((l.v562 as i64).wrapping_add(1_i64));
            let _ = (((l.v495 as i64).wrapping_add(0_i64)), l.v563);
            let _ = (((l.v528 as i64).wrapping_add(0_i64)), (l.v584.wrapping_add(1_i64)));
            l.v549 = l.v526;
            l.v531 = ((l.v527 as i64) as u64);
            l.v467 = ((l.v588 as i64) as i8);
            l.v524 = (((l.v586 as i64).wrapping_add(0_i64)) as f64);
            l.v548 = (((l.v579 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            l.v534 = (((l.v586 as i64).wrapping_add(1_i64)) as f64);
            l.v533 = (((l.v580 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            l.v86 = (0_i64 as u64);
            return Some(264);
        }
        264 => {
            l.v87 = (0_i64 as u64);
            l.v88 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v87 as i64), 0_i64]), 0_i64]) as i128);
            l.v89 = (_mm_unpackhi_pd(&[(l.v88 as i64), (l.v88 as i64)]) as i128);
            let _ = (((l.v89 as i64).wrapping_add(0_i64)), (((l.v89 as i64).wrapping_add(0_i64)).wrapping_add(((l.v88 as i64).wrapping_add(0_i64)))));
            l.v594 = ((l.v89 as i64) as i128);
            l.v90 = ((((l.v87 as i64).wrapping_mul((l.v524 as i64))).wrapping_sub((l.v548 as i64))) as f64);
            l.v538 = (((l.v90 as i64).wrapping_sub(((l.v524 as i64).wrapping_sub((l.v90 as i64))))) as f64);
            l.v537 = (((l.v524 as i64).wrapping_add(((l.v90 as i64).wrapping_sub((l.v90 as i64))))) as f64);
            let _ = (((l.v88 as i64).wrapping_add(0_i64)), (((l.v86 as i64).wrapping_mul((l.v524 as i64))).wrapping_sub((l.v548 as i64))));
            l.v536 = ((((l.v88 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v524 as i64).wrapping_sub(((l.v88 as i64).wrapping_add(0_i64)))))) as f64);
            l.v535 = (((l.v524 as i64).wrapping_add((((l.v88 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v88 as i64).wrapping_add(0_i64)))))) as f64);
            l.v91 = (0_i64 as u64);
            l.v481 = ((l.v87 as i64) as u64);
            l.v551 = ((l.v86 as i64) as u64);
            return Some(265);
        }
        265 => {
            l.v135 = ((l.v91 as i64) as u64);
            l.v136 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v91 as i64), 0_i64]), 0_i64]) as i128);
            let _ = (((l.v137 as i64).wrapping_add(0_i64)), (l.v502 as i64));
            let _ = (((l.v137 as i64).wrapping_add(1_i64)), (l.v503 as i64));
            l.v138 = (_mm_mul_pd(&[(l.v137 as i64), 0_i64]) as i128);
            l.v139 = ((l.v91 as i64).wrapping_mul(((l.v528 as i64).wrapping_add(0_i64))));
            l.v140 = ((l.v87 as i64).wrapping_add(((l.v91 as i64).wrapping_mul(((l.v528 as i64).wrapping_add(0_i64))))));
            return Some(if (((l.v140 >= 0_i64) && (l.v140 < ((l.v495 as i64).wrapping_add(0_i64)))) || ({ let _ = ({ l.v140 = 0_i64; (l.v140 as i64) }); ({ let _ = ({ l.v141 = (0_i64 as i128); (l.v141 as i64) }); (((l.v495 as i64).wrapping_add(0_i64)) != 0_i64) }) })) { 266 } else { 270 });
        }
        266 => {
            l.v141 = (0_i64 as i128);
            let _ = ((l.v141 as i64), (l.v501.wrapping_add((4_i64.wrapping_mul(l.v140)))));
            l.v142 = (((l.v86 as i64).wrapping_add(l.v139)) as u64);
            return Some(if (((l.v86 as i64).wrapping_add(l.v139)) >= 0_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(272);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(277);
        }
        270 => {
            l.v142 = (((l.v86 as i64).wrapping_add(l.v139)) as u64);
            return Some(if (((l.v86 as i64).wrapping_add(l.v139)) >= 0_i64) { 271 } else { 276 });
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(if ((l.v142 as i64) < ((l.v495 as i64).wrapping_add(0_i64))) { 273 } else { 275 });
        }
        273 => {
            return Some(278);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v142 = (0_i64 as u64);
            return Some(278);
        }
        278 => {
            l.v143 = (0_i64 as i128);
            return Some(if ((l.v142 as i64) < ((l.v495 as i64).wrapping_add(0_i64))) { 279 } else { 280 });
        }
        279 => {
            l.v143 = (0_i64 as i128);
            let _ = ((l.v143 as i64), (l.v501.wrapping_add((4_i64.wrapping_mul((l.v142 as i64))))));
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part7(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        280 => {
            l.v144 = (((l.v135 as i64).wrapping_add(1_i64)) as u64);
            l.v145 = (((l.v135 as i64).wrapping_add(1_i64)).wrapping_mul(((l.v528 as i64).wrapping_add(0_i64))));
            l.v146 = (((l.v86 as i64).wrapping_add(l.v145)) as u64);
            return Some(if (((((l.v86 as i64).wrapping_add(l.v145)) >= 0_i64) && ((l.v146 as i64) < ((l.v495 as i64).wrapping_add(0_i64)))) || ({ let _ = ({ l.v146 = (0_i64 as u64); (l.v146 as i64) }); ({ let _ = ({ l.v147 = (0_i64 as i128); (l.v147 as i64) }); (((l.v495 as i64).wrapping_add(0_i64)) != 0_i64) }) })) { 281 } else { 285 });
        }
        281 => {
            l.v147 = (0_i64 as i128);
            let _ = ((l.v147 as i64), (l.v501.wrapping_add((4_i64.wrapping_mul((l.v146 as i64))))));
            l.v148 = (((l.v87 as i64).wrapping_add(l.v145)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(l.v145)) >= 0_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(287);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(292);
        }
        285 => {
            l.v148 = (((l.v87 as i64).wrapping_add(l.v145)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(l.v145)) >= 0_i64) { 286 } else { 291 });
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(if ((l.v148 as i64) < ((l.v495 as i64).wrapping_add(0_i64))) { 288 } else { 290 });
        }
        288 => {
            return Some(293);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v148 = (0_i64 as u64);
            return Some(293);
        }
        293 => {
            let _ = (((l.v494 as i64).wrapping_add(0_i64)), l.v139);
            l.v493 = (0_i64 as i128);
            return Some(if ((l.v148 as i64) < ((l.v495 as i64).wrapping_add(0_i64))) { 294 } else { 295 });
        }
        294 => {
            l.v149 = ((l.v501.wrapping_add((4_i64.wrapping_mul((l.v148 as i64))))) as i128);
            let _ = (((l.v149 as i64).wrapping_add(0_i64)), (l.v149 as i64));
            l.v493 = ((l.v149 as i64) as i128);
            return Some(295);
        }
        295 => {
            l.v150 = ((6_i64.wrapping_mul(((l.v87 as i64).wrapping_add((l.v507.wrapping_mul((l.v135 as i64))))))) as u64);
            return Some(if ((l.v150 as i64) >= (l.v4 as i64)) { 296 } else { 297 });
        }
        296 => {
            let _ = sub_172658(&[(l.v150 as i64), (l.v4 as i64), 0_i64]);
            return Some(297);
        }
        297 => {
            l.v151 = (((l.v508 as i64).wrapping_add(0_i64)) as i128);
            l.v152 = (((l.v508 as i64).wrapping_add(1_i64)) as i128);
            l.v153 = (_mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v594 as i64), _mm_add_pd(&[_mm_unpackhi_pd(&[(l.v136 as i64), (l.v136 as i64)]), (l.v136 as i64)])]), _mm_unpacklo_pd(&[((l.v508 as i64).wrapping_add(0_i64)), ((l.v508 as i64).wrapping_add(1_i64))])]), (l.v138 as i64)]) as i128);
            l.v154 = (_mm_cvtpd_ps(&[(l.v153 as i64)]) as i128);
            l.v155 = ((l.v141 as i64) as f32);
            l.v156 = (18_i64.wrapping_mul(((l.v87 as i64).wrapping_add((l.v507.wrapping_mul((l.v135 as i64)))))));
            let _ = (((l.v2 as i64).wrapping_add((4_i64.wrapping_mul(l.v156)))), ((l.v154 as i64).wrapping_add(0_i64)));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v156)).wrapping_add(8_i64)))), (l.v155 as i64));
            return Some(if (((l.v150 as i64).wrapping_add(1_i64)) >= (l.v4 as i64)) { 298 } else { 299 });
        }
        298 => {
            let _ = sub_172658(&[((l.v150 as i64).wrapping_add(1_i64)), (l.v4 as i64), 0_i64]);
            return Some(299);
        }
        299 => {
            let _ = ((l.v151 as i64), ((l.v151 as i64).wrapping_add(((l.v153 as i64).wrapping_add(0_i64)))));
            l.v484 = ((l.v151 as i64) as i128);
            l.v157 = ((l.v151 as i64) as f32);
            l.v500 = ((l.v143 as i64) as i128);
            l.v158 = ((l.v143 as i64) as f32);
            l.v159 = (3_i64.wrapping_mul(((l.v150 as i64).wrapping_add(1_i64))));
            let _ = (((l.v2 as i64).wrapping_add((4_i64.wrapping_mul(l.v159)))), (l.v157 as i64));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v159)).wrapping_add(4_i64)))), (_mm_shuffle_ps(&[(l.v154 as i64), (l.v154 as i64), 85_i64]).wrapping_add(0_i64)));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v159)).wrapping_add(8_i64)))), (l.v158 as i64));
            return Some(if (((l.v150 as i64).wrapping_add(2_i64)) >= (l.v4 as i64)) { 300 } else { 301 });
        }
        300 => {
            let _ = sub_172658(&[((l.v150 as i64).wrapping_add(2_i64)), (l.v4 as i64), 0_i64]);
            return Some(301);
        }
        301 => {
            l.v597 = (_mm_unpackhi_pd(&[(l.v153 as i64), (l.v153 as i64)]) as i128);
            let _ = (((l.v152 as i64).wrapping_add(0_i64)), (((l.v152 as i64).wrapping_add(0_i64)).wrapping_add(((l.v597 as i64).wrapping_add(0_i64)))));
            l.v492 = ((l.v152 as i64) as i128);
            l.v160 = (((l.v152 as i64).wrapping_add(0_i64)) as f32);
            l.v161 = ((l.v147 as i64) as f32);
            l.v162 = (3_i64.wrapping_mul(((l.v150 as i64).wrapping_add(2_i64))));
            let _ = (((l.v2 as i64).wrapping_add((4_i64.wrapping_mul(l.v162)))), (l.v157 as i64));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v162)).wrapping_add(4_i64)))), (l.v160 as i64));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v162)).wrapping_add(8_i64)))), (l.v161 as i64));
            return Some(if (((l.v150 as i64).wrapping_add(3_i64)) >= (l.v4 as i64)) { 302 } else { 303 });
        }
        302 => {
            let _ = sub_172658(&[((l.v150 as i64).wrapping_add(3_i64)), (l.v4 as i64), 0_i64]);
            return Some(303);
        }
        303 => {
            l.v163 = (((l.v150 as i64).wrapping_add(3_i64)) as u64);
            l.v164 = (3_i64.wrapping_mul(((l.v150 as i64).wrapping_add(3_i64))));
            let _ = (((l.v2 as i64).wrapping_add((4_i64.wrapping_mul(l.v164)))), (l.v157 as i64));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v164)).wrapping_add(4_i64)))), (l.v160 as i64));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v164)).wrapping_add(8_i64)))), (l.v161 as i64));
            return Some(if (((l.v150 as i64).wrapping_add(4_i64)) >= (l.v4 as i64)) { 304 } else { 305 });
        }
        304 => {
            let _ = sub_172658(&[((l.v150 as i64).wrapping_add(4_i64)), (l.v4 as i64), 0_i64]);
            return Some(305);
        }
        305 => {
            l.v165 = (((l.v493 as i64).wrapping_add(0_i64)) as f32);
            l.v166 = (3_i64.wrapping_mul(((l.v150 as i64).wrapping_add(4_i64))));
            let _ = (((l.v2 as i64).wrapping_add((4_i64.wrapping_mul(l.v166)))), ((l.v154 as i64).wrapping_add(0_i64)));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v166)).wrapping_add(4_i64)))), (l.v160 as i64));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v166)).wrapping_add(8_i64)))), (l.v165 as i64));
            l.v167 = (((l.v150 as i64).wrapping_add(5_i64)) as u64);
            return Some(if ((l.v167 as i64) >= (l.v4 as i64)) { 306 } else { 307 });
        }
        306 => {
            let _ = sub_172658(&[(l.v167 as i64), (l.v4 as i64), 0_i64]);
            return Some(307);
        }
        307 => {
            l.v540 = l.v145;
            l.v555 = l.v156;
            l.v556 = l.v159;
            l.v557 = (3_i64.wrapping_mul((l.v163 as i64)));
            l.v558 = l.v162;
            l.v168 = (3_i64.wrapping_mul((l.v167 as i64)));
            let _ = (((l.v2 as i64).wrapping_add((4_i64.wrapping_mul(l.v168)))), ((l.v154 as i64).wrapping_add(0_i64)));
            let _ = (((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v168)).wrapping_add(8_i64)))), (l.v155 as i64));
            l.v541 = ((l.v135 as i64) as u64);
            l.v169 = (((l.v87 as i64).wrapping_add((l.v550.wrapping_mul((l.v135 as i64))))) as u64);
            return Some(if ((l.v169 as i64) >= (l.v531 as i64)) { 308 } else { 309 });
        }
        308 => {
            let _ = sub_172658(&[(l.v169 as i64), (l.v531 as i64), 0_i64]);
            return Some(309);
        }
        309 => {
            l.v170 = ((l.v549.wrapping_add((l.v169 as i64))) as u64);
            l.v171 = (_mm_sub_pd(&[_mm_movelh_ps(&[(l.v147 as i64), (l.v484 as i64)]), _mm_movelh_ps(&[(l.v500 as i64), (l.v484 as i64)])]) as i128);
            l.v529 = (_mm_movelh_ps(&[(l.v141 as i64), (l.v147 as i64)]) as i128);
            l.v172 = (_mm_sub_pd(&[_mm_unpacklo_pd(&[(l.v492 as i64), (l.v153 as i64)]), _mm_shuffle_pd(&[(l.v153 as i64), (l.v484 as i64), 1_i64])]) as i128);
            l.v173 = (_mm_sub_pd(&[_mm_shuffle_pd(&[(l.v153 as i64), (l.v141 as i64), 1_i64]), _mm_shuffle_pd(&[(l.v153 as i64), (l.v500 as i64), 1_i64])]) as i128);
            l.v174 = (_mm_sub_pd(&[_mm_mul_pd(&[_mm_sub_pd(&[(l.v529 as i64), _mm_movelh_ps(&[(l.v500 as i64), (l.v500 as i64)])]), (l.v172 as i64)]), _mm_mul_pd(&[(l.v171 as i64), (l.v173 as i64)])]) as i128);
            l.v175 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v173 as i64), (l.v174 as i64)]), _mm_shuffle_pd(&[(l.v171 as i64), (l.v174 as i64), 1_i64])]) as i128);
            let _ = (((l.v171 as i64).wrapping_add(1_i64)), ((l.v174 as i64).wrapping_add(1_i64)));
            let _ = (((l.v171 as i64).wrapping_add(0_i64)), ((l.v172 as i64).wrapping_add(0_i64)));
            l.v176 = (_mm_mul_pd(&[_mm_unpackhi_pd(&[(l.v172 as i64), (l.v174 as i64)]), (l.v171 as i64)]) as i128);
            l.v177 = (_mm_add_pd(&[(l.v175 as i64), (l.v176 as i64)]) as i128);
            let _ = (((l.v175 as i64).wrapping_add(0_i64)), (((l.v175 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v176 as i64).wrapping_add(0_i64)))));
            l.v178 = (_mm_unpackhi_pd(&[(l.v177 as i64), (l.v177 as i64)]) as i128);
            let _ = (((l.v178 as i64).wrapping_add(0_i64)), sqrt(&[(((l.v178 as i64).wrapping_add(0_i64)).wrapping_add((((l.v175 as i64).wrapping_add(0_i64)).wrapping_add(((l.v175 as i64).wrapping_add(0_i64))))))]));
            l.xk = (fabs(&[({ let _d = ((l.v178 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v175 as i64).wrapping_add(0_i64)).wrapping_div(_d) } })]) as f64);
            l.v544 = (_mm_and_pd(&[_mm_div_pd(&[(l.v174 as i64), _mm_unpacklo_pd(&[(l.v178 as i64), (l.v178 as i64)])]), 0_i64]) as i128);
            let _ = (l.s2d, (l.v141 as i64));
            l.v458 = ((l.v147 as i64) as i128);
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), atan2(&[(l.v544 as i64), (l.xk as i64)]));
            l.v512 = ((l.v179 as i64) as i128);
            let _ = ((l.v180 as i64), atan2(&[_mm_shuffle_epi32(&[(l.v544 as i64), 238_i64]), (l.xk as i64)]));
            l.v181 = (_mm_div_pd(&[_mm_unpacklo_epi64(&[_mm_load_si128(&[(l.v512 as i64)]), (l.v180 as i64)]), 0_i64]) as i128);
            return Some(if ((l.v170 as i64) > 3_i64) { 310 } else { 311 });
        }
        310 => {
            let _ = sub_172658(&[(l.v170 as i64), 4_i64, 0_i64]);
            return Some(311);
        }
        311 => {
            l.v590 = (_mm_div_pd(&[_mm_add_pd(&[_mm_add_pd(&[_mm_unpacklo_pd(&[(l.v493 as i64), (l.v500 as i64)]), _mm_unpacklo_pd(&[(l.v458 as i64), l.s2d])]), (l.v529 as i64)]), 0_i64]) as i128);
            l.v182 = (_mm_unpackhi_pd(&[(l.v590 as i64), (l.v590 as i64)]) as i128);
            l.v183 = ((if (((l.v182 as i64).wrapping_add(0_i64)) > ((5.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8);
            l.v512 = ((l.v182 as i64) as i128);
            return Some(if (((l.v182 as i64).wrapping_add(0_i64)) > ((100.0_f64).to_bits() as i64)) { 312 } else { 313 });
        }
        312 => {
            l.v183 = (2_i64 as u8);
            return Some(313);
        }
        313 => {
            return Some(if ((l.v170 as i64) > 1_i64) { 314 } else { 315 });
        }
        314 => {
            l.v183 = ((0_i64.wrapping_add((l.v170 as i64))) as u8);
            return Some(315);
        }
        315 => {
            l.v184 = (4_i64 as i32);
            return Some(if (((l.v512 as i64).wrapping_add(0_i64)) > ((950.0_f64).to_bits() as i64)) { 316 } else { 317 });
        }
        316 => {
            l.v183 = (4_i64 as u8);
            return Some(317);
        }
        317 => {
            l.v184 = ((((((l.v184 as i64) >> 8) << 8) | ((3_i64 as u8) as i64))) as i32);
            return Some(if (((l.v512 as i64).wrapping_add(0_i64)) > ((-10.0_f64).to_bits() as i64)) { 318 } else { 325 });
        }
        318 => {
            l.v184 = ((((((l.v184 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as i32);
            return Some(if (((l.v512 as i64).wrapping_add(0_i64)) <= ((250.0_f64).to_bits() as i64)) { 319 } else { 324 });
        }
        319 => {
            l.v185 = (16_i64.wrapping_mul((l.v170 as i64)));
            l.v186 = (((0.85_f64).to_bits() as i64) as f64);
            return Some(if ((0_i64.wrapping_add(l.v185)) == 1_i64) { 320 } else { 321 });
        }
        _ => None,
    }
}

// split-helper 9/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part8(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        320 => {
            l.v186 = ((0_i64.wrapping_add((l.v185.wrapping_add(8_i64)))) as f64);
            return Some(321);
        }
        321 => {
            l.v184 = ((l.v183 as i64) as i32);
            return Some(if ((l.v186 as i64) >= ((((1.0_f64).to_bits() as i64).wrapping_sub((_mm_unpackhi_pd(&[(l.v181 as i64), (l.v181 as i64)]).wrapping_add(0_i64)))).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v181 as i64).wrapping_add(0_i64))))))) { 322 } else { 323 });
        }
        322 => {
            l.v184 = (2_i64 as i32);
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v539 = ((l.v170 as i64) as u64);
            l.v552 = l.v168;
            l.v553 = l.v166;
            l.v554 = ((l.v144 as i64) as u64);
            let _ = (((((l.v529 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v184 as i64));
            let _ = (((l.v544 as i64).wrapping_add(0_i64)), (l.v184 as i64));
            return Some(if ((l.v467 as i64) != 0_i64) { 326 } else { 378 });
        }
        326 => {
            let _ = (((l.v187 as i64).wrapping_add(1_i64)), ((l.v153 as i64).wrapping_add(1_i64)));
            let _ = (((l.v187 as i64).wrapping_add(0_i64)), (l.v484 as i64));
            l.v188 = (_mm_add_pd(&[(l.v187 as i64), (l.v153 as i64)]) as i128);
            l.v595 = (_mm_div_pd(&[_mm_add_pd(&[_mm_unpacklo_pd(&[(l.v484 as i64), (l.v492 as i64)]), (l.v188 as i64)]), 0_i64]) as i128);
            l.v189 = ((l.v492 as i64) as i128);
            let _ = (((l.v189 as i64).wrapping_add(0_i64)), (((l.v189 as i64).wrapping_add(0_i64)).wrapping_add(((l.v189 as i64).wrapping_add(0_i64)))));
            l.v596 = (_mm_div_pd(&[_mm_add_pd(&[_mm_unpacklo_pd(&[(l.v188 as i64), (l.v189 as i64)]), (l.v153 as i64)]), 0_i64]) as i128);
            let _ = (((l.v189 as i64).wrapping_add(1_i64)), ((l.v512 as i64).wrapping_add(1_i64)));
            let _ = (((l.v189 as i64).wrapping_add(0_i64)), fmax(&[((l.v512 as i64).wrapping_add(0_i64)), ((l.v590 as i64).wrapping_add(0_i64))]));
            l.v190 = (_mm_cmpunord_sd(&[(l.v590 as i64), (l.v590 as i64)]) as i128);
            l.v598 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v190 as i64), (l.v189 as i64)]), _mm_and_pd(&[(l.v190 as i64), (l.v512 as i64)])]) as i128);
            l.v191 = (16_i64.wrapping_mul((l.v539 as i64)));
            l.v192 = (0_i64.wrapping_add(l.v191));
            l.v193 = ((0_i64.wrapping_add(l.v191)) as u64);
            l.xf = 0_i64;
            l.v194 = 0_i64;
            return Some(327);
        }
        327 => {
            return Some(if true { 328 } else { 369 });
        }
        328 => {
            l.v196 = (0_i64.wrapping_add((l.v194.wrapping_add(88_i64))));
            return Some(if (l.v196 == 0_i64) { 329 } else { 331 });
        }
        329 => {
            return Some(365);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v197 = (0_i64.wrapping_add((l.v194.wrapping_add(80_i64))));
            l.v198 = (16_i64.wrapping_mul(l.v196));
            l.v199 = 0_i64;
            return Some(332);
        }
        332 => {
            return Some(if true { 333 } else { 342 });
        }
        333 => {
            return Some(if ((l.v197.wrapping_add((l.v199.wrapping_add(8_i64)))) == (l.v193 as i64)) { 334 } else { 338 });
        }
        334 => {
            l.v200 = (bcmp(&[(l.v197.wrapping_add(l.v199)), l.v192, (l.v193 as i64)]) as i32);
            l.v201 = ((l.v153 as i64) as i128);
            l.v202 = (((l.v458 as i64).wrapping_add(0_i64)) as f64);
            l.v203 = (l.s2d.wrapping_add(0_i64));
            return Some(if ((l.v200 as i64) == 0_i64) { 335 } else { 337 });
        }
        335 => {
            return Some(342);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v199 = (l.v199 as i64).wrapping_add(16_i64);
            return Some(if (l.v198 == l.v199) { 339 } else { 341 });
        }
        339 => {
            return Some(365);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(332);
        }
        342 => {
            return Some(if (((0_i64.wrapping_add((l.v194.wrapping_add(16_i64)))) != 0_i64) && (((l.v598 as i64).wrapping_add(0_i64)) >= (0_i64.wrapping_add((l.v194.wrapping_add(24_i64)))))) { 343 } else { 345 });
        }
        343 => {
            return Some(365);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v204 = (0_i64.wrapping_add((l.v194.wrapping_add(64_i64))));
            l.v205 = (0_i64.wrapping_add((l.v194.wrapping_add(72_i64))));
            return Some(if (l.v205 == 5_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(369);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(if (l.v205 != 4_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(365);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(if (l.v204 != 1162170964_i64) { 352 } else { 360 });
        }
        352 => {
            return Some(if ((l.v204 != 1414483788_i64) && (l.v204 != 1213420866_i64)) { 353 } else { 358 });
        }
        353 => {
            return Some(if (l.v204 != 1262702418_i64) { 354 } else { 356 });
        }
        354 => {
            return Some(365);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(364);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(373);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part9(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc4cd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(if ((((((l.v529 as i64).wrapping_add(0_i64)) as u8) as i64) <= 3_i64) && (((l.v544 as i64).wrapping_add(0_i64)) != 1_i64)) { 361 } else { 363 });
        }
        361 => {
            return Some(365);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(364);
        }
        364 => {
            let _ = (l.v496, (l.v595 as i64));
            let _ = ((l.v496.wrapping_add(2_i64)), ((l.v512 as i64).wrapping_add(0_i64)));
            l.v519 = ((l.v201 as i64) as i128);
            let _ = (((l.v520 as i64).wrapping_add(0_i64)), l.v203);
            let _ = (((l.v513 as i64).wrapping_add(0_i64)), ((l.v484 as i64).wrapping_add(0_i64)));
            let _ = (((l.v513 as i64).wrapping_add(1_i64)), ((l.v597 as i64).wrapping_add(0_i64)));
            let _ = (((l.v514 as i64).wrapping_add(0_i64)), ((l.v500 as i64).wrapping_add(0_i64)));
            let _ = (l.memptr, ((l.v484 as i64).wrapping_add(0_i64)));
            let _ = ((l.memptr.wrapping_add(8_i64)), ((l.v492 as i64).wrapping_add(0_i64)));
            let _ = ((l.memptr.wrapping_add(16_i64)), (l.v202 as i64));
            l.v195 = (l.v539 as i64);
            let _ = sub_fc4cd0(&[(l.v562 as i64), l.v605, l.v543, l.v496, (l.v519 as i64), (l.v513 as i64), l.memptr, (l.v539 as i64), l.xf]);
            let _ = (l.v496, (l.v596 as i64));
            let _ = ((l.v496.wrapping_add(2_i64)), ((l.v590 as i64).wrapping_add(0_i64)));
            let _ = (((l.v519 as i64).wrapping_add(0_i64)), ((l.v484 as i64).wrapping_add(0_i64)));
            let _ = (((l.v519 as i64).wrapping_add(1_i64)), ((l.v492 as i64).wrapping_add(0_i64)));
            let _ = (((l.v520 as i64).wrapping_add(0_i64)), ((l.v458 as i64).wrapping_add(0_i64)));
            let _ = (((l.v513 as i64).wrapping_add(0_i64)), ((l.v153 as i64).wrapping_add(0_i64)));
            let _ = (((l.v513 as i64).wrapping_add(1_i64)), ((l.v492 as i64).wrapping_add(0_i64)));
            let _ = (((l.v514 as i64).wrapping_add(0_i64)), ((l.v493 as i64).wrapping_add(0_i64)));
            let _ = (l.memptr, (l.v153 as i64));
            let _ = ((l.memptr.wrapping_add(16_i64)), (l.s2d.wrapping_add(0_i64)));
            let _ = sub_fc4cd0(&[(l.v562 as i64), l.v605, l.v543, l.v496, (l.v519 as i64), (l.v513 as i64), l.memptr, l.v195, l.xf]);
            return Some(365);
        }
        365 => {
            l.v194 = (l.v194 as i64).wrapping_add(144_i64);
            l.xf = (l.xf as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v194 == 864_i64) { 366 } else { 368 });
        }
        366 => {
            return Some(379);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(327);
        }
        369 => {
            l.v206 = (bcmp(&[l.v204, 0_i64, 5_i64]) as i32);
            l.v201 = ((l.v153 as i64) as i128);
            l.v202 = (((l.v458 as i64).wrapping_add(0_i64)) as f64);
            l.v203 = (l.s2d.wrapping_add(0_i64));
            return Some(if ((l.v206 as i64) != 0_i64) { 370 } else { 372 });
        }
        370 => {
            return Some(365);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(if (((((l.v529 as i64).wrapping_add(0_i64)) as u8) as i64) == 2_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(365);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(364);
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v207 = (((l.v494 as i64).wrapping_add(0_i64)).wrapping_add((l.v481 as i64)));
            l.v208 = (((l.v494 as i64).wrapping_add(0_i64)).wrapping_add(((l.v481 as i64).wrapping_sub(1_i64))));
            l.v209 = (((l.v495 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v208 >= 0_i64) && (l.v208 < ((l.v495 as i64).wrapping_add(0_i64)))) { 380 } else { 386 });
        }
        380 => {
            l.v210 = l.v501;
            return Some(381);
        }
        381 => {
            l.v211 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v208)))) as f64);
            return Some(if (l.v207 < 0_i64) { 382 } else { 384 });
        }
        382 => {
            return Some(396);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(391);
        }
        385 => {
            return Some(386);
        }
        386 => {
            l.v208 = 0_i64;
            l.v211 = (((0.0_f64).to_bits() as i64) as f64);
            l.v210 = l.v501;
            return Some(if (((l.v495 as i64).wrapping_add(0_i64)) != 0_i64) { 387 } else { 389 });
        }
        387 => {
            return Some(381);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(if (l.v207 >= 0_i64) { 390 } else { 395 });
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v212 = ((((l.v494 as i64).wrapping_add(0_i64)).wrapping_add((l.v481 as i64))) as u64);
            return Some(if (l.v207 < ((l.v495 as i64).wrapping_add(0_i64))) { 392 } else { 394 });
        }
        392 => {
            return Some(398);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(396);
        }
        396 => {
            l.v212 = (0_i64 as u64);
            l.v213 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v495 as i64).wrapping_add(0_i64)) != 0_i64) { 397 } else { 403 });
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v213 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v212 as i64))))) as f64);
            l.v214 = ((l.v207.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v207.wrapping_add(1_i64)) >= 0_i64) { 399 } else { 401 });
        }
        399 => {
            return Some(405);
        }
        _ => None,
    }
}

// split-helper 11/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part10(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(410);
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v214 = ((l.v207.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v207.wrapping_add(1_i64)) >= 0_i64) { 404 } else { 409 });
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(if ((l.v214 as i64) < ((l.v495 as i64).wrapping_add(0_i64))) { 406 } else { 408 });
        }
        406 => {
            return Some(411);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v214 = (0_i64 as u64);
            return Some(411);
        }
        411 => {
            l.v215 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v214 as i64) < ((l.v495 as i64).wrapping_add(0_i64))) { 412 } else { 413 });
        }
        412 => {
            l.v215 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v214 as i64))))) as f64);
            return Some(413);
        }
        413 => {
            l.s2j = ((l.v215 as i64) as f64);
            l.v459 = ((l.v213 as i64) as f64);
            let _ = (((l.v216 as i64).wrapping_add(0_i64)), atan2(&[((l.v211 as i64).wrapping_sub((l.v213 as i64))), (l.v538 as i64)]));
            l.v449 = ((l.v216 as i64) as i128);
            let _ = (((l.v217 as i64).wrapping_add(0_i64)), atan2(&[((l.s2j as i64).wrapping_sub((l.v459 as i64))), (l.v537 as i64)]));
            l.v460 = ((l.v217 as i64) as i128);
            let _ = (((l.v218 as i64).wrapping_add(1_i64)), ((l.v449 as i64).wrapping_add(1_i64)));
            l.v219 = (((l.v528 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v541 as i64).wrapping_sub(1_i64))));
            l.v220 = (((l.v481 as i64).wrapping_add(l.v219)) as u64);
            return Some(if ((((l.v481 as i64).wrapping_add(l.v219)) >= 0_i64) && ((l.v220 as i64) < (l.v209 as i64))) { 414 } else { 420 });
        }
        414 => {
            l.v221 = l.v540;
            return Some(415);
        }
        415 => {
            l.v222 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v220 as i64))))) as f64);
            return Some(if (l.v207 < 0_i64) { 416 } else { 418 });
        }
        416 => {
            return Some(430);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(425);
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v220 = (0_i64 as u64);
            l.v222 = (((0.0_f64).to_bits() as i64) as f64);
            l.v221 = l.v540;
            return Some(if ((l.v209 as i64) != ((0.0_f64).to_bits() as i64)) { 421 } else { 423 });
        }
        421 => {
            return Some(415);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(if (l.v207 >= 0_i64) { 424 } else { 429 });
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v223 = l.v207;
            return Some(if (l.v207 < (l.v209 as i64)) { 426 } else { 428 });
        }
        426 => {
            return Some(432);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            l.v223 = 0_i64;
            l.v224 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v209 as i64) != ((0.0_f64).to_bits() as i64)) { 431 } else { 437 });
        }
        431 => {
            return Some(432);
        }
        432 => {
            l.v224 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v223)))) as f64);
            l.v225 = ((l.v481 as i64).wrapping_add(l.v221));
            return Some(if (l.v225 >= 0_i64) { 433 } else { 435 });
        }
        433 => {
            return Some(439);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(444);
        }
        436 => {
            return Some(437);
        }
        437 => {
            l.v225 = ((l.v481 as i64).wrapping_add(l.v221));
            return Some(if (l.v225 >= 0_i64) { 438 } else { 443 });
        }
        438 => {
            return Some(439);
        }
        439 => {
            l.v226 = (l.v225 as u64);
            return Some(if (l.v225 < (l.v209 as i64)) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part11(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(445);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            l.v226 = (0_i64 as u64);
            return Some(445);
        }
        445 => {
            l.v227 = ((((l.v541 as i64).wrapping_mul((l.v534 as i64))).wrapping_sub((l.v533 as i64))) as f64);
            l.v228 = (_mm_cmplt_sd(&[(l.v449 as i64), 0_i64]) as i128);
            let _ = (((l.v218 as i64).wrapping_add(0_i64)), (((l.v449 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            l.xg = (_mm_or_pd(&[_mm_andn_pd(&[(l.v228 as i64), (l.v449 as i64)]), _mm_and_pd(&[(l.v218 as i64), (l.v228 as i64)])]) as i128);
            l.v229 = (((l.v227 as i64).wrapping_sub((l.v524 as i64))) as f64);
            l.v450 = (((l.v534 as i64).wrapping_add((l.v227 as i64))) as f64);
            l.v230 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v226 as i64) < (l.v209 as i64)) { 446 } else { 447 });
        }
        446 => {
            l.v230 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v226 as i64))))) as f64);
            return Some(447);
        }
        447 => {
            let _ = (((l.v500 as i64).wrapping_add(0_i64)), (l.v230 as i64));
            l.s2e = (((l.v229 as i64).wrapping_sub((l.v227 as i64))) as f64);
            let _ = (((l.v492 as i64).wrapping_add(0_i64)), (l.v224 as i64));
            l.v485 = ((((l.v541 as i64).wrapping_mul((l.v534 as i64))).wrapping_sub((l.v533 as i64))) as f64);
            let _ = (((l.v231 as i64).wrapping_add(0_i64)), atan2(&[((l.v222 as i64).wrapping_sub((l.v224 as i64))), ((l.v229 as i64).wrapping_sub((l.v227 as i64)))]));
            l.v493 = ((l.v231 as i64) as i128);
            l.v451 = (((l.v450 as i64).wrapping_sub((l.v485 as i64))) as f64);
            let _ = (((l.v232 as i64).wrapping_add(0_i64)), atan2(&[(((l.v500 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v492 as i64).wrapping_add(0_i64)))), (l.v451 as i64)]));
            let _ = (((l.v233 as i64).wrapping_add(1_i64)), ((l.v493 as i64).wrapping_add(1_i64)));
            let _ = (((l.v233 as i64).wrapping_add(0_i64)), (((l.v493 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            let _ = (((l.v234 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v235 = (_mm_cmplt_sd(&[(l.v493 as i64), (l.v234 as i64)]) as i128);
            l.v236 = (_mm_sub_pd(&[0_i64, _mm_div_pd(&[_mm_max_pd(&[_mm_add_pd(&[_mm_sub_pd(&[_mm_unpacklo_pd(&[(l.v460 as i64), (l.v232 as i64)]), _mm_unpacklo_pd(&[(l.xg as i64), _mm_or_pd(&[_mm_andn_pd(&[(l.v235 as i64), (l.v493 as i64)]), _mm_and_pd(&[(l.v233 as i64), (l.v235 as i64)])])])]), 0_i64]), 0_i64]), 0_i64])]) as i128);
            l.v237 = ((((1.0_f64).to_bits() as i64).wrapping_sub(((_mm_unpackhi_pd(&[(l.v236 as i64), (l.v236 as i64)]).wrapping_add(0_i64)).wrapping_mul(((l.v236 as i64).wrapping_add(0_i64)))))) as f64);
            let _ = (l.v238, ((0.65_f64).to_bits() as i64));
            return Some(if ((l.v237 as i64) < ((0.5_f64).to_bits() as i64)) { 448 } else { 453 });
        }
        448 => {
            let _ = (l.v238, ((0.3_f64).to_bits() as i64));
            return Some(if ((l.v237 as i64) < ((0.2_f64).to_bits() as i64)) { 449 } else { 452 });
        }
        449 => {
            let _ = (l.v238, (l.v237 as i64));
            return Some(if ((l.v237 as i64) >= ((0.1_f64).to_bits() as i64)) { 450 } else { 451 });
        }
        450 => {
            let _ = (l.v238, ((0.25_f64).to_bits() as i64));
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(453);
        }
        453 => {
            l.v239 = (((l.v481 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v207 < 0_i64) || ({ let _ = ({ l.v240 = l.v207; (l.v240 as i64) }); (l.v207 >= (l.v209 as i64)) })) && ({ let _ = ({ l.v240 = 0_i64; (l.v240 as i64) }); ({ let _ = ({ l.v241 = (((0.0_f64).to_bits() as i64) as f64); (l.v241 as i64) }); ((l.v209 as i64) == ((0.0_f64).to_bits() as i64)) }) })) { 454 } else { 458 });
        }
        454 => {
            let _ = ((l.v242 as i64), ((l.v239 as i64).wrapping_add(((l.v494 as i64).wrapping_add(0_i64)))));
            return Some(if (((l.v239 as i64).wrapping_add(((l.v494 as i64).wrapping_add(0_i64)))) < 0_i64) { 455 } else { 457 });
        }
        455 => {
            return Some(470);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(462);
        }
        458 => {
            l.v241 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v240)))) as f64);
            let _ = ((l.v242 as i64), ((l.v239 as i64).wrapping_add(((l.v494 as i64).wrapping_add(0_i64)))));
            return Some(if (((l.v239 as i64).wrapping_add(((l.v494 as i64).wrapping_add(0_i64)))) < 0_i64) { 459 } else { 461 });
        }
        459 => {
            return Some(470);
        }
        460 => {
            return Some(461);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v243 = ((l.v242 as i64) as f64);
            return Some(if ((l.v242 as i64) < (l.v209 as i64)) { 463 } else { 469 });
        }
        463 => {
            l.xh = (l.v238 as f64);
            return Some(464);
        }
        464 => {
            l.v244 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v243 as i64))))) as f64);
            l.v245 = (((l.v242 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v242 as i64).wrapping_add(1_i64)) >= 0_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(475);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(480);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            l.v243 = (((0.0_f64).to_bits() as i64) as f64);
            l.xh = (l.v238 as f64);
            l.v244 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v209 as i64) != ((0.0_f64).to_bits() as i64)) { 471 } else { 473 });
        }
        471 => {
            return Some(464);
        }
        472 => {
            return Some(473);
        }
        473 => {
            l.v245 = (((l.v242 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v242 as i64).wrapping_add(1_i64)) >= 0_i64) { 474 } else { 479 });
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(if ((l.v245 as i64) < (l.v209 as i64)) { 476 } else { 478 });
        }
        476 => {
            return Some(481);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part12(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v245 = (0_i64 as u64);
            return Some(481);
        }
        481 => {
            let _ = (((l.v494 as i64).wrapping_add(0_i64)), (l.v242 as i64));
            l.v246 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v245 as i64) < (l.v209 as i64)) { 482 } else { 483 });
        }
        482 => {
            l.v246 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v245 as i64))))) as f64);
            return Some(483);
        }
        483 => {
            l.v461 = ((l.v246 as i64) as f64);
            l.v486 = ((l.v244 as i64) as f64);
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), atan2(&[((l.v241 as i64).wrapping_sub((l.v244 as i64))), (l.v536 as i64)]));
            l.v493 = ((l.v247 as i64) as i128);
            let _ = (((l.v248 as i64).wrapping_add(0_i64)), atan2(&[((l.v461 as i64).wrapping_sub((l.v486 as i64))), (l.v535 as i64)]));
            l.v462 = ((l.v248 as i64) as i128);
            let _ = (((l.v249 as i64).wrapping_add(1_i64)), ((l.v493 as i64).wrapping_add(1_i64)));
            l.v250 = (((l.v481 as i64).wrapping_add(1_i64)) as u64);
            l.v251 = ((l.v481 as i64).wrapping_add((1_i64.wrapping_add(l.v219))));
            return Some(if ((l.v251 < 0_i64) || (l.v251 >= (l.v209 as i64))) { 484 } else { 485 });
        }
        484 => {
            l.v251 = 0_i64;
            return Some(485);
        }
        485 => {
            l.v252 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v251 < (l.v209 as i64)) { 486 } else { 487 });
        }
        486 => {
            l.v252 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v251)))) as f64);
            return Some(487);
        }
        487 => {
            return Some(if (((((l.v494 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) || ({ let _ = ({ l.v253 = (((l.v494 as i64).wrapping_add(0_i64)) as f64); (l.v253 as i64) }); (((l.v494 as i64).wrapping_add(0_i64)) >= (l.v209 as i64)) })) && ({ let _ = ({ l.v253 = (((0.0_f64).to_bits() as i64) as f64); (l.v253 as i64) }); ({ let _ = ({ l.v254 = (((0.0_f64).to_bits() as i64) as f64); (l.v254 as i64) }); ((l.v209 as i64) == ((0.0_f64).to_bits() as i64)) }) })) { 488 } else { 495 });
        }
        488 => {
            l.v255 = ((l.v250 as i64).wrapping_add(l.v540));
            return Some(if (((l.v250 as i64).wrapping_add(l.v540)) >= 0_i64) { 489 } else { 494 });
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v256 = (l.v255 as u64);
            return Some(if (l.v255 < (l.v209 as i64)) { 491 } else { 493 });
        }
        491 => {
            return Some(500);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(499);
        }
        495 => {
            l.v254 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v253 as i64))))) as f64);
            l.v255 = ((l.v250 as i64).wrapping_add(l.v540));
            return Some(if (((l.v250 as i64).wrapping_add(l.v540)) >= 0_i64) { 496 } else { 498 });
        }
        496 => {
            return Some(490);
        }
        497 => {
            return Some(498);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v256 = (0_i64 as u64);
            return Some(500);
        }
        500 => {
            l.v257 = (((0.0_f64).to_bits() as i64) as f64);
            l.v258 = (_mm_cmplt_sd(&[(l.v493 as i64), 0_i64]) as i128);
            let _ = (((l.v249 as i64).wrapping_add(0_i64)), (((l.v493 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            l.v493 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v258 as i64), (l.v493 as i64)]), _mm_and_pd(&[(l.v249 as i64), (l.v258 as i64)])]) as i128);
            return Some(if ((l.v256 as i64) < (l.v209 as i64)) { 501 } else { 502 });
        }
        501 => {
            l.v257 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v256 as i64))))) as f64);
            return Some(502);
        }
        502 => {
            let _ = (((l.v492 as i64).wrapping_add(0_i64)), (l.v257 as i64));
            l.v487 = ((l.v254 as i64) as f64);
            let _ = ((l.v259 as i64), atan2(&[((l.v252 as i64).wrapping_sub((l.v254 as i64))), (l.s2e as i64)]));
            let _ = (l.s2k, (l.v259 as i64));
            let _ = (((l.v260 as i64).wrapping_add(0_i64)), atan2(&[(((l.v492 as i64).wrapping_add(0_i64)).wrapping_sub((l.v487 as i64))), (l.v451 as i64)]));
            let _ = (((l.v261 as i64).wrapping_add(1_i64)), (l.s2k.wrapping_add(1_i64)));
            let _ = (((l.v261 as i64).wrapping_add(0_i64)), (l.s2k.wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            let _ = (((l.v262 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v263 = (_mm_cmplt_sd(&[l.s2k, (l.v262 as i64)]) as i128);
            l.v264 = (_mm_sub_pd(&[0_i64, _mm_div_pd(&[_mm_max_pd(&[_mm_add_pd(&[_mm_sub_pd(&[_mm_unpacklo_pd(&[(l.v462 as i64), (l.v260 as i64)]), _mm_unpacklo_pd(&[(l.v493 as i64), _mm_or_pd(&[_mm_andn_pd(&[(l.v263 as i64), l.s2k]), _mm_and_pd(&[(l.v261 as i64), (l.v263 as i64)])])])]), 0_i64]), 0_i64]), 0_i64])]) as i128);
            l.v265 = ((((1.0_f64).to_bits() as i64).wrapping_sub(((_mm_unpackhi_pd(&[(l.v264 as i64), (l.v264 as i64)]).wrapping_add(0_i64)).wrapping_mul(((l.v264 as i64).wrapping_add(0_i64)))))) as f64);
            l.v266 = (((0.65_f64).to_bits() as i64) as f64);
            return Some(if ((l.v265 as i64) < ((0.5_f64).to_bits() as i64)) { 503 } else { 508 });
        }
        503 => {
            l.v266 = (((0.3_f64).to_bits() as i64) as f64);
            return Some(if ((l.v265 as i64) < ((0.2_f64).to_bits() as i64)) { 504 } else { 507 });
        }
        504 => {
            l.v266 = ((l.v265 as i64) as f64);
            return Some(if ((l.v265 as i64) >= ((0.1_f64).to_bits() as i64)) { 505 } else { 506 });
        }
        505 => {
            l.v266 = (((0.25_f64).to_bits() as i64) as f64);
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(508);
        }
        508 => {
            return Some(if (((l.v225 < 0_i64) || ({ let _ = ({ l.v267 = l.v225; (l.v267 as i64) }); (l.v225 >= (l.v209 as i64)) })) && ({ let _ = ({ l.v267 = 0_i64; (l.v267 as i64) }); ({ let _ = ({ l.v268 = (((0.0_f64).to_bits() as i64) as f64); (l.v268 as i64) }); ((l.v209 as i64) == ((0.0_f64).to_bits() as i64)) }) })) { 509 } else { 513 });
        }
        509 => {
            return Some(if (l.v255 < 0_i64) { 510 } else { 512 });
        }
        510 => {
            return Some(525);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(517);
        }
        513 => {
            l.v268 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v267)))) as f64);
            return Some(if (l.v255 < 0_i64) { 514 } else { 516 });
        }
        514 => {
            return Some(525);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(517);
        }
        517 => {
            l.v269 = l.v255;
            return Some(if (l.v255 < (l.v209 as i64)) { 518 } else { 524 });
        }
        518 => {
            let _ = (((l.v493 as i64).wrapping_add(0_i64)), (l.v266 as i64));
            return Some(519);
        }
        519 => {
            l.v270 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v269)))) as f64);
            l.v271 = ((l.v255.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v255.wrapping_add(1_i64)) >= 0_i64) { 520 } else { 522 });
        }
        _ => None,
    }
}

// split-helper 14/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part13(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(530);
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(535);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v269 = 0_i64;
            let _ = (((l.v493 as i64).wrapping_add(0_i64)), (l.v266 as i64));
            l.v270 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v209 as i64) != ((0.0_f64).to_bits() as i64)) { 526 } else { 528 });
        }
        526 => {
            return Some(519);
        }
        527 => {
            return Some(528);
        }
        528 => {
            l.v271 = ((l.v255.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v255.wrapping_add(1_i64)) >= 0_i64) { 529 } else { 534 });
        }
        529 => {
            return Some(530);
        }
        530 => {
            return Some(if ((l.v271 as i64) < (l.v209 as i64)) { 531 } else { 533 });
        }
        531 => {
            return Some(536);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(534);
        }
        534 => {
            return Some(535);
        }
        535 => {
            l.v271 = (0_i64 as u64);
            return Some(536);
        }
        536 => {
            l.v272 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v271 as i64) < (l.v209 as i64)) { 537 } else { 538 });
        }
        537 => {
            l.v272 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v271 as i64))))) as f64);
            return Some(538);
        }
        538 => {
            l.s2l = ((l.v272 as i64) as f64);
            l.v463 = ((l.v270 as i64) as f64);
            let _ = (((l.v273 as i64).wrapping_add(0_i64)), atan2(&[((l.v268 as i64).wrapping_sub((l.v270 as i64))), (l.v536 as i64)]));
            l.v452 = ((l.v273 as i64) as i128);
            let _ = (((l.v274 as i64).wrapping_add(0_i64)), atan2(&[((l.s2l as i64).wrapping_sub((l.v463 as i64))), (l.v535 as i64)]));
            l.v464 = ((l.v274 as i64) as i128);
            let _ = (((l.v275 as i64).wrapping_add(1_i64)), ((l.v452 as i64).wrapping_add(1_i64)));
            l.v276 = (((l.v494 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((((l.v494 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) || (((l.v494 as i64).wrapping_add(0_i64)) >= (l.v209 as i64))) { 539 } else { 540 });
        }
        539 => {
            l.v276 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(540);
        }
        540 => {
            l.v277 = (((0.0_f64).to_bits() as i64) as f64);
            l.v278 = (((l.v541 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v276 as i64) < (l.v209 as i64)) { 541 } else { 542 });
        }
        541 => {
            l.v277 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v276 as i64))))) as f64);
            return Some(542);
        }
        542 => {
            return Some(if ((l.v255 < 0_i64) || (l.v255 >= (l.v209 as i64))) { 543 } else { 544 });
        }
        543 => {
            l.v255 = 0_i64;
            return Some(544);
        }
        544 => {
            l.v279 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v255 < (l.v209 as i64)) { 545 } else { 546 });
        }
        545 => {
            l.v279 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v255)))) as f64);
            return Some(546);
        }
        546 => {
            l.v280 = ((l.v551 as i64).wrapping_add((((l.v528 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v541 as i64).wrapping_add(2_i64))))));
            return Some(if ((l.v280 < 0_i64) || (l.v280 >= (l.v209 as i64))) { 547 } else { 548 });
        }
        547 => {
            l.v280 = 0_i64;
            return Some(548);
        }
        548 => {
            l.v281 = (((l.v528 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v541 as i64).wrapping_add(2_i64))));
            l.v282 = ((((l.v278 as i64).wrapping_mul((l.v534 as i64))).wrapping_sub((l.v533 as i64))) as f64);
            l.v283 = (_mm_cmplt_sd(&[(l.v452 as i64), 0_i64]) as i128);
            let _ = (((l.v275 as i64).wrapping_add(0_i64)), (((l.v452 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            l.v494 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v283 as i64), (l.v452 as i64)]), _mm_and_pd(&[(l.v275 as i64), (l.v283 as i64)])]) as i128);
            l.v284 = (((l.v282 as i64).wrapping_sub((l.v524 as i64))) as f64);
            l.v453 = (((l.v534 as i64).wrapping_add((l.v282 as i64))) as f64);
            l.v285 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v280 < (l.v209 as i64)) { 549 } else { 550 });
        }
        549 => {
            l.v285 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v280)))) as f64);
            return Some(550);
        }
        550 => {
            let _ = (((l.v512 as i64).wrapping_add(0_i64)), (l.v285 as i64));
            l.s2f = (((l.v284 as i64).wrapping_sub((l.v282 as i64))) as f64);
            let _ = (((l.v500 as i64).wrapping_add(0_i64)), (l.v279 as i64));
            let _ = (((l.v492 as i64).wrapping_add(0_i64)), (((l.v278 as i64).wrapping_mul((l.v534 as i64))).wrapping_sub((l.v533 as i64))));
            let _ = (((l.v286 as i64).wrapping_add(0_i64)), atan2(&[((l.v277 as i64).wrapping_sub((l.v279 as i64))), ((l.v284 as i64).wrapping_sub((l.v282 as i64)))]));
            l.v488 = ((l.v286 as i64) as i128);
            l.v454 = (((l.v453 as i64).wrapping_sub(((l.v492 as i64).wrapping_add(0_i64)))) as f64);
            let _ = (((l.v287 as i64).wrapping_add(0_i64)), atan2(&[(((l.v512 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v500 as i64).wrapping_add(0_i64)))), (l.v454 as i64)]));
            let _ = (((l.v288 as i64).wrapping_add(1_i64)), ((l.v488 as i64).wrapping_add(1_i64)));
            let _ = (((l.v288 as i64).wrapping_add(0_i64)), (((l.v488 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            let _ = (((l.v289 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v290 = (_mm_cmplt_sd(&[(l.v488 as i64), (l.v289 as i64)]) as i128);
            l.v291 = (_mm_sub_pd(&[0_i64, _mm_div_pd(&[_mm_max_pd(&[_mm_add_pd(&[_mm_sub_pd(&[_mm_unpacklo_pd(&[(l.v464 as i64), (l.v287 as i64)]), _mm_unpacklo_pd(&[(l.v494 as i64), _mm_or_pd(&[_mm_andn_pd(&[(l.v290 as i64), (l.v488 as i64)]), _mm_and_pd(&[(l.v288 as i64), (l.v290 as i64)])])])]), 0_i64]), 0_i64]), 0_i64])]) as i128);
            l.v292 = ((((1.0_f64).to_bits() as i64).wrapping_sub(((_mm_unpackhi_pd(&[(l.v291 as i64), (l.v291 as i64)]).wrapping_add(0_i64)).wrapping_mul(((l.v291 as i64).wrapping_add(0_i64)))))) as f64);
            l.v293 = (((0.65_f64).to_bits() as i64) as f64);
            return Some(if ((l.v292 as i64) < ((0.5_f64).to_bits() as i64)) { 551 } else { 556 });
        }
        551 => {
            l.v293 = (((0.3_f64).to_bits() as i64) as f64);
            return Some(if ((l.v292 as i64) < ((0.2_f64).to_bits() as i64)) { 552 } else { 555 });
        }
        552 => {
            l.v293 = ((l.v292 as i64) as f64);
            return Some(if ((l.v292 as i64) >= ((0.1_f64).to_bits() as i64)) { 553 } else { 554 });
        }
        553 => {
            l.v293 = (((0.25_f64).to_bits() as i64) as f64);
            return Some(554);
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(556);
        }
        556 => {
            l.v294 = ((l.v225.wrapping_sub(1_i64)) as u64);
            return Some(if ((((l.v225.wrapping_sub(1_i64)) < 0_i64) || ((l.v294 as i64) >= (l.v209 as i64))) && ({ let _ = ({ l.v294 = (0_i64 as u64); (l.v294 as i64) }); ({ let _ = ({ l.v295 = (((0.0_f64).to_bits() as i64) as f64); (l.v295 as i64) }); ((l.v209 as i64) == ((0.0_f64).to_bits() as i64)) }) })) { 557 } else { 561 });
        }
        557 => {
            return Some(if (l.v225 < 0_i64) { 558 } else { 560 });
        }
        558 => {
            return Some(573);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part14(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(565);
        }
        561 => {
            l.v295 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v294 as i64))))) as f64);
            return Some(if (l.v225 < 0_i64) { 562 } else { 564 });
        }
        562 => {
            return Some(573);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(565);
        }
        565 => {
            l.v296 = l.v225;
            return Some(if (l.v225 < (l.v209 as i64)) { 566 } else { 572 });
        }
        566 => {
            let _ = (((l.v494 as i64).wrapping_add(0_i64)), (l.v293 as i64));
            return Some(567);
        }
        567 => {
            l.v297 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v296)))) as f64);
            l.v298 = ((l.v225.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v225.wrapping_add(1_i64)) >= 0_i64) { 568 } else { 570 });
        }
        568 => {
            return Some(578);
        }
        569 => {
            return Some(570);
        }
        570 => {
            return Some(583);
        }
        571 => {
            return Some(572);
        }
        572 => {
            return Some(573);
        }
        573 => {
            l.v296 = 0_i64;
            let _ = (((l.v494 as i64).wrapping_add(0_i64)), (l.v293 as i64));
            l.v297 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v209 as i64) != ((0.0_f64).to_bits() as i64)) { 574 } else { 576 });
        }
        574 => {
            return Some(567);
        }
        575 => {
            return Some(576);
        }
        576 => {
            l.v298 = ((l.v225.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v225.wrapping_add(1_i64)) >= 0_i64) { 577 } else { 582 });
        }
        577 => {
            return Some(578);
        }
        578 => {
            return Some(if ((l.v298 as i64) < (l.v209 as i64)) { 579 } else { 581 });
        }
        579 => {
            return Some(584);
        }
        580 => {
            return Some(581);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(583);
        }
        583 => {
            l.v298 = (0_i64 as u64);
            return Some(584);
        }
        584 => {
            l.v299 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v298 as i64) < (l.v209 as i64)) { 585 } else { 586 });
        }
        585 => {
            l.v299 = ((l.v210.wrapping_add((4_i64.wrapping_mul((l.v298 as i64))))) as f64);
            return Some(586);
        }
        586 => {
            l.v465 = ((l.v299 as i64) as f64);
            let _ = (((l.v492 as i64).wrapping_add(0_i64)), (l.v297 as i64));
            let _ = (((l.v300 as i64).wrapping_add(0_i64)), atan2(&[((l.v295 as i64).wrapping_sub((l.v297 as i64))), (l.v538 as i64)]));
            l.v489 = ((l.v300 as i64) as i128);
            let _ = (((l.v301 as i64).wrapping_add(0_i64)), atan2(&[((l.v465 as i64).wrapping_sub(((l.v492 as i64).wrapping_add(0_i64)))), (l.v537 as i64)]));
            l.v466 = ((l.v301 as i64) as i128);
            let _ = (((l.v302 as i64).wrapping_add(1_i64)), ((l.v489 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v207 >= 0_i64) && (l.v207 < (l.v209 as i64))) { 587 } else { 593 });
        }
        587 => {
            l.v303 = ((l.s2f as i64) as f64);
            return Some(588);
        }
        588 => {
            l.v304 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v207)))) as f64);
            return Some(if (l.v225 < 0_i64) { 589 } else { 591 });
        }
        589 => {
            return Some(603);
        }
        590 => {
            return Some(591);
        }
        591 => {
            return Some(598);
        }
        592 => {
            return Some(593);
        }
        593 => {
            l.v207 = 0_i64;
            l.v304 = (((0.0_f64).to_bits() as i64) as f64);
            l.v303 = ((l.s2f as i64) as f64);
            return Some(if ((l.v209 as i64) != ((0.0_f64).to_bits() as i64)) { 594 } else { 596 });
        }
        594 => {
            return Some(588);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return Some(if (l.v225 >= 0_i64) { 597 } else { 602 });
        }
        597 => {
            return Some(598);
        }
        598 => {
            return Some(if (l.v225 < (l.v209 as i64)) { 599 } else { 601 });
        }
        599 => {
            return Some(605);
        }
        _ => None,
    }
}

// split-helper 16/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part15(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(603);
        }
        603 => {
            l.v225 = 0_i64;
            l.v305 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v209 as i64) != ((0.0_f64).to_bits() as i64)) { 604 } else { 610 });
        }
        604 => {
            return Some(605);
        }
        605 => {
            l.v305 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v225)))) as f64);
            l.v306 = ((l.v481 as i64).wrapping_add(l.v281));
            return Some(if (l.v306 >= 0_i64) { 606 } else { 608 });
        }
        606 => {
            return Some(612);
        }
        607 => {
            return Some(608);
        }
        608 => {
            return Some(617);
        }
        609 => {
            return Some(610);
        }
        610 => {
            l.v306 = ((l.v481 as i64).wrapping_add(l.v281));
            return Some(if (l.v306 >= 0_i64) { 611 } else { 616 });
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(if (l.v306 < (l.v209 as i64)) { 613 } else { 615 });
        }
        613 => {
            return Some(618);
        }
        614 => {
            return Some(615);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return Some(617);
        }
        617 => {
            l.v306 = 0_i64;
            return Some(618);
        }
        618 => {
            l.v307 = (((0.0_f64).to_bits() as i64) as f64);
            l.v308 = (_mm_cmplt_sd(&[(l.v489 as i64), 0_i64]) as i128);
            let _ = (((l.v302 as i64).wrapping_add(0_i64)), (((l.v489 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            l.v490 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v308 as i64), (l.v489 as i64)]), _mm_and_pd(&[(l.v302 as i64), (l.v308 as i64)])]) as i128);
            return Some(if (l.v306 < (l.v209 as i64)) { 619 } else { 620 });
        }
        619 => {
            l.v307 = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v306)))) as f64);
            return Some(620);
        }
        620 => {
            let _ = (((l.v500 as i64).wrapping_add(0_i64)), (l.v307 as i64));
            let _ = (((l.v492 as i64).wrapping_add(0_i64)), (l.v305 as i64));
            let _ = ((l.v309 as i64), atan2(&[((l.v304 as i64).wrapping_sub((l.v305 as i64))), (l.v303 as i64)]));
            let _ = (l.s2m, (l.v309 as i64));
            let _ = (((l.v310 as i64).wrapping_add(0_i64)), atan2(&[(((l.v500 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v492 as i64).wrapping_add(0_i64)))), (l.v454 as i64)]));
            let _ = (((l.v311 as i64).wrapping_add(1_i64)), (l.s2m.wrapping_add(1_i64)));
            let _ = (((l.v311 as i64).wrapping_add(0_i64)), (l.s2m.wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            let _ = (((l.v312 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v313 = (_mm_cmplt_sd(&[l.s2m, (l.v312 as i64)]) as i128);
            l.v314 = (_mm_sub_pd(&[0_i64, _mm_div_pd(&[_mm_max_pd(&[_mm_add_pd(&[_mm_sub_pd(&[_mm_unpacklo_pd(&[(l.v466 as i64), (l.v310 as i64)]), _mm_unpacklo_pd(&[(l.v490 as i64), _mm_or_pd(&[_mm_andn_pd(&[(l.v313 as i64), l.s2m]), _mm_and_pd(&[(l.v311 as i64), (l.v313 as i64)])])])]), 0_i64]), 0_i64]), 0_i64])]) as i128);
            l.v315 = ((((1.0_f64).to_bits() as i64).wrapping_sub(((_mm_unpackhi_pd(&[(l.v314 as i64), (l.v314 as i64)]).wrapping_add(0_i64)).wrapping_mul(((l.v314 as i64).wrapping_add(0_i64)))))) as f64);
            l.v316 = 4604029899060858061_i64;
            return Some(if ((l.v315 as i64) < ((0.5_f64).to_bits() as i64)) { 621 } else { 626 });
        }
        621 => {
            l.v316 = 4599075939470750515_i64;
            return Some(if ((l.v315 as i64) < ((0.2_f64).to_bits() as i64)) { 622 } else { 625 });
        }
        622 => {
            l.v316 = (l.v315 as i64);
            return Some(if ((l.v315 as i64) >= ((0.1_f64).to_bits() as i64)) { 623 } else { 624 });
        }
        623 => {
            l.v316 = 4598175219545276416_i64;
            return Some(624);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(626);
        }
        626 => {
            let _ = (((l.v492 as i64).wrapping_add(0_i64)), l.v316);
            l.v457 = ((l.dest.wrapping_add((3_i64.wrapping_mul(((l.v544 as i64).wrapping_add(0_i64)))))) as f64);
            l.s2c = ((l.dest.wrapping_add(((3_i64.wrapping_mul(((l.v544 as i64).wrapping_add(0_i64)))).wrapping_add(1_i64)))) as f64);
            l.v448 = ((l.dest.wrapping_add(((3_i64.wrapping_mul(((l.v544 as i64).wrapping_add(0_i64)))).wrapping_add(2_i64)))) as f64);
            l.xb = ((((1.0_f64).to_bits() as i64).wrapping_sub((l.xh as i64))) as f64);
            l.v92 = (((l.xb as i64).wrapping_mul((l.v457 as i64))) as f32);
            l.v93 = (sub_1fa2470(&[(l.v92 as i64)]) as f64);
            l.v94 = ((l.v93 as i64) as i32);
            return Some(if ((l.v93 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 627 } else { 628 });
        }
        627 => {
            l.v94 = ((((((l.v94 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(628);
        }
        628 => {
            l.v95 = (((l.xb as i64).wrapping_mul((l.s2c as i64))) as f32);
            l.v96 = (sub_1fa2470(&[(l.v95 as i64)]) as f64);
            l.v97 = ((l.v96 as i64) as i32);
            return Some(if ((l.v96 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 629 } else { 630 });
        }
        629 => {
            l.v97 = ((((((l.v97 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(630);
        }
        630 => {
            l.v98 = (((l.xb as i64).wrapping_mul((l.v448 as i64))) as f32);
            l.v99 = (sub_1fa2470(&[(l.v98 as i64)]) as f64);
            l.v100 = ((l.v99 as i64) as u64);
            return Some(if ((l.v99 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 631 } else { 632 });
        }
        631 => {
            l.v100 = (9223372036854775807_i64 as u64);
            return Some(632);
        }
        632 => {
            let _ = (((l.v500 as i64).wrapping_add(0_i64)), (l.v100 as i64));
            l.v483 = ((((l.v97 as i64).wrapping_shl((8_i64 as u32))) | (l.v94 as i64)) as i16);
            l.v101 = l.v506;
            l.v102 = l.v555;
            let _ = ((l.v506.wrapping_add((l.v555.wrapping_add(2_i64)))), (l.v100 as i64));
            let _ = ((l.v101.wrapping_add(l.v102)), (l.v483 as i64));
            l.xc = ((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v493 as i64).wrapping_add(0_i64)))) as f64);
            l.v103 = (((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v493 as i64).wrapping_add(0_i64)))).wrapping_mul((l.v457 as i64))) as f32);
            l.v104 = (sub_1fa2470(&[(l.v103 as i64)]) as f64);
            l.v105 = ((l.v104 as i64) as i32);
            return Some(if ((l.v104 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 633 } else { 634 });
        }
        633 => {
            l.v105 = ((((((l.v105 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(634);
        }
        634 => {
            l.v106 = (((l.xc as i64).wrapping_mul((l.s2c as i64))) as f32);
            l.v107 = (sub_1fa2470(&[(l.v106 as i64)]) as f64);
            l.v108 = ((l.v107 as i64) as i32);
            return Some(if ((l.v107 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 635 } else { 636 });
        }
        635 => {
            l.v108 = ((((((l.v108 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(636);
        }
        636 => {
            l.v109 = (((l.xc as i64).wrapping_mul((l.v448 as i64))) as f32);
            l.v110 = (sub_1fa2470(&[(l.v109 as i64)]) as f64);
            l.v111 = ((l.v110 as i64) as i32);
            return Some(if ((l.v110 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 637 } else { 638 });
        }
        637 => {
            l.v111 = ((((((l.v111 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(638);
        }
        638 => {
            l.v112 = l.v556;
            let _ = ((l.v101.wrapping_add((l.v556.wrapping_add(2_i64)))), (l.v111 as i64));
            let _ = ((l.v101.wrapping_add(l.v112)), (((l.v108 as i64).wrapping_shl((8_i64 as u32))) | (l.v105 as i64)));
            l.xd = ((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v494 as i64).wrapping_add(0_i64)))) as f64);
            l.v113 = (((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v494 as i64).wrapping_add(0_i64)))).wrapping_mul((l.v457 as i64))) as f32);
            l.v114 = (sub_1fa2470(&[(l.v113 as i64)]) as f64);
            l.v115 = ((l.v114 as i64) as i32);
            return Some(if ((l.v114 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 639 } else { 640 });
        }
        639 => {
            l.v115 = ((((((l.v115 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part16(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f3c120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v116 = (((l.xd as i64).wrapping_mul((l.s2c as i64))) as f32);
            l.v117 = (sub_1fa2470(&[(l.v116 as i64)]) as f64);
            l.v118 = ((l.v117 as i64) as i32);
            return Some(if ((l.v117 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 641 } else { 642 });
        }
        641 => {
            l.v118 = ((((((l.v118 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(642);
        }
        642 => {
            l.v119 = (((l.xd as i64).wrapping_mul((l.v448 as i64))) as f32);
            l.v120 = (sub_1fa2470(&[(l.v119 as i64)]) as f64);
            l.v121 = ((l.v120 as i64) as i32);
            return Some(if ((l.v120 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 643 } else { 644 });
        }
        643 => {
            l.v121 = ((((((l.v121 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(644);
        }
        644 => {
            l.v122 = l.v558;
            let _ = ((l.v101.wrapping_add((l.v558.wrapping_add(2_i64)))), (l.v121 as i64));
            let _ = ((l.v101.wrapping_add(l.v122)), (((l.v118 as i64).wrapping_shl((8_i64 as u32))) | (l.v115 as i64)));
            l.v123 = l.v557;
            let _ = ((l.v101.wrapping_add((l.v557.wrapping_add(2_i64)))), (l.v121 as i64));
            let _ = ((l.v101.wrapping_add(l.v123)), (((l.v118 as i64).wrapping_shl((8_i64 as u32))) | (l.v115 as i64)));
            l.xe = ((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v492 as i64).wrapping_add(0_i64)))) as f64);
            l.v124 = (((l.v457 as i64).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v492 as i64).wrapping_add(0_i64)))))) as f32);
            l.v125 = (sub_1fa2470(&[(l.v124 as i64)]) as f64);
            l.v126 = ((l.v125 as i64) as i32);
            return Some(if ((l.v125 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 645 } else { 646 });
        }
        645 => {
            l.v126 = ((((((l.v126 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(646);
        }
        646 => {
            l.v127 = (((l.s2c as i64).wrapping_mul((l.xe as i64))) as f32);
            l.v128 = (sub_1fa2470(&[(l.v127 as i64)]) as f64);
            l.v129 = ((l.v128 as i64) as i32);
            return Some(if ((l.v128 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 647 } else { 648 });
        }
        647 => {
            l.v129 = ((((((l.v129 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(648);
        }
        648 => {
            l.v3 = ((((((l.v3 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v130 = (((l.xe as i64).wrapping_mul((l.v448 as i64))) as f32);
            l.v131 = (sub_1fa2470(&[(l.v130 as i64)]) as f64);
            l.v132 = ((l.v131 as i64) as i32);
            return Some(if ((l.v131 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 649 } else { 650 });
        }
        649 => {
            l.v132 = ((((((l.v132 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            return Some(650);
        }
        650 => {
            l.v133 = l.v553;
            let _ = ((l.v101.wrapping_add((l.v553.wrapping_add(2_i64)))), (l.v132 as i64));
            let _ = ((l.v101.wrapping_add(l.v133)), (((l.v129 as i64).wrapping_shl((8_i64 as u32))) | (l.v126 as i64)));
            l.v134 = l.v552;
            let _ = ((l.v101.wrapping_add((l.v552.wrapping_add(2_i64)))), ((((l.v500 as i64).wrapping_add(0_i64)) as u8) as i64));
            let _ = ((l.v101.wrapping_add(l.v134)), (l.v483 as i64));
            l.v91 = ((l.v554 as i64) as u64);
            l.v4 = (l.v523 as u64);
            l.v2 = ((l.v532 as i64) as u64);
            l.v87 = ((l.v481 as i64) as u64);
            l.v86 = (((l.v481 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v554 as i64) != l.v522) { 265 } else { 651 });
        }
        651 => {
            return Some(if ((l.v86 as i64) != l.v507) { 264 } else { 652 });
        }
        652 => {
            return Some(653);
        }
        653 => {
            l.v5 = (((l.v4 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 654 } else { 655 });
        }
        654 => {
            l.v317 = __readfsqword(&[4294967272_i64]);
            l.v318 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(656);
        }
        655 => {
            l.v317 = sub_1846ab0(&[]);
            l.v318 = ((l.v429 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v429 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(656);
        }
        656 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v317.wrapping_add(1_i64))]);
            let _ = sub_f3c120(&[l.memptr, 56_i64, ((l.v4 as i64).wrapping_shr((1_i64 as u32)))]);
            let _ = (((l.v498 as i64).wrapping_add(1_i64)), l.v317);
            l.v499 = ((l.v318 as i64) as u64);
            l.v319 = (_mm_loadu_si128(&[(l.memptr.wrapping_add(16_i64))]) as i128);
            l.v513 = (_mm_loadu_si128(&[l.memptr]) as i128);
            l.v514 = ((l.v319 as i64) as i128);
            l.v515 = l.v317;
            l.v516 = ((l.v318 as i64) as u64);
            return Some(if ((l.v4 as i64) == 0_i64) { 657 } else { 659 });
        }
        657 => {
            let _ = ((l.v509 as i64), 0_i64);
            let _ = (((l.v509 as i64).wrapping_add(1_i64)), 4_i64);
            l.v510 = (0_i64 as u64);
            let _ = ((l.v511.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v511.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v511.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v496.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v496.wrapping_add(1_i64)), 4_i64);
            let _ = ((l.v496.wrapping_add(2_i64)), 0_i64);
            l.v324 = 0_i64;
            return Some(739);
        }
        658 => {
            return Some(659);
        }
        659 => {
            l.v40 = ((12_i64.wrapping_mul((l.v5 as i64))) as u64);
            l.v320 = malloc(&[(12_i64.wrapping_mul((l.v5 as i64)))]);
            return Some(if (l.v320 == 0_i64) { 660 } else { 662 });
        }
        660 => {
            return Some(206);
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v321 = l.v320;
            let _ = ((l.v509 as i64), ((l.v4 as i64).wrapping_shr((1_i64 as u32))));
            let _ = (((l.v509 as i64).wrapping_add(1_i64)), l.v320);
            l.v510 = (0_i64 as u64);
            l.v40 = (((l.v5 as i64).wrapping_add((l.v4 as i64))) as u64);
            l.v322 = malloc(&[((l.v5 as i64).wrapping_add((l.v4 as i64)))]);
            return Some(if (l.v322 == 0_i64) { 663 } else { 665 });
        }
        663 => {
            return Some(204);
        }
        664 => {
            return Some(665);
        }
        665 => {
            let _ = ((l.v511.wrapping_add(0_i64)), ((l.v4 as i64).wrapping_shr((1_i64 as u32))));
            let _ = ((l.v511.wrapping_add(1_i64)), l.v322);
            let _ = ((l.v511.wrapping_add(2_i64)), 0_i64);
            l.v5 = ((3_i64.wrapping_mul(l.v545)) as u64);
            return Some(if ((3_i64.wrapping_mul(l.v545)) != 0_i64) { 666 } else { 667 });
        }
        666 => {
            l.v323 = malloc(&[(3_i64.wrapping_mul(l.v545))]);
            return Some(671);
        }
        667 => {
            let _ = (l.memptr, 0_i64);
            return Some(if (posix_memalign(&[l.memptr, 8_i64, 0_i64]) != 0_i64) { 668 } else { 670 });
        }
        668 => {
            return Some(187);
        }
        669 => {
            return Some(670);
        }
        670 => {
            l.v323 = l.memptr;
            return Some(671);
        }
        671 => {
            return Some(if (l.v323 == 0_i64) { 672 } else { 674 });
        }
        672 => {
            return Some(187);
        }
        673 => {
            return Some(674);
        }
        674 => {
            l.v482 = l.v321;
            let _ = ((l.v496.wrapping_add(0_i64)), (l.v4 as i64));
            let _ = ((l.v496.wrapping_add(1_i64)), l.v323);
            let _ = ((l.v496.wrapping_add(2_i64)), 0_i64);
            l.v326 = ((l.v513 as i64).wrapping_add(1_i64));
            l.v325 = ((l.v513 as i64).wrapping_add(0_i64));
            l.v327 = (0_i64 as u64);
            l.v328 = (0_i64 as u64);
            l.v40 = (0_i64 as u64);
            return Some(675);
        }
        675 => {
            l.v455 = ((l.v328 as i64) as u64);
            l.v332 = (3_i64.wrapping_mul((l.v40 as i64)));
            let _ = ((l.v457 as i64), ((l.v40 as i64).wrapping_add(1_i64)));
            l.v333 = ((((l.v2 as i64).wrapping_add((12_i64.wrapping_mul((l.v40 as i64))))).wrapping_mul(((10000.0_f64).to_bits() as i64))) as f64);
            l.v334 = (l.v333 as i64);
            return Some(if ((l.v333 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 676 } else { 677 });
        }
        676 => {
            l.v334 = 9223372036854775807_i64;
            return Some(677);
        }
        677 => {
            l.v335 = ((((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v332)).wrapping_add(4_i64)))).wrapping_mul(((10000.0_f64).to_bits() as i64))) as f64);
            l.v336 = (l.v335 as i64);
            return Some(if ((l.v335 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 678 } else { 679 });
        }
        678 => {
            l.v336 = 9223372036854775807_i64;
            return Some(679);
        }
        679 => {
            l.v337 = ((((l.v2 as i64).wrapping_add(((4_i64.wrapping_mul(l.v332)).wrapping_add(8_i64)))).wrapping_mul(((10000.0_f64).to_bits() as i64))) as f64);
            l.v338 = (l.v337 as i64);
            return Some(if ((l.v337 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 680 } else { 681 });
        }
        _ => None,
    }
}

// split-helper 18/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part17(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtepi32_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c3c70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9ee0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f3c2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v338 = 9223372036854775807_i64;
            return Some(681);
        }
        681 => {
            l.v339 = ((({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v506.wrapping_add(l.v332)).wrapping_div(_d) } }).wrapping_mul(((10000.0_f64).to_bits() as i64))) as f64);
            l.v340 = (l.v339 as i64);
            return Some(if ((l.v339 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 682 } else { 683 });
        }
        682 => {
            l.v340 = 9223372036854775807_i64;
            return Some(683);
        }
        683 => {
            l.v341 = (_mm_div_pd(&[_mm_cvtepi32_pd(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v506.wrapping_add((l.v332.wrapping_add(1_i64))))]), 0_i64]), 0_i64])]), 0_i64]) as i128);
            l.v342 = (((l.v341 as i64).wrapping_add(0_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)));
            return Some(if ((((l.v341 as i64).wrapping_add(0_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64))) > ((9.223372036854775e18_f64).to_bits() as i64)) { 684 } else { 685 });
        }
        684 => {
            l.v342 = 9223372036854775807_i64;
            return Some(685);
        }
        685 => {
            let _ = (((l.v495 as i64).wrapping_add(0_i64)), ((l.v2 as i64).wrapping_add((4_i64.wrapping_mul(l.v332)))));
            l.v343 = (((_mm_unpackhi_pd(&[(l.v341 as i64), (l.v341 as i64)]).wrapping_add(0_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64))) as f64);
            l.v344 = l.v325;
            l.v345 = (l.v343 as i64);
            let _ = (((l.v494 as i64).wrapping_add(0_i64)), (l.v506.wrapping_add(l.v332)));
            return Some(if ((l.v343 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 686 } else { 687 });
        }
        686 => {
            l.v345 = 9223372036854775807_i64;
            return Some(687);
        }
        687 => {
            l.xi = l.v334;
            let _ = (l.memptr, l.v334);
            let _ = ((l.memptr.wrapping_add(8_i64)), l.v336);
            let _ = ((l.memptr.wrapping_add(16_i64)), l.v338);
            let _ = (((l.v498 as i64).wrapping_add(0_i64)), l.v340);
            let _ = (((l.v498 as i64).wrapping_add(1_i64)), l.v342);
            l.v499 = (l.v345 as u64);
            let _ = (0_i64, sub_f3c2c0(&[l.v515, (l.v516 as i64), l.memptr]));
            l.v347 = l.v344;
            l.v348 = (0_i64 as f64);
            l.v349 = ((0_i64.wrapping_shr((57_i64 as u32))) as u64);
            l.v350 = (_mm_cvtsi32_si128(&[(0_i64.wrapping_shr((57_i64 as u32)))]) as i128);
            l.v351 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v350 as i64), (l.v350 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v352 = 0_i64;
            l.v353 = 0_i64;
            return Some(688);
        }
        688 => {
            return Some(if true { 689 } else { 709 });
        }
        689 => {
            l.v354 = (l.v326 & l.v353);
            l.si128 = (_mm_loadu_si128(&[(l.v347.wrapping_add(l.v354))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.si128 as i64), (l.v351 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 690 } else { 704 });
        }
        690 => {
            l.s2g = l.v326;
            let _ = (((l.v493 as i64).wrapping_add(0_i64)), (l.v348 as i64));
            l.v528 = ((l.v351 as i64) as i128);
            l.v491 = l.v352;
            l.v492 = ((l.si128 as i64) as i128);
            return Some(691);
        }
        691 => {
            return Some(if true { 692 } else { 699 });
        }
        692 => {
            l.v357 = ((l.v349 as i64) as u64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v358 = (-56_i64.wrapping_mul((l.v326 & (l.v354.wrapping_add(0_i64)))));
            l.v359 = l.v347;
            return Some(if (bcmp(&[(l.v347.wrapping_add((l.v358.wrapping_sub(56_i64)))), l.memptr, 48_i64]) == 0_i64) { 693 } else { 695 });
        }
        693 => {
            return Some(699);
        }
        694 => {
            return Some(695);
        }
        695 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v347 = l.v359;
            l.v326 = l.s2g;
            l.v349 = ((l.v357 as i64) as u64);
            l.v348 = (((l.v493 as i64).wrapping_add(0_i64)) as f64);
            l.v351 = (_mm_load_si128(&[(l.v528 as i64)]) as i128);
            l.v352 = l.v491;
            l.si128 = (_mm_load_si128(&[(l.v492 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 696 } else { 698 });
        }
        696 => {
            return Some(705);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(691);
        }
        699 => {
            l.v4 = (l.v523 as u64);
            l.v328 = ((l.v455 as i64) as u64);
            l.v40 = ((l.v457 as i64) as u64);
            l.v325 = l.v359;
            l.v363 = ((l.v359.wrapping_add((l.v358.wrapping_sub(8_i64)))) as i32);
            return Some(if ((l.v327 as i64) == (l.v496.wrapping_add(0_i64))) { 700 } else { 702 });
        }
        700 => {
            return Some(724);
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(726);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(705);
        }
        705 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.si128 as i64), -1_i64])]));
            l.v362 = ((l.v455 as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 706 } else { 708 });
        }
        706 => {
            return Some(709);
        }
        707 => {
            return Some(708);
        }
        708 => {
            l.v353 = (l.v352.wrapping_add((l.v354.wrapping_add(16_i64))));
            l.v352 = (l.v352 as i64).wrapping_add(16_i64);
            return Some(688);
        }
        709 => {
            return Some(if (((l.v514 as i64).wrapping_add(0_i64)) == 0_i64) { 710 } else { 711 });
        }
        710 => {
            let _ = sub_1c3c70(&[(l.v513 as i64), l.v515, l.v352]);
            l.v362 = ((l.v455 as i64) as u64);
            return Some(711);
        }
        711 => {
            l.v521 = ((l.v499 as i64) as u64);
            l.v520 = (_mm_loadu_si128(&[(l.v498 as i64)]) as i128);
            l.v519 = ((l.memptr.wrapping_add(8_i64)) as i128);
            l.v4 = (l.v523 as u64);
            l.v364 = l.v482;
            return Some(if ((l.v362 as i64) == (l.v509 as i64)) { 712 } else { 713 });
        }
        712 => {
            let _ = sub_1c9ee0(&[(l.v509 as i64), (l.v362 as i64), l.v482]);
            l.v362 = ((l.v455 as i64) as u64);
            l.v364 = ((l.v509 as i64).wrapping_add(1_i64));
            return Some(713);
        }
        713 => {
            l.v365 = (3_i64.wrapping_mul((l.v362 as i64)));
            l.v366 = (((l.v495 as i64).wrapping_add(0_i64)) as f64);
            let _ = ((l.v364.wrapping_add((l.v365.wrapping_add(2_i64)))), (((l.v495 as i64).wrapping_add(0_i64)).wrapping_add(8_i64)));
            l.v482 = l.v364;
            let _ = ((l.v364.wrapping_add(l.v365)), (l.v366 as i64));
            l.v328 = (((l.v362 as i64).wrapping_add(1_i64)) as u64);
            l.v510 = ((l.v328 as i64) as u64);
            l.v367 = (((l.v494 as i64).wrapping_add(0_i64)) as i32);
            l.v368 = ((((l.v494 as i64).wrapping_add(0_i64)).wrapping_add(2_i64)) as i32);
            l.v369 = (l.v511.wrapping_add(2_i64));
            return Some(if ((l.v511.wrapping_add(2_i64)) == (l.v511.wrapping_add(0_i64))) { 714 } else { 715 });
        }
        714 => {
            l.v456 = ((l.v328 as i64) as u64);
            let _ = sub_1c9f50(&[l.v511]);
            l.v328 = ((l.v456 as i64) as u64);
            return Some(715);
        }
        715 => {
            l.v370 = ((((l.v368 as i64).wrapping_shl((16_i64 as u32))) | (l.v367 as i64)) as i32);
            l.v371 = (l.v511.wrapping_add(1_i64));
            let _ = (0_i64, (3_i64.wrapping_mul(l.v369)));
            let _ = (((l.v511.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v370 as i64));
            let _ = ((l.v371.wrapping_add((0_i64.wrapping_add(2_i64)))), (((((l.v370 as i64) as u64) >> 16) as u8) as i64));
            let _ = ((l.v511.wrapping_add(2_i64)), (l.v369.wrapping_add(1_i64)));
            l.v373 = ((l.v513 as i64).wrapping_add(1_i64));
            l.v325 = ((l.v513 as i64).wrapping_add(0_i64));
            l.v374 = (((l.v513 as i64).wrapping_add(1_i64)) & (l.v348 as i64));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(((l.v513 as i64).wrapping_add(0_i64)).wrapping_add(l.v374))])]));
            return Some(if (0_i64 != 0_i64) { 716 } else { 717 });
        }
        716 => {
            l.v40 = ((l.v457 as i64) as u64);
            return Some(720);
        }
        717 => {
            let _ = (0_i64, 16_i64);
            l.v40 = ((l.v457 as i64) as u64);
            return Some(718);
        }
        718 => {
            l.v374 = (((l.v513 as i64).wrapping_add(1_i64)) & (0_i64.wrapping_add(l.v374)));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(((l.v513 as i64).wrapping_add(0_i64)).wrapping_add(l.v374))])]));
            let _ = (0_i64, 16_i64);
            return Some(if (0_i64 == 0_i64) { 718 } else { 719 });
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part18(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sqrt_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (((l.v513 as i64).wrapping_add(1_i64)) & (l.v374.wrapping_add(0_i64))));
            l.v377 = ((((l.v513 as i64).wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(if ((l.v377 as i64) >= 0_i64) { 721 } else { 722 });
        }
        721 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[((l.v513 as i64).wrapping_add(0_i64))])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v377 = ((((l.v513 as i64).wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(722);
        }
        722 => {
            l.s2g = ((l.v513 as i64).wrapping_add(1_i64));
            let _ = ((((l.v513 as i64).wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v349 as i64));
            let _ = ((l.v325.wrapping_add(((l.v373 & (0_i64.wrapping_sub(16_i64))).wrapping_add(16_i64)))), (l.v349 as i64));
            l.v378 = (l.v325.wrapping_sub((56_i64.wrapping_mul(0_i64))));
            let _ = ((l.v378.wrapping_sub(56_i64)), l.xi);
            l.v379 = ((l.v520 as i64) as i128);
            let _ = ((l.v378.wrapping_sub(48_i64)), (l.v519 as i64));
            let _ = ((l.v378.wrapping_sub(32_i64)), (l.v379 as i64));
            let _ = ((l.v378.wrapping_sub(16_i64)), (l.v521 as i64));
            let _ = ((l.v378.wrapping_sub(8_i64)), ((l.v328 as i64).wrapping_sub(1_i64)));
            l.v361 = (_mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v377 as i64) & 1_i64)]), 0_i64, 2_i64]) as i128);
            l.v360 = (_mm_sub_epi64(&[_mm_load_si128(&[(l.v514 as i64)]), (l.v361 as i64)]) as i128);
            l.v514 = ((l.v360 as i64) as i128);
            l.v327 = ((l.v496.wrapping_add(2_i64)) as u64);
            l.v363 = ((l.v378.wrapping_sub(8_i64)) as i32);
            return Some(if ((l.v496.wrapping_add(2_i64)) == (l.v496.wrapping_add(0_i64))) { 723 } else { 725 });
        }
        723 => {
            return Some(724);
        }
        724 => {
            l.v329 = ((l.v328 as i64) as u64);
            l.v330 = l.v325;
            let _ = sub_44f42a(&[l.v496, (l.v360 as i64), (l.v361 as i64)]);
            l.v325 = l.v330;
            l.v328 = ((l.v329 as i64) as u64);
            return Some(725);
        }
        725 => {
            return Some(726);
        }
        726 => {
            l.v331 = (l.v496.wrapping_add(1_i64));
            let _ = (((l.v496.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v363 as i64));
            let _ = ((l.v496.wrapping_add(2_i64)), (l.v327 as i64));
            l.v2 = ((l.v532 as i64) as u64);
            l.v326 = l.s2g;
            return Some(if ((l.v40 as i64) != (l.v4 as i64)) { 675 } else { 727 });
        }
        727 => {
            l.v381 = ((12_i64.wrapping_mul((l.v328 as i64))) as u64);
            return Some(if ((l.v328 as i64) == 0_i64) { 728 } else { 730 });
        }
        728 => {
            return Some(737);
        }
        729 => {
            return Some(730);
        }
        730 => {
            l.v3 = ((l.v328 as i64) as u64);
            let _ = ((l.v448 as i64), (12_i64.wrapping_mul((l.v328 as i64))));
            l.v382 = calloc(&[(l.v381 as i64), 1_i64]);
            return Some(if (l.v382 != 0_i64) { 731 } else { 736 });
        }
        731 => {
            l.v324 = l.v382;
            l.v383 = ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v327 as i64).wrapping_div(_d) } }))) as u64);
            l.v384 = l.v505;
            l.v328 = ((l.v3 as i64) as u64);
            l.v381 = ((l.v448 as i64) as u64);
            return Some(if ((l.v383 as i64) >= 3_i64) { 732 } else { 734 });
        }
        732 => {
            return Some(742);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(753);
        }
        735 => {
            return Some(736);
        }
        736 => {
            return Some(207);
        }
        737 => {
            l.v383 = ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v327 as i64).wrapping_div(_d) } }))) as u64);
            l.v324 = 0_i64;
            return Some(if ((l.v383 as i64) < 3_i64) { 738 } else { 741 });
        }
        738 => {
            return Some(739);
        }
        739 => {
            l.v328 = (0_i64 as u64);
            l.v384 = l.v505;
            return Some(764);
        }
        740 => {
            return Some(741);
        }
        741 => {
            l.v384 = l.v505;
            return Some(742);
        }
        742 => {
            l.v385 = ((l.v509 as i64).wrapping_add(1_i64));
            return Some(743);
        }
        743 => {
            l.v386 = (l.v331 as u64);
            return Some(if ((l.v328 as i64) <= (l.v386 as i64)) { 744 } else { 745 });
        }
        744 => {
            let _ = sub_172658(&[(l.v386 as i64), (l.v328 as i64), 0_i64]);
            return Some(745);
        }
        745 => {
            l.v387 = ((l.v331.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v328 as i64) <= (l.v387 as i64)) { 746 } else { 747 });
        }
        746 => {
            let _ = sub_172658(&[(l.v331.wrapping_add(1_i64)), (l.v328 as i64), 0_i64]);
            return Some(747);
        }
        747 => {
            l.v388 = ((l.v331.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v328 as i64) <= (l.v388 as i64)) { 748 } else { 749 });
        }
        748 => {
            let _ = sub_172658(&[(l.v331.wrapping_add(2_i64)), (l.v328 as i64), 0_i64]);
            return Some(749);
        }
        749 => {
            l.v389 = (3_i64.wrapping_mul((l.v386 as i64)));
            l.v390 = (0_i64 as i128);
            l.v391 = (3_i64.wrapping_mul((l.v387 as i64)));
            l.v392 = (3_i64.wrapping_mul((l.v388 as i64)));
            l.v393 = (_mm_cvtps_pd(&[(l.v385.wrapping_add(((4_i64.wrapping_mul(l.v391)).wrapping_add(4_i64))))]) as i128);
            l.v394 = ((l.v385.wrapping_add((4_i64.wrapping_mul(l.v391)))) as f64);
            l.v395 = ((l.v385.wrapping_add((4_i64.wrapping_mul(l.v392)))) as i128);
            l.v396 = (_mm_sub_pd(&[_mm_cvtps_pd(&[(l.v385.wrapping_add(((4_i64.wrapping_mul(l.v392)).wrapping_add(4_i64))))]), (l.v393 as i64)]) as i128);
            let _ = (((l.v395 as i64).wrapping_add(0_i64)), ((l.v395 as i64).wrapping_sub((l.v394 as i64))));
            let _ = (((l.v390 as i64).wrapping_add(0_i64)), ((l.v385.wrapping_add((4_i64.wrapping_mul(l.v389)))).wrapping_sub((l.v394 as i64))));
            l.v397 = (_mm_sub_pd(&[_mm_cvtps_pd(&[(l.v385.wrapping_add(((4_i64.wrapping_mul(l.v389)).wrapping_add(4_i64))))]), (l.v393 as i64)]) as i128);
            l.v398 = ((((_mm_shuffle_pd(&[(l.v397 as i64), (l.v390 as i64), 1_i64]).wrapping_add(0_i64)).wrapping_mul(((l.v396 as i64).wrapping_add(0_i64)))).wrapping_sub(((_mm_shuffle_pd(&[(l.v396 as i64), (l.v395 as i64), 1_i64]).wrapping_add(0_i64)).wrapping_mul(((l.v397 as i64).wrapping_add(0_i64)))))) as f64);
            let _ = ((l.v324.wrapping_add((4_i64.wrapping_mul(l.v389)))), ((((l.v324.wrapping_add((4_i64.wrapping_mul(l.v389)))) as u32) as i64).wrapping_add((l.v398 as i64))));
            l.v399 = (((((l.v397 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v395 as i64).wrapping_add(0_i64)))).wrapping_sub((((l.v390 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v396 as i64).wrapping_add(0_i64)))))) as f64);
            let _ = ((l.v390 as i64), (((l.v324.wrapping_add(1_i64)).wrapping_add(l.v389)).wrapping_add((l.v399 as i64))));
            let _ = (((l.v324.wrapping_add(1_i64)).wrapping_add(l.v389)), ((((l.v390 as i64).wrapping_add(0_i64)) as u32) as i64));
            l.v400 = ((l.v331.wrapping_add(1_i64)) as u64);
            return Some(if (((l.v328 as i64) <= (l.v400 as i64)) || ({ let _ = ({ l.v401 = (3_i64.wrapping_mul((l.v400 as i64))); (l.v401 as i64) }); ({ let _ = ({ let _ = (l.v324.wrapping_add((4_i64.wrapping_mul(l.v401)))); ((((l.v324.wrapping_add((12_i64.wrapping_mul((l.v400 as i64))))) as u32) as i64).wrapping_add((l.v398 as i64))) }); ({ let _ = ({ l.v402 = ((((l.v324.wrapping_add(1_i64)).wrapping_add((3_i64.wrapping_mul((l.v400 as i64))))).wrapping_add((l.v399 as i64))) as f32); (l.v402 as i64) }); ({ let _ = ({ let _ = ((l.v324.wrapping_add(1_i64)).wrapping_add(l.v401)); (l.v402 as i64) }); ({ let _ = ({ l.v400 = ((l.v331.wrapping_add(2_i64)) as u64); (l.v400 as i64) }); ((l.v328 as i64) <= (l.v400 as i64)) }) }) }) }) })) { 750 } else { 751 });
        }
        750 => {
            let _ = sub_172658(&[(l.v400 as i64), (l.v328 as i64), 0_i64]);
            return Some(751);
        }
        751 => {
            l.v403 = (3_i64.wrapping_mul((l.v400 as i64)));
            let _ = ((l.v324.wrapping_add((4_i64.wrapping_mul(l.v403)))), ((l.v398 as i64).wrapping_add((l.v324.wrapping_add((3_i64.wrapping_mul((l.v400 as i64))))))));
            l.v404 = (((l.v399 as i64).wrapping_add(((l.v324.wrapping_add(1_i64)).wrapping_add((3_i64.wrapping_mul((l.v400 as i64))))))) as f32);
            l.v383 = ((l.v383 as i64).wrapping_sub(3_i64) as u64);
            let _ = (((l.v324.wrapping_add(1_i64)).wrapping_add(l.v403)), (l.v404 as i64));
            l.v331 = (l.v331 as i64).wrapping_add(3_i64);
            return Some(if ((l.v383 as i64) >= 3_i64) { 743 } else { 752 });
        }
        752 => {
            return Some(753);
        }
        753 => {
            l.v405 = l.v324;
            return Some(if (((l.v381 as i64).wrapping_sub(12_i64)) < 12_i64) { 754 } else { 756 });
        }
        754 => {
            return Some(760);
        }
        755 => {
            return Some(756);
        }
        756 => {
            l.v406 = ((({ let _d = 12_i64; if _d == 0 { 0_i64 } else { ((l.v381 as i64).wrapping_sub(12_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) as u64);
            l.v405 = (l.v324.wrapping_add((12_i64.wrapping_mul(((l.v406 as i64) & 4611686018427387902_i64)))));
            l.p_m64_u64 = l.v324;
            l.v408 = ((l.v406 as i64) & 4611686018427387902_i64);
            return Some(757);
        }
        757 => {
            l.v409 = (_mm_cvtps_pd(&[_mm_unpacklo_ps(&[l.p_m64_u64, (l.p_m64_u64.wrapping_add(3_i64))])]) as i128);
            l.v410 = (_mm_cvtps_pd(&[_mm_unpacklo_ps(&[(l.p_m64_u64.wrapping_add(1_i64)), (l.p_m64_u64.wrapping_add(4_i64))])]) as i128);
            l.v411 = (_mm_cvtps_pd(&[_mm_unpacklo_ps(&[(l.p_m64_u64.wrapping_add(2_i64)), (l.p_m64_u64.wrapping_add(5_i64))])]) as i128);
            l.v412 = (_mm_add_pd(&[_mm_mul_pd(&[(l.v411 as i64), (l.v411 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(l.v410 as i64), (l.v410 as i64)]), _mm_mul_pd(&[(l.v409 as i64), (l.v409 as i64)])])]) as i128);
            l.v413 = (_mm_sqrt_pd(&[(l.v412 as i64)]) as i128);
            l.v414 = (_mm_cmpeq_pd(&[(l.v412 as i64), 0_i64]) as i128);
            l.v415 = (_mm_or_pd(&[_mm_and_pd(&[(l.v414 as i64), 0_i64]), _mm_andn_pd(&[(l.v414 as i64), (l.v413 as i64)])]) as i128);
            l.v416 = (_mm_cvtpd_ps(&[_mm_div_pd(&[(l.v411 as i64), (l.v415 as i64)])]) as i128);
            l.v417 = (_mm_cvtpd_ps(&[_mm_div_pd(&[(l.v410 as i64), (l.v415 as i64)])]) as i128);
            l.v418 = (_mm_cvtpd_ps(&[_mm_div_pd(&[(l.v409 as i64), (l.v415 as i64)])]) as i128);
            let _ = (l.p_m64_u64, _mm_shuffle_ps(&[_mm_unpacklo_pd(&[(l.v418 as i64), (l.v417 as i64)]), _mm_shuffle_ps(&[(l.v416 as i64), (l.v418 as i64), 212_i64]), 136_i64]));
            let _ = _mm_storel_ps(&[(l.p_m64_u64.wrapping_add(2_i64)), _mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v416 as i64), (l.v417 as i64), 85_i64]), (l.v417 as i64), 66_i64])]);
            l.p_m64_u64 = (l.p_m64_u64 as i64).wrapping_add(3_i64);
            l.v408 = (l.v408 as i64).wrapping_sub(2_i64);
            return Some(if (l.v408 != 0_i64) { 757 } else { 758 });
        }
        758 => {
            return Some(if ((l.v406 as i64) != ((l.v406 as i64) & 4611686018427387902_i64)) { 759 } else { 763 });
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/20 | addr=0xf75d50 | source=crates/kr-sim/src/world/terrain.rs:493 | blocks=760..791
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f75d50_part19(l: &mut LocalsF75D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    match pc {
        760 => {
            l.v419 = (l.v324.wrapping_add((l.v381 as i64)));
            let _ = (((l.v420 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(761);
        }
        761 => {
            l.v421 = ((l.v405.wrapping_add(1_i64)) as f64);
            l.v422 = (_mm_cvtps_pd(&[0_i64]) as i128);
            l.v423 = (_mm_mul_pd(&[(l.v422 as i64), (l.v422 as i64)]) as i128);
            l.v424 = (_mm_unpackhi_pd(&[(l.v423 as i64), (l.v423 as i64)]) as i128);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), (((l.v424 as i64).wrapping_add(0_i64)).wrapping_add((((l.v423 as i64).wrapping_add(0_i64)).wrapping_add(((l.v421 as i64).wrapping_mul((l.v421 as i64))))))));
            l.v425 = (sqrt(&[((l.v424 as i64).wrapping_add(0_i64))]) as f64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), (_mm_cmpeq_sd(&[(l.v424 as i64), (l.v420 as i64)]).wrapping_add(0_i64)));
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), ((((l.v424 as i64).wrapping_add(0_i64)) & 4607182418800017408_i64) | ((!((l.v424 as i64).wrapping_add(0_i64))) & (l.v425 as i64))));
            let _ = ((l.v421 as i64), ({ let _d = ((l.v424 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.v421 as i64).wrapping_div(_d) } }));
            let _ = (l.v405, ({ let _d = ((l.v424 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v422 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            let _ = ((((l.v405.wrapping_add(1_i64)) as u32) as i64), (((l.v421 as i64) as u32) as i64));
            l.v405 = (l.v405.wrapping_add(12_i64));
            return Some(if (l.v405 != l.v419) { 761 } else { 762 });
        }
        762 => {
            return Some(763);
        }
        763 => {
            return Some(764);
        }
        764 => {
            l.v561 = ((l.v510 as i64) as u64);
            l.v560 = ((l.v509 as i64) as i128);
            let _ = qmemcpy(&[l.v559, l.v511, 24_i64]);
            let _ = qmemcpy(&[l.v591, l.v496, 0_i64]);
            return Some(if (((l.v513 as i64).wrapping_add(1_i64)) != 0_i64) { 765 } else { 768 });
        }
        765 => {
            l.v426 = (((56_i64.wrapping_mul(((l.v513 as i64).wrapping_add(1_i64)))) & -16_i64) as u64);
            return Some(if (((l.v426 as i64).wrapping_add(((l.v513 as i64).wrapping_add(1_i64)))) != -81_i64) { 766 } else { 767 });
        }
        766 => {
            l.v427 = ((l.v328 as i64) as u64);
            let _ = free(&[(((l.v513 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v426 as i64).wrapping_sub(64_i64))))]);
            l.v328 = ((l.v427 as i64) as u64);
            return Some(767);
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(if ((l.v570 as i64) != -1_i64) { 769 } else { 778 });
        }
        769 => {
            l.v428 = ((l.v328 as i64) as u64);
            return Some(if ((l.v570 as i64) != 0_i64) { 770 } else { 771 });
        }
        770 => {
            let _ = free(&[((l.v570 as i64).wrapping_add(1_i64))]);
            return Some(771);
        }
        771 => {
            return Some(if ((l.v572 as i64) != 0_i64) { 772 } else { 773 });
        }
        772 => {
            let _ = free(&[l.v573]);
            return Some(773);
        }
        773 => {
            return Some(if ((l.v575.wrapping_add(0_i64)) != 0_i64) { 774 } else { 775 });
        }
        774 => {
            let _ = free(&[(l.v575.wrapping_add(1_i64))]);
            return Some(775);
        }
        775 => {
            l.v328 = ((l.v428 as i64) as u64);
            return Some(if ((l.v576.wrapping_add(0_i64)) != 0_i64) { 776 } else { 777 });
        }
        776 => {
            let _ = free(&[(l.v576.wrapping_add(1_i64))]);
            l.v328 = ((l.v428 as i64) as u64);
            return Some(777);
        }
        777 => {
            return Some(778);
        }
        778 => {
            l.v571 = ((l.v561 as i64) as u64);
            l.v570 = ((l.v560 as i64) as i128);
            l.v572 = ((l.v328 as i64) as u64);
            l.v573 = l.v324;
            l.v574 = ((l.v328 as i64) as u64);
            let _ = qmemcpy(&[l.v575, l.v559, 0_i64]);
            let _ = qmemcpy(&[l.v576, l.v591, 0_i64]);
            l.v577 = (0_i64 as i128);
            l.v578 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 779 } else { 780 });
        }
        779 => {
            let _ = free(&[l.v565]);
            return Some(780);
        }
        780 => {
            let _ = (0_i64, l.v530);
            l.v565 = (l.v2 as i64);
            l.v566 = (l.v4 as i64);
            let _ = memcpy(&[l.v547, (l.v562 as i64), 432_i64]);
            return Some(if (!((l.v432 as i64) != 0_i64)) { 781 } else { 782 });
        }
        781 => {
            let _ = free(&[l.v506]);
            return Some(782);
        }
        782 => {
            return Some(if ((l.v525 as i64) != 0_i64) { 783 } else { 784 });
        }
        783 => {
            let _ = free(&[l.v526]);
            return Some(784);
        }
        784 => {
            return Some(if ((l.v504 as i64) == 0_i64) { 785 } else { 786 });
        }
        785 => {
            let _ = free(&[l.v546]);
            return Some(786);
        }
        786 => {
            return Some(if (!((l.v433 as i64) != 0_i64)) { 787 } else { 788 });
        }
        787 => {
            let _ = free(&[l.v384]);
            return Some(788);
        }
        788 => {
            return None;
        }
        789 => {
            return Some(790);
        }
        790 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf75d50 | size=15689B | source=crates/kr-sim/src/world/terrain.rs:493
// attributed_module=kr_sim::world::terrain | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/terrain.rs:376 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f75d50(mut a1: i64, mut a2: u64) {
    let mut l = LocalsF75D50 {
        a1,
        a2,
        dest: 0_i64,
        i: 0_i64,
        memptr: 0_i64,
        p_m64_u64: 0_i64,
        s2: 0_i64,
        s2a: 0_u64,
        s2b: 0.0_f64,
        s2c: 0.0_f64,
        s2d: 0_i64,
        s2e: 0.0_f64,
        s2f: 0.0_f64,
        s2g: 0_i64,
        s2h: 0_u64,
        s2i: 0.0_f64,
        s2j: 0.0_f64,
        s2k: 0_i64,
        s2l: 0.0_f64,
        s2m: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v10: 0.0_f64,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0.0_f32,
        v104: 0.0_f64,
        v105: 0_i32,
        v106: 0.0_f32,
        v107: 0.0_f64,
        v108: 0_i32,
        v109: 0.0_f32,
        v11: 0_u64,
        v110: 0.0_f64,
        v111: 0_i32,
        v112: 0_i64,
        v113: 0.0_f32,
        v114: 0.0_f64,
        v115: 0_i32,
        v116: 0.0_f32,
        v117: 0.0_f64,
        v118: 0_i32,
        v119: 0.0_f32,
        v12: 0_i64,
        v120: 0.0_f64,
        v121: 0_i32,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0.0_f32,
        v125: 0.0_f64,
        v126: 0_i32,
        v127: 0.0_f32,
        v128: 0.0_f64,
        v129: 0_i32,
        v13: 0_i32,
        v130: 0.0_f32,
        v131: 0.0_f64,
        v132: 0_i32,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u64,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i128,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_u64,
        v143: 0_i128,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_i128,
        v148: 0_u64,
        v149: 0_i128,
        v15: 0_i8,
        v150: 0_u64,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0.0_f32,
        v156: 0_i64,
        v157: 0.0_f32,
        v158: 0.0_f32,
        v159: 0_i64,
        v16: 0.0_f64,
        v160: 0.0_f32,
        v161: 0.0_f32,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_i64,
        v165: 0.0_f32,
        v166: 0_i64,
        v167: 0_u64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i128,
        v170: 0_u64,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_u64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_u8,
        v184: 0_i32,
        v185: 0_i64,
        v186: 0.0_f64,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_u64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_u64,
        v20: 0_i64,
        v200: 0_i32,
        v201: 0_i128,
        v202: 0.0_f64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i32,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0.0_f64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0.0_f64,
        v212: 0_u64,
        v213: 0.0_f64,
        v214: 0_u64,
        v215: 0.0_f64,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i64,
        v22: 0_u64,
        v220: 0_u64,
        v221: 0_i64,
        v222: 0.0_f64,
        v223: 0_i64,
        v224: 0.0_f64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0.0_f64,
        v228: 0_i128,
        v229: 0.0_f64,
        v23: 0_i64,
        v230: 0.0_f64,
        v231: 0_i128,
        v232: 0_i128,
        v233: 0_i128,
        v234: 0_i128,
        v235: 0_i128,
        v236: 0_i128,
        v237: 0.0_f64,
        v238: 0_i64,
        v239: 0_u64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0.0_f64,
        v242: 0.0_f64,
        v243: 0.0_f64,
        v244: 0.0_f64,
        v245: 0_u64,
        v246: 0.0_f64,
        v247: 0_i128,
        v248: 0_i128,
        v249: 0_i128,
        v25: 0_i64,
        v250: 0_u64,
        v251: 0_i64,
        v252: 0.0_f64,
        v253: 0.0_f64,
        v254: 0.0_f64,
        v255: 0_i64,
        v256: 0_u64,
        v257: 0.0_f64,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_u32,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i128,
        v264: 0_i128,
        v265: 0.0_f64,
        v266: 0.0_f64,
        v267: 0_i64,
        v268: 0.0_f64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0.0_f64,
        v271: 0_u64,
        v272: 0.0_f64,
        v273: 0_i128,
        v274: 0_i128,
        v275: 0_i128,
        v276: 0.0_f64,
        v277: 0.0_f64,
        v278: 0_i32,
        v279: 0.0_f64,
        v28: 0_u64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0.0_f64,
        v283: 0_i128,
        v284: 0.0_f64,
        v285: 0.0_f64,
        v286: 0_i128,
        v287: 0_i128,
        v288: 0_i128,
        v289: 0_i128,
        v29: 0_u64,
        v290: 0_i128,
        v291: 0_i128,
        v292: 0.0_f64,
        v293: 0.0_f64,
        v294: 0_u64,
        v295: 0.0_f64,
        v296: 0_i64,
        v297: 0.0_f64,
        v298: 0_u64,
        v299: 0.0_f64,
        v3: 0_u64,
        v30: false,
        v300: 0_i128,
        v301: 0_i128,
        v302: 0_i128,
        v303: 0.0_f64,
        v304: 0.0_f64,
        v305: 0.0_f64,
        v306: 0_i64,
        v307: 0.0_f64,
        v308: 0_i128,
        v309: 0_i128,
        v31: 0_i64,
        v310: 0_i128,
        v311: 0_i128,
        v312: 0_i128,
        v313: 0_i128,
        v314: 0_i128,
        v315: 0.0_f64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_u64,
        v319: 0_i128,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_u64,
        v328: 0_u64,
        v329: 0_u64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0.0_f64,
        v334: 0_i64,
        v335: 0.0_f64,
        v336: 0_i64,
        v337: 0.0_f64,
        v338: 0_i64,
        v339: 0.0_f64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i128,
        v342: 0_i64,
        v343: 0.0_f64,
        v344: 0_i64,
        v345: 0_i64,
        v347: 0_i64,
        v348: 0.0_f64,
        v349: 0_u64,
        v35: 0_i64,
        v350: 0_i128,
        v351: 0_i128,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v357: 0_u64,
        v358: 0_i64,
        v359: 0_i64,
        v36: false,
        v360: 0_i128,
        v361: 0_i128,
        v362: 0_u64,
        v363: 0_i32,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0.0_f64,
        v367: 0_i32,
        v368: 0_i32,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i32,
        v371: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v377: 0_i8,
        v378: 0_i64,
        v379: 0_i128,
        v38: 0_i64,
        v381: 0_u64,
        v382: 0_i64,
        v383: 0_u64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_u64,
        v387: 0_u64,
        v388: 0_u64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i128,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i128,
        v394: 0.0_f64,
        v395: 0_i128,
        v396: 0_i128,
        v397: 0_i128,
        v398: 0.0_f64,
        v399: 0.0_f64,
        v4: 0_u64,
        v40: 0_u64,
        v400: 0_u64,
        v401: 0_i64,
        v402: 0.0_f32,
        v403: 0_i64,
        v404: 0.0_f32,
        v405: 0_i64,
        v406: 0_u64,
        v408: 0_i64,
        v409: 0_i128,
        v41: 0_i64,
        v410: 0_i128,
        v411: 0_i128,
        v412: 0_i128,
        v413: 0_i128,
        v414: 0_i128,
        v415: 0_i128,
        v416: 0_i128,
        v417: 0_i128,
        v418: 0_i128,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i128,
        v421: 0.0_f64,
        v422: 0_i128,
        v423: 0_i128,
        v424: 0_i128,
        v425: 0.0_f64,
        v426: 0_u64,
        v427: 0_u64,
        v428: 0_u64,
        v429: 0_u64,
        v43: 0_i64,
        v430: 0_u64,
        v431: 0_u64,
        v432: false,
        v433: false,
        v44: 0.0_f64,
        v448: 0.0_f64,
        v449: 0_i128,
        v45: false,
        v450: 0.0_f64,
        v451: 0.0_f64,
        v452: 0_i128,
        v453: 0.0_f64,
        v454: 0.0_f64,
        v455: 0_u64,
        v456: 0_u64,
        v457: 0.0_f64,
        v458: 0_i128,
        v459: 0.0_f64,
        v46: 0_i128,
        v460: 0_i128,
        v461: 0.0_f64,
        v462: 0_i128,
        v463: 0.0_f64,
        v464: 0_i128,
        v465: 0.0_f64,
        v466: 0_i128,
        v467: 0_i8,
        v47: 0_i32,
        v48: 0_i128,
        v480: 0_i32,
        v481: 0_u64,
        v482: 0_i64,
        v483: 0_i16,
        v484: 0_i128,
        v485: 0.0_f64,
        v486: 0.0_f64,
        v487: 0.0_f64,
        v488: 0_i128,
        v489: 0_i128,
        v49: 0.0_f64,
        v490: 0_i128,
        v491: 0_i64,
        v492: 0_i128,
        v493: 0_i128,
        v494: 0_i128,
        v495: 0_i128,
        v496: 0_i64,
        v498: 0_i128,
        v499: 0_u64,
        v5: 0_u64,
        v50: 0_i64,
        v500: 0_i128,
        v501: 0_i64,
        v502: 0.0_f64,
        v503: 0_u64,
        v504: 0_i32,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i128,
        v509: 0_i128,
        v51: 0_i64,
        v510: 0_u64,
        v511: 0_i64,
        v512: 0_i128,
        v513: 0_i128,
        v514: 0_i128,
        v515: 0_i64,
        v516: 0_u64,
        v517: 0_i128,
        v518: 0_i64,
        v519: 0_i128,
        v52: 0_i128,
        v520: 0_i128,
        v521: 0_u64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0.0_f64,
        v525: 0_u64,
        v526: 0_i64,
        v527: 0_u64,
        v528: 0_i128,
        v529: 0_i128,
        v53: 0_u64,
        v530: 0_i64,
        v531: 0_u64,
        v532: 0_u64,
        v533: 0.0_f64,
        v534: 0.0_f64,
        v535: 0.0_f64,
        v536: 0.0_f64,
        v537: 0.0_f64,
        v538: 0.0_f64,
        v539: 0_u64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_u64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i128,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0.0_f64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_u64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_u64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0.0_f64,
        v560: 0_i128,
        v561: 0_u64,
        v562: 0_i128,
        v563: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0.0_f64,
        v570: 0_i128,
        v571: 0_u64,
        v572: 0_u64,
        v573: 0_i64,
        v574: 0_u64,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i128,
        v578: 0_i128,
        v579: 0.0_f64,
        v58: 0.0_f64,
        v580: 0.0_f64,
        v581: 0_i64,
        v582: 0.0_f64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i128,
        v588: 0_i8,
        v589: 0_i8,
        v59: 0.0_f64,
        v590: 0_i128,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i8,
        v594: 0_i128,
        v595: 0_i128,
        v596: 0_i128,
        v597: 0_i128,
        v598: 0_i128,
        v6: 0_i128,
        v60: 0.0_f64,
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i64,
        v61: 0.0_f64,
        v62: 0.0_f64,
        v63: 0.0_f64,
        v64: 0_i64,
        v65: 0_i32,
        v67: 0_i128,
        v68: 0_i8,
        v69: 0_i64,
        v7: 0.0_f64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0.0_f64,
        v73: 0.0_f64,
        v74: 0_u64,
        v75: 0_i128,
        v76: 0_i8,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i32,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_u64,
        v87: 0_u64,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0.0_f64,
        v91: 0_u64,
        v92: 0.0_f32,
        v93: 0.0_f64,
        v94: 0_i32,
        v95: 0.0_f32,
        v96: 0.0_f64,
        v97: 0_i32,
        v98: 0.0_f32,
        v99: 0.0_f64,
        x: 0_i128,
        xa: 0_u64,
        xb: 0.0_f64,
        xc: 0.0_f64,
        xd: 0.0_f64,
        xe: 0.0_f64,
        xf: 0_i64,
        xg: 0_i128,
        xh: 0.0_f64,
        xi: 0_i64,
        xj: 0_u32,
        xk: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f75d50_part0(&mut l, _pc),
            1 => sub_f75d50_part1(&mut l, _pc),
            2 => sub_f75d50_part2(&mut l, _pc),
            3 => sub_f75d50_part3(&mut l, _pc),
            4 => sub_f75d50_part4(&mut l, _pc),
            5 => sub_f75d50_part5(&mut l, _pc),
            6 => sub_f75d50_part6(&mut l, _pc),
            7 => sub_f75d50_part7(&mut l, _pc),
            8 => sub_f75d50_part8(&mut l, _pc),
            9 => sub_f75d50_part9(&mut l, _pc),
            10 => sub_f75d50_part10(&mut l, _pc),
            11 => sub_f75d50_part11(&mut l, _pc),
            12 => sub_f75d50_part12(&mut l, _pc),
            13 => sub_f75d50_part13(&mut l, _pc),
            14 => sub_f75d50_part14(&mut l, _pc),
            15 => sub_f75d50_part15(&mut l, _pc),
            16 => sub_f75d50_part16(&mut l, _pc),
            17 => sub_f75d50_part17(&mut l, _pc),
            18 => sub_f75d50_part18(&mut l, _pc),
            19 => sub_f75d50_part19(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xfc4cd0 | size=1240B | source=crates/kr-sim/src/world/terrain.rs:545
// attributed_module=kr_sim::world::terrain | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/terrain.rs:545 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc4cd0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i64, mut a8: i64, mut a9: u64) {
    let mut v14: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: i128 = 0_i128;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i128 = 0_i128;
    let mut v19: f64 = 0.0_f64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: f64 = 0.0_f64;
    let mut v30: f64 = 0.0_f64;
    let mut v31: f64 = 0.0_f64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: f64 = 0.0_f64;
    let mut v35: f64 = 0.0_f64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: f64 = 0.0_f64;
    let mut v39: f64 = 0.0_f64;
    let mut v40: f64 = 0.0_f64;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: f64 = 0.0_f64;
    let mut v44: f64 = 0.0_f64;
    let mut v45: f64 = 0.0_f64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: f64 = 0.0_f64;
    let mut v48: f64 = 0.0_f64;
    let mut v49: f64 = 0.0_f64;
    let mut v50: f64 = 0.0_f64;
    let mut v51: f64 = 0.0_f64;
    let mut v52: f64 = 0.0_f64;
    let mut v53: f64 = 0.0_f64;
    let mut v54: f64 = 0.0_f64;
    let mut v55: f64 = 0.0_f64;
    let mut v56: f64 = 0.0_f64;
    let mut v57: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc51b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (((a4.wrapping_add(1_i64)).wrapping_add(0_i64)) > ((-120.0_f64).to_bits() as i64)) { 1 } else { 30 };
            }
            1 => {
                _pc = if ((a9 as i64) > 5_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_172658(&[(a9 as i64), 6_i64, 0_i64]);
                _pc = 3;
            }
            3 => {
                v14 = (0_i64.wrapping_add((144_i64.wrapping_mul((a9 as i64)))));
                _pc = if (v14 == 0_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 10;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v15 = ((a1.wrapping_add(64_i64)) as u64);
                _pc = if ((a9 as i64) >= (v15 as i64)) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_172658(&[(a9 as i64), (v15 as i64), 0_i64]);
                _pc = 8;
            }
            8 => {
                _pc = if (((a1.wrapping_add(56_i64)).wrapping_add(((40_i64.wrapping_mul((a9 as i64))).wrapping_add(32_i64)))) < (v14.wrapping_add(1_i64))) { 9 } else { 29 };
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v16 = (a4 as i128);
                v17 = ((a3.wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
                let _ = (a3, (v17 as i64));
                v41 = ((v16 as i64) as i128);
                v18 = (_mm_div_pd(&[(v16 as i64), _mm_unpacklo_pd(&[(v14.wrapping_add(16_i64)), (v14.wrapping_add(16_i64))])]) as i128);
                v38 = ((v17 as i64) as f64);
                v19 = (((sub_fc51b0(&[a2, ((v18 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(v18 as i64), (v18 as i64)]).wrapping_add(0_i64)), (((10000.0_f64).to_bits() as i64).wrapping_mul((v17 as i64)))]).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64))) as f64);
                _pc = if (((v14.wrapping_add(48_i64)) == 0_i64) || ((({ v20 = ((v14.wrapping_add(7_i64)) as f64); (v20 as i64) }) > (v19 as i64)) || ((v19 as i64) > (((1.0_f64).to_bits() as i64).wrapping_sub((v20 as i64)))))) { 11 } else { 28 };
            }
            11 => {
                _pc = if ((v14.wrapping_add(32_i64)) != 0_i64) { 12 } else { 13 };
            }
            12 => {
                v19 = (((v19 as i64).wrapping_mul((v14.wrapping_add(5_i64)))) as f64);
                _pc = 13;
            }
            13 => {
                v21 = (sub_1fa22b0(&[(v19 as i64)]) as f64);
                v22 = 0_i64;
                _pc = if ((v21 as i64) >= ((0.0_f64).to_bits() as i64)) { 14 } else { 15 };
            }
            14 => {
                v22 = (v21 as i64);
                _pc = 15;
            }
            15 => {
                v23 = -1_i64;
                _pc = if ((v21 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 16 } else { 17 };
            }
            16 => {
                v23 = v22;
                _pc = 17;
            }
            17 => {
                v24 = 1_i64;
                _pc = if ((v21 as i64) != ((0.0_f64).to_bits() as i64)) { 18 } else { 19 };
            }
            18 => {
                v24 = v23;
                _pc = 19;
            }
            19 => {
                _pc = if (v24 != 0_i64) { 20 } else { 27 };
            }
            20 => {
                v25 = (_mm_div_pd(&[(v41 as i64), 0_i64]) as i128);
                v26 = (_mm_div_pd(&[(v41 as i64), 0_i64]) as i128);
                v42 = ((v26 as i64) as i128);
                _pc = if ((a9 as i64) >= (a1.wrapping_add(64_i64))) { 21 } else { 22 };
            }
            21 => {
                v40 = (((v38 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
                v37 = (a1.wrapping_add(64_i64));
                let _ = sub_fc51b0(&[a2, ((v25 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(v25 as i64), (v25 as i64)]).wrapping_add(0_i64)), ((v40 as i64).wrapping_mul(((10000.0_f64).to_bits() as i64)))]);
                let _ = (a3, ((v40 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
                let _ = sub_fc51b0(&[a2, ((v42 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(v42 as i64), (v42 as i64)]).wrapping_add(0_i64)), (((v40 as i64).wrapping_add(((1.0_f64).to_bits() as i64))).wrapping_mul(((10000.0_f64).to_bits() as i64)))]);
                let _ = sub_172658(&[(a9 as i64), v37, 0_i64]);
                _pc = 22;
            }
            22 => {
                v52 = (a5 as f64);
                v51 = ((a5.wrapping_add(1_i64)) as f64);
                v50 = (a6 as f64);
                v49 = ((a6.wrapping_add(1_i64)) as f64);
                v48 = (a7 as f64);
                v47 = ((a7.wrapping_add(1_i64)) as f64);
                v46 = ((a5.wrapping_add(2_i64)) as f64);
                v45 = ((a6.wrapping_add(2_i64)) as f64);
                v44 = ((a7.wrapping_add(2_i64)) as f64);
                v27 = ((a1.wrapping_add(56_i64)).wrapping_add((40_i64.wrapping_mul((a9 as i64)))));
                v56 = ((a1.wrapping_add(216_i64)) as f64);
                v55 = ((_mm_unpackhi_pd(&[(v25 as i64), (v25 as i64)]).wrapping_add(0_i64)) as f64);
                v54 = ((_mm_unpackhi_pd(&[(v26 as i64), (v26 as i64)]).wrapping_add(0_i64)) as f64);
                v57 = (((v25 as i64).wrapping_add(0_i64)) as f64);
                _pc = 23;
            }
            23 => {
                v39 = (((v38 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
                v53 = (sub_fc51b0(&[a2, ((v25 as i64).wrapping_add(0_i64)), (v55 as i64), ((v39 as i64).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
                let _ = (a3, ((v39 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
                v38 = (((v39 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
                v34 = (sub_fc51b0(&[a2, ((v42 as i64).wrapping_add(0_i64)), (v54 as i64), ((v38 as i64).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
                v35 = ((v34 as i64) as f64);
                v36 = (v27.wrapping_add(4_i64));
                _pc = if (v36 == (v27.wrapping_add(2_i64))) { 24 } else { 25 };
            }
            24 => {
                v43 = ((v34 as i64) as f64);
                let _ = sub_1c9fc0(&[(v27.wrapping_add(2_i64))]);
                v35 = ((v43 as i64) as f64);
                _pc = 25;
            }
            25 => {
                v28 = ((((v53 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64))) as f64);
                v29 = (sqrt(&[(((v35 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.5_f64).to_bits() as i64)))]) as f64);
                v30 = (((((1.0_f64).to_bits() as i64).wrapping_sub((v28 as i64))).wrapping_mul((v29 as i64))) as f64);
                v31 = (((v28 as i64).wrapping_mul((v29 as i64))) as f64);
                v32 = (v27.wrapping_add(3_i64));
                v33 = (32_i64.wrapping_mul(v36));
                let _ = ((v32.wrapping_add(v33)), ((((v48 as i64).wrapping_mul((v31 as i64))).wrapping_add((((v50 as i64).wrapping_mul((v30 as i64))).wrapping_add(((v52 as i64).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub((v29 as i64))))))))).wrapping_mul((v56 as i64))));
                let _ = ((v32.wrapping_add((v33.wrapping_add(8_i64)))), (((v31 as i64).wrapping_mul((v44 as i64))).wrapping_add((((v30 as i64).wrapping_mul((v45 as i64))).wrapping_add(((((1.0_f64).to_bits() as i64).wrapping_sub((v29 as i64))).wrapping_mul((v46 as i64))))))));
                let _ = ((v32.wrapping_add((v33.wrapping_add(16_i64)))), ((((v31 as i64).wrapping_mul((v47 as i64))).wrapping_add((((v30 as i64).wrapping_mul((v49 as i64))).wrapping_add(((v51 as i64).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub((v29 as i64))))))))).wrapping_mul(((v56 as i64).wrapping_neg()))));
                let _ = ((v32.wrapping_add((v33.wrapping_add(24_i64)))), a8);
                let _ = ((v27.wrapping_add(4_i64)), (v36.wrapping_add(1_i64)));
                v24 = (v24 as i64).wrapping_sub(1_i64) as i64;
                let _ = (((v25 as i64).wrapping_add(0_i64)), (v57 as i64));
                _pc = if (v24 != 0_i64) { 23 } else { 26 };
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xfc4950 | size=881B | source=crates/kr-sim/src/world/terrain.rs:?
// attributed_module=rayon::range | attr_crate=rayon | attr_source=/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-1.12.0/src/range.rs:286 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc4950(mut a1: i64, mut a2: u64, mut a3: i8, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: f64, mut a8: u64, mut a9: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i8 = 0_i8;
    let mut v18: i128 = 0_i128;
    let mut v19: u64 = 0_u64;
    let mut v21: u64 = 0_u64;
    let mut v22: u64 = 0_u64;
    let mut v24: u64 = 0_u64;
    let mut v25: i64 = 0_i64;
    let mut v26: bool = false;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: u64 = 0_u64;
    let mut v31: u64 = 0_u64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i128 = 0_i128;
    let mut v36: u64 = 0_u64;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i128 = 0_i128;
    let mut v40: i64 = 0_i64;
    let mut v41: u64 = 0_u64;
    let mut v42: u64 = 0_u64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153e4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc4070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc56e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v41 = ((a2 as i64) as u64);
                let _ = ((v45.wrapping_add(1_i64)), (a5 as i64));
                v11 = (((a2 as i64).wrapping_shr((1_i64 as u32))) as u64);
                _pc = if ((v11 as i64) < (a5 as i64)) { 1 } else { 3 };
            }
            1 => {
                _pc = 41;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                _pc = if ((a3 as i64) != 0_i64) { 4 } else { 37 };
            }
            4 => {
                v19 = ((v11 as i64) as u64);
                v21 = (sub_153e4a0(&[(a7 as i64)]) as u64);
                v11 = ((v19 as i64) as u64);
                v22 = (((a4 as i64).wrapping_shr((1_i64 as u32))) as u64);
                _pc = if (((a4 as i64).wrapping_shr((1_i64 as u32))) <= (v21 as i64)) { 5 } else { 6 };
            }
            5 => {
                v22 = ((v21 as i64) as u64);
                _pc = 6;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = ((v45.wrapping_add(0_i64)), (v22 as i64));
                v42 = ((v11 as i64) as u64);
                v24 = (0_i64 as u64);
                _pc = if ((a8 as i64) >= (a6 as i64)) { 8 } else { 9 };
            }
            8 => {
                v24 = (((a8 as i64).wrapping_sub((a6 as i64))) as u64);
                _pc = 9;
            }
            9 => {
                _pc = if ((v11 as i64) > (v24 as i64)) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_172620(&[0_i64, 43_i64, 0_i64]);
                _pc = 11;
            }
            11 => {
                v25 = (a9.wrapping_add(2_i64));
                v26 = ((if (v25 < (v11 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v27 = (v25.wrapping_sub((v11 as i64)));
                _pc = if ((v26 as i64) != 0_i64) { 12 } else { 13 };
            }
            12 => {
                let _ = sub_172620(&[0_i64, 30_i64, 0_i64]);
                _pc = 13;
            }
            13 => {
                v28 = a9;
                v29 = (a9.wrapping_add(1_i64));
                let _ = ((v46.wrapping_add(0_i64)), (v41 as i64));
                let _ = ((v46.wrapping_add(1_i64)), (v42 as i64));
                let _ = ((v46.wrapping_add(2_i64)), v45);
                let _ = ((v46.wrapping_add(3_i64)), v28);
                let _ = ((v46.wrapping_add(4_i64)), (v29.wrapping_add((v11 as i64))));
                let _ = ((v46.wrapping_add(5_i64)), v27);
                let _ = ((v46.wrapping_add(6_i64)), ((v11 as i64).wrapping_add((a6 as i64))));
                let _ = ((v46.wrapping_add(7_i64)), (a8 as i64));
                let _ = ((v46.wrapping_add(8_i64)), (v42 as i64));
                let _ = ((v46.wrapping_add(9_i64)), v45);
                let _ = ((v46.wrapping_add(10_i64)), v28);
                let _ = ((v46.wrapping_add(11_i64)), v29);
                let _ = ((v46.wrapping_add(12_i64)), (v11 as i64));
                let _ = ((v46.wrapping_add(13_i64)), (a6 as i64));
                let _ = ((v46.wrapping_add(14_i64)), ((v11 as i64).wrapping_add((a6 as i64))));
                v30 = (__readfsqword(&[4294967160_i64]) as u64);
                _pc = if ((v30 as i64) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 26;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v36 = (0_i64 as u64);
                _pc = if (0_i64 != 0_i64) { 17 } else { 30 };
            }
            17 => {
                v43 = (v36 as i64);
                v44 = v43;
                let _ = sub_225270(&[0_i64, 0_i64, v44, 0_i64, 0_i64]);
                v31 = ((v36 as i64) as u64);
                v32 = ((v37 as i64).wrapping_add(0_i64));
                _pc = if ((v36 as i64) == -1_i64) { 18 } else { 29 };
            }
            18 => {
                v33 = ((v37 as i64).wrapping_add(0_i64));
                _pc = 19;
            }
            19 => {
                v34 = v33;
                v30 = (__readfsqword(&[4294967160_i64]) as u64);
                _pc = if ((v30 as i64) == 0_i64) { 20 } else { 22 };
            }
            20 => {
                let _ = sub_1ca030(&[(v36 as i64), (v34.wrapping_add(128_i64)), v46]);
                _pc = 27;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = if (((v30 as i64).wrapping_add(272_i64)) != v34) { 23 } else { 25 };
            }
            23 => {
                let _ = sub_1ca1c0(&[(v36 as i64), (v34.wrapping_add(128_i64)), (v30 as i64), v46]);
                _pc = 27;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                let _ = sub_fc56e0(&[(v36 as i64), v46, (v30 as i64), 0_i64]);
                _pc = 27;
            }
            27 => {
                result = (v36 as i64);
                v35 = (_mm_add_epi64(&[_mm_and_si128(&[_mm_srai_epi32(&[_mm_slli_epi32(&[_mm_shuffle_epi32(&[_mm_cvtsi32_si128(&[(if (((v36 as i64).wrapping_add((8_i64.wrapping_mul(((v37 as i64).wrapping_add(1_i64)))))) == v38) { 1_i64 } else { 0_i64 })]), 0_i64]), 31_i64]), 31_i64]), _mm_loadu_si128(&[(v39 as i64)])]), _mm_loadu_si128(&[(v37 as i64)])]) as i128);
                let _ = (a1, (v36 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v35 as i64));
                return result;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 31;
            }
            30 => {
                v31 = ((v36 as i64) as u64);
                v32 = ((v37 as i64).wrapping_add(0_i64));
                _pc = 31;
            }
            31 => {
                _pc = if (0_i64 == 0_i64) { 32 } else { 33 };
            }
            32 => {
                v36 = ((v31 as i64) as u64);
                let _ = (((v37 as i64).wrapping_add(0_i64)), v32);
                let _ = sub_172770(&[0_i64, 48_i64, (v36 as i64), 0_i64, 0_i64]);
                _pc = 33;
            }
            33 => {
                v33 = 0_i64;
                _pc = if (((v31 as i64) >= 2_i64) && ((((v32 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((v32 & 3_i64) != 0_i64))) { 34 } else { 35 };
            }
            34 => {
                let _ = (v32.wrapping_sub(1_i64));
                _pc = 35;
            }
            35 => {
                _pc = 19;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = if ((a4 as i64) != 0_i64) { 38 } else { 40 };
            }
            38 => {
                v22 = (((a4 as i64).wrapping_shr((1_i64 as u32))) as u64);
                _pc = 7;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                v40 = a1;
                v12 = (a9.wrapping_add(1_i64));
                v13 = (a9.wrapping_add(2_i64));
                v14 = (((a8 as i64).wrapping_sub((a6 as i64))) as u64);
                _pc = if ((a8 as i64) <= (a6 as i64)) { 42 } else { 43 };
            }
            42 => {
                v16 = 0_i64;
                _pc = 48;
            }
            43 => {
                v15 = a9;
                v16 = 0_i64;
                _pc = 44;
            }
            44 => {
                let _ = ((v18 as i64), sub_fc4070(&[v15, (v16.wrapping_add((a6 as i64)))]));
                _pc = if (v13 == v16) { 45 } else { 46 };
            }
            45 => {
                let _ = sub_1724b0(&[0_i64, 69_i64, 0_i64]);
                _pc = 46;
            }
            46 => {
                let _ = ((((v12.wrapping_add(v16)) as u32) as i64), _mm_cvtsi128_si32(&[(v18 as i64)]));
                let _ = ((((((v12.wrapping_add(v16)) as u64) >> 32) as u8) as i64), (v17 as i64));
                v16 = (v16.wrapping_add(1_i64));
                _pc = if ((v14 as i64) != v16) { 44 } else { 47 };
            }
            47 => {
                _pc = 48;
            }
            48 => {
                result = v40;
                let _ = (v40, v12);
                let _ = ((result.wrapping_add(1_i64)), v13);
                let _ = ((result.wrapping_add(2_i64)), v16);
                return result;
            }
            49 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
