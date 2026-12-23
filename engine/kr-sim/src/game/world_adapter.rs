// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/game/world_adapter.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x1099e90 | size=539B | source=crates/kr-sim/src/game/world_adapter.rs:235
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1099e90(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i64 = 0_i64;
    let mut v29: i128 = 0_i128;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: f64 = 0.0_f64;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v36: f64 = 0.0_f64;
    let mut v37: i32 = 0_i32;
    let mut v38: u32 = 0_u32;
    let mut v39: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v6: f64 = 0.0_f64;
    let mut v7: f64 = 0.0_f64;
    let mut v8: f64 = 0.0_f64;
    let mut v9: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a74cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v6 = (a3 as f64);
    v7 = ((a3.wrapping_add(1_i64)) as f64);
    v8 = ((a3.wrapping_add(2_i64)) as f64);
    v9 = ((a4.wrapping_add(1_i64)) as f64);
    v10 = ((a4.wrapping_add(2_i64)) as i128);
    v40 = (a4 as i128);
    v36 = ((v9 as i64) as f64);
    v41 = ((v10 as i64) as i128);
    let _ = sub_a74cc0(&[(v37 as i64), (a2.wrapping_add(120_i64)), (v6 as i64), (v7 as i64), (v8 as i64)]);
    if ((v37 as i64) == 1_i64) {
        v11 = ((a2.wrapping_add(136_i64)) as u64);
        if ((v11 as i64) <= (v38 as i64)) {
            let _ = sub_172658(&[(v38 as i64), (v11 as i64), 0_i64]);
        }
        v12 = v39;
        v13 = (a2.wrapping_add(128_i64));
        v14 = ((v13.wrapping_add(((144_i64.wrapping_mul((v38 as i64))).wrapping_add(16_i64)))) as i128);
        v15 = ((v13.wrapping_add(((144_i64.wrapping_mul((v38 as i64))).wrapping_add(24_i64)))) as i128);
        v16 = ((v13.wrapping_add(((144_i64.wrapping_mul((v38 as i64))).wrapping_add(64_i64)))) as i128);
        v17 = (_mm_sub_pd(&[(v13.wrapping_add(((144_i64.wrapping_mul((v38 as i64))).wrapping_add(48_i64)))), (v15 as i64)]) as i128);
        v18 = (_mm_unpacklo_pd(&[(v13.wrapping_add(((144_i64.wrapping_mul((v38 as i64))).wrapping_add(80_i64)))), (v16 as i64)]) as i128);
        let _ = (((v16 as i64).wrapping_add(0_i64)), (v13.wrapping_add(((144_i64.wrapping_mul((v38 as i64))).wrapping_add(40_i64)))));
        v19 = (_mm_sub_pd(&[(v16 as i64), (v14 as i64)]) as i128);
        v20 = (_mm_sub_pd(&[(v18 as i64), _mm_shuffle_pd(&[(v15 as i64), (v14 as i64), 1_i64])]) as i128);
        v21 = (_mm_sub_pd(&[_mm_mul_pd(&[(v17 as i64), (v20 as i64)]), _mm_mul_pd(&[_mm_shuffle_pd(&[(v17 as i64), (v20 as i64), 1_i64]), _mm_shuffle_pd(&[(v19 as i64), (v19 as i64), 1_i64])])]) as i128);
        v22 = (_mm_mul_pd(&[_mm_shuffle_pd(&[(v19 as i64), (v21 as i64), 1_i64]), _mm_unpacklo_pd(&[(v19 as i64), (v21 as i64)])]) as i128);
        v23 = (_mm_mul_pd(&[_mm_unpackhi_pd(&[(v20 as i64), (v21 as i64)]), _mm_shuffle_pd(&[(v17 as i64), (v21 as i64), 2_i64])]) as i128);
        v24 = (_mm_sub_pd(&[(v22 as i64), (v23 as i64)]) as i128);
        v25 = (_mm_add_pd(&[(v23 as i64), (v22 as i64)]) as i128);
        let _ = (((v15 as i64).wrapping_add(0_i64)), ((((v24 as i64).wrapping_add(0_i64)).wrapping_mul(((v24 as i64).wrapping_add(0_i64)))).wrapping_add((_mm_unpackhi_pd(&[(v25 as i64), (v25 as i64)]).wrapping_add(0_i64)))));
        v26 = (0_i64 as i128);
        let _ = (((v26 as i64).wrapping_add(0_i64)), sqrt(&[((v15 as i64).wrapping_add(0_i64))]));
        if (((v26 as i64).wrapping_add(0_i64)) >= ((1.0e-12_f64).to_bits() as i64)) {
            v29 = ((v40 as i64) as i128);
            v30 = ((v41 as i64) as i128);
            v31 = ((v41 as i64) as i128);
            let _ = (((v31 as i64).wrapping_add(0_i64)), sqrt(&[((((v31 as i64).wrapping_add(0_i64)).wrapping_mul(((v31 as i64).wrapping_add(0_i64)))).wrapping_add((((v36 as i64).wrapping_mul((v36 as i64))).wrapping_add((((v40 as i64).wrapping_add(0_i64)).wrapping_mul(((v40 as i64).wrapping_add(0_i64))))))))]));
            v32 = (({ let _d = ((v31 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (v36 as i64).wrapping_div(_d) } }) as f64);
            let _ = (((v24 as i64).wrapping_add(0_i64)), ({ let _d = ((v26 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((v24 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            v33 = (_mm_div_pd(&[(v21 as i64), _mm_unpacklo_pd(&[(v26 as i64), (v26 as i64)])]) as i128);
            let _ = ((a1.wrapping_add(16_i64)), (v33 as i64));
            let _ = ((a1.wrapping_add(32_i64)), ((v24 as i64).wrapping_add(0_i64)));
            v34 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(v24 as i64), (v33 as i64)]), _mm_div_pd(&[_mm_unpacklo_pd(&[(v30 as i64), (v29 as i64)]), _mm_unpacklo_pd(&[(v31 as i64), (v31 as i64)])])]) as i128);
            if (((_mm_unpackhi_pd(&[(v34 as i64), (v34 as i64)]).wrapping_add(0_i64)).wrapping_add((((_mm_unpackhi_pd(&[(v33 as i64), (v33 as i64)]).wrapping_add(0_i64)).wrapping_mul((v32 as i64))).wrapping_add(((v34 as i64).wrapping_add(0_i64)))))) > ((0.0_f64).to_bits() as i64)) {
                let _ = (((v33 as i64).wrapping_add(0_i64)), (((v33 as i64).wrapping_add(0_i64)).wrapping_neg()));
                let _ = (((v33 as i64).wrapping_add(1_i64)), (((v33 as i64).wrapping_add(1_i64)).wrapping_neg()));
                let _ = ((a1.wrapping_add(16_i64)), (v33 as i64));
                let _ = ((a1.wrapping_add(32_i64)), (((v24 as i64).wrapping_add(0_i64)).wrapping_neg()));
            }
        } else {
            let _ = ((v27 as i64), 0_i64);
            let _ = (((v27 as i64).wrapping_add(1_i64)), ((1.0_f64).to_bits() as i64));
            let _ = ((a1.wrapping_add(16_i64)), (v27 as i64));
            let _ = ((a1.wrapping_add(32_i64)), 0_i64);
        }
        let _ = ((a1.wrapping_add(8_i64)), v12);
        v28 = 1_i64;
    } else {
        v28 = 0_i64;
    }
    let _ = (a1, v28);
    return a1;
    0_i64
}

// evidence=ida-playable | addr=0x109b320 | size=339B | source=crates/kr-sim/src/game/world_adapter.rs:245
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109b320(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64) -> i64 {
    let mut ptr: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v22: u64 = 0_u64;
    let mut v23: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a75e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                result = (a1.wrapping_add(136_i64));
                v19 = result;
                _pc = if (result == 0_i64) { 1 } else { 3 };
            }
            1 => {
                return result;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v20 = 0_i64;
                ptr = 0_i64;
                v22 = (0_i64 as u64);
                let _ = sub_a75e50(&[(0_i64.wrapping_add(120_i64)), 0_i64, (a3 as i64), (0_i64.wrapping_add(((a6 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))), (a5 as i64), 0_i64]);
                v23 = v20;
                v10 = ptr;
                v11 = ((v22 as i64) as u64);
                v12 = (a2.wrapping_add(2_i64));
                v18 = a2;
                _pc = if ((v22 as i64) > (a2.wrapping_sub(v12))) { 4 } else { 11 };
            }
            4 => {
                let _ = sub_1c9350(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                v12 = (a2.wrapping_add(2_i64));
                _pc = 5;
            }
            5 => {
                v13 = (4_i64.wrapping_mul((v11 as i64)));
                v14 = (a1.wrapping_add(128_i64));
                v15 = ((v18.wrapping_add(1_i64)).wrapping_add((144_i64.wrapping_mul(v12))));
                v16 = 0_i64;
                _pc = 6;
            }
            6 => {
                v17 = ((v10.wrapping_add(v16)) as u64);
                _pc = if (v19 <= (v17 as i64)) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = memmove(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v14.wrapping_add((144_i64.wrapping_mul((v17 as i64)))))]); 0_i64 }), 0_i64]);
                v12 = (v12 as i64).wrapping_add(1_i64) as i64;
                v15 = (v15 as i64).wrapping_add(144_i64);
                v16 = (v16 as i64).wrapping_add(4_i64);
                _pc = if (v13 != v16) { 6 } else { 9 };
            }
            9 => {
                _pc = 15;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = if ((v22 as i64) != 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 5;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (v23 != 0_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = free(&[0_i64]);
                _pc = 17;
            }
            17 => {
                result = v18;
                let _ = ((v18.wrapping_add(2_i64)), v12);
                return result;
            }
            18 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
