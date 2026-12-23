// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-entity/src/geom.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xa77030 | source=crates/kr-entity/src/geom.rs:337 | blocks=69 | chunks=2
#[allow(dead_code)]
struct LocalsA77030 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i128,
    v10: i128,
    v11: f64,
    v12: i128,
    v13: u64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i128,
    v18: i64,
    v19: f64,
    v20: f64,
    v21: i128,
    v22: i128,
    v23: f64,
    v24: i128,
    v25: u64,
    v26: f64,
    v27: u64,
    v28: i64,
    v29: u64,
    v30: f64,
    v31: f64,
    v32: f64,
    v33: f64,
    v34: f64,
    v35: i64,
    v36: i128,
    v37: bool,
    v38: f64,
    v39: i64,
    v41: f64,
    v42: f64,
    v43: i64,
    v44: f64,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: i64,
    v49: i64,
    v5: i128,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i128,
    v6: i128,
    v60: f64,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i8,
    v65: f64,
    v66: f64,
    v67: i128,
    v68: i128,
    v69: i64,
    v7: i128,
    v70: f64,
    v71: f64,
    v72: i128,
    v73: f64,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: f64,
    v78: i128,
    v79: f64,
    v8: f64,
    v80: i128,
    v81: f64,
    v9: f64,
}

