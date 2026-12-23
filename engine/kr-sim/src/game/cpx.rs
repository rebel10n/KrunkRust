// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/game/cpx.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xffa110 | source=crates/kr-sim/src/game/cpx.rs:104 | blocks=127 | chunks=4
#[allow(dead_code)]
struct LocalsFFA110 {
    a1: i64,
    a10: u8,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: u64,
    a6: u64,
    a7: f64,
    a8: f64,
    a9: f64,
    si128: i128,
    v10: f64,
    v100: f64,
    v101: i64,
    v102: f64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i8,
    v108: i32,
    v109: i8,
    v110: i8,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: f64,
    v117: f64,
    v118: u8,
    v119: i64,
    v120: i128,
    v121: i128,
    v122: f64,
    v123: f64,
    v124: f64,
    v125: i8,
    v126: u64,
    v127: i128,
    v128: i128,
    v129: i128,
    v130: i128,
    v131: i64,
    v132: i128,
    v133: f64,
    v134: f64,
    v135: i64,
    v136: i32,
    v137: i8,
    v138: i32,
    v139: i8,
    v14: u8,
    v140: i8,
    v141: i8,
    v142: f64,
    v143: u32,
    v144: i128,
    v145: f64,
    v146: f64,
    v147: f64,
    v148: i128,
    v149: f64,
    v15: i128,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: f64,
    v156: i64,
    v157: i64,
    v158: f64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: i64,
    v27: i128,
    v28: u64,
    v29: i128,
    v30: i64,
    v31: i64,
    v32: i8,
    v33: i32,
    v34: i8,
    v35: u32,
    v36: u32,
    v37: i64,
    v38: i8,
    v39: i8,
    v40: i128,
    v41: f64,
    v42: f64,
    v43: i64,
    v44: i64,
    v45: u32,
    v46: i64,
    v47: f64,
    v48: f64,
    v49: i128,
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
    v60: i128,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: i32,
    v66: i32,
    v67: i32,
    v68: i32,
    v69: i32,
    v70: f64,
    v71: f64,
    v72: f64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i128,
    v77: i128,
    v78: f64,
    v79: i128,
    v80: i128,
    v81: f64,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: f64,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i128,
    v96: f64,
    v97: f64,
    v98: f64,
    v99: i64,
}

