// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-entity/src/carry.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa744c0 | size=828B | source=crates/kr-entity/src/carry.rs:27
// attributed_module=kr_entity::carry | attr_crate=kr-entity | attr_source=crates/kr-entity/src/carry.rs:27 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a744c0(mut a1: i64, mut a2: i64, mut a3: i128, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i64) {
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: bool = false;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: f64 = 0.0_f64;
    let mut v24: u64 = 0_u64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: f64 = 0.0_f64;
    let mut v39: f64 = 0.0_f64;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: f64 = 0.0_f64;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: f64 = 0.0_f64;
    let mut v47: f64 = 0.0_f64;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i128 = 0_i128;
    let mut v7: u64 = 0_u64;
    let mut v8: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v7 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v7 as i64) == 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 2;
            }
            2 => {
                v8 = ((a2.wrapping_add(2_i64)) as u64);
                v9 = (a2 as u64);
                v10 = (0_i64 as u64);
                _pc = if ((v8 as i64) >= a2) { 3 } else { 4 };
            }
            3 => {
                v10 = (a2 as u64);
                _pc = 4;
            }
            4 => {
                v11 = ((a2.wrapping_add(1_i64)) as u64);
                v12 = ((v11 as i64).wrapping_add((56_i64.wrapping_mul(((v8 as i64).wrapping_sub((v10 as i64)))))));
                _pc = if (((v12.wrapping_add(3_i64)).wrapping_add(0_i64)) >= (a3 as i64)) { 5 } else { 8 };
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v29 = (v12 as i128);
                v30 = ((v12.wrapping_add(1_i64)) as i128);
                let _ = ((a1.wrapping_add(2_i64)), (v12.wrapping_add(2_i64)));
                let _ = ((a1.wrapping_add(1_i64)), (v30 as i64));
                let _ = (a1, (v29 as i64));
                return;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v13 = (((v7 as i64).wrapping_add(((v8 as i64).wrapping_sub(1_i64)))) as u64);
                v14 = (0_i64 as u64);
                _pc = if ((v13 as i64) >= (v9 as i64)) { 9 } else { 10 };
            }
            9 => {
                v14 = ((v9 as i64) as u64);
                _pc = 10;
            }
            10 => {
                v15 = (56_i64.wrapping_mul(((v13 as i64).wrapping_sub((v14 as i64)))));
                v16 = (((v11 as i64).wrapping_add(v15)) as i128);
                v17 = (((v11 as i64).wrapping_add((v15.wrapping_add(16_i64)))) as i128);
                v18 = ((if ((a3 as i64) < ((v11 as i64).wrapping_add((v15.wrapping_add(48_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
                let _ = ((a1.wrapping_add(2_i64)), ((v11 as i64).wrapping_add((v15.wrapping_add(32_i64)))));
                let _ = ((a1.wrapping_add(1_i64)), (v17 as i64));
                let _ = (a1, (v16 as i64));
                _pc = if ((v18 as i64) != 0_i64) { 11 } else { 38 };
            }
            11 => {
                v19 = ((v11 as i64).wrapping_add(((56_i64.wrapping_mul(((v7 as i64).wrapping_add((v8 as i64))))).wrapping_sub(64_i64))));
                _pc = 12;
            }
            12 => {
                _pc = if ((v7 as i64) != 1_i64) { 13 } else { 36 };
            }
            13 => {
                v20 = ((v9 as i64) as u64);
                _pc = if ((((v8 as i64).wrapping_sub(2_i64)).wrapping_add((v7 as i64))) < (v9 as i64)) { 14 } else { 15 };
            }
            14 => {
                v20 = (0_i64 as u64);
                _pc = 15;
            }
            15 => {
                v21 = (-56_i64.wrapping_mul((v20 as i64)));
                v22 = ((v19.wrapping_sub((56_i64.wrapping_mul((v20 as i64))))) as f64);
                v7 = (v7 as i64).wrapping_sub(1_i64) as u64;
                v19 = (v19 as i64).wrapping_sub(56_i64);
                _pc = if ((a3 as i64) >= (v22 as i64)) { 16 } else { 35 };
            }
            16 => {
                v43 = ((v22 as i64) as f64);
                v51 = ((v19.wrapping_add((v21.wrapping_add(8_i64)))) as i128);
                v24 = (((v8 as i64).wrapping_add((v7 as i64))) as u64);
                v25 = (0_i64 as u64);
                _pc = if ((v24 as i64) >= (v9 as i64)) { 17 } else { 18 };
            }
            17 => {
                v25 = ((v9 as i64) as u64);
                _pc = 18;
            }
            18 => {
                v45 = ((v19.wrapping_add((v21.wrapping_add(40_i64)))) as i128);
                v26 = (56_i64.wrapping_mul(((v24 as i64).wrapping_sub((v25 as i64)))));
                v49 = (((v11 as i64).wrapping_add(v26)) as i128);
                v50 = (((v11 as i64).wrapping_add((v26.wrapping_add(16_i64)))) as i128);
                v46 = (((v11 as i64).wrapping_add((v26.wrapping_add(32_i64)))) as f64);
                v47 = (((v11 as i64).wrapping_add((v26.wrapping_add(40_i64)))) as f64);
                v38 = (((v11 as i64).wrapping_add((v26.wrapping_add(48_i64)))) as f64);
                v52 = ((v19.wrapping_add((v21.wrapping_add(24_i64)))) as i128);
                let _ = (((v27 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((v11 as i64).wrapping_add((v26.wrapping_add(24_i64))))]); 0_i64 }).wrapping_sub((_mm_unpackhi_pd(&[(v52 as i64), (v52 as i64)]).wrapping_add(0_i64)))), 0_i64]));
                _pc = if (((v27 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 19 } else { 22 };
            }
            19 => {
                v28 = ((a3 as i64) as i128);
                _pc = if (((v27 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 20 } else { 21 };
            }
            20 => {
                let _ = (((v27 as i64).wrapping_add(0_i64)), (((v27 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
                _pc = 21;
            }
            21 => {
                _pc = 23;
            }
            22 => {
                let _ = (((v27 as i64).wrapping_add(0_i64)), (((v27 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
                v28 = ((a3 as i64) as i128);
                _pc = 23;
            }
            23 => {
                v48 = ((v27 as i64) as i128);
                let _ = ((v28 as i64), ((v28 as i64).wrapping_sub((v43 as i64))));
                v41 = ((v28 as i64) as i128);
                v39 = (((v38 as i64).wrapping_sub((v43 as i64))) as f64);
                let _ = (((v31 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(0_i64.wrapping_sub(((v45 as i64).wrapping_add(0_i64)))), 0_i64]));
                _pc = if (((v31 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 24 } else { 27 };
            }
            24 => {
                _pc = if (((v31 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 25 } else { 26 };
            }
            25 => {
                let _ = (((v31 as i64).wrapping_add(0_i64)), (((v31 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
                _pc = 26;
            }
            26 => {
                _pc = 28;
            }
            27 => {
                let _ = (((v31 as i64).wrapping_add(0_i64)), (((v31 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
                _pc = 28;
            }
            28 => {
                v44 = ((v31 as i64) as i128);
                let _ = (((v32 as i64).wrapping_add(1_i64)), ((v41 as i64).wrapping_add(1_i64)));
                let _ = (((v32 as i64).wrapping_add(0_i64)), ({ let _d = (v39 as i64); if _d == 0 { 0_i64 } else { (v41 as i64).wrapping_div(_d) } }));
                v42 = ((v32 as i64) as i128);
                let _ = (((v33 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(0_i64.wrapping_sub((_mm_unpackhi_pd(&[(v45 as i64), (v45 as i64)]).wrapping_add(0_i64)))), 0_i64]));
                _pc = if (((v33 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 29 } else { 32 };
            }
            29 => {
                v34 = ((v44 as i64) as i128);
                _pc = if (((v33 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 30 } else { 31 };
            }
            30 => {
                let _ = (((v33 as i64).wrapping_add(0_i64)), (((v33 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
                _pc = 31;
            }
            31 => {
                _pc = 33;
            }
            32 => {
                let _ = (((v33 as i64).wrapping_add(0_i64)), (((v33 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
                v34 = ((v44 as i64) as i128);
                _pc = 33;
            }
            33 => {
                v35 = (_mm_unpacklo_pd(&[(v34 as i64), (v33 as i64)]) as i128);
                let _ = (((v36 as i64).wrapping_add(1_i64)), ((v50 as i64).wrapping_add(1_i64)));
                let _ = (((v36 as i64).wrapping_add(0_i64)), ((v50 as i64).wrapping_sub(((v52 as i64).wrapping_add(0_i64)))));
                v37 = (_mm_unpacklo_pd(&[(v42 as i64), (v42 as i64)]) as i128);
                let _ = (a1, _mm_add_pd(&[_mm_mul_pd(&[_mm_sub_pd(&[(v49 as i64), (v51 as i64)]), (v37 as i64)]), (v51 as i64)]));
                let _ = ((a1.wrapping_add(2_i64)), _mm_add_pd(&[(v45 as i64), _mm_mul_pd(&[(v35 as i64), (v37 as i64)])]));
                let _ = ((a1.wrapping_add(1_i64)), _mm_add_pd(&[_mm_mul_pd(&[(v37 as i64), _mm_unpacklo_pd(&[(v36 as i64), (v48 as i64)])]), (v52 as i64)]));
                return;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 12;
            }
            36 => {
                _pc = 6;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa85f90 | size=883B | source=crates/kr-entity/src/carry.rs:79
// attributed_module=kr_entity::carry | attr_crate=kr-entity | attr_source=crates/kr-entity/src/carry.rs:68 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a85f90(mut a1: i64, mut a2: u32, mut a3: i64) {
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: f64 = 0.0_f64;
    let mut v38: f64 = 0.0_f64;
    let mut v39: f64 = 0.0_f64;
    let mut v4: i64 = 0_i64;
    let mut v40: f64 = 0.0_f64;
    let mut v41: f64 = 0.0_f64;
    let mut v42: f64 = 0.0_f64;
    let mut v43: f64 = 0.0_f64;
    let mut v44: f64 = 0.0_f64;
    let mut v45: f64 = 0.0_f64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: f64 = 0.0_f64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: f64 = 0.0_f64;
    let mut v57: f64 = 0.0_f64;
    let mut v58: f64 = 0.0_f64;
    let mut v6: i64 = 0_i64;
    let mut v7: i8 = 0_i8;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a4d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a5080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a4140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a86310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (((a1.wrapping_add(392_i64)) == 0_i64) && (((a1.wrapping_add(394_i64)) != 0_i64) && ((a3 != ((0.0_f64).to_bits() as i64)) || (((a3.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) || ((a3.wrapping_add(2_i64)) != ((0.0_f64).to_bits() as i64)))))) { 1 } else { 39 };
            }
            1 => {
                v3 = (a1.wrapping_add(272_i64));
                _pc = if (v3 != 0_i64) { 2 } else { 38 };
            }
            2 => {
                v4 = (a1.wrapping_add(280_i64));
                _pc = 3;
            }
            3 => {
                v5 = (4_i64.wrapping_mul((v3.wrapping_add(7182_i64))));
                v6 = -1_i64;
                _pc = 4;
            }
            4 => {
                _pc = if (v5 == 0_i64) { 5 } else { 11 };
            }
            5 => {
                v6 = (v3.wrapping_add(7182_i64));
                _pc = 6;
            }
            6 => {
                _pc = if (0_i64 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                return;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v3 = (v3.wrapping_add(((8_i64.wrapping_mul(v6)).wrapping_add(7184_i64))));
                _pc = 3;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v7 = (((if ((a2 as i64) > (v3.wrapping_add(((4_i64.wrapping_mul(v6)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((a2 as i64) < (v3.wrapping_add(((4_i64.wrapping_mul(v6)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
                v6 = (v6 as i64).wrapping_add(1_i64) as i64;
                v5 = (v5 as i64).wrapping_sub(4_i64);
                _pc = if ((v7 as i64) == 1_i64) { 4 } else { 12 };
            }
            12 => {
                _pc = if ((v7 as i64) != 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 6;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v9 = (648_i64.wrapping_mul(v6));
                v10 = ((v3.wrapping_add(((648_i64.wrapping_mul(v6)).wrapping_add(496_i64)))) as u64);
                v11 = ((a1.wrapping_add(16_i64)) as u64);
                _pc = if ((v10 as i64) >= (v11 as i64)) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 17;
            }
            17 => {
                v12 = (a1.wrapping_add(8_i64));
                v13 = (200_i64.wrapping_mul((v10 as i64)));
                _pc = if ((v12.wrapping_add((v13.wrapping_add(192_i64)))) != 0_i64) { 18 } else { 37 };
            }
            18 => {
                v16 = (v3.wrapping_add((v9.wrapping_add(8_i64))));
                v17 = (v13.wrapping_add(v12));
                v58 = (sub_13a4d40(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v3.wrapping_add((v9.wrapping_add(544_i64))))]); 0_i64 })]) as f64);
                v23 = (sub_13a5080(&[0_i64, 0_i64, 0_i64, 0_i64]) as f64);
                v24 = (v17.wrapping_add(40_i64));
                _pc = if (v24 != 0_i64) { 19 } else { 30 };
            }
            19 => {
                v57 = ((v23 as i64) as f64);
                v25 = (v17.wrapping_add(32_i64));
                v26 = malloc(&[(0_i64.wrapping_mul(v24))]);
                _pc = if (v26 == 0_i64) { 20 } else { 22 };
            }
            20 => {
                v51 = (sub_16c973(&[0_i64, (0_i64.wrapping_mul(v24))]) as f64);
                let _ = sub_a86310(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                return;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v27 = (fabs(&[(v58 as i64)]) as f64);
                v28 = (fabs(&[(v57 as i64)]) as f64);
                v22 = (v16.wrapping_add(248_i64));
                v29 = (v25.wrapping_add(376_i64));
                v30 = (v26.wrapping_add(6_i64));
                v31 = 0_i64;
                v32 = 0_i64;
                v33 = a1;
                v34 = (a2 as i64);
                v35 = a3;
                _pc = 23;
            }
            23 => {
                _pc = if (v22 == v31) { 24 } else { 25 };
            }
            24 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 25;
            }
            25 => {
                v36 = (v16.wrapping_add(240_i64));
                v37 = ((v36.wrapping_add(v32)) as f64);
                v38 = ((v36.wrapping_add((v32.wrapping_add(16_i64)))) as f64);
                v39 = ((((v58 as i64).wrapping_mul((v38 as i64))).wrapping_add(((v57 as i64).wrapping_mul((v37 as i64))))) as f64);
                v40 = ((((v38 as i64).wrapping_mul((v57 as i64))).wrapping_sub(((v37 as i64).wrapping_mul((v58 as i64))))) as f64);
                v41 = (((v39 as i64).wrapping_add((v16.wrapping_add(512_i64)))) as f64);
                v42 = (((v29.wrapping_sub(1_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
                v43 = (((v16.wrapping_add(520_i64)).wrapping_add(((v36.wrapping_add((v32.wrapping_add(8_i64)))).wrapping_add((v42 as i64))))) as f64);
                v44 = (((v40 as i64).wrapping_add((v16.wrapping_add(528_i64)))) as f64);
                v45 = ((v29.wrapping_sub(2_i64)) as f64);
                v46 = (v29 as f64);
                let _ = ((v30.wrapping_sub(24_i64)), v31);
                let _ = ((v30.wrapping_sub(5_i64)), (v41 as i64));
                let _ = ((v30.wrapping_sub(4_i64)), (v43 as i64));
                let _ = ((v30.wrapping_sub(3_i64)), (v44 as i64));
                let _ = ((v30.wrapping_sub(2_i64)), ((((v27 as i64).wrapping_mul((v46 as i64))).wrapping_add(((v28 as i64).wrapping_mul((v45 as i64))))).wrapping_mul(((0.5_f64).to_bits() as i64))));
                let _ = ((v30.wrapping_sub(1_i64)), (v42 as i64));
                let _ = (v30, ((((v46 as i64).wrapping_mul((v28 as i64))).wrapping_add(((v45 as i64).wrapping_mul((v27 as i64))))).wrapping_mul(((0.5_f64).to_bits() as i64))));
                v31 = (v31 as i64).wrapping_add(1_i64) as i64;
                v29 = (v29 as i64).wrapping_add(51_i64);
                v32 = (v32 as i64).wrapping_add(48_i64);
                v30 = (v30 as i64).wrapping_add(7_i64);
                _pc = if (v24 != v31) { 23 } else { 26 };
            }
            26 => {
                v47 = (a1.wrapping_add(264_i64));
                _pc = if (v47 != (a1.wrapping_add(248_i64))) { 27 } else { 29 };
            }
            27 => {
                _pc = 32;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 35;
            }
            30 => {
                v26 = 0_i64;
                v33 = a1;
                v34 = (a2 as i64);
                v35 = a3;
                v47 = (a1.wrapping_add(264_i64));
                _pc = if (v47 != (a1.wrapping_add(248_i64))) { 31 } else { 34 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v48 = (v33.wrapping_add(256_i64));
                v49 = (56_i64.wrapping_mul(v47));
                let _ = ((v48.wrapping_add(v49)), v24);
                let _ = ((v48.wrapping_add((v49.wrapping_add(8_i64)))), v26);
                let _ = ((v48.wrapping_add((v49.wrapping_add(16_i64)))), v24);
                let _ = ((v48.wrapping_add((v49.wrapping_add(24_i64)))), v35);
                let _ = ((v48.wrapping_add((v49.wrapping_add(40_i64)))), (v35.wrapping_add(2_i64)));
                let _ = ((v48.wrapping_add((v49.wrapping_add(48_i64)))), v34);
                let _ = ((v33.wrapping_add(264_i64)), (v47.wrapping_add(1_i64)));
                return;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v50 = v26;
                let _ = sub_1a4140(&[(0_i64.wrapping_add(248_i64)), 0_i64, 0_i64]);
                v26 = v50;
                v35 = a3;
                v34 = (((((v34 as i64) >> 32) << 32) | (((a2 as i64) as u32) as i64)));
                v33 = a1;
                _pc = 32;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