// split-helper 1/2 | addr=0xa77030 | source=crates/kr-entity/src/geom.rs:337 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a77030_part0(l: &mut LocalsA77030, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    match pc {
        0 => {
            l.v5 = ((l.a5 as i64) as i128);
            return Some(if (((l.a5 as i64) <= ((0.0_f64).to_bits() as i64)) || ({ let _ = ({ l.v6 = (l.a4 as i128); (l.v6 as i64) }); ({ let _ = ({ l.v7 = (_mm_mul_pd(&[(l.v6 as i64), (l.v6 as i64)]) as i128); (l.v7 as i64) }); ({ let _ = ({ l.v8 = (((l.a4.wrapping_add(1_i64)).wrapping_add(0_i64)) as f64); (l.v8 as i64) }); (({ l.v9 = ((((l.v8 as i64).wrapping_mul((l.v8 as i64))).wrapping_add(((_mm_unpackhi_pd(&[(l.v7 as i64), (l.v7 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v7 as i64).wrapping_add(0_i64)))))) as f64); (l.v9 as i64) }) <= ((0.0_f64).to_bits() as i64)) }) }) })) { 1 } else { 2 });
        }
        1 => {
            let _ = ((l.a1.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(56_i64)), 0_i64);
            return Some(68);
        }
        2 => {
            l.v10 = (0_i64 as i128);
            let _ = (((l.v10 as i64).wrapping_add(0_i64)), sqrt(&[(l.v9 as i64)]));
            l.v11 = (({ let _d = ((l.v10 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.v8 as i64).wrapping_div(_d) } }) as f64);
            l.v12 = (_mm_div_pd(&[(l.v6 as i64), _mm_unpacklo_pd(&[(l.v10 as i64), (l.v10 as i64)])]) as i128);
            l.v78 = ((l.v12 as i64) as i128);
            l.v79 = ((l.v11 as i64) as f64);
            l.v80 = (_mm_div_pd(&[0_i64, (l.v12 as i64)]) as i128);
            l.v81 = (({ let _d = (l.v11 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            let _ = memset(&[l.v69, 0_i64, 24_i64]);
            l.v13 = ((l.a2.wrapping_add(5_i64)) as u64);
            l.v14 = (l.a2.wrapping_add(2_i64));
            return Some(if (l.v14 != 0_i64) { 3 } else { 48 });
        }
        3 => {
            l.v15 = (l.a2.wrapping_add(1_i64));
            l.v16 = (l.v15.wrapping_add((56_i64.wrapping_mul(l.v14))));
            l.v17 = (0_i64 as i128);
            return Some(4);
        }
        4 => {
            return Some(if (2_i64 != 0_i64) { 5 } else { 47 });
        }
        5 => {
            l.v18 = l.v15;
            return Some(6);
        }
        6 => {
            return Some(if true { 7 } else { 15 });
        }
        7 => {
            l.v15 = (l.v18.wrapping_add(56_i64));
            return Some(if (((l.v13 as i64) == 0_i64) || ((l.v18.wrapping_add(48_i64)) == 0_i64)) { 8 } else { 10 });
        }
        8 => {
            return Some(15);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v18 = l.v15;
            return Some(if (l.v15 == l.v16) { 12 } else { 14 });
        }
        12 => {
            return Some(50);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(6);
        }
        15 => {
            l.v19 = ((l.v18.wrapping_add(16_i64)) as f64);
            l.v20 = ((l.v18.wrapping_add(40_i64)) as f64);
            l.v21 = (l.v18 as i128);
            l.v22 = ((l.v18.wrapping_add(24_i64)) as i128);
            l.v76 = (_mm_sub_pd(&[l.v18, (l.v22 as i64)]) as i128);
            l.v77 = (((l.v19 as i64).wrapping_sub((l.v20 as i64))) as f64);
            l.v72 = (_mm_add_pd(&[(l.v21 as i64), (l.v22 as i64)]) as i128);
            l.v73 = (((l.v19 as i64).wrapping_add((l.v20 as i64))) as f64);
            l.v23 = (((0.0_f64).to_bits() as i64) as f64);
            l.v24 = (-4503599627370496_i64 as i128);
            l.v25 = (0_i64 as u64);
            l.v26 = (0_i64 as f64);
            l.v27 = (0_i64 as u64);
            return Some(16);
        }
        16 => {
            l.v28 = 3_i64;
            return Some(if ((l.v27 as i64) >= 4_i64) { 17 } else { 18 });
        }
        17 => {
            l.v28 = (l.v27 as i64);
            return Some(18);
        }
        18 => {
            l.v29 = ((l.v27 as i64) as u64);
            return Some(19);
        }
        19 => {
            return Some(if (l.v28 != (l.v29 as i64)) { 20 } else { 37 });
        }
        20 => {
            l.v27 = (((l.v29 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v78 as i64).wrapping_add((l.v29 as i64))) != ((0.0_f64).to_bits() as i64)) { 21 } else { 30 });
        }
        21 => {
            l.v31 = ((l.a3.wrapping_add((l.v29 as i64))) as f64);
            l.v32 = (((l.v80 as i64).wrapping_add((l.v29 as i64))) as f64);
            l.v33 = (((((l.v76 as i64).wrapping_add((l.v29 as i64))).wrapping_sub((l.v31 as i64))).wrapping_mul((l.v32 as i64))) as f64);
            l.v34 = (((((l.v72 as i64).wrapping_add((l.v29 as i64))).wrapping_sub((l.v31 as i64))).wrapping_mul((l.v32 as i64))) as f64);
            l.v35 = 0_i64;
            l.v36 = ((l.v31 as i64) as i128);
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), fmin(&[(l.v34 as i64), (l.v33 as i64)]));
            l.v37 = ((if (((l.v36 as i64).wrapping_add(0_i64)) <= ((l.v24 as i64).wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.v36 as i64).wrapping_add(0_i64)) > ((l.v24 as i64).wrapping_add(0_i64))) { 22 } else { 23 });
        }
        22 => {
            l.v35 = (((((l.v35 as i64) >> 8) << 8) | (((if ((l.v33 as i64) > (l.v34 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v23 = ((0_i64.wrapping_add(l.v35)) as f64);
            return Some(23);
        }
        23 => {
            l.v38 = (fmax(&[(l.v33 as i64), (l.v34 as i64)]) as f64);
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), fmax(&[((l.v36 as i64).wrapping_add(0_i64)), ((l.v24 as i64).wrapping_add(0_i64))]));
            return Some(if (!((l.v37 as i64) != 0_i64)) { 24 } else { 25 });
        }
        24 => {
            l.v25 = ((l.v29 as i64) as u64);
            return Some(25);
        }
        25 => {
            l.v24 = ((l.v36 as i64) as i128);
            l.v26 = (fmin(&[(l.v38 as i64), (l.v26 as i64)]) as f64);
            return Some(if (((l.v36 as i64).wrapping_add(0_i64)) <= (l.v26 as i64)) { 26 } else { 28 });
        }
        26 => {
            return Some(16);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(11);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v30 = ((l.a3.wrapping_add((l.v29 as i64))) as f64);
            return Some(if (((l.v76 as i64).wrapping_add((l.v29 as i64))) <= (l.v30 as i64)) { 31 } else { 35 });
        }
        31 => {
            l.v37 = ((if ((l.v30 as i64) <= ((l.v72 as i64).wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v37 as i64) != 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(19);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(11);
        }
        36 => {
            return Some(19);
        }
        37 => {
            return Some(if ((((l.v24 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) || ((((l.v24 as i64).wrapping_add(0_i64)) > (l.v5 as i64)) || ((l.v26 as i64) < ((0.0_f64).to_bits() as i64)))) { 38 } else { 40 });
        }
        38 => {
            return Some(11);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xa77030 | source=crates/kr-entity/src/geom.rs:337 | blocks=40..69
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a77030_part1(l: &mut LocalsA77030, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a74cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (((l.v17 as i64).wrapping_add(0_i64)) > ((l.v24 as i64).wrapping_add(0_i64))) { 41 } else { 42 });
        }
        41 => {
            let _ = memset(&[l.v69, 0_i64, 24_i64]);
            let _ = ((l.v69.wrapping_add((l.v25 as i64))), (l.v23 as i64));
            l.v17 = ((l.v24 as i64) as i128);
            return Some(42);
        }
        42 => {
            return Some(if (l.v15 != l.v16) { 43 } else { 45 });
        }
        43 => {
            return Some(4);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(47);
        }
        46 => {
            return Some(4);
        }
        47 => {
            return Some(49);
        }
        48 => {
            l.v17 = (0_i64 as i128);
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if ((l.v13 as i64) != 0_i64) { 51 } else { 64 });
        }
        51 => {
            l.v74 = ((l.v17 as i64) as i128);
            l.v39 = l.a1;
            l.v41 = ((l.a3.wrapping_add(0_i64)) as f64);
            l.v42 = ((l.a3.wrapping_add(1_i64)) as f64);
            l.v43 = l.a3;
            l.v44 = (((l.a3.wrapping_add(1_i64)).wrapping_add(0_i64)) as f64);
            let _ = (((l.v45 as i64).wrapping_add(1_i64)), ((l.v5 as i64).wrapping_add(1_i64)));
            let _ = (((l.v45 as i64).wrapping_add(0_i64)), ((l.v5 as i64).wrapping_mul(((l.v12 as i64).wrapping_add(0_i64)))));
            l.v75 = ((l.v12 as i64) as i128);
            l.v46 = (_mm_unpackhi_pd(&[(l.v12 as i64), (l.v12 as i64)]) as i128);
            let _ = (((l.v46 as i64).wrapping_add(0_i64)), (((l.v46 as i64).wrapping_add(0_i64)).wrapping_mul((l.v5 as i64))));
            l.v71 = ((l.v11 as i64) as f64);
            l.v70 = ((l.v5 as i64) as f64);
            let _ = sub_a74cc0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_mul((l.v11 as i64)))]);
            return Some(if (((((l.v72 as i64).wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 52 } else { 62 });
        }
        52 => {
            l.v47 = ((l.v73 as i64) as i128);
            let _ = ((l.v5 as i64), (l.v70 as i64));
            let _ = (((l.v47 as i64).wrapping_add(0_i64)), ((l.v73 as i64).wrapping_mul((l.v70 as i64))));
            l.v17 = ((l.v74 as i64) as i128);
            l.a1 = l.v39;
            l.a3 = l.v43;
            l.v12 = ((l.v75 as i64) as i128);
            l.v11 = ((l.v71 as i64) as f64);
            return Some(if (((l.v74 as i64).wrapping_add(0_i64)) > ((l.v73 as i64).wrapping_mul((l.v70 as i64)))) { 53 } else { 61 });
        }
        53 => {
            return Some(if ((l.v13 as i64) <= ((((l.v72 as i64).wrapping_add(1_i64)) as u32) as i64)) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_172658(&[({ let _ = (0_i64, [((l.v72 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(55);
        }
        55 => {
            l.v48 = (l.a2.wrapping_add(4_i64));
            l.v49 = (144_i64.wrapping_mul(((((l.v72 as i64).wrapping_add(1_i64)) as u32) as i64)));
            l.v50 = ((l.v48.wrapping_add((l.v49.wrapping_add(16_i64)))) as i128);
            l.v51 = ((l.v48.wrapping_add((l.v49.wrapping_add(24_i64)))) as i128);
            l.v52 = ((l.v48.wrapping_add((l.v49.wrapping_add(64_i64)))) as i128);
            l.v53 = (_mm_sub_pd(&[(l.v48.wrapping_add((l.v49.wrapping_add(48_i64)))), (l.v51 as i64)]) as i128);
            l.v54 = (_mm_unpacklo_pd(&[(l.v48.wrapping_add((l.v49.wrapping_add(80_i64)))), (l.v52 as i64)]) as i128);
            let _ = (((l.v52 as i64).wrapping_add(0_i64)), (l.v48.wrapping_add((l.v49.wrapping_add(40_i64)))));
            l.v55 = (_mm_sub_pd(&[(l.v52 as i64), (l.v50 as i64)]) as i128);
            l.v56 = (_mm_sub_pd(&[(l.v54 as i64), _mm_shuffle_pd(&[(l.v51 as i64), (l.v50 as i64), 1_i64])]) as i128);
            l.v57 = (_mm_sub_pd(&[_mm_mul_pd(&[(l.v53 as i64), (l.v56 as i64)]), _mm_mul_pd(&[_mm_shuffle_pd(&[(l.v53 as i64), (l.v56 as i64), 1_i64]), _mm_shuffle_pd(&[(l.v55 as i64), (l.v55 as i64), 1_i64])])]) as i128);
            l.v58 = (_mm_mul_pd(&[_mm_shuffle_pd(&[(l.v55 as i64), (l.v57 as i64), 1_i64]), _mm_unpacklo_pd(&[(l.v55 as i64), (l.v57 as i64)])]) as i128);
            l.v59 = (_mm_mul_pd(&[_mm_unpackhi_pd(&[(l.v56 as i64), (l.v57 as i64)]), _mm_shuffle_pd(&[(l.v53 as i64), (l.v57 as i64), 2_i64])]) as i128);
            l.v60 = ((((l.v58 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v59 as i64).wrapping_add(0_i64)))) as f64);
            l.v61 = (_mm_add_pd(&[(l.v59 as i64), (l.v58 as i64)]) as i128);
            let _ = (((l.v51 as i64).wrapping_add(0_i64)), (((l.v60 as i64).wrapping_mul((l.v60 as i64))).wrapping_add((_mm_unpackhi_pd(&[(l.v61 as i64), (l.v61 as i64)]).wrapping_add(0_i64)))));
            l.v62 = (0_i64 as i128);
            let _ = (((l.v62 as i64).wrapping_add(0_i64)), sqrt(&[((l.v51 as i64).wrapping_add(0_i64))]));
            return Some(if (((l.v62 as i64).wrapping_add(0_i64)) >= ((1.0e-12_f64).to_bits() as i64)) { 56 } else { 59 });
        }
        56 => {
            l.v66 = (({ let _d = ((l.v62 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.v60 as i64).wrapping_div(_d) } }) as f64);
            l.v67 = (_mm_div_pd(&[(l.v57 as i64), _mm_unpacklo_pd(&[(l.v62 as i64), (l.v62 as i64)])]) as i128);
            let _ = (l.v69, (l.v67 as i64));
            let _ = ((l.v69.wrapping_add(2_i64)), (l.v66 as i64));
            l.v68 = (_mm_mul_pd(&[(l.v75 as i64), (l.v67 as i64)]) as i128);
            return Some(if ((((l.v71 as i64).wrapping_mul((l.v66 as i64))).wrapping_add(((_mm_unpackhi_pd(&[(l.v68 as i64), (l.v68 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v68 as i64).wrapping_add(0_i64)))))) > ((0.0_f64).to_bits() as i64)) { 57 } else { 58 });
        }
        57 => {
            let _ = (((l.v67 as i64).wrapping_add(0_i64)), (((l.v67 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v67 as i64).wrapping_add(1_i64)), (((l.v67 as i64).wrapping_add(1_i64)).wrapping_neg()));
            let _ = (l.v69, (l.v67 as i64));
            let _ = ((l.v69.wrapping_add(2_i64)), ((l.v66 as i64).wrapping_neg()));
            return Some(58);
        }
        58 => {
            l.v17 = ((l.v47 as i64) as i128);
            return Some(60);
        }
        59 => {
            let _ = ((l.v63 as i64), 0_i64);
            let _ = (((l.v63 as i64).wrapping_add(1_i64)), ((1.0_f64).to_bits() as i64));
            let _ = (l.v69, (l.v63 as i64));
            let _ = ((l.v69.wrapping_add(2_i64)), ((0.0_f64).to_bits() as i64));
            l.v17 = ((l.v47 as i64) as i128);
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(63);
        }
        62 => {
            l.a1 = l.v39;
            l.a3 = l.v43;
            let _ = ((l.v5 as i64), (l.v70 as i64));
            l.v12 = ((l.v75 as i64) as i128);
            l.v11 = ((l.v71 as i64) as f64);
            l.v17 = ((l.v74 as i64) as i128);
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if (((((l.v17 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 65 } else { 66 });
        }
        65 => {
            let _ = ((l.a1.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), 0_i64);
            l.v64 = (0_i64 as i8);
            return Some(67);
        }
        66 => {
            l.v65 = ((((l.v11 as i64).wrapping_mul(((l.v17 as i64).wrapping_add(0_i64)))).wrapping_add(((l.a3.wrapping_add(1_i64)).wrapping_add(0_i64)))) as f64);
            let _ = qmemcpy(&[(l.a1.wrapping_add(8_i64)), l.v69, 24_i64]);
            let _ = ((l.a1.wrapping_add(32_i64)), _mm_add_pd(&[l.a3, _mm_mul_pd(&[(l.v12 as i64), _mm_unpacklo_pd(&[(l.v17 as i64), (l.v17 as i64)])])]));
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v65 as i64));
            l.v64 = (1_i64 as i8);
            let _ = (((l.v5 as i64).wrapping_add(0_i64)), ((l.v17 as i64).wrapping_add(0_i64)));
            return Some(67);
        }
        67 => {
            let _ = ((l.a1.wrapping_add(56_i64)), (l.v64 as i64));
            return Some(68);
        }
        68 => {
            let _ = (l.a1, ((l.v5 as i64).wrapping_add(0_i64)));
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa77030 | size=1453B | source=crates/kr-entity/src/geom.rs:337
// attributed_module=kr_entity::geom | attr_crate=kr-entity | attr_source=crates/kr-entity/src/geom.rs:337 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a77030(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i128) {
    let mut l = LocalsA77030 {
        a1,
        a2,
        a3,
        a4,
        a5,
        v10: 0_i128,
        v11: 0.0_f64,
        v12: 0_i128,
        v13: 0_u64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i128,
        v18: 0_i64,
        v19: 0.0_f64,
        v20: 0.0_f64,
        v21: 0_i128,
        v22: 0_i128,
        v23: 0.0_f64,
        v24: 0_i128,
        v25: 0_u64,
        v26: 0.0_f64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0.0_f64,
        v31: 0.0_f64,
        v32: 0.0_f64,
        v33: 0.0_f64,
        v34: 0.0_f64,
        v35: 0_i64,
        v36: 0_i128,
        v37: false,
        v38: 0.0_f64,
        v39: 0_i64,
        v41: 0.0_f64,
        v42: 0.0_f64,
        v43: 0_i64,
        v44: 0.0_f64,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i128,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i128,
        v60: 0.0_f64,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i8,
        v65: 0.0_f64,
        v66: 0.0_f64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i64,
        v7: 0_i128,
        v70: 0.0_f64,
        v71: 0.0_f64,
        v72: 0_i128,
        v73: 0.0_f64,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0.0_f64,
        v78: 0_i128,
        v79: 0.0_f64,
        v8: 0.0_f64,
        v80: 0_i128,
        v81: 0.0_f64,
        v9: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a77030_part0(&mut l, _pc),
            1 => sub_a77030_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
