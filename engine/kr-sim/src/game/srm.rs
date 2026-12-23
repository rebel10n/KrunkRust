// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/game/srm.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x1010e10 | size=1188B | source=crates/kr-sim/src/game/srm.rs:223
// attributed_module=kr_sim::game::srm | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/srm.rs:223 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1010e10(mut a1: i64, mut a2: f64, mut a3: f64, mut a4: i64, mut a5: i32, mut a6: i64, mut a7: i32, mut a8: i8) -> i64 {
    let mut cosx: f64 = 0.0_f64;
    let mut sinx: i64 = 0_i64;
    let mut v10: i8 = 0_i8;
    let mut v12: f64 = 0.0_f64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i32 = 0_i32;
    let mut v19: f64 = 0.0_f64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: i32 = 0_i32;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: i64 = 0_i64;
    let mut v30: f64 = 0.0_f64;
    let mut v31: f64 = 0.0_f64;
    let mut v32: f64 = 0.0_f64;
    let mut v33: f64 = 0.0_f64;
    let mut v34: f64 = 0.0_f64;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: f64 = 0.0_f64;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v40: i128 = 0_i128;
    let mut v41: f64 = 0.0_f64;
    let mut v42: f64 = 0.0_f64;
    let mut v44: f64 = 0.0_f64;
    let mut v45: f64 = 0.0_f64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: f64 = 0.0_f64;
    let mut v48: f64 = 0.0_f64;
    let mut v49: f64 = 0.0_f64;
    let mut v50: f64 = 0.0_f64;
    let mut v51: f64 = 0.0_f64;
    let mut v52: i128 = 0_i128;
    let mut v53: f64 = 0.0_f64;
    let mut v54: f64 = 0.0_f64;
    let mut v55: f64 = 0.0_f64;
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_10112c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_ff6c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v10 = ((a5 as i64) as i8);
                _pc = if ((a5 as i64) != 0_i64) { 1 } else { 10 };
            }
            1 => {
                v46 = ((a2 as i64) as f64);
                v51 = (((0.07000000000000001_f64).to_bits() as i64) as f64);
                v18 = (((a1.wrapping_add(4536_i64)).wrapping_sub(1_i64)) as i32);
                _pc = if ((v18 as i64) >= 4_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_172658(&[(v18 as i64), 4_i64, 0_i64]);
                _pc = 3;
            }
            3 => {
                v19 = ((0_i64.wrapping_add((3_i64.wrapping_mul((v18 as i64))))) as f64);
                v20 = ((0_i64.wrapping_add(((3_i64.wrapping_mul((v18 as i64))).wrapping_add(2_i64)))) as f64);
                v17 = (((0.0_f64).to_bits() as i64) as f64);
                v21 = ((((a1.wrapping_add(3936_i64)).wrapping_mul((v20 as i64))).wrapping_add((((a1.wrapping_add(3920_i64)).wrapping_mul((v19 as i64))).wrapping_add(((0.0_f64).to_bits() as i64))))) as f64);
                v22 = (((v21 as i64).wrapping_add((v21 as i64))) as f64);
                v23 = (((a1.wrapping_add(3920_i64)).wrapping_sub(((v19 as i64).wrapping_mul((v22 as i64))))) as f64);
                v13 = (((v22 as i64).wrapping_mul((v20 as i64))) as f64);
                v24 = (((a1.wrapping_add(3936_i64)).wrapping_sub((v13 as i64))) as f64);
                v25 = ((_mm_cvtsi128_si32(&[_mm_or_pd(&[_mm_cmpgt_sd(&[_mm_and_pd(&[(a1.wrapping_add(3936_i64)), 0_i64]), 0_i64]), _mm_cmpgt_sd(&[_mm_and_pd(&[(a1.wrapping_add(3920_i64)), 0_i64]), 0_i64])])]) | (a7 as i64)) as i32);
                _pc = if ((a8 as i64) != 0_i64) { 4 } else { 5 };
            }
            4 => {
                v26 = (((0.7_f64).to_bits() as i64) as f64);
                _pc = 6;
            }
            5 => {
                v26 = (((1.0_f64).to_bits() as i64) as f64);
                _pc = 6;
            }
            6 => {
                v27 = (((v23 as i64).wrapping_mul((v26 as i64))) as f64);
                let _ = ((a1.wrapping_add(3920_i64)), (v27 as i64));
                v28 = (((v24 as i64).wrapping_mul((v26 as i64))) as f64);
                let _ = ((a1.wrapping_add(3936_i64)), (v28 as i64));
                let _ = ((a1.wrapping_add(3896_i64)), 0_i64);
                let _ = ((a1.wrapping_add(3912_i64)), 4652772568934121472_i64);
                v16 = (((25000.0_f64).to_bits() as i64) as f64);
                _pc = if (((v25 as i64) & 1_i64) != 0_i64) { 7 } else { 8 };
            }
            7 => {
                v15 = ((v28 as i64) as f64);
                v14 = ((v27 as i64) as f64);
                _pc = 9;
            }
            8 => {
                v29 = (0_i64.wrapping_add((3_i64.wrapping_mul((v18 as i64)))));
                v52 = (v29 as i128);
                v15 = ((v29.wrapping_add(2_i64)) as f64);
                v14 = ((v52 as i64) as f64);
                v17 = (((v52 as i64).wrapping_add(1_i64)) as f64);
                _pc = 9;
            }
            9 => {
                _pc = 14;
            }
            10 => {
                v46 = ((a2 as i64) as f64);
                v51 = (((0.035_f64).to_bits() as i64) as f64);
                let _ = ((a1.wrapping_add(3896_i64)), _mm_loadh_ps(&[0_i64]));
                v12 = ((a1.wrapping_add(3544_i64)) as f64);
                v47 = ((a1.wrapping_add(3920_i64)) as f64);
                v50 = ((a1.wrapping_add(3936_i64)) as f64);
                _pc = if ((((a7 as i64) & 1_i64) == 0_i64) || ((__readfsqword(&[4294965552_i64]) == ((0.0_f64).to_bits() as i64)) && (__readfsqword(&[4294965544_i64]) == ((0.0_f64).to_bits() as i64)))) { 11 } else { 12 };
            }
            11 => {
                let _ = sincos(&[(v12 as i64), sinx, (cosx as i64)]);
                v14 = (((sinx.wrapping_add(0_i64)).wrapping_neg()) as f64);
                v15 = (((cosx as i64).wrapping_neg()) as f64);
                v16 = (((1500.0_f64).to_bits() as i64) as f64);
                v17 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = 13;
            }
            12 => {
                let _ = sincos(&[((a3 as i64).wrapping_sub((v12 as i64))), (v55 as i64), (v54 as i64)]);
                v17 = (((0.0_f64).to_bits() as i64) as f64);
                v14 = ((v54 as i64) as f64);
                v15 = ((v55 as i64) as f64);
                v16 = (((1500.0_f64).to_bits() as i64) as f64);
                _pc = 13;
            }
            13 => {
                v28 = ((v50 as i64) as f64);
                v27 = ((v47 as i64) as f64);
                _pc = 14;
            }
            14 => {
                v30 = ((((v15 as i64).wrapping_mul((v15 as i64))).wrapping_add((((v17 as i64).wrapping_mul((v17 as i64))).wrapping_add(((v14 as i64).wrapping_mul((v14 as i64))))))) as f64);
                v31 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = if ((v30 as i64) > ((0.0_f64).to_bits() as i64)) { 15 } else { 16 };
            }
            15 => {
                v31 = (sqrt(&[(v30 as i64)]) as f64);
                v32 = (({ let _d = (v31 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
                _pc = 17;
            }
            16 => {
                v32 = (((1.0_f64).to_bits() as i64) as f64);
                _pc = 17;
            }
            17 => {
                v33 = (((v14 as i64).wrapping_mul((v32 as i64))) as f64);
                let _ = ((v52 as i64), (v33 as i64));
                let _ = (((v52 as i64).wrapping_add(1_i64)), ((v17 as i64).wrapping_mul((v32 as i64))));
                v34 = (((v15 as i64).wrapping_mul((v32 as i64))) as f64);
                v53 = ((v34 as i64) as f64);
                _pc = if (a6 == 0_i64) { 18 } else { 27 };
            }
            18 => {
                v35 = (v51 as i64);
                _pc = if ((a8 as i64) != 0_i64) { 19 } else { 20 };
            }
            19 => {
                v49 = ((v27 as i64) as f64);
                v45 = ((v16 as i64) as f64);
                let _ = sub_ff6c60(&[a1, (v34 as i64), (v33 as i64), (v32 as i64), (v31 as i64), (v27 as i64), (v51 as i64)]);
                v16 = ((v45 as i64) as f64);
                v27 = ((v49 as i64) as f64);
                let _ = ((a1.wrapping_add(3520_i64)), 0_i64);
                a6 = (((((a6 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
                v35 = 9221120237041090560_i64;
                _pc = 21;
            }
            20 => {
                let _ = ((a1.wrapping_add(3520_i64)), 0_i64);
                a6 = (((((a6 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
                _pc = 21;
            }
            21 => {
                v36 = ((v46 as i64) as i128);
                _pc = if ((v10 as i64) == 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 34;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v37 = (((0.0525_f64).to_bits() as i64) as f64);
                _pc = 35;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v44 = ((v16 as i64) as f64);
                v48 = ((v27 as i64) as f64);
                let _ = sub_ff6c60(&[a1, (v34 as i64), (v33 as i64), (v32 as i64), (v31 as i64), (v27 as i64), (v13 as i64)]);
                let _ = ((a1.wrapping_add(3520_i64)), 0_i64);
                a6 = (((((a6 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
                _pc = if ((a8 as i64) != 0_i64) { 28 } else { 29 };
            }
            28 => {
                v35 = 9221120237041090560_i64;
                v36 = ((v46 as i64) as i128);
                _pc = 30;
            }
            29 => {
                v36 = ((v46 as i64) as i128);
                v35 = (v51 as i64);
                _pc = 30;
            }
            30 => {
                v27 = ((v48 as i64) as f64);
                v16 = ((v44 as i64) as f64);
                _pc = if ((v10 as i64) != 0_i64) { 31 } else { 33 };
            }
            31 => {
                _pc = 25;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                v37 = (((0.09999500000000001_f64).to_bits() as i64) as f64);
                _pc = 35;
            }
            35 => {
                let _ = (((v38 as i64).wrapping_add(1_i64)), ((v36 as i64).wrapping_add(1_i64)));
                let _ = (((v38 as i64).wrapping_add(0_i64)), (({ let _d = (v16 as i64); if _d == 0 { 0_i64 } else { (v36 as i64).wrapping_div(_d) } }).wrapping_add((v37 as i64))));
                let _ = (((v39 as i64).wrapping_add(0_i64)), (((v28 as i64).wrapping_mul((v28 as i64))).wrapping_add(((v27 as i64).wrapping_mul((v27 as i64))))));
                v40 = (0_i64 as i128);
                let _ = (((v40 as i64).wrapping_add(0_i64)), sqrt(&[((v39 as i64).wrapping_add(0_i64))]));
                v41 = (fmax(&[((v38 as i64).wrapping_add(0_i64)), ((v40 as i64).wrapping_add(0_i64))]) as f64);
                let _ = (((v40 as i64).wrapping_add(0_i64)), (_mm_cmpunord_sd(&[(v40 as i64), (v40 as i64)]).wrapping_add(0_i64)));
                let _ = (((v40 as i64).wrapping_add(0_i64)), (((!((v40 as i64).wrapping_add(0_i64))) & (v41 as i64)) | (((v40 as i64).wrapping_add(0_i64)) & ((v38 as i64).wrapping_add(0_i64)))));
                v42 = ((_mm_cmpgt_sd(&[0_i64, (v39 as i64)]).wrapping_add(0_i64)) as f64);
                let _ = (((v38 as i64).wrapping_add(0_i64)), (_mm_cmpunord_sd(&[(v38 as i64), (v38 as i64)]).wrapping_add(0_i64)));
                let _ = ((a1.wrapping_add(3528_i64)), v35);
                let _ = ((a1.wrapping_add(3536_i64)), 0_i64);
                let _ = ((a1.wrapping_add(3920_i64)), 0_i64);
                let _ = ((a1.wrapping_add(3928_i64)), v35);
                let _ = ((a1.wrapping_add(3936_i64)), 0_i64);
                let _ = sub_10112c0(&[a1, (v52 as i64), ((((v38 as i64).wrapping_add(0_i64)) & 9221120237041090560_i64) | ((!((v38 as i64).wrapping_add(0_i64))) & (((v42 as i64) & 9221120237041090560_i64) | ((!(v42 as i64)) & ((v40 as i64).wrapping_add(0_i64)))))), ((1000.0_f64).to_bits() as i64)]);
                return a6;
            }
            36 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