// split-helper 1/4 | addr=0xffa110 | source=crates/kr-sim/src/game/cpx.rs:104 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffa110_part0(l: &mut LocalsFFA110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packus_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ffb3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a5 as i64) < (l.a6 as i64)) { 1 } else { 126 });
        }
        1 => {
            l.v10 = ((l.a7 as i64) as f64);
            l.v14 = ((l.a10 as i64) as u8);
            l.v118 = (((l.a2.wrapping_add(64_i64)).wrapping_add(295_i64)) as u8);
            l.v15 = ((l.a1.wrapping_add(3624_i64)) as i128);
            let _ = (((l.v15 as i64).wrapping_add(0_i64)), (((l.v15 as i64).wrapping_add(0_i64)).wrapping_add((l.a8 as i64))));
            l.v156 = l.a2;
            return Some(if (l.a4 != 0_i64) { 2 } else { 16 });
        }
        2 => {
            let _ = (((l.v144 as i64).wrapping_add(0_i64)), (l.a8 as i64));
            let _ = (((l.v151 as i64).wrapping_add(0_i64)), (l.a9 as i64));
            l.v147 = ((((((l.v147 as i64) >> 8) << 8) | (((l.a10 as i64) as u8) as i64))) as f64);
            l.v120 = ((l.v15 as i64) as i128);
            l.v116 = ((l.a7 as i64) as f64);
            let _ = ((l.v121 as i64), l.a3);
            l.v16 = (8_i64.wrapping_mul(l.a4));
            l.v17 = l.a4;
            l.v18 = malloc(&[(8_i64.wrapping_mul(l.a4))]);
            return Some(if (l.v18 == 0_i64) { 3 } else { 5 });
        }
        3 => {
            let _ = sub_16c973(&[8_i64, l.v16]);
            let _ = sub_ffb3d0(&[l.v114, l.v115, l.v113]);
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v19 = l.v18;
            l.v20 = (144_i64.wrapping_mul(l.v17));
            l.a4 = l.v17;
            l.v10 = ((l.v116 as i64) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            l.a8 = (((l.v144 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (((144_i64.wrapping_mul(l.v17)).wrapping_sub(144_i64)) >= 432_i64) { 6 } else { 12 });
        }
        6 => {
            l.v24 = ((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((144_i64.wrapping_mul(l.v17)).wrapping_sub(144_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) as u64);
            l.v21 = (((l.v24 as i64) & 288230376151711740_i64) as u64);
            l.v22 = (l.v121 as i64);
            l.v23 = ((l.v121 as i64).wrapping_add((144_i64.wrapping_mul(((l.v24 as i64) & 288230376151711740_i64)))));
            l.v25 = 0_i64;
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v27 = (_mm_load_si128(&[0_i64]) as i128);
            l.v28 = ((l.v121 as i64) as u64);
            l.v14 = ((((l.v147 as i64) as u8) as i64) as u8);
            return Some(7);
        }
        7 => {
            l.v29 = (_mm_shuffle_epi32(&[(l.v28 as i64), 68_i64]) as i128);
            let _ = ((l.v19.wrapping_add((8_i64.wrapping_mul(l.v25)))), _mm_add_epi64(&[(l.v29 as i64), (l.si128 as i64)]));
            let _ = ((l.v19.wrapping_add(((8_i64.wrapping_mul(l.v25)).wrapping_add(16_i64)))), _mm_add_epi64(&[(l.v29 as i64), (l.v27 as i64)]));
            l.v25 = (l.v25 as i64).wrapping_add(4_i64);
            l.v28 = ((l.v28 as i64).wrapping_add(576_i64) as u64);
            return Some(if ((l.v21 as i64) != l.v25) { 7 } else { 8 });
        }
        8 => {
            l.a9 = (((l.v151 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v24 as i64) == (l.v21 as i64)) { 9 } else { 11 });
        }
        9 => {
            return Some(18);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(13);
        }
        12 => {
            l.v21 = (0_i64 as u64);
            l.v22 = (l.v121 as i64);
            l.v23 = (l.v121 as i64);
            l.v14 = ((((l.v147 as i64) as u8) as i64) as u8);
            l.a9 = (((l.v151 as i64).wrapping_add(0_i64)) as f64);
            return Some(13);
        }
        13 => {
            l.v30 = (l.v20.wrapping_add(l.v22));
            return Some(14);
        }
        14 => {
            let _ = ((l.v19.wrapping_add((8_i64.wrapping_mul((l.v21 as i64))))), l.v23);
            l.v23 = (l.v23 as i64).wrapping_add(144_i64);
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as u64;
            return Some(if (l.v23 != l.v30) { 14 } else { 15 });
        }
        15 => {
            return Some(17);
        }
        16 => {
            l.v19 = 0_i64;
            l.v21 = (0_i64 as u64);
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v31 = (l.a1.wrapping_add(3536_i64));
            l.v32 = ((l.a1.wrapping_add(4557_i64)) as i8);
            l.v33 = ((l.a1.wrapping_add(4536_i64)) as i32);
            l.v34 = ((l.a1.wrapping_add(4560_i64)) as i8);
            l.v35 = ((l.a1.wrapping_add(64_i64)) as u32);
            l.v36 = ((l.a1.wrapping_add(72_i64)) as u32);
            l.v37 = (l.a1.wrapping_add(3632_i64));
            l.v38 = ((l.a1.wrapping_add(80_i64)) as i8);
            l.v39 = ((l.a1.wrapping_add(4566_i64)) as i8);
            l.v127 = ((l.a1.wrapping_add(3472_i64)) as i128);
            l.v128 = ((l.a1.wrapping_add(3488_i64)) as i128);
            l.v129 = ((l.a1.wrapping_add(3504_i64)) as i128);
            l.v130 = ((l.a1.wrapping_add(3520_i64)) as i128);
            l.v131 = l.v31;
            l.v132 = ((l.a1.wrapping_add(3576_i64)) as i128);
            l.v133 = ((l.a8 as i64) as f64);
            l.v134 = ((l.a9 as i64) as f64);
            l.v137 = ((l.v32 as i64) as i8);
            l.v136 = ((l.v33 as i64) as i32);
            l.v40 = (_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.a1.wrapping_add(4569_i64))]), 0_i64]), 180_i64]) as i128);
            l.v138 = (_mm_cvtsi128_si32(&[_mm_packus_epi16(&[(l.v40 as i64), (l.v40 as i64)])]) as i32);
            l.v139 = ((l.v34 as i64) as i8);
            l.v126 = (__PAIR64__(&[(l.v36 as i64), (l.v35 as i64)]) as u64);
            l.v135 = l.v37;
            l.v140 = ((l.v38 as i64) as i8);
            l.v141 = ((l.v39 as i64) as i8);
            return Some(if ((l.a6 as i64) > (l.v21 as i64)) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_172550(&[(l.a5 as i64), (l.a6 as i64), (l.v21 as i64), 0_i64]);
            return Some(20);
        }
        20 => {
            l.v41 = (((l.v10 as i64).wrapping_mul(((0.03_f64).to_bits() as i64))) as f64);
            l.v147 = ((((l.v15 as i64).wrapping_add(0_i64)).wrapping_add(((-0.001_f64).to_bits() as i64))) as f64);
            l.v151 = (_mm_xor_pd(&[0_i64, (l.v15 as i64)]) as i128);
            l.v42 = ((((l.v15 as i64).wrapping_add(0_i64)).wrapping_add(((1.1_f64).to_bits() as i64))) as f64);
            l.v43 = (8_i64.wrapping_mul((l.a5 as i64)));
            l.v44 = (8_i64.wrapping_mul((l.a6 as i64)));
            l.v45 = ((l.v14 as i64) as u32);
            return Some(21);
        }
        21 => {
            return Some(if true { 22 } else { 75 });
        }
        22 => {
            l.v46 = (l.v19.wrapping_add(l.v43));
            l.v47 = ((l.v127 as i64) as f64);
            return Some(if ((((l.v127 as i64).wrapping_sub(((l.v15 as i64).wrapping_add(0_i64)))).wrapping_add(((-1.1_f64).to_bits() as i64))) > (l.v46.wrapping_add(112_i64))) { 23 } else { 25 });
        }
        23 => {
            return Some(69);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if ((l.v46.wrapping_add(88_i64)) > (((l.v15 as i64).wrapping_add(0_i64)).wrapping_add(((l.v127 as i64).wrapping_add(((1.1_f64).to_bits() as i64)))))) { 26 } else { 28 });
        }
        26 => {
            return Some(69);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v48 = ((l.v128 as i64) as f64);
            return Some(if ((((l.v128 as i64).wrapping_sub(((l.v15 as i64).wrapping_add(0_i64)))).wrapping_add(((-1.1_f64).to_bits() as i64))) > (l.v46.wrapping_add(128_i64))) { 29 } else { 31 });
        }
        29 => {
            return Some(69);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if ((l.v46.wrapping_add(104_i64)) > (((l.v15 as i64).wrapping_add(0_i64)).wrapping_add(((l.v128 as i64).wrapping_add(((1.1_f64).to_bits() as i64)))))) { 32 } else { 34 });
        }
        32 => {
            return Some(69);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if ((((l.v127 as i64).wrapping_add(1_i64)).wrapping_add(((-0.01_f64).to_bits() as i64))) > (l.v46.wrapping_add(120_i64))) { 35 } else { 37 });
        }
        35 => {
            return Some(69);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if ((l.v46.wrapping_add(96_i64)) > (((l.v127 as i64).wrapping_add(1_i64)).wrapping_add((l.v132 as i64)))) { 38 } else { 40 });
        }
        38 => {
            return Some(69);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xffa110 | source=crates/kr-sim/src/game/cpx.rs:104 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffa110_part1(l: &mut LocalsFFA110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sqrt_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a8c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8cb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ff7ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v49 = ((l.v46.wrapping_add(16_i64)) as i128);
            l.v50 = ((l.v46.wrapping_add(24_i64)) as i128);
            l.v51 = (_mm_sub_pd(&[(l.v46.wrapping_add(40_i64)), (l.v49 as i64)]) as i128);
            l.v52 = (_mm_sub_pd(&[(l.v46.wrapping_add(48_i64)), (l.v50 as i64)]) as i128);
            l.v121 = ((l.v132 as i64) as i128);
            l.v53 = ((l.v46.wrapping_add(64_i64)) as i128);
            l.v54 = ((l.v46.wrapping_add(72_i64)) as i128);
            l.v144 = ((l.v49 as i64) as i128);
            l.v55 = (_mm_sub_pd(&[(l.v53 as i64), (l.v49 as i64)]) as i128);
            l.v56 = (_mm_sub_pd(&[(l.v54 as i64), (l.v50 as i64)]) as i128);
            l.v57 = (_mm_sub_pd(&[_mm_mul_pd(&[_mm_unpackhi_pd(&[(l.v52 as i64), (l.v52 as i64)]), (l.v55 as i64)]), _mm_mul_pd(&[_mm_unpackhi_pd(&[(l.v56 as i64), (l.v56 as i64)]), (l.v51 as i64)])]) as i128);
            l.v58 = (_mm_sub_pd(&[_mm_mul_pd(&[(l.v56 as i64), (l.v51 as i64)]), _mm_mul_pd(&[(l.v55 as i64), (l.v52 as i64)])]) as i128);
            l.v59 = (_mm_mul_pd(&[(l.v58 as i64), (l.v58 as i64)]) as i128);
            let _ = (((l.v55 as i64).wrapping_add(0_i64)), ((_mm_unpackhi_pd(&[(l.v59 as i64), (l.v59 as i64)]).wrapping_add(0_i64)).wrapping_add(((((l.v57 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v57 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v59 as i64).wrapping_add(0_i64)))))));
            l.v60 = (0_i64 as i128);
            let _ = (((l.v60 as i64).wrapping_add(0_i64)), sqrt(&[((l.v55 as i64).wrapping_add(0_i64))]));
            return Some(if (((l.v60 as i64).wrapping_add(0_i64)) < ((1.0e-12_f64).to_bits() as i64)) { 41 } else { 43 });
        }
        41 => {
            return Some(69);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = (((l.v57 as i64).wrapping_add(0_i64)), ({ let _d = ((l.v60 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v57 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v61 = (_mm_div_pd(&[(l.v58 as i64), _mm_unpacklo_pd(&[(l.v60 as i64), (l.v60 as i64)])]) as i128);
            l.v62 = (_mm_unpackhi_pd(&[(l.v61 as i64), (l.v61 as i64)]) as i128);
            let _ = (((l.v148 as i64).wrapping_add(0_i64)), ((l.v61 as i64).wrapping_add(1_i64)));
            let _ = (((l.v148 as i64).wrapping_add(1_i64)), ((l.v57 as i64).wrapping_add(0_i64)));
            l.v149 = (((l.v61 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v63 as i64).wrapping_add(1_i64)), ((l.v121 as i64).wrapping_add(1_i64)));
            l.v64 = (_mm_unpackhi_pd(&[(l.v50 as i64), (l.v50 as i64)]) as i128);
            return Some(if ((((((l.v129 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v64 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v61 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v129 as i64).wrapping_add((((l.v121 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_sub((_mm_unpackhi_pd(&[(l.v144 as i64), (l.v144 as i64)]).wrapping_add(0_i64)))))).wrapping_mul(((l.v57 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v128 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v144 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v62 as i64).wrapping_add(0_i64)))))))) < ((0.0_f64).to_bits() as i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), (((l.v61 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v61 as i64).wrapping_add(1_i64)), (((l.v61 as i64).wrapping_add(1_i64)).wrapping_neg()));
            l.v62 = (_mm_shuffle_epi32(&[(l.v61 as i64), 238_i64]) as i128);
            let _ = (((l.v57 as i64).wrapping_add(0_i64)), (((l.v57 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v57 as i64).wrapping_add(1_i64)), (((l.v57 as i64).wrapping_add(1_i64)).wrapping_neg()));
            l.v148 = (_mm_shuffle_pd(&[(l.v61 as i64), (l.v57 as i64), 1_i64]) as i128);
            l.v149 = (((l.v61 as i64).wrapping_add(0_i64)) as f64);
            return Some(45);
        }
        45 => {
            l.v119 = l.a4;
            l.v116 = ((l.v41 as i64) as f64);
            l.v120 = ((l.v15 as i64) as i128);
            l.v117 = ((l.v42 as i64) as f64);
            l.v143 = ((l.v45 as i64) as u32);
            l.v154 = ((l.v57 as i64) as i128);
            return Some(if (((l.v57 as i64).wrapping_add(0_i64)) < ((0.7_f64).to_bits() as i64)) { 46 } else { 48 });
        }
        46 => {
            return Some(75);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v150 = ((l.v64 as i64) as i128);
            l.v152 = ((l.v62 as i64) as i128);
            l.v153 = ((l.v61 as i64) as i128);
            let _ = sub_a8c310(&[(l.v122 as i64), l.v46, (l.v127 as i64), (l.v128 as i64), ((l.v15 as i64).wrapping_add(0_i64))]);
            return Some(if ((((l.v122 as i64) as u8) as i64) == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(123);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.a4 = l.v119;
            l.v41 = ((l.v116 as i64) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            l.v42 = ((l.v117 as i64) as f64);
            return Some(if ((((l.v127 as i64).wrapping_add(1_i64)) > ((l.v124 as i64).wrapping_add(((0.01_f64).to_bits() as i64)))) || ((l.v123 as i64) >= ((l.v121 as i64).wrapping_add(((l.v127 as i64).wrapping_add(1_i64)))))) { 52 } else { 54 });
        }
        52 => {
            return Some(68);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v146 = (((l.v127 as i64).wrapping_add(1_i64)) as f64);
            l.v76 = (((l.v129 as i64).wrapping_add(1_i64)) as i128);
            l.v142 = ((l.v124 as i64) as f64);
            l.v155 = (((l.v128 as i64).wrapping_add(1_i64)) as f64);
            l.v145 = (((l.v129 as i64).wrapping_add(1_i64)) as f64);
            l.v77 = (_mm_and_pd(&[(l.v153 as i64), 0_i64]) as i128);
            let _ = (((l.v76 as i64).wrapping_add(0_i64)), (((((l.v129 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v150 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v153 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v128 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v144 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v152 as i64).wrapping_add(0_i64)))))));
            l.v78 = ((l.v124 as i64) as f64);
            let _ = (((l.v77 as i64).wrapping_add(0_i64)), ((((l.v77 as i64).wrapping_add(0_i64)).wrapping_add(fabs(&[((l.v152 as i64).wrapping_add(0_i64))]))).wrapping_mul(((l.v120 as i64).wrapping_add(0_i64)))));
            l.v79 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(l.v77 as i64), (l.v76 as i64)]), _mm_unpacklo_pd(&[(l.v154 as i64), (l.v154 as i64)])]) as i128);
            l.v80 = (_mm_sub_pd(&[(l.v144 as i64), (l.v79 as i64)]) as i128);
            let _ = (((l.v80 as i64).wrapping_add(0_i64)), ((_mm_unpackhi_pd(&[(l.v80 as i64), (l.v80 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v79 as i64).wrapping_add(0_i64)))));
            l.v81 = (((l.v124 as i64).wrapping_sub(((l.v127 as i64).wrapping_add(1_i64)))) as f64);
            let _ = (((l.v144 as i64).wrapping_add(0_i64)), (l.v129 as i64));
            return Some(if ((l.v129 as i64) >= (((l.v80 as i64).wrapping_add(0_i64)).wrapping_add(((-0.01_f64).to_bits() as i64)))) { 55 } else { 63 });
        }
        55 => {
            l.v82 = ((l.v127 as i64) as i128);
            let _ = (((l.v150 as i64).wrapping_add(0_i64)), (l.v127 as i64));
            let _ = (((l.v82 as i64).wrapping_add(0_i64)), ((l.v127 as i64).wrapping_sub((l.v155 as i64))));
            l.v83 = ((l.v128 as i64) as i128);
            let _ = (((l.v83 as i64).wrapping_add(0_i64)), ((l.v128 as i64).wrapping_sub((l.v145 as i64))));
            l.v84 = (_mm_unpacklo_pd(&[(l.v152 as i64), (l.v82 as i64)]) as i128);
            l.v85 = (_mm_unpacklo_pd(&[(l.v153 as i64), (l.v83 as i64)]) as i128);
            l.v86 = (_mm_sqrt_pd(&[_mm_add_pd(&[_mm_mul_pd(&[(l.v85 as i64), (l.v85 as i64)]), _mm_mul_pd(&[(l.v84 as i64), (l.v84 as i64)])])]) as i128);
            return Some(if ((((_mm_unpackhi_pd(&[(l.v86 as i64), (l.v86 as i64)]).wrapping_add(0_i64)).wrapping_mul(({ let _d = ((l.v154 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((l.v86 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }))).wrapping_add(((((l.v144 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v127 as i64).wrapping_add(1_i64)))).wrapping_add(((0.05_f64).to_bits() as i64))))) >= (l.v81 as i64)) { 56 } else { 62 });
        }
        56 => {
            let _ = ((l.v121 as i64), (l.v128 as i64));
            l.v126 = (l.v46 as u64);
            let _ = (((l.v127 as i64).wrapping_add(1_i64)), (l.v124 as i64));
            return Some(if ((l.v137 as i64) == 0_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = ((l.a1.wrapping_add(3480_i64)), (l.v142 as i64));
            let _ = ((l.a1.wrapping_add(3520_i64)), (l.v130 as i64));
            let _ = ((l.a1.wrapping_add(3536_i64)), l.v131);
            let _ = sub_ff7ef0(&[l.a1, l.v156, (l.v143 as i64), l.a4]);
            l.v78 = ((l.v142 as i64) as f64);
            l.v42 = ((l.v117 as i64) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            l.v41 = ((l.v116 as i64) as f64);
            l.a4 = l.v119;
            l.v101 = (l.a1.wrapping_add(3536_i64));
            l.v130 = ((l.a1.wrapping_add(3520_i64)) as i128);
            l.v131 = l.v101;
            return Some(58);
        }
        58 => {
            return Some(if ((((((l.v138 as i64) as u64) >> 8) as u8) as i64) == 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = (((l.v130 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(60);
        }
        60 => {
            l.v102 = (((l.v150 as i64).wrapping_add(0_i64)) as f64);
            let _ = ((l.a1.wrapping_add(3472_i64)), ((l.v150 as i64).wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(3480_i64)), (l.v78 as i64));
            l.v103 = (l.v121 as i64);
            let _ = ((l.a1.wrapping_add(3488_i64)), (l.v121 as i64));
            l.v104 = (l.v132 as i64);
            let _ = ((l.a1.wrapping_add(3576_i64)), (l.v132 as i64));
            let _ = ((l.a1.wrapping_add(4557_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(3688_i64)), (l.v102 as i64));
            let _ = ((l.a1.wrapping_add(3696_i64)), (l.v78 as i64));
            let _ = ((l.a1.wrapping_add(3704_i64)), l.v103);
            let _ = ((l.a1.wrapping_add(3712_i64)), l.v104);
            return Some(65);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if (((l.v124 as i64) > ((l.v144 as i64).wrapping_add(0_i64))) && (((l.v81 as i64) <= ((3.0_f64).to_bits() as i64)) && ((l.v138 as i64) != 0_i64))) { 64 } else { 67 });
        }
        64 => {
            l.v87 = (fmin(&[(l.v124 as i64), (((l.v127 as i64).wrapping_add(1_i64)).wrapping_add((l.v116 as i64)))]) as f64);
            let _ = (((l.v127 as i64).wrapping_add(1_i64)), (l.v87 as i64));
            l.v88 = (l.v127 as i64);
            let _ = ((l.a1.wrapping_add(3472_i64)), (l.v127 as i64));
            l.v89 = (l.v128 as i64);
            let _ = ((l.a1.wrapping_add(3488_i64)), (l.v128 as i64));
            l.v90 = (l.v132 as i64);
            let _ = ((l.a1.wrapping_add(3576_i64)), (l.v132 as i64));
            let _ = ((l.a1.wrapping_add(4557_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(3688_i64)), l.v88);
            let _ = ((l.a1.wrapping_add(3696_i64)), (l.v87 as i64));
            let _ = ((l.a1.wrapping_add(3704_i64)), l.v89);
            let _ = ((l.a1.wrapping_add(3712_i64)), l.v90);
            return Some(65);
        }
        65 => {
            l.v137 = (1_i64 as i8);
            l.v139 = (0_i64 as i8);
            return Some(68);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = sub_a8cb10(&[(l.v126 as i64), l.v46, (l.v148 as i64), l.v119, ((l.v120 as i64).wrapping_add(0_i64)), (l.v121 as i64)]);
            l.v42 = ((l.v117 as i64) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            l.v41 = ((l.v116 as i64) as f64);
            l.a4 = l.v119;
            return Some(68);
        }
        68 => {
            l.v45 = ((l.v143 as i64) as u32);
            return Some(69);
        }
        69 => {
            l.v43 = (l.v43 as i64).wrapping_add(8_i64);
            return Some(if (l.v44 == l.v43) { 70 } else { 74 });
        }
        70 => {
            l.v105 = (l.v128 as i64);
            l.v106 = l.v131;
            l.v107 = ((l.v137 as i64) as i8);
            l.v108 = ((l.v136 as i64) as i32);
            l.v109 = ((((((l.v138 as i64) as u64) >> 16) as u8) as i64) as i8);
            l.v110 = ((l.v139 as i64) as i8);
            l.v111 = (l.v126 as i64);
            let _ = ((l.a1.wrapping_add(3472_i64)), (l.v127 as i64));
            let _ = ((l.a1.wrapping_add(3488_i64)), l.v105);
            let _ = ((l.a1.wrapping_add(3520_i64)), (l.v130 as i64));
            let _ = ((l.a1.wrapping_add(3536_i64)), l.v106);
            let _ = ((l.a1.wrapping_add(4557_i64)), (l.v107 as i64));
            let _ = ((l.a1.wrapping_add(4536_i64)), (l.v108 as i64));
            l.v112 = ((((l.v126 as i64) as u64) >> 32) as i64);
            let _ = ((l.a1.wrapping_add(4572_i64)), (l.v109 as i64));
            let _ = ((l.a1.wrapping_add(4560_i64)), (l.v110 as i64));
            let _ = ((l.a1.wrapping_add(64_i64)), l.v111);
            let _ = ((l.a1.wrapping_add(72_i64)), l.v112);
            return Some(if (l.a4 != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[l.v19]);
            return Some(72);
        }
        72 => {
            return None;
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(21);
        }
        75 => {
            return Some(if (((l.v57 as i64).wrapping_add(0_i64)) <= ((-0.7_f64).to_bits() as i64)) { 76 } else { 101 });
        }
        76 => {
            l.v150 = ((l.v64 as i64) as i128);
            l.v152 = ((l.v62 as i64) as i128);
            l.v153 = ((l.v61 as i64) as i128);
            l.v142 = ((l.v133 as i64) as f64);
            l.v146 = ((l.v134 as i64) as f64);
            let _ = sub_a8c310(&[(l.v122 as i64), l.v46, (l.v127 as i64), (l.v128 as i64), ((l.v15 as i64).wrapping_add(0_i64))]);
            return Some(if ((((l.v122 as i64) as u8) as i64) != 0_i64) { 77 } else { 100 });
        }
        77 => {
            l.a4 = l.v119;
            l.v41 = ((l.v116 as i64) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            l.v42 = ((l.v117 as i64) as f64);
            return Some(if ((((l.v127 as i64).wrapping_add(1_i64)) >= (l.v124 as i64)) || ((l.v123 as i64) >= (((l.v127 as i64).wrapping_add(1_i64)).wrapping_add((l.v121 as i64))))) { 78 } else { 80 });
        }
        78 => {
            return Some(68);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xffa110 | source=crates/kr-sim/src/game/cpx.rs:104 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffa110_part2(l: &mut LocalsFFA110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a86740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8c8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8cb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v145 = ((l.v123 as i64) as f64);
            let _ = sub_a8c310(&[(l.v122 as i64), l.v46, ((l.v128 as i64).wrapping_add(1_i64)), ((l.v129 as i64).wrapping_add(1_i64)), (l.v147 as i64)]);
            return Some(if ((l.v122 as i64) == ((0.0_f64).to_bits() as i64)) { 81 } else { 82 });
        }
        81 => {
            l.v99 = l.v46;
            l.v100 = (((l.v120 as i64).wrapping_add(0_i64)) as f64);
            l.v96 = ((l.v121 as i64) as f64);
            return Some(98);
        }
        82 => {
            l.v91 = (((l.v128 as i64).wrapping_add(1_i64)) as i128);
            l.v92 = (_mm_and_pd(&[(l.v153 as i64), 0_i64]) as i128);
            l.v93 = (_mm_shuffle_epi32(&[(l.v92 as i64), 238_i64]) as i128);
            let _ = (((l.v91 as i64).wrapping_add(0_i64)), (((((l.v128 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v144 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v152 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v129 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v150 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v153 as i64).wrapping_add(0_i64)))))));
            let _ = (((l.v93 as i64).wrapping_add(0_i64)), ((((l.v93 as i64).wrapping_add(0_i64)).wrapping_add((l.v92 as i64))).wrapping_mul(((l.v151 as i64).wrapping_add(0_i64)))));
            l.v94 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(l.v93 as i64), (l.v91 as i64)]), _mm_unpacklo_pd(&[_mm_and_pd(&[(l.v154 as i64), 0_i64]), (l.v154 as i64)])]) as i128);
            l.v95 = (_mm_sub_pd(&[(l.v144 as i64), (l.v94 as i64)]) as i128);
            l.v96 = ((l.v121 as i64) as f64);
            l.v97 = (((_mm_unpackhi_pd(&[(l.v95 as i64), (l.v95 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v94 as i64).wrapping_add(0_i64)).wrapping_add(((0.01_f64).to_bits() as i64))))) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            return Some(if ((l.v97 as i64) >= ((l.v121 as i64).wrapping_add(((l.v129 as i64).wrapping_add((l.v146 as i64)))))) { 83 } else { 91 });
        }
        83 => {
            let _ = ((((((l.v138 as i64) as u64) >> 16) as u8) as i64), 1_i64);
            l.a4 = l.v119;
            l.v41 = ((l.v116 as i64) as f64);
            l.v42 = ((l.v117 as i64) as f64);
            return Some(if (((l.v118 as i64) & (((((l.v138 as i64) as u64) >> 8) as u8) as i64)) != 0_i64) { 84 } else { 85 });
        }
        84 => {
            l.v96 = (((l.v132 as i64).wrapping_add(1_i64)) as f64);
            return Some(85);
        }
        85 => {
            let _ = (((l.v127 as i64).wrapping_add(1_i64)), ((l.v145 as i64).wrapping_sub(((l.v96 as i64).wrapping_sub((l.v142 as i64))))));
            return Some(if ((((((l.v138 as i64) as u64) >> 8) as u8) as i64) != 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(68);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = (((l.v130 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(68);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v98 = ((_mm_cmpneq_sd(&[((l.v132 as i64).wrapping_add(1_i64)), 0_i64]).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v97 as i64) >= ((l.v146 as i64).wrapping_add(((l.v129 as i64).wrapping_add((((!(l.v98 as i64)) & (l.v121 as i64)) | (((l.v132 as i64).wrapping_add(1_i64)) & (l.v98 as i64)))))))) { 92 } else { 97 });
        }
        92 => {
            let _ = ((((((l.v138 as i64) as u64) >> 16) as u8) as i64), 1_i64);
            let _ = (((l.v127 as i64).wrapping_add(1_i64)), ((l.v145 as i64).wrapping_sub(((l.v121 as i64).wrapping_sub((l.v142 as i64))))));
            l.a4 = l.v119;
            l.v41 = ((l.v116 as i64) as f64);
            l.v42 = ((l.v117 as i64) as f64);
            return Some(if (((((((l.v138 as i64) as u64) >> 8) as u8) as i64) != 0_i64) || (((l.v130 as i64).wrapping_add(1_i64)) <= ((0.0_f64).to_bits() as i64))) { 93 } else { 95 });
        }
        93 => {
            return Some(68);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(89);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v99 = l.v46;
            l.v100 = (((l.v120 as i64).wrapping_add(0_i64)) as f64);
            return Some(98);
        }
        98 => {
            return Some(119);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(122);
        }
        101 => {
            return Some(if (((l.v138 as i64) == 0_i64) && ((l.v46.wrapping_add(136_i64)) == 0_i64)) { 102 } else { 109 });
        }
        102 => {
            let _ = (((l.v63 as i64).wrapping_add(0_i64)), ((l.v121 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))));
            l.v144 = ((l.v63 as i64) as i128);
            let _ = sub_a8c310(&[l.v157, l.v46, (l.v127 as i64), (l.v128 as i64), (l.v42 as i64)]);
            return Some(if (((l.v157.wrapping_add(0_i64)) == 1_i64) && (((l.v158 as i64) > ((l.v127 as i64).wrapping_add(1_i64))) && (((l.v158 as i64).wrapping_sub(((l.v127 as i64).wrapping_add(1_i64)))) > ((3.0_f64).to_bits() as i64)))) { 103 } else { 108 });
        }
        103 => {
            let _ = sub_a86740(&[(l.v122 as i64), l.v46, (l.v65 as i64), (l.v66 as i64), (l.v67 as i64), (l.v68 as i64), (l.v117 as i64)]);
            return Some(if ((l.v125 as i64) != 2_i64) { 104 } else { 107 });
        }
        104 => {
            l.v69 = (((if ((l.v122 as i64) <= ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }).wrapping_add(1_i64)) as i32);
            return Some(if (fabs(&[(l.v122 as i64)]) < fabs(&[(l.v123 as i64)])) { 105 } else { 106 });
        }
        105 => {
            l.v69 = (((if ((l.v123 as i64) <= ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }).wrapping_add(3_i64)) as i32);
            return Some(106);
        }
        106 => {
            l.v136 = ((l.v69 as i64) as i32);
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v47 = ((l.v127 as i64) as f64);
            l.v48 = ((l.v128 as i64) as f64);
            let _ = (((l.v15 as i64).wrapping_add(0_i64)), ((l.v120 as i64).wrapping_add(0_i64)));
            return Some(109);
        }
        109 => {
            let _ = sub_a8c310(&[(l.v122 as i64), l.v46, (l.v47 as i64), (l.v48 as i64), ((l.v15 as i64).wrapping_add(0_i64))]);
            return Some(if ((((l.v122 as i64) as u8) as i64) != 0_i64) { 110 } else { 121 });
        }
        110 => {
            l.a4 = l.v119;
            l.v41 = ((l.v116 as i64) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            l.v42 = ((l.v117 as i64) as f64);
            l.v70 = ((l.v121 as i64) as f64);
            return Some(if ((((l.v127 as i64).wrapping_add(1_i64)) >= (l.v124 as i64)) || ((l.v123 as i64) >= ((l.v121 as i64).wrapping_add(((l.v127 as i64).wrapping_add(1_i64)))))) { 111 } else { 113 });
        }
        111 => {
            return Some(68);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(if ((((l.v124 as i64).wrapping_sub(((l.v127 as i64).wrapping_add(1_i64)))) <= ((3.0_f64).to_bits() as i64)) && ((fabs(&[((l.v154 as i64).wrapping_add(0_i64))]) < ((0.3_f64).to_bits() as i64)) && ((l.v138 as i64) != 0_i64))) { 114 } else { 118 });
        }
        114 => {
            l.v71 = (sub_a8c8f0(&[l.v19, (l.v21 as i64), l.v46, (l.v148 as i64), (l.v127 as i64), ((l.v127 as i64).wrapping_add(1_i64)), (l.v128 as i64), ((l.v120 as i64).wrapping_add(0_i64)), (l.v121 as i64), ((1.0e-12_f64).to_bits() as i64)]) as f64);
            l.v70 = ((l.v121 as i64) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            return Some(if ((((l.v71 as i64).wrapping_sub(((l.v127 as i64).wrapping_add(1_i64)))) <= ((3.0_f64).to_bits() as i64)) && ((l.v71 as i64) > (l.v129 as i64))) { 115 } else { 117 });
        }
        115 => {
            l.v41 = ((l.v116 as i64) as f64);
            l.v72 = (fmin(&[(l.v71 as i64), (((l.v127 as i64).wrapping_add(1_i64)).wrapping_add((l.v116 as i64)))]) as f64);
            let _ = (((l.v127 as i64).wrapping_add(1_i64)), (l.v72 as i64));
            l.v73 = (l.v127 as i64);
            let _ = ((l.a1.wrapping_add(3472_i64)), (l.v127 as i64));
            l.v74 = (l.v128 as i64);
            let _ = ((l.a1.wrapping_add(3488_i64)), (l.v128 as i64));
            l.v75 = (l.v132 as i64);
            let _ = ((l.a1.wrapping_add(3576_i64)), (l.v132 as i64));
            let _ = ((l.a1.wrapping_add(4557_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(3688_i64)), l.v73);
            let _ = ((l.a1.wrapping_add(3696_i64)), (l.v72 as i64));
            let _ = ((l.a1.wrapping_add(3704_i64)), l.v74);
            let _ = ((l.a1.wrapping_add(3712_i64)), l.v75);
            l.v137 = (1_i64 as i8);
            l.v139 = (0_i64 as i8);
            l.a4 = l.v119;
            return Some(124);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v99 = l.v46;
            l.v100 = (((l.v15 as i64).wrapping_add(0_i64)) as f64);
            l.v96 = ((l.v70 as i64) as f64);
            return Some(119);
        }
        119 => {
            let _ = sub_a8cb10(&[(l.v126 as i64), l.v99, (l.v148 as i64), l.a4, (l.v100 as i64), (l.v96 as i64)]);
            l.v15 = ((l.v120 as i64) as i128);
            l.a4 = l.v119;
            l.v41 = ((l.v116 as i64) as f64);
            return Some(124);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xffa110 | source=crates/kr-sim/src/game/cpx.rs:104 | blocks=120..127
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_ffa110_part3(l: &mut LocalsFFA110, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.a4 = l.v119;
            l.v41 = ((l.v116 as i64) as f64);
            l.v15 = ((l.v120 as i64) as i128);
            return Some(124);
        }
        124 => {
            l.v42 = ((l.v117 as i64) as f64);
            return Some(68);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xffa110 | size=4787B | source=crates/kr-sim/src/game/cpx.rs:104
// attributed_module=kr_sim::game::cpx | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/cpx.rs:104 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ffa110(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: u64, mut a6: u64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: u8) {
    let mut l = LocalsFFA110 {
        a1,
        a10,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        si128: 0_i128,
        v10: 0.0_f64,
        v100: 0.0_f64,
        v101: 0_i64,
        v102: 0.0_f64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i8,
        v108: 0_i32,
        v109: 0_i8,
        v110: 0_i8,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0.0_f64,
        v117: 0.0_f64,
        v118: 0_u8,
        v119: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0.0_f64,
        v123: 0.0_f64,
        v124: 0.0_f64,
        v125: 0_i8,
        v126: 0_u64,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i128,
        v130: 0_i128,
        v131: 0_i64,
        v132: 0_i128,
        v133: 0.0_f64,
        v134: 0.0_f64,
        v135: 0_i64,
        v136: 0_i32,
        v137: 0_i8,
        v138: 0_i32,
        v139: 0_i8,
        v14: 0_u8,
        v140: 0_i8,
        v141: 0_i8,
        v142: 0.0_f64,
        v143: 0_u32,
        v144: 0_i128,
        v145: 0.0_f64,
        v146: 0.0_f64,
        v147: 0.0_f64,
        v148: 0_i128,
        v149: 0.0_f64,
        v15: 0_i128,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0.0_f64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0.0_f64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v27: 0_i128,
        v28: 0_u64,
        v29: 0_i128,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i8,
        v33: 0_i32,
        v34: 0_i8,
        v35: 0_u32,
        v36: 0_u32,
        v37: 0_i64,
        v38: 0_i8,
        v39: 0_i8,
        v40: 0_i128,
        v41: 0.0_f64,
        v42: 0.0_f64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u32,
        v46: 0_i64,
        v47: 0.0_f64,
        v48: 0.0_f64,
        v49: 0_i128,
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
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i32,
        v66: 0_i32,
        v67: 0_i32,
        v68: 0_i32,
        v69: 0_i32,
        v70: 0.0_f64,
        v71: 0.0_f64,
        v72: 0.0_f64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0.0_f64,
        v79: 0_i128,
        v80: 0_i128,
        v81: 0.0_f64,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0.0_f64,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0.0_f64,
        v97: 0.0_f64,
        v98: 0.0_f64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_ffa110_part0(&mut l, _pc),
            1 => sub_ffa110_part1(&mut l, _pc),
            2 => sub_ffa110_part2(&mut l, _pc),
            3 => sub_ffa110_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
