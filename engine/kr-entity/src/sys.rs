// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-entity/src/sys.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa714f0 | size=355B | source=crates/kr-entity/src/sys.rs:52
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:52 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a714f0(mut a1: i64, mut a2: i8, mut a3: i8, mut a4: i8, mut a5: i8, mut a6: f64, mut a7: i128, mut a8: i128) {
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: bool = false;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i64 = 0_i64;
    let mut v19: u64 = 0_u64;
    let mut v20: u64 = 0_u64;
    let mut v21: i128 = 0_i128;
    let mut v23: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_add_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a4d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a5080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v14 = (sub_1fa2550(&[a1, 0_i64]) as f64);
    v15 = (((0.0_f64).to_bits() as i64) as f64);
    if (((a6 as i64) < ((0.0_f64).to_bits() as i64)) || ((a6 as i64) >= ((8.0_f64).to_bits() as i64))) {
        v17 = (((0.0_f64).to_bits() as i64) as f64);
    } else {
        v16 = ((if ((a6 as i64) == (v14 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
        v17 = (((0.0_f64).to_bits() as i64) as f64);
        if ((v16 as i64) != 0_i64) {
            v18 = (a6 as i64);
            v19 = (0_i64 as u64);
            if ((a6 as i64) >= ((0.0_f64).to_bits() as i64)) {
                v19 = ((a6 as i64) as u64);
            }
            v20 = (-1_i64 as u64);
            if ((a6 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) {
                v20 = ((v19 as i64) as u64);
            }
            if ((v20 as i64) >= 8_i64) {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            }
            v23 = (((0_i64.wrapping_add((v20 as i64))).wrapping_add(((1.570796326794897_f64).to_bits() as i64))) as f64);
            v24 = (sub_13a5080(&[0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            v17 = (sub_13a4d40(&[0_i64]) as f64);
            v15 = ((v24 as i64) as f64);
        }
    }
    v21 = (_mm_unpacklo_pd(&[(a7 as i64), (a8 as i64)]) as i128);
    let _ = (a1, (v15 as i64));
    let _ = ((a1.wrapping_add(8_i64)), (v17 as i64));
    let _ = ((a1.wrapping_add(32_i64)), (a2 as i64));
    let _ = ((a1.wrapping_add(33_i64)), (a3 as i64));
    let _ = ((a1.wrapping_add(34_i64)), (a4 as i64));
    let _ = ((a1.wrapping_add(35_i64)), (a5 as i64));
    let _ = ((a1.wrapping_add(16_i64)), _mm_andnot_si128(&[_mm_cmpgt_epi32(&[_mm_xor_si128(&[_mm_shuffle_epi32(&[_mm_add_epi64(&[(v21 as i64), (v21 as i64)]), 245_i64]), 0_i64]), 0_i64]), _mm_div_pd(&[(v21 as i64), 0_i64])]));
}

// split-locals | addr=0xa775e0 | source=crates/kr-entity/src/sys.rs:234 | blocks=142 | chunks=4
#[allow(dead_code)]
struct LocalsA775E0 {
    a1: i64,
    a2: i64,
    a3: f64,
    v10: i64,
    v100: u64,
    v101: u64,
    v102: i128,
    v103: i128,
    v104: i64,
    v105: i128,
    v106: i128,
    v107: i128,
    v108: i64,
    v109: i128,
    v11: f64,
    v110: i128,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i128,
    v115: i128,
    v116: i128,
    v117: i128,
    v118: i64,
    v119: u64,
    v12: u64,
    v120: i64,
    v121: i64,
    v122: u64,
    v123: i64,
    v124: i64,
    v127: i128,
    v128: i128,
    v129: f64,
    v13: u64,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i128,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i128,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: f64,
    v145: u64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i128,
    v15: u64,
    v150: i64,
    v151: i128,
    v152: i128,
    v153: i64,
    v16: u64,
    v17: u64,
    v18: f64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: bool,
    v23: u64,
    v24: f64,
    v25: u64,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: u64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: f64,
    v35: i64,
    v36: u64,
    v37: u64,
    v38: i64,
    v39: u64,
    v4: f64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i128,
    v45: i64,
    v46: i128,
    v47: i128,
    v48: i64,
    v49: i128,
    v5: u64,
    v50: i128,
    v51: i64,
    v52: i64,
    v53: u64,
    v54: u64,
    v55: u64,
    v56: u64,
    v57: u64,
    v58: u64,
    v59: i64,
    v6: u64,
    v60: u64,
    v61: u64,
    v62: u64,
    v63: i64,
    v64: u64,
    v65: f64,
    v66: i128,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i128,
    v8: i64,
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: u64,
    v87: u64,
    v88: u64,
    v89: i64,
    v9: i64,
    v90: u64,
    v91: u64,
    v92: i64,
    v93: u64,
    v94: u64,
    v95: i64,
    v96: i128,
    v97: i128,
    v98: i128,
    v99: u64,
}

// split-helper 1/4 | addr=0xa775e0 | source=crates/kr-entity/src/sys.rs:234 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a775e0_part0(l: &mut LocalsA775E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (l.a2 == 0_i64) { 1 } else { 58 });
        }
        1 => {
            l.v23 = ((l.a2.wrapping_add(280_i64)) as u64);
            return Some(if ((l.v23 as i64) != 0_i64) { 2 } else { 55 });
        }
        2 => {
            l.v24 = (({ let _d = ((33.33333333333334_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.a3 as i64).wrapping_div(_d) } }) as f64);
            l.v25 = ((l.a2.wrapping_add(272_i64)) as u64);
            l.v26 = ((l.a2.wrapping_add(256_i64)) as u64);
            l.v27 = (l.a2.wrapping_add(264_i64));
            l.v28 = 0_i64;
            return Some(if ((l.v25 as i64) >= (l.v26 as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v28 = (l.a2.wrapping_add(256_i64));
            return Some(4);
        }
        4 => {
            l.v29 = (80_i64.wrapping_mul(((l.v25 as i64).wrapping_sub(l.v28))));
            l.v30 = (l.v27.wrapping_add((l.v29.wrapping_add(24_i64))));
            return Some(if (l.v30 < (l.v24 as i64)) { 5 } else { 52 });
        }
        5 => {
            l.v31 = (((l.v25 as i64).wrapping_add(((l.v23 as i64).wrapping_sub(1_i64)))) as u64);
            l.v32 = 0_i64;
            return Some(if ((l.v31 as i64) >= (l.v26 as i64)) { 6 } else { 7 });
        }
        6 => {
            l.v32 = (l.a2.wrapping_add(256_i64));
            return Some(7);
        }
        7 => {
            l.v29 = (80_i64.wrapping_mul(((l.v31 as i64).wrapping_sub(l.v32))));
            return Some(if ((l.v24 as i64) < (l.v27.wrapping_add((l.v29.wrapping_add(24_i64))))) { 8 } else { 51 });
        }
        8 => {
            l.v129 = ((l.v24 as i64) as f64);
            l.v34 = (sub_1fa22b0(&[0_i64]) as f64);
            l.v35 = 9223372036854775807_i64;
            return Some(if ((l.v34 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 9 } else { 10 });
        }
        9 => {
            l.v35 = (l.v34 as i64);
            return Some(10);
        }
        10 => {
            l.v36 = (0_i64 as u64);
            return Some(if (l.v30 > l.v35) { 11 } else { 12 });
        }
        11 => {
            l.v35 = l.v30;
            return Some(12);
        }
        12 => {
            l.v37 = ((l.v35.wrapping_sub(l.v30)) as u64);
            return Some(if (((l.v23 as i64).wrapping_sub(1_i64)) < (l.v35.wrapping_sub(l.v30))) { 13 } else { 14 });
        }
        13 => {
            l.v37 = (((l.v23 as i64).wrapping_sub(1_i64)) as u64);
            return Some(14);
        }
        14 => {
            return Some(if ((l.v37 as i64) != 0_i64) { 15 } else { 27 });
        }
        15 => {
            l.v38 = ((80_i64.wrapping_mul(((l.v25 as i64).wrapping_add((l.v37 as i64))))).wrapping_add((l.v27.wrapping_add(24_i64))));
            l.v36 = (0_i64 as u64);
            return Some(16);
        }
        16 => {
            return Some(if true { 17 } else { 26 });
        }
        17 => {
            l.v39 = ((l.v26 as i64) as u64);
            return Some(if (((l.v25 as i64).wrapping_add((l.v37 as i64))) < (l.v26 as i64)) { 18 } else { 19 });
        }
        18 => {
            l.v39 = (0_i64 as u64);
            return Some(19);
        }
        19 => {
            return Some(if ((l.v38.wrapping_sub((80_i64.wrapping_mul((l.v39 as i64))))) <= l.v35) { 20 } else { 22 });
        }
        20 => {
            return Some(26);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v38 = (l.v38 as i64).wrapping_sub(80_i64);
            return Some(if ((((l.v37 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(28);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(16);
        }
        26 => {
            l.v36 = ((l.v37 as i64) as u64);
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v86 = (((l.v36 as i64).wrapping_add(1_i64)) as u64);
            l.v87 = (((l.v36 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v23 as i64) > ((l.v36 as i64).wrapping_add(1_i64))) { 29 } else { 30 });
        }
        29 => {
            l.v87 = ((l.v23 as i64) as u64);
            return Some(30);
        }
        30 => {
            l.v88 = (((l.v87 as i64).wrapping_sub(1_i64)) as u64);
            l.v89 = (l.v27.wrapping_add((80_i64.wrapping_mul(((l.v25 as i64).wrapping_add((l.v36 as i64)))))));
            return Some(31);
        }
        31 => {
            return Some(if ((l.v86 as i64) >= (l.v23 as i64)) { 32 } else { 38 });
        }
        32 => {
            return Some(if ((l.v88 as i64) >= (l.v23 as i64)) { 33 } else { 34 });
        }
        33 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(34);
        }
        34 => {
            l.v99 = (((l.v25 as i64).wrapping_add((l.v88 as i64))) as u64);
            l.v100 = (0_i64 as u64);
            return Some(if ((l.v99 as i64) >= (l.v26 as i64)) { 35 } else { 36 });
        }
        35 => {
            l.v100 = ((l.v26 as i64) as u64);
            return Some(36);
        }
        36 => {
            l.v101 = (((l.v99 as i64).wrapping_sub((l.v100 as i64))) as u64);
            l.v102 = ((l.v27.wrapping_add(((80_i64.wrapping_mul((l.v101 as i64))).wrapping_add(32_i64)))) as i128);
            l.v103 = ((l.v27.wrapping_add(((80_i64.wrapping_mul((l.v101 as i64))).wrapping_add(48_i64)))) as i128);
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v27.wrapping_add(((80_i64.wrapping_mul((l.v101 as i64))).wrapping_add(64_i64)))));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v103 as i64));
            let _ = (l.a1, (l.v102 as i64));
            l.v98 = ((l.v27.wrapping_add(((80_i64.wrapping_mul((l.v101 as i64))).wrapping_add(8_i64)))) as i128);
            return Some(45);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v90 = ((l.v86 as i64) as u64);
            l.v91 = ((l.v26 as i64) as u64);
            return Some(if (((l.v25 as i64).wrapping_add((l.v86 as i64))) < (l.v26 as i64)) { 39 } else { 40 });
        }
        39 => {
            l.v91 = (0_i64 as u64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xa775e0 | source=crates/kr-entity/src/sys.rs:234 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a775e0_part1(l: &mut LocalsA775E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a780e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a783c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v92 = (80_i64.wrapping_mul((l.v91 as i64)));
            l.v33 = ((l.v89.wrapping_sub(l.v92)).wrapping_add(104_i64));
            l.v86 = (l.v86 as i64).wrapping_add(1_i64) as u64;
            l.v89 = (l.v89 as i64).wrapping_add(80_i64);
            return Some(if (l.v33 <= l.v35) { 31 } else { 41 });
        }
        41 => {
            l.v93 = (((l.v25 as i64).wrapping_add(((l.v90 as i64).wrapping_sub(1_i64)))) as u64);
            l.v94 = (0_i64 as u64);
            return Some(if ((l.v93 as i64) >= (l.v26 as i64)) { 42 } else { 43 });
        }
        42 => {
            l.v94 = ((l.v26 as i64) as u64);
            return Some(43);
        }
        43 => {
            l.v95 = (l.v27.wrapping_add((80_i64.wrapping_mul(((l.v93 as i64).wrapping_sub((l.v94 as i64)))))));
            l.v144 = (fmin(&[((1.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), ({ let _d = (l.v33.wrapping_sub((l.v95.wrapping_add(24_i64)))); if _d == 0 { 0_i64 } else { ((l.v129 as i64).wrapping_sub((l.v95.wrapping_add(24_i64)))).wrapping_div(_d) } })])]) as f64);
            return Some(if ((l.v144 as i64) == ((0.0_f64).to_bits() as i64)) { 44 } else { 47 });
        }
        44 => {
            l.v96 = ((l.v95.wrapping_add(32_i64)) as i128);
            l.v97 = ((l.v95.wrapping_add(48_i64)) as i128);
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v95.wrapping_add(64_i64)));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v97 as i64));
            let _ = (l.a1, (l.v96 as i64));
            l.v98 = ((l.v95.wrapping_add(8_i64)) as i128);
            return Some(45);
        }
        45 => {
            let _ = ((l.a1.wrapping_add(48_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(56_i64)), (l.v98 as i64));
            return None;
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v118 = (l.v89.wrapping_sub(l.v92));
            l.v119 = ((l.v95.wrapping_add(16_i64)) as u64);
            l.v120 = ((l.v95.wrapping_add(8_i64)).wrapping_add((48_i64.wrapping_mul((l.v119 as i64)))));
            l.v121 = (l.v118.wrapping_add(8_i64));
            l.v122 = ((l.v118.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v122 as i64) < (l.v119 as i64)) { 48 } else { 49 });
        }
        48 => {
            l.v119 = ((l.v118.wrapping_add(16_i64)) as u64);
            return Some(49);
        }
        49 => {
            let _ = ((l.v150.wrapping_add(0_i64)), (l.v95.wrapping_add(8_i64)));
            let _ = ((l.v150.wrapping_add(1_i64)), l.v120);
            let _ = ((l.v150.wrapping_add(2_i64)), l.v121);
            let _ = ((l.v150.wrapping_add(3_i64)), (l.v121.wrapping_add((48_i64.wrapping_mul((l.v122 as i64))))));
            let _ = ((l.v150.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(5_i64)), (l.v119 as i64));
            let _ = ((l.v150.wrapping_add(6_i64)), (l.v144 as i64));
            let _ = sub_a780e0(&[0_i64, 0_i64]);
            let _ = sub_a783c0(&[l.a1, (0_i64.wrapping_add(32_i64)), (0_i64.wrapping_add(32_i64)), 0_i64]);
            let _ = ((l.a1.wrapping_add(64_i64)), l.v153);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v152 as i64));
            return None;
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v45 = (l.v29.wrapping_add(l.v27));
            l.v46 = ((l.v45.wrapping_add(2_i64)) as i128);
            l.v47 = ((l.v45.wrapping_add(3_i64)) as i128);
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v45.wrapping_add(4_i64)));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v47 as i64));
            let _ = (l.a1, (l.v46 as i64));
            l.v42 = ((l.v45.wrapping_add(8_i64)) as i128);
            return Some(53);
        }
        53 => {
            let _ = ((l.a1.wrapping_add(48_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(56_i64)), (l.v42 as i64));
            return None;
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v40 = ((l.a2.wrapping_add(512_i64)) as i128);
            l.v41 = ((l.a2.wrapping_add(528_i64)) as i128);
            let _ = ((l.a1.wrapping_add(32_i64)), (l.a2.wrapping_add(544_i64)));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v41 as i64));
            let _ = (l.a1, (l.v40 as i64));
            l.v42 = ((l.a2.wrapping_add(240_i64)) as i128);
            return Some(53);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v3 = ((l.a2.wrapping_add(416_i64)) as u64);
            return Some(if ((l.v3 as i64) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(56);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v4 = (((l.a3 as i64).wrapping_add(((-200.0_f64).to_bits() as i64))) as f64);
            l.v5 = ((l.a2.wrapping_add(408_i64)) as u64);
            l.v6 = ((l.a2.wrapping_add(392_i64)) as u64);
            l.v7 = (l.a2.wrapping_add(400_i64));
            l.v8 = 0_i64;
            return Some(if ((l.v5 as i64) >= (l.v6 as i64)) { 62 } else { 63 });
        }
        62 => {
            l.v8 = (l.a2.wrapping_add(392_i64));
            return Some(63);
        }
        63 => {
            l.v9 = ((l.v5 as i64).wrapping_sub(l.v8));
            l.v10 = (l.v7.wrapping_add((80_i64.wrapping_mul(((l.v5 as i64).wrapping_sub(l.v8))))));
            l.v11 = ((l.v10.wrapping_add(6_i64)) as f64);
            return Some(if ((l.v11 as i64) >= (l.v4 as i64)) { 64 } else { 66 });
        }
        64 => {
            l.v43 = (l.v10 as i128);
            l.v44 = ((l.v10.wrapping_add(1_i64)) as i128);
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v10.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v44 as i64));
            let _ = (l.a1, (l.v43 as i64));
            l.v42 = ((l.v10.wrapping_add(4_i64)) as i128);
            return Some(53);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v12 = (((l.v3 as i64).wrapping_add(((l.v5 as i64).wrapping_sub(1_i64)))) as u64);
            l.v13 = (0_i64 as u64);
            return Some(if ((l.v12 as i64) >= (l.v6 as i64)) { 67 } else { 68 });
        }
        67 => {
            l.v13 = ((l.v6 as i64) as u64);
            return Some(68);
        }
        68 => {
            l.v14 = (80_i64.wrapping_mul(((l.v12 as i64).wrapping_sub((l.v13 as i64)))));
            return Some(if ((l.v4 as i64) >= (l.v7.wrapping_add((l.v14.wrapping_add(48_i64))))) { 69 } else { 71 });
        }
        69 => {
            l.v48 = (l.v14.wrapping_add(l.v7));
            l.v49 = (l.v48 as i128);
            l.v50 = ((l.v48.wrapping_add(1_i64)) as i128);
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v48.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v50 as i64));
            let _ = (l.a1, (l.v49 as i64));
            l.v42 = ((l.v48.wrapping_add(4_i64)) as i128);
            return Some(53);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v15 = (((l.v6 as i64).wrapping_sub(l.v9)) as u64);
            l.v16 = ((l.v3 as i64) as u64);
            l.v17 = (((l.v3 as i64).wrapping_sub((l.v15 as i64))) as u64);
            return Some(if ((l.v3 as i64) > (l.v15 as i64)) { 72 } else { 82 });
        }
        72 => {
            l.v18 = ((l.v7.wrapping_add(48_i64)) as f64);
            return Some(if ((l.v4 as i64) >= (l.v18 as i64)) { 73 } else { 81 });
        }
        73 => {
            l.v51 = 0_i64;
            return Some(if ((l.v17 as i64) != 1_i64) { 74 } else { 79 });
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v52 = l.v51;
            l.v53 = (((l.v17 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v51 = (l.v51 as i64).wrapping_add(((l.v17 as i64).wrapping_shr((1_i64 as u32))));
            return Some(if ((l.v4 as i64) < (l.v7.wrapping_add(((80_i64.wrapping_mul(l.v51)).wrapping_add(48_i64))))) { 76 } else { 77 });
        }
        76 => {
            l.v51 = l.v52;
            return Some(77);
        }
        77 => {
            l.v22 = ((if ((l.v17 as i64) == (l.v53 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v17 = ((l.v17 as i64).wrapping_sub((l.v53 as i64)) as u64);
            return Some(if ((!((l.v22 as i64) != 0_i64)) && ((l.v17 as i64) != 1_i64)) { 75 } else { 78 });
        }
        78 => {
            l.v18 = ((l.v7.wrapping_add(((80_i64.wrapping_mul(l.v51)).wrapping_add(48_i64)))) as f64);
            return Some(79);
        }
        79 => {
            l.v16 = (((l.v15 as i64).wrapping_add((l.v51.wrapping_sub(((if ((l.v4 as i64) < (l.v18 as i64)) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))))) as u64);
            return Some(91);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xa775e0 | source=crates/kr-entity/src/sys.rs:234 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a775e0_part2(l: &mut LocalsA775E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a780e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v16 = ((l.v15 as i64) as u64);
            return Some(82);
        }
        82 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 83 } else { 90 });
        }
        83 => {
            l.v19 = 0_i64;
            return Some(if ((l.v16 as i64) != 1_i64) { 84 } else { 89 });
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v20 = l.v19;
            l.v21 = (((l.v16 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v19 = (l.v19 as i64).wrapping_add(((l.v16 as i64).wrapping_shr((1_i64 as u32))));
            return Some(if ((l.v4 as i64) < (l.v10.wrapping_add(((10_i64.wrapping_mul(l.v19)).wrapping_add(6_i64))))) { 86 } else { 87 });
        }
        86 => {
            l.v19 = l.v20;
            return Some(87);
        }
        87 => {
            l.v22 = ((if ((l.v16 as i64) == (l.v21 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v16 = ((l.v16 as i64).wrapping_sub((l.v21 as i64)) as u64);
            return Some(if ((!((l.v22 as i64) != 0_i64)) && ((l.v16 as i64) != 1_i64)) { 85 } else { 88 });
        }
        88 => {
            l.v11 = ((l.v10.wrapping_add(((10_i64.wrapping_mul(l.v19)).wrapping_add(6_i64)))) as f64);
            return Some(89);
        }
        89 => {
            l.v15 = ((l.v19.wrapping_sub(((if ((l.v4 as i64) < (l.v11 as i64)) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))) as u64);
            l.v16 = ((l.v15 as i64) as u64);
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v54 = (((if ((l.v16 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v16 as i64))) as u64);
            l.v55 = (((l.v54 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if (((l.v54 as i64).wrapping_sub(1_i64)) >= (l.v3 as i64)) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(93);
        }
        93 => {
            l.v56 = (((l.v5 as i64).wrapping_add((l.v55 as i64))) as u64);
            l.v57 = (0_i64 as u64);
            return Some(if ((l.v56 as i64) >= (l.v6 as i64)) { 94 } else { 95 });
        }
        94 => {
            l.v57 = ((l.v6 as i64) as u64);
            return Some(95);
        }
        95 => {
            return Some(if ((l.v54 as i64) >= (l.v3 as i64)) { 96 } else { 97 });
        }
        96 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(97);
        }
        97 => {
            l.v58 = (((l.v56 as i64).wrapping_sub((l.v57 as i64))) as u64);
            l.v59 = (l.v7.wrapping_add((80_i64.wrapping_mul((l.v58 as i64)))));
            l.v60 = (((l.v5 as i64).wrapping_add((l.v54 as i64))) as u64);
            l.v61 = (0_i64 as u64);
            return Some(if ((l.v60 as i64) >= (l.v6 as i64)) { 98 } else { 99 });
        }
        98 => {
            l.v61 = ((l.v6 as i64) as u64);
            return Some(99);
        }
        99 => {
            l.v62 = (((l.v60 as i64).wrapping_sub((l.v61 as i64))) as u64);
            l.v63 = (80_i64.wrapping_mul((l.v62 as i64)));
            l.v64 = ((l.v59.wrapping_add(72_i64)) as u64);
            return Some(if ((l.v7.wrapping_add(((80_i64.wrapping_mul((l.v62 as i64))).wrapping_add(72_i64)))) < (l.v64 as i64)) { 100 } else { 101 });
        }
        100 => {
            l.v64 = ((l.v7.wrapping_add(((80_i64.wrapping_mul((l.v62 as i64))).wrapping_add(72_i64)))) as u64);
            return Some(101);
        }
        101 => {
            return Some(if ((l.v64 as i64) >= 192153584101141163_i64) { 102 } else { 103 });
        }
        102 => {
            let _ = sub_16c9a0(&[l.a1, 0_i64, 0_i64]);
            return Some(103);
        }
        103 => {
            l.v65 = (fmax(&[((0.0_f64).to_bits() as i64), ({ let _d = fmax(&[((l.v7.wrapping_add((l.v63.wrapping_add(48_i64)))).wrapping_sub((l.v59.wrapping_add(48_i64)))), ((0.000000001_f64).to_bits() as i64)]); if _d == 0 { 0_i64 } else { ((l.v4 as i64).wrapping_sub((l.v59.wrapping_add(48_i64)))).wrapping_div(_d) } })]) as f64);
            l.v66 = (0_i64 as i128);
            let _ = (((l.v66 as i64).wrapping_add(0_i64)), fmin(&[((1.0_f64).to_bits() as i64), (l.v65 as i64)]));
            l.v149 = ((l.v66 as i64) as i128);
            return Some(if ((l.v64 as i64) != 0_i64) { 104 } else { 125 });
        }
        104 => {
            l.v147 = (l.v7.wrapping_add((80_i64.wrapping_mul((l.v58 as i64)))));
            l.v67 = (l.v59.wrapping_add(64_i64));
            l.v148 = l.v7;
            l.v146 = (80_i64.wrapping_mul((l.v62 as i64)));
            l.v68 = (l.v7.wrapping_add((l.v63.wrapping_add(64_i64))));
            l.v69 = malloc(&[(0_i64.wrapping_mul((l.v64 as i64)))]);
            return Some(if (l.v69 == 0_i64) { 105 } else { 107 });
        }
        105 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul((l.v64 as i64)))]);
            let _ = sub_a780e0(&[0_i64, 0_i64]);
            return None;
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v70 = l.v69;
            l.v71 = ((l.v64 as i64) as u64);
            l.v151 = (_mm_unpacklo_pd(&[(l.v149 as i64), (l.v149 as i64)]) as i128);
            l.v72 = 0_i64;
            l.v145 = ((l.v64 as i64) as u64);
            return Some(108);
        }
        108 => {
            l.v140 = ((l.v67.wrapping_add(l.v72)) as i128);
            l.v130 = ((l.v67.wrapping_add((l.v72.wrapping_add(16_i64)))) as i128);
            l.v138 = ((l.v68.wrapping_add(l.v72)) as i128);
            l.v142 = ((l.v68.wrapping_add((l.v72.wrapping_add(16_i64)))) as i128);
            let _ = (((l.v82 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v68.wrapping_add((l.v72.wrapping_add(24_i64))))]); 0_i64 }).wrapping_sub((l.v67.wrapping_add((l.v72.wrapping_add(24_i64)))))), 0_i64]));
            l.v83 = ((l.v82 as i64) as i128);
            return Some(if (((l.v82 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 109 } else { 112 });
        }
        109 => {
            return Some(if (((l.v82 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 110 } else { 111 });
        }
        110 => {
            let _ = (((l.v83 as i64).wrapping_add(0_i64)), (((l.v82 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            return Some(111);
        }
        111 => {
            return Some(113);
        }
        112 => {
            let _ = (((l.v83 as i64).wrapping_add(0_i64)), (((l.v82 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
            return Some(113);
        }
        113 => {
            l.v132 = ((l.v83 as i64) as i128);
            l.v136 = ((l.v67.wrapping_add((l.v72.wrapping_add(32_i64)))) as i128);
            let _ = (((l.v84 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v68.wrapping_add((l.v72.wrapping_add(32_i64))))]); 0_i64 }).wrapping_sub(((l.v136 as i64).wrapping_add(0_i64)))), 0_i64]));
            l.v85 = ((l.v84 as i64) as i128);
            return Some(if (((l.v84 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 114 } else { 117 });
        }
        114 => {
            return Some(if (((l.v84 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 115 } else { 116 });
        }
        115 => {
            let _ = (((l.v85 as i64).wrapping_add(0_i64)), (((l.v84 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            return Some(116);
        }
        116 => {
            return Some(118);
        }
        117 => {
            let _ = (((l.v85 as i64).wrapping_add(0_i64)), (((l.v84 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
            return Some(118);
        }
        118 => {
            l.v127 = ((l.v85 as i64) as i128);
            l.v134 = ((l.v67.wrapping_add((l.v72.wrapping_add(40_i64)))) as i128);
            let _ = (((l.v73 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v68.wrapping_add((l.v72.wrapping_add(40_i64))))]); 0_i64 }).wrapping_sub(((l.v134 as i64).wrapping_add(0_i64)))), 0_i64]));
            return Some(if (((l.v73 as i64).wrapping_add(0_i64)) > ((3.141592653589793_f64).to_bits() as i64)) { 119 } else { 120 });
        }
        119 => {
            let _ = (((l.v73 as i64).wrapping_add(0_i64)), (((l.v73 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
            l.v74 = ((l.v130 as i64) as i128);
            l.v75 = ((l.v142 as i64) as i128);
            l.v76 = ((l.v140 as i64) as i128);
            l.v77 = ((l.v138 as i64) as i128);
            l.v78 = ((l.v132 as i64) as i128);
            l.v79 = ((l.v136 as i64) as i128);
            return Some(123);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xa775e0 | source=crates/kr-entity/src/sys.rs:234 | blocks=120..142
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a775e0_part3(l: &mut LocalsA775E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v75 = ((l.v142 as i64) as i128);
            l.v76 = ((l.v140 as i64) as i128);
            l.v77 = ((l.v138 as i64) as i128);
            l.v78 = ((l.v132 as i64) as i128);
            l.v79 = ((l.v136 as i64) as i128);
            return Some(if (((l.v73 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 121 } else { 122 });
        }
        121 => {
            let _ = (((l.v73 as i64).wrapping_add(0_i64)), (((l.v73 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            return Some(122);
        }
        122 => {
            l.v74 = ((l.v130 as i64) as i128);
            return Some(123);
        }
        123 => {
            l.v80 = (_mm_unpacklo_pd(&[(l.v127 as i64), (l.v73 as i64)]) as i128);
            let _ = (((l.v75 as i64).wrapping_add(0_i64)), (((l.v75 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v74 as i64).wrapping_add(0_i64)))));
            l.v81 = ((l.v151 as i64) as i128);
            let _ = ((l.v70.wrapping_add(l.v72)), _mm_add_pd(&[_mm_mul_pd(&[_mm_sub_pd(&[(l.v77 as i64), (l.v76 as i64)]), (l.v151 as i64)]), (l.v76 as i64)]));
            let _ = ((l.v70.wrapping_add((l.v72.wrapping_add(32_i64)))), _mm_add_pd(&[_mm_unpacklo_pd(&[(l.v79 as i64), (l.v134 as i64)]), _mm_mul_pd(&[(l.v80 as i64), (l.v81 as i64)])]));
            let _ = ((l.v70.wrapping_add((l.v72.wrapping_add(16_i64)))), _mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v75 as i64), (l.v78 as i64)]), (l.v81 as i64)]), (l.v74 as i64)]));
            l.v72 = (l.v72 as i64).wrapping_add(48_i64);
            l.v71 = (l.v71 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v71 as i64) != 0_i64) { 108 } else { 124 });
        }
        124 => {
            l.v7 = l.v148;
            l.v64 = ((l.v145 as i64) as u64);
            l.v59 = l.v147;
            l.v63 = l.v146;
            return Some(126);
        }
        125 => {
            l.v70 = 8_i64;
            return Some(126);
        }
        126 => {
            l.v104 = (l.v63.wrapping_add(l.v7));
            l.v141 = (l.v59 as i128);
            l.v131 = ((l.v59.wrapping_add(16_i64)) as i128);
            l.v139 = (l.v104 as i128);
            l.v143 = ((l.v104.wrapping_add(16_i64)) as i128);
            let _ = (((l.v105 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v104.wrapping_add(24_i64))]); 0_i64 }).wrapping_sub((l.v59.wrapping_add(24_i64)))), 0_i64]));
            return Some(if (((l.v105 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 127 } else { 130 });
        }
        127 => {
            return Some(if (((l.v105 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 128 } else { 129 });
        }
        128 => {
            let _ = (((l.v105 as i64).wrapping_add(0_i64)), (((l.v105 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            return Some(129);
        }
        129 => {
            return Some(131);
        }
        130 => {
            let _ = (((l.v105 as i64).wrapping_add(0_i64)), (((l.v105 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
            return Some(131);
        }
        131 => {
            l.v133 = ((l.v105 as i64) as i128);
            l.v137 = ((l.v59.wrapping_add(32_i64)) as i128);
            let _ = (((l.v106 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v104.wrapping_add(32_i64))]); 0_i64 }).wrapping_sub(((l.v137 as i64).wrapping_add(0_i64)))), 0_i64]));
            return Some(if (((l.v106 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 132 } else { 135 });
        }
        132 => {
            return Some(if (((l.v106 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 133 } else { 134 });
        }
        133 => {
            let _ = (((l.v106 as i64).wrapping_add(0_i64)), (((l.v106 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            return Some(134);
        }
        134 => {
            return Some(136);
        }
        135 => {
            let _ = (((l.v106 as i64).wrapping_add(0_i64)), (((l.v106 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
            return Some(136);
        }
        136 => {
            l.v128 = ((l.v106 as i64) as i128);
            l.v135 = ((l.v59.wrapping_add(40_i64)) as i128);
            let _ = (((l.v107 as i64).wrapping_add(0_i64)), sub_1fa2670(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v104.wrapping_add(40_i64))]); 0_i64 }).wrapping_sub(((l.v135 as i64).wrapping_add(0_i64)))), 0_i64]));
            return Some(if (((l.v107 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 137 } else { 140 });
        }
        137 => {
            l.v108 = l.a1;
            l.v109 = ((l.v131 as i64) as i128);
            l.v110 = ((l.v143 as i64) as i128);
            l.v111 = ((l.v141 as i64) as i128);
            l.v112 = ((l.v139 as i64) as i128);
            l.v113 = ((l.v133 as i64) as i128);
            l.v114 = ((l.v137 as i64) as i128);
            l.v115 = ((l.v128 as i64) as i128);
            return Some(if (((l.v107 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 138 } else { 139 });
        }
        138 => {
            let _ = (((l.v107 as i64).wrapping_add(0_i64)), (((l.v107 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
            return Some(139);
        }
        139 => {
            return Some(141);
        }
        140 => {
            let _ = (((l.v107 as i64).wrapping_add(0_i64)), (((l.v107 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
            l.v108 = l.a1;
            l.v109 = ((l.v131 as i64) as i128);
            l.v110 = ((l.v143 as i64) as i128);
            l.v111 = ((l.v141 as i64) as i128);
            l.v112 = ((l.v139 as i64) as i128);
            l.v113 = ((l.v133 as i64) as i128);
            l.v114 = ((l.v137 as i64) as i128);
            l.v115 = ((l.v128 as i64) as i128);
            return Some(141);
        }
        141 => {
            l.v116 = (_mm_unpacklo_pd(&[(l.v115 as i64), (l.v107 as i64)]) as i128);
            let _ = (((l.v110 as i64).wrapping_add(0_i64)), (((l.v110 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v109 as i64).wrapping_add(0_i64)))));
            l.v117 = (_mm_unpacklo_pd(&[(l.v149 as i64), (l.v149 as i64)]) as i128);
            let _ = (l.v108, _mm_add_pd(&[_mm_mul_pd(&[_mm_sub_pd(&[(l.v112 as i64), (l.v111 as i64)]), (l.v117 as i64)]), (l.v111 as i64)]));
            let _ = ((l.v108.wrapping_add(32_i64)), _mm_add_pd(&[_mm_unpacklo_pd(&[(l.v114 as i64), (l.v135 as i64)]), _mm_mul_pd(&[(l.v117 as i64), (l.v116 as i64)])]));
            let _ = ((l.v108.wrapping_add(16_i64)), _mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v110 as i64), (l.v113 as i64)]), (l.v117 as i64)]), (l.v109 as i64)]));
            let _ = ((l.v108.wrapping_add(48_i64)), (l.v64 as i64));
            let _ = ((l.v108.wrapping_add(56_i64)), l.v70);
            let _ = ((l.v108.wrapping_add(64_i64)), (l.v64 as i64));
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa775e0 | size=2814B | source=crates/kr-entity/src/sys.rs:234
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:234 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a775e0(mut a1: i64, mut a2: i64, mut a3: f64) {
    let mut l = LocalsA775E0 {
        a1,
        a2,
        a3,
        v10: 0_i64,
        v100: 0_u64,
        v101: 0_u64,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i64,
        v109: 0_i128,
        v11: 0.0_f64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_u64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_u64,
        v123: 0_i64,
        v124: 0_i64,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0.0_f64,
        v13: 0_u64,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0.0_f64,
        v145: 0_u64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i128,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0.0_f64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: false,
        v23: 0_u64,
        v24: 0.0_f64,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0.0_f64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0.0_f64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i64,
        v49: 0_i128,
        v5: 0_u64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_u64,
        v55: 0_u64,
        v56: 0_u64,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_u64,
        v61: 0_u64,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0.0_f64,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_u64,
        v87: 0_u64,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_u64,
        v92: 0_i64,
        v93: 0_u64,
        v94: 0_u64,
        v95: 0_i64,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a775e0_part0(&mut l, _pc),
            1 => sub_a775e0_part1(&mut l, _pc),
            2 => sub_a775e0_part2(&mut l, _pc),
            3 => sub_a775e0_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x105ce80 | source=crates/kr-entity/src/sys.rs:481 | blocks=67 | chunks=2
#[allow(dead_code)]
struct Locals105CE80 {
    a1: i64,
    a2: i64,
    a3: i64,
    i: i64,
    src: i64,
    v11: i64,
    v12: i32,
    v13: u64,
    v15: i64,
    v16: i64,
    v17: i128,
    v18: i128,
    v20: u64,
    v21: i128,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: u64,
    v31: u64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i8,
    v41: i64,
    v42: i32,
    v44: i64,
    v45: f64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i8,
    _ret: i64,
}

// split-helper 1/2 | addr=0x105ce80 | source=crates/kr-entity/src/sys.rs:481 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_105ce80_part0(l: &mut Locals105CE80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = l.a2;
            l.v5 = (l.a2.wrapping_add(1032_i64));
            return Some(if (l.v5 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(20);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v6 = (l.v4.wrapping_add(130_i64));
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 18 });
        }
        5 => {
            l.v7 = (4_i64.wrapping_mul((l.v5.wrapping_add(7182_i64))));
            l.v8 = -1_i64;
            return Some(6);
        }
        6 => {
            return Some(if (l.v7 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            l.v8 = (l.v5.wrapping_add(7182_i64));
            return Some(14);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v9 = (((if (l.a3 > (l.v5.wrapping_add(((4_i64.wrapping_mul(l.v8)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.a3 < (l.v5.wrapping_add(((4_i64.wrapping_mul(l.v8)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v7 = (l.v7 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v9 as i64) == 1_i64) { 6 } else { 10 });
        }
        10 => {
            return Some(if ((l.v9 as i64) == 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(18);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if (0_i64 == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(20);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v5 = (l.v5.wrapping_add(((8_i64.wrapping_mul(l.v8)).wrapping_add(7184_i64))));
            return Some(4);
        }
        18 => {
            return Some(if ((l.v5.wrapping_add(((648_i64.wrapping_mul(l.v8)).wrapping_add(648_i64)))) != 1_i64) { 19 } else { 22 });
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = (l.a1, -1_i64);
            l._ret = l.a1;
            return None;
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v11 = (l.v5.wrapping_add(((648_i64.wrapping_mul(l.v8)).wrapping_add(8_i64))));
            return Some(if ((l.v4.wrapping_add(174_i64)) != 0_i64) { 23 } else { 47 });
        }
        23 => {
            l.v12 = (l.a3 as i32);
            l.v13 = (sub_109d660(&[(0_i64.wrapping_add(175_i64)), (0_i64.wrapping_add(176_i64)), l.a3]) as u64);
            l.v15 = (l.v4.wrapping_add(171_i64));
            l.v16 = (l.v4.wrapping_add(172_i64));
            l.v17 = (_mm_cvtsi32_si128(&[((l.v13 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v18 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v17 as i64), (l.v17 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(24);
        }
        24 => {
            return Some(if true { 25 } else { 34 });
        }
        25 => {
            l.v20 = ((l.v16 & (l.v13 as i64)) as u64);
            l.v21 = (_mm_loadu_si128(&[(l.v15.wrapping_add((l.v20 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v21 as i64), (l.v18 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 27 } else { 29 });
        }
        26 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(24);
        }
        27 => {
            return Some(34);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v21 as i64), -1_i64])]) != 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(48);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v13 = ((l.i.wrapping_add(((l.v20 as i64).wrapping_add(16_i64)))) as u64);
            return Some(24);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if true { 36 } else { 43 });
        }
        36 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v23 = (-80_i64.wrapping_mul((l.v16 & ((l.v20 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v12 as i64) == (l.v15.wrapping_add((l.v23.wrapping_sub(80_i64))))) { 37 } else { 39 });
        }
        37 => {
            return Some(43);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x105ce80 | source=crates/kr-entity/src/sys.rs:481 | blocks=40..67
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_105ce80_part1(l: &mut Locals105CE80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_105d1e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            return Some(30);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(35);
        }
        43 => {
            l.v44 = (l.v23.wrapping_add(l.v15));
            l.v24 = (l.v44.wrapping_sub(72_i64));
            l.v25 = (l.v44.wrapping_sub(64_i64));
            l.v26 = (l.v44.wrapping_sub(56_i64));
            l.v27 = (l.v44.wrapping_sub(48_i64));
            l.v28 = (l.v44.wrapping_sub(40_i64));
            l.v29 = (l.v44.wrapping_sub(32_i64));
            l.v30 = ((l.v11.wrapping_add(488_i64)) as u64);
            l.v31 = ((l.v4.wrapping_add(97_i64)) as u64);
            return Some(if ((l.v30 as i64) >= (l.v31 as i64)) { 44 } else { 46 });
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(46);
        }
        46 => {
            return Some(52);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v24 = (l.v11.wrapping_add(512_i64));
            l.v25 = (l.v11.wrapping_add(520_i64));
            l.v26 = (l.v11.wrapping_add(528_i64));
            l.v27 = (l.v11.wrapping_add(536_i64));
            l.v28 = (l.v11.wrapping_add(544_i64));
            l.v29 = (l.v11.wrapping_add(552_i64));
            l.v30 = ((l.v11.wrapping_add(488_i64)) as u64);
            l.v31 = ((l.v4.wrapping_add(97_i64)) as u64);
            return Some(if ((l.v30 as i64) >= (l.v31 as i64)) { 49 } else { 51 });
        }
        49 => {
            return Some(45);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v52 = l.v29;
            l.v51 = l.v28;
            l.v50 = l.v27;
            l.v49 = l.v26;
            l.v48 = l.v25;
            l.v47 = l.v24;
            l.v32 = (l.v4.wrapping_add(96_i64));
            l.v33 = ((l.v32.wrapping_add(((200_i64.wrapping_mul((l.v30 as i64))).wrapping_add(16_i64)))) as u64);
            l.v34 = 1_i64;
            l.v35 = 1_i64;
            return Some(if ((l.v33 as i64) != 0_i64) { 53 } else { 57 });
        }
        53 => {
            l.v36 = (l.v32.wrapping_add(((200_i64.wrapping_mul((l.v30 as i64))).wrapping_add(8_i64))));
            l.v37 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v32.wrapping_add(((200_i64.wrapping_mul((l.v30 as i64))).wrapping_add(16_i64))))]); 0_i64 })]);
            return Some(if (l.v37 == 0_i64) { 54 } else { 56 });
        }
        54 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(65);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v35 = l.v37;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(57);
        }
        57 => {
            l.v36 = (l.v11.wrapping_add(200_i64));
            return Some(if (l.v36 == 0_i64) { 58 } else { 61 });
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v39 = (l.v11.wrapping_add(504_i64));
            l.v40 = ((l.v11.wrapping_add(640_i64)) as i8);
            l.v41 = (l.v11.wrapping_add(8_i64));
            l.v42 = ((l.v11 & (if (l.v41 >= 0_i64) { 1_i64 } else { 0_i64 })) as i32);
            let _ = (l.a1, (l.v33 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), l.v35);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v33 as i64));
            let _ = ((l.a1.wrapping_add(24_i64)), l.v36);
            let _ = ((l.a1.wrapping_add(32_i64)), l.v34);
            let _ = ((l.a1.wrapping_add(40_i64)), l.v36);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v42 as i64));
            let _ = ((l.a1.wrapping_add(52_i64)), l.v41);
            let _ = ((l.a1.wrapping_add(56_i64)), l.v39);
            let _ = ((l.a1.wrapping_add(64_i64)), l.v47);
            let _ = ((l.a1.wrapping_add(72_i64)), l.v48);
            let _ = ((l.a1.wrapping_add(80_i64)), l.v49);
            let _ = ((l.a1.wrapping_add(88_i64)), l.v51);
            let _ = ((l.a1.wrapping_add(96_i64)), l.v50);
            let _ = ((l.a1.wrapping_add(104_i64)), l.v52);
            let _ = ((l.a1.wrapping_add(112_i64)), (l.v40 as i64));
            l._ret = l.a1;
            return None;
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.src = (l.v11.wrapping_add(192_i64));
            l.v38 = malloc(&[0_i64]);
            return Some(if (l.v38 != 0_i64) { 62 } else { 64 });
        }
        62 => {
            l.v34 = l.v38;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(59);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v45 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            l._ret = sub_105d1e0(&[0_i64]);
            return None;
        }
        66 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x105ce80 | size=857B | source=crates/kr-entity/src/sys.rs:481
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_105ce80(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = Locals105CE80 {
        a1,
        a2,
        a3,
        i: 0_i64,
        src: 0_i64,
        v11: 0_i64,
        v12: 0_i32,
        v13: 0_u64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i128,
        v18: 0_i128,
        v20: 0_u64,
        v21: 0_i128,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i8,
        v41: 0_i64,
        v42: 0_i32,
        v44: 0_i64,
        v45: 0.0_f64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i8,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_105ce80_part0(&mut l, _pc),
            1 => sub_105ce80_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x105d480 | size=655B | source=crates/kr-entity/src/sys.rs:481
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_105d480(mut a1: i64, mut a2: u32, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: i64) -> i8 {
    let mut s2a: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i8 = 0_i8;
    let mut v18: u64 = 0_u64;
    let mut v19: u64 = 0_u64;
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
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_105d710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c93d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v9 = a1;
                v10 = (a1.wrapping_add(1032_i64));
                _pc = if (v10 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                return (0_i64 as i8);
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v13 = (v9.wrapping_add(130_i64));
                _pc = 4;
            }
            4 => {
                v14 = (4_i64.wrapping_mul((v10.wrapping_add(7182_i64))));
                v15 = -1_i64;
                _pc = 5;
            }
            5 => {
                _pc = if (v14 == 0_i64) { 6 } else { 12 };
            }
            6 => {
                v15 = (v10.wrapping_add(7182_i64));
                _pc = 7;
            }
            7 => {
                _pc = if (0_i64 == 0_i64) { 8 } else { 10 };
            }
            8 => {
                return (0_i64 as i8);
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v10 = (v10.wrapping_add(((8_i64.wrapping_mul(v15)).wrapping_add(7184_i64))));
                _pc = 4;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v16 = (((if ((a2 as i64) > (v10.wrapping_add(((4_i64.wrapping_mul(v15)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((a2 as i64) < (v10.wrapping_add(((4_i64.wrapping_mul(v15)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
                v15 = (v15 as i64).wrapping_add(1_i64) as i64;
                v14 = (v14 as i64).wrapping_sub(4_i64);
                _pc = if ((v16 as i64) == 1_i64) { 5 } else { 13 };
            }
            13 => {
                _pc = if ((v16 as i64) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 7;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if ((v10.wrapping_add(((648_i64.wrapping_mul(v15)).wrapping_add(648_i64)))) != 1_i64) { 17 } else { 19 };
            }
            17 => {
                return (0_i64 as i8);
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v18 = (((648_i64.wrapping_mul(v15)).wrapping_add((v10.wrapping_add(496_i64)))) as u64);
                v19 = ((v9.wrapping_add(97_i64)) as u64);
                _pc = if ((v18 as i64) >= (v19 as i64)) { 20 } else { 21 };
            }
            20 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 21;
            }
            21 => {
                v20 = (v9.wrapping_add(96_i64));
                v21 = (v20.wrapping_add(((200_i64.wrapping_mul((v18 as i64))).wrapping_add(40_i64))));
                _pc = if (v21 == 0_i64) { 22 } else { 24 };
            }
            22 => {
                return (0_i64 as i8);
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v46 = a1;
                v22 = (v20.wrapping_add(((200_i64.wrapping_mul((v18 as i64))).wrapping_add(32_i64))));
                v23 = (408_i64.wrapping_mul(v21));
                v24 = 0_i64;
                _pc = 25;
            }
            25 => {
                _pc = if (((v22.wrapping_add((v24.wrapping_add(72_i64)))) == -1_i64) || (((v22.wrapping_add((v24.wrapping_add(88_i64)))) != a4) || ((bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v22.wrapping_add((v24.wrapping_add(80_i64))))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) || ((v22.wrapping_add((v24.wrapping_add(288_i64)))) == -1_i64)))) { 26 } else { 30 };
            }
            26 => {
                v24 = (v24 as i64).wrapping_add(408_i64);
                _pc = if (v23 == v24) { 27 } else { 29 };
            }
            27 => {
                return (0_i64 as i8);
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 25;
            }
            30 => {
                _pc = if (a4 < 0_i64) { 31 } else { 33 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
                _pc = 33;
            }
            33 => {
                v28 = (v46.wrapping_add(56_i64));
                _pc = if (a4 == 0_i64) { 34 } else { 51 };
            }
            34 => {
                v32 = 1_i64;
                v30 = a6;
                v31 = a5;
                _pc = 35;
            }
            35 => {
                _pc = if (v31 != 0_i64) { 36 } else { 46 };
            }
            36 => {
                _pc = if (v30 < 0_i64) { 37 } else { 39 };
            }
            37 => {
                _pc = 32;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                s2a = v32;
                _pc = if (v30 != 0_i64) { 40 } else { 44 };
            }
            40 => {
                v34 = sub_308640(&[0_i64, 0_i64]);
                _pc = if (v34 == 0_i64) { 41 } else { 43 };
            }
            41 => {
                _pc = 55;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                v32 = v34;
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
                _pc = 45;
            }
            44 => {
                v32 = 1_i64;
                v30 = 0_i64;
                _pc = 45;
            }
            45 => {
                _pc = 47;
            }
            46 => {
                s2a = v32;
                v30 = -1_i64;
                _pc = 47;
            }
            47 => {
                v35 = (v28.wrapping_add(2_i64));
                _pc = if (v35 == v28) { 48 } else { 49 };
            }
            48 => {
                let _ = sub_1c93d0(&[0_i64]);
                _pc = 49;
            }
            49 => {
                v36 = (v28.wrapping_add(1_i64));
                v37 = (9_i64.wrapping_mul(v35));
                let _ = ((v36.wrapping_add((8_i64.wrapping_mul(v37)))), a4);
                let _ = ((v36.wrapping_add(((8_i64.wrapping_mul(v37)).wrapping_add(8_i64)))), s2a);
                let _ = ((v36.wrapping_add(((8_i64.wrapping_mul(v37)).wrapping_add(16_i64)))), a4);
                let _ = ((v36.wrapping_add(((8_i64.wrapping_mul(v37)).wrapping_add(24_i64)))), v30);
                let _ = ((v36.wrapping_add(((8_i64.wrapping_mul(v37)).wrapping_add(32_i64)))), v32);
                let _ = ((v36.wrapping_add(((8_i64.wrapping_mul(v37)).wrapping_add(40_i64)))), v30);
                let _ = ((v36.wrapping_add(((8_i64.wrapping_mul(v37)).wrapping_add(48_i64)))), (a2 as i64));
                let _ = ((v36.wrapping_add(((8_i64.wrapping_mul(v37)).wrapping_add(56_i64)))), a8);
                let _ = ((v36.wrapping_add(((8_i64.wrapping_mul(v37)).wrapping_add(64_i64)))), (a7 as i64));
                let _ = ((v28.wrapping_add(2_i64)), (v35.wrapping_add(1_i64)));
                return (1_i64 as i8);
            }
            50 => {
                _pc = 51;
            }
            51 => {
                v29 = sub_308640(&[0_i64, 0_i64]);
                v30 = a6;
                v31 = a5;
                _pc = if (v29 != 0_i64) { 52 } else { 54 };
            }
            52 => {
                v32 = v29;
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
                _pc = 35;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                let _ = sub_16c973(&[0_i64, 0_i64]);
                _pc = 55;
            }
            55 => {
                let _ = sub_16c973(&[0_i64, 0_i64]);
                return (sub_105d710(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// split-locals | addr=0xa78b10 | source=crates/kr-entity/src/sys.rs:702 | blocks=179 | chunks=5
#[allow(dead_code)]
struct LocalsA78B10 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    src: i64,
    v10: i128,
    v100: i64,
    v101: i64,
    v102: i128,
    v103: i8,
    v104: u64,
    v105: i64,
    v106: f64,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: u64,
    v110: i128,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i64,
    v115: u32,
    v116: i32,
    v117: i16,
    v118: bool,
    v119: i16,
    v12: i64,
    v120: i128,
    v121: i128,
    v122: i128,
    v13: f64,
    v14: i128,
    v15: i64,
    v16: i64,
    v17: i128,
    v18: f64,
    v19: u32,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i8,
    v27: i64,
    v28: f64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: bool,
    v37: i64,
    v38: i64,
    v39: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: u64,
    v50: i128,
    v51: i128,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: u64,
    v58: u64,
    v59: i64,
    v6: i64,
    v60: i128,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i128,
    v75: i64,
    v76: i128,
    v77: i64,
    v79: u64,
    v8: i64,
    v80: i128,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i128,
    v86: i128,
    v87: i64,
    v88: i128,
    v89: i64,
    v9: f64,
    v90: i64,
    v91: i128,
    v92: i64,
    v93: i128,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i128,
}

// split-helper 1/5 | addr=0xa78b10 | source=crates/kr-entity/src/sys.rs:702 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a78b10_part0(l: &mut LocalsA78B10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a1.wrapping_add(392_i64)) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if (l.a2 != -9223372036854775801_i64) { 4 } else { 6 });
        }
        4 => {
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v5 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v5 as i64) == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v6 = (l.a2.wrapping_add(2_i64));
            l.v7 = ((l.v6 ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v7 as i64) {
                0_i64 => 11, /* unrecovered variant at 0xa78b10 */
                _ => 33, /* unrecovered default arm at 0xa78b10 */
            });
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v9 = ((l.v6.wrapping_add(8_i64)) as f64);
            return Some(if ((l.v5 as i64) == 1_i64) { 12 } else { 14 });
        }
        12 => {
            return None;
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(41);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v9 = ((l.v6.wrapping_add(8_i64)) as f64);
            return Some(if ((l.v5 as i64) == 1_i64) { 17 } else { 19 });
        }
        17 => {
            return None;
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(41);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v8 = (l.v6.wrapping_add(16_i64));
            return Some(if ((l.v6.wrapping_add(8_i64)) != 0_i64) { 22 } else { 28 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v9 = (l.v8 as f64);
            return Some(if ((l.v5 as i64) == 1_i64) { 24 } else { 26 });
        }
        24 => {
            return None;
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(41);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v10 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v8, 0_i64]), 0_i64]) as i128);
            l.v9 = (((_mm_unpackhi_pd(&[(l.v10 as i64), (l.v10 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v10 as i64).wrapping_add(0_i64)))) as f64);
            return Some(if ((l.v5 as i64) == 1_i64) { 29 } else { 31 });
        }
        29 => {
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(41);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if (l.v6 != -9223372036854775806_i64) { 34 } else { 36 });
        }
        34 => {
            return None;
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v8 = (l.v6.wrapping_add(16_i64));
            return Some(if ((l.v8 < 0_i64) && ((l.v6.wrapping_add(8_i64)) == 0_i64)) { 37 } else { 39 });
        }
        37 => {
            return None;
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(23);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xa78b10 | source=crates/kr-entity/src/sys.rs:702 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a78b10_part1(l: &mut LocalsA78B10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v11 = (((l.v6.wrapping_add(40_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v11 as i64) {
                0_i64 => 43, /* unrecovered variant at 0xa78b10 */
                _ => 53, /* unrecovered default arm at 0xa78b10 */
            });
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v13 = ((l.v6.wrapping_add(48_i64)) as f64);
            return Some(61);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v13 = ((l.v6.wrapping_add(48_i64)) as f64);
            return Some(61);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v12 = (l.v6.wrapping_add(56_i64));
            return Some(if ((l.v6.wrapping_add(48_i64)) != 0_i64) { 48 } else { 51 });
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v13 = (l.v12 as f64);
            return Some(61);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v14 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v12, 0_i64]), 0_i64]) as i128);
            l.v13 = (((_mm_unpackhi_pd(&[(l.v14 as i64), (l.v14 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v14 as i64).wrapping_add(0_i64)))) as f64);
            return Some(61);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(if ((l.v6.wrapping_add(40_i64)) != -9223372036854775806_i64) { 54 } else { 56 });
        }
        54 => {
            return None;
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v12 = (l.v6.wrapping_add(56_i64));
            return Some(if ((l.v12 < 0_i64) && ((l.v6.wrapping_add(48_i64)) == 0_i64)) { 57 } else { 59 });
        }
        57 => {
            return None;
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(49);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v15 = (l.v13 as i64);
            return Some(if ((l.v13 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 62 } else { 63 });
        }
        62 => {
            l.v15 = 9223372036854775807_i64;
            return Some(63);
        }
        63 => {
            l.v16 = (l.a1.wrapping_add(16_i64));
            return Some(if (l.v16 != 0_i64) { 64 } else { 178 });
        }
        64 => {
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), fmax(&[((0.0_f64).to_bits() as i64), (l.v9 as i64)]));
            l.v18 = (fmin(&[((4294967295.0_f64).to_bits() as i64), ((l.v17 as i64).wrapping_add(0_i64))]) as f64);
            l.v19 = ((l.v18 as i64) as u32);
            l.v20 = (200_i64.wrapping_mul(l.v16));
            l.v21 = (0_i64 as u64);
            l.v22 = 0_i64;
            return Some(65);
        }
        65 => {
            return Some(if (((l.a1.wrapping_add(8_i64)).wrapping_add((l.v22.wrapping_add(104_i64)))) != l.v15) { 66 } else { 70 });
        }
        66 => {
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as u64;
            l.v22 = (l.v22 as i64).wrapping_add(200_i64);
            return Some(if (l.v20 == l.v22) { 67 } else { 69 });
        }
        67 => {
            return None;
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(65);
        }
        70 => {
            l.v75 = (l.a1.wrapping_add(272_i64));
            l.v23 = (l.a1.wrapping_add(272_i64));
            l.v69 = (l.v18 as i64);
            return Some(if (l.v23 != 0_i64) { 71 } else { 87 });
        }
        71 => {
            l.v24 = (l.a1.wrapping_add(280_i64));
            return Some(72);
        }
        72 => {
            l.a5 = (4_i64.wrapping_mul((l.v23.wrapping_add(7182_i64))));
            l.v20 = -1_i64;
            return Some(73);
        }
        73 => {
            return Some(if (l.a5 == 0_i64) { 74 } else { 80 });
        }
        74 => {
            l.v20 = (l.v23.wrapping_add(7182_i64));
            return Some(75);
        }
        75 => {
            return Some(if (0_i64 == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(88);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v23 = (l.v23.wrapping_add(((8_i64.wrapping_mul(l.v20)).wrapping_add(7184_i64))));
            return Some(72);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xa78b10 | source=crates/kr-entity/src/sys.rs:702 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a78b10_part2(l: &mut LocalsA78B10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7a260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7a4e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v25 = (((if ((l.v19 as i64) > (l.v23.wrapping_add(((4_i64.wrapping_mul(l.v20)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v19 as i64) < (l.v23.wrapping_add(((4_i64.wrapping_mul(l.v20)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v20 = (l.v20 as i64).wrapping_add(1_i64) as i64;
            l.a5 = (l.a5 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v25 as i64) == 1_i64) { 73 } else { 81 });
        }
        81 => {
            return Some(if ((l.v25 as i64) != 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(75);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v27 = l.a1;
            let _ = sub_a79550(&[0_i64, 0_i64, 0_i64, 0_i64, l.a5]);
            return Some(if ((l.v120 as i64) != 2_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_a79890(&[0_i64]);
            return Some(86);
        }
        86 => {
            l.a1 = l.v27;
            l.v19 = (l.v69 as u32);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v28 = (((0.0_f64).to_bits() as i64) as f64);
            l.v29 = 8_i64;
            l.v30 = 1_i64;
            l.v68 = l.a1;
            return Some(if ((l.v5 as i64) < 3_i64) { 89 } else { 90 });
        }
        89 => {
            l.v33 = 0_i64;
            return Some(175);
        }
        90 => {
            l.v31 = (((l.v6.wrapping_add(80_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v31 as i64) {
                0_i64 => 92, /* unrecovered variant at 0xa78b10 */
                _ => 164, /* unrecovered default arm at 0xa78b10 */
            });
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v18 = ((l.v6.wrapping_add(88_i64)) as f64);
            return Some(101);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v18 = ((l.v6.wrapping_add(88_i64)) as f64);
            return Some(101);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v32 = (l.v6.wrapping_add(96_i64));
            return Some(if ((l.v6.wrapping_add(88_i64)) != 0_i64) { 97 } else { 100 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v18 = (l.v32 as f64);
            return Some(101);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v17 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v32, 0_i64]), 0_i64]) as i128);
            l.v18 = (((_mm_unpackhi_pd(&[(l.v17 as i64), (l.v17 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v17 as i64).wrapping_add(0_i64)))) as f64);
            return Some(101);
        }
        101 => {
            l.v38 = (l.v18 as i64);
            return Some(if ((l.v18 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 102 } else { 103 });
        }
        102 => {
            l.v38 = 9223372036854775807_i64;
            return Some(103);
        }
        103 => {
            l.v33 = l.v38;
            return Some(if ((l.v5 as i64) == 3_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(176);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v70 = l.v33;
            let _ = sub_a79c00(&[0_i64, (0_i64.wrapping_add(120_i64)), 0_i64, 0_i64, l.a5, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            l.v29 = ((l.v120 as i64).wrapping_add(1_i64));
            l.v34 = (l.v120 as i64);
            l.v35 = (l.v121 as i64);
            return Some(if ((l.v5 as i64) == 4_i64) { 108 } else { 125 });
        }
        108 => {
            l.v36 = (0_i64 != 0_i64);
            l.v37 = 0_i64;
            l.a1 = l.v68;
            l.v19 = (l.v69 as u32);
            l.v28 = (((0.0_f64).to_bits() as i64) as f64);
            l.v30 = 1_i64;
            l.v33 = l.v70;
            return Some(109);
        }
        109 => {
            l.v79 = (-9223372036854775808_i64 as u64);
            l.v115 = ((l.v19 as i64) as u32);
            l.v104 = ((l.v21 as i64) as u64);
            let _ = ((l.v82.wrapping_add(23_i64)), l.v37);
            let _ = ((l.v82.wrapping_add(24_i64)), l.v30);
            let _ = ((l.v82.wrapping_add(25_i64)), l.v37);
            l.v103 = (0_i64 as i8);
            l.v117 = (1_i64 as i16);
            l.v118 = ((l.v36 as i64) != 0_i64);
            let _ = ((l.v82.wrapping_add(26_i64)), l.v34);
            l.v83 = l.v29;
            l.v84 = l.v35;
            l.v105 = l.v33;
            l.v106 = ((l.v28 as i64) as f64);
            let _ = ((l.v85 as i64), 0_i64);
            l.v107 = (0_i64 as i128);
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            l.v111 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            let _ = (((l.v85 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v82.wrapping_add(0_i64)), 0_i64);
            l.v119 = (0_i64 as i16);
            l.v116 = (0_i64 as i32);
            l.v86 = (0_i64 as i128);
            l.v113 = (0_i64 as i128);
            l.v114 = 0_i64;
            l.v87 = 8_i64;
            l.v88 = (0_i64 as i128);
            l.v89 = 0_i64;
            l.v90 = 8_i64;
            l.v91 = (0_i64 as i128);
            l.v92 = 8_i64;
            l.v93 = (0_i64 as i128);
            l.v94 = 0_i64;
            l.v95 = 8_i64;
            l.v97 = 0_i64;
            let _ = memset(&[l.v96, 0_i64, 0_i64]);
            l.v98 = 8_i64;
            let _ = ((l.v82.wrapping_add(2_i64)), 0_i64);
            l.v99 = (0_i64 as i128);
            l.v100 = 0_i64;
            l.v101 = 8_i64;
            let _ = ((l.v82.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(14_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(16_i64)), 0_i64);
            l.v102 = (0_i64 as i128);
            l.v39 = ((l.a1.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v21 as i64) >= (l.v39 as i64)) { 110 } else { 111 });
        }
        110 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(111);
        }
        111 => {
            l.v40 = (l.a1.wrapping_add(8_i64));
            l.v41 = (200_i64.wrapping_mul((l.v21 as i64)));
            l.v42 = (l.v40.wrapping_add(((200_i64.wrapping_mul((l.v21 as i64))).wrapping_add(32_i64))));
            l.v71 = l.v40;
            l.v72 = l.v41;
            l.v43 = (l.v40.wrapping_add((l.v41.wrapping_add(40_i64))));
            l.v112 = (0_i64 as i128);
            l.v111 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            let _ = sub_a724b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v109 = ((l.v122 as i64) as i128);
            l.v108 = ((l.v121 as i64) as i128);
            l.v107 = ((l.v120 as i64) as i128);
            l.v76 = ((l.v85 as i64) as i128);
            l.v77 = 0_i64;
            return Some(if (l.v43 != 0_i64) { 112 } else { 117 });
        }
        112 => {
            l.v44 = (408_i64.wrapping_mul(l.v43));
            l.v45 = l.v83;
            l.v46 = l.v84;
            l.v47 = 0_i64;
            l.v48 = 0_i64;
            return Some(113);
        }
        113 => {
            let _ = sub_a79e80(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v48 == (l.v76 as i64)) { 114 } else { 115 });
        }
        114 => {
            let _ = sub_1a3f20(&[0_i64]);
            return Some(115);
        }
        115 => {
            l.v42 = (l.v42 as i64).wrapping_add(408_i64);
            l.v49 = ((l.v76 as i64).wrapping_add(1_i64));
            l.v50 = ((l.v120 as i64) as i128);
            l.v51 = ((l.v121 as i64) as i128);
            let _ = ((((l.v76 as i64).wrapping_add(1_i64)).wrapping_add((l.v47.wrapping_add(32_i64)))), (l.v122 as i64));
            let _ = ((l.v49.wrapping_add((l.v47.wrapping_add(16_i64)))), (l.v51 as i64));
            let _ = ((l.v49.wrapping_add(l.v47)), (l.v50 as i64));
            l.v77 = 0_i64;
            l.v47 = (l.v47 as i64).wrapping_add(48_i64);
            l.v44 = (l.v44 as i64).wrapping_sub(408_i64);
            return Some(if (l.v44 != 0_i64) { 113 } else { 116 });
        }
        116 => {
            return Some(117);
        }
        117 => {
            let _ = ((l.v86 as i64), l.v77);
            l.v85 = ((l.v76 as i64) as i128);
            return Some(if ((l.v68.wrapping_add(394_i64)) == 0_i64) { 118 } else { 119 });
        }
        118 => {
            l.v112 = ((l.v109 as i64) as i128);
            l.v111 = ((l.v108 as i64) as i128);
            l.v110 = ((l.v107 as i64) as i128);
            return Some(119);
        }
        119 => {
            let _ = sub_a7a260(&[0_i64]);
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v72.wrapping_add((l.v71.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v72.wrapping_add((l.v71.wrapping_add(16_i64))))]); 0_i64 })]);
            let _ = sub_a7a4e0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v120 as i64) != 2_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xa78b10 | source=crates/kr-entity/src/sys.rs:702 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a78b10_part3(l: &mut LocalsA78B10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_a79890(&[0_i64]);
            return Some(121);
        }
        121 => {
            l.v52 = l.v68;
            l.v53 = (l.v68.wrapping_add(216_i64));
            return Some(if (l.v53 == (l.v68.wrapping_add(200_i64))) { 122 } else { 123 });
        }
        122 => {
            let _ = sub_1a3f20(&[(0_i64.wrapping_add(200_i64))]);
            l.v52 = l.v68;
            return Some(123);
        }
        123 => {
            l.v54 = (l.v52.wrapping_add(208_i64));
            l.v55 = (48_i64.wrapping_mul(l.v53));
            let _ = ((l.v54.wrapping_add(l.v55)), (l.v79 as i64));
            let _ = ((l.v54.wrapping_add((l.v55.wrapping_add(8_i64)))), (l.v80 as i64));
            let _ = ((l.v54.wrapping_add((l.v55.wrapping_add(24_i64)))), l.v81);
            let _ = ((l.v54.wrapping_add((l.v55.wrapping_add(32_i64)))), l.v69);
            let _ = ((l.v52.wrapping_add(216_i64)), (l.v53.wrapping_add(1_i64)));
            return None;
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v30 = 1_i64;
            l.a1 = l.v68;
            l.v19 = (l.v69 as u32);
            l.v28 = (((0.0_f64).to_bits() as i64) as f64);
            l.v33 = l.v70;
            return Some(if ((l.v6.wrapping_add(160_i64)) == -1_i64) { 126 } else { 138 });
        }
        126 => {
            l.v37 = (l.v6.wrapping_add(184_i64));
            return Some(if (l.v37 < 0_i64) { 127 } else { 128 });
        }
        127 => {
            let _ = sub_16c9a0(&[0_i64, ({ let _ = (0_i64, [((l.v120 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(128);
        }
        128 => {
            l.v74 = ((l.v120 as i64) as i128);
            l.v73 = (l.v121 as i64);
            return Some(if (l.v37 != 0_i64) { 129 } else { 133 });
        }
        129 => {
            l.src = (l.v6.wrapping_add(176_i64));
            l.v61 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v61 == 0_i64) { 130 } else { 132 });
        }
        130 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            let _ = sub_a79550(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v62 = l.v61;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            l.v30 = l.v62;
            l.a1 = l.v68;
            l.v29 = ((l.v74 as i64).wrapping_add(1_i64));
            l.v35 = l.v73;
            l.v19 = (l.v69 as u32);
            l.v28 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(134);
        }
        133 => {
            l.v37 = 0_i64;
            l.a1 = l.v68;
            l.v29 = ((l.v120 as i64).wrapping_add(1_i64));
            l.v35 = (l.v121 as i64);
            l.v19 = (l.v69 as u32);
            return Some(134);
        }
        134 => {
            l.v33 = l.v70;
            l.v34 = (l.v74 as i64);
            return Some(if ((l.v5 as i64) > 5_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(140);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(162);
        }
        138 => {
            l.v37 = 0_i64;
            return Some(if ((l.v5 as i64) > 5_i64) { 139 } else { 161 });
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v36 = ((if (((l.v6.wrapping_add(200_i64)) == -1_i64) && (((l.v6.wrapping_add(224_i64)) == 8_i64) && ((l.v6.wrapping_add(216_i64)) == 7234308641521824883_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v5 as i64) != 6_i64) { 141 } else { 159 });
        }
        141 => {
            l.v56 = l.v34;
            l.v57 = (((l.v6.wrapping_add(240_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v57 as i64) {
                0_i64 => 143, /* unrecovered variant at 0xa78b10 */
                _ => 152, /* unrecovered default arm at 0xa78b10 */
            });
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v28 = ((l.v6.wrapping_add(248_i64)) as f64);
            return Some(158);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v28 = ((l.v6.wrapping_add(248_i64)) as f64);
            return Some(158);
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v58 = ((l.v6.wrapping_add(256_i64)) as u64);
            return Some(if ((l.v6.wrapping_add(248_i64)) != 0_i64) { 148 } else { 149 });
        }
        148 => {
            l.v28 = ((l.v58 as i64) as f64);
            return Some(150);
        }
        149 => {
            l.v60 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v58 as i64), 0_i64]), 0_i64]) as i128);
            l.v28 = (((_mm_unpackhi_pd(&[(l.v60 as i64), (l.v60 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v60 as i64).wrapping_add(0_i64)))) as f64);
            return Some(150);
        }
        150 => {
            return Some(158);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(if ((l.v6.wrapping_add(240_i64)) == -9223372036854775806_i64) { 153 } else { 156 });
        }
        153 => {
            l.v59 = (l.v6.wrapping_add(256_i64));
            return Some(if ((l.v59 >= 0_i64) || ((l.v6.wrapping_add(248_i64)) != 0_i64)) { 154 } else { 155 });
        }
        154 => {
            l.v28 = (l.v59 as f64);
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.a1 = l.v68;
            l.v19 = (l.v69 as u32);
            l.v33 = l.v70;
            return Some(158);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v34 = l.v56;
            return Some(159);
        }
        159 => {
            return Some(109);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xa78b10 | source=crates/kr-entity/src/sys.rs:702 | blocks=160..179
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a78b10_part4(l: &mut LocalsA78B10, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v36 = (0_i64 != 0_i64);
            return Some(109);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(166);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v31 = (-9223372036854775806_i64 as u64);
            return Some(if ((l.v6.wrapping_add(80_i64)) == -9223372036854775806_i64) { 167 } else { 171 });
        }
        167 => {
            l.v32 = (l.v6.wrapping_add(96_i64));
            return Some(if ((l.v32 >= 0_i64) || ((l.v6.wrapping_add(88_i64)) != 0_i64)) { 168 } else { 170 });
        }
        168 => {
            return Some(98);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v33 = 0_i64;
            return Some(if ((l.v5 as i64) != 3_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(107);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v36 = (0_i64 != 0_i64);
            l.v37 = 0_i64;
            l.v35 = 0_i64;
            l.v34 = 0_i64;
            return Some(109);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa78b10 | size=2618B | source=crates/kr-entity/src/sys.rs:702
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:702 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a78b10(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) {
    let mut l = LocalsA78B10 {
        a1,
        a2,
        a3,
        a4,
        a5,
        src: 0_i64,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i128,
        v103: 0_i8,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0.0_f64,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_u64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i64,
        v115: 0_u32,
        v116: 0_i32,
        v117: 0_i16,
        v118: false,
        v119: 0_i16,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i128,
        v13: 0.0_f64,
        v14: 0_i128,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i128,
        v18: 0.0_f64,
        v19: 0_u32,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i8,
        v27: 0_i64,
        v28: 0.0_f64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: false,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i64,
        v79: 0_u64,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i64,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0_i64,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a78b10_part0(&mut l, _pc),
            1 => sub_a78b10_part1(&mut l, _pc),
            2 => sub_a78b10_part2(&mut l, _pc),
            3 => sub_a78b10_part3(&mut l, _pc),
            4 => sub_a78b10_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=494 | chunks=13
#[allow(dead_code)]
struct LocalsA8ADF0 {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    ptra: u8,
    v10: i64,
    v100: i64,
    v101: i32,
    v102: i64,
    v103: u32,
    v104: f64,
    v105: f64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i8,
    v114: i64,
    v115: u32,
    v116: i64,
    v117: u64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: u64,
    v121: u64,
    v122: i64,
    v123: f64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i8,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: f64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v141: u32,
    v142: u32,
    v143: i64,
    v144: u32,
    v145: i64,
    v146: u64,
    v147: u64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: f64,
    v162: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: f64,
    v169: i128,
    v17: u32,
    v170: f64,
    v171: f64,
    v172: i64,
    v173: i64,
    v174: f64,
    v175: f64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i128,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v19: i64,
    v20: i64,
    v21: i8,
    v22: bool,
    v23: i64,
    v24: i8,
    v25: i64,
    v26: i64,
    v27: i8,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i8,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i8,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: bool,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: u64,
    v54: i128,
    v55: u32,
    v56: i64,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: u32,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: u64,
    v68: i64,
    v69: i64,
    v7: f64,
    v70: i64,
    v71: u64,
    v72: u64,
    v73: u32,
    v74: i64,
    v75: i64,
    v76: i8,
    v77: i64,
    v78: u64,
    v79: i64,
    v8: f64,
    v80: u64,
    v81: i64,
    v82: u64,
    v83: i64,
    v84: u64,
    v85: i64,
    v86: i64,
    v87: u64,
    v88: i32,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: f64,
    v92: u64,
    v93: u64,
    v94: i64,
    v95: u64,
    v96: i8,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part0(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8ab40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = l.a1;
            l.v4 = l.a3;
            return Some(if ((l.a3 == 0_i64) || ((((l.v4.wrapping_add(194_i64)).wrapping_add(0_i64)) != 0_i64) || ({ let _ = ({ l.v5 = ((if (((l.v4.wrapping_add(77_i64)).wrapping_add(1_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v5 as i64) }); ((({ l.v6 = (l.a1.wrapping_add(36_i64)); (l.v6 as i64) }) == 0_i64) || (!((l.v5 as i64) != 0_i64))) }))) { 1 } else { 3 });
        }
        1 => {
            let _ = ((l.a1.wrapping_add(40_i64)), l.a2);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v7 = ((l.a1.wrapping_add(34_i64)) as f64);
            l.v8 = ((l.a1.wrapping_add(35_i64)) as f64);
            return Some(if ((l.v7 as i64) == ((0.0_f64).to_bits() as i64)) { 4 } else { 5 });
        }
        4 => {
            l.v6 = 0_i64;
            return Some(5);
        }
        5 => {
            l.v169 = ((if ((l.v7 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) as i128);
            l.v170 = ((l.v7 as i64) as f64);
            l.v171 = ((l.v8 as i64) as f64);
            l.v172 = (if ((l.v7 as i64) != 0_i64) { 1_i64 } else { 0_i64 });
            l.v173 = 0_i64;
            l.v174 = ((l.v7 as i64) as f64);
            l.v175 = ((l.v8 as i64) as f64);
            l.v176 = l.v6;
            let _ = sub_a8ab40(&[0_i64, 0_i64]);
            l.v13 = (l.v3.wrapping_add(320_i64));
            l.v14 = l.v178;
            return Some(if (l.v179 != 0_i64) { 6 } else { 64 });
        }
        6 => {
            l.v15 = (l.v178.wrapping_add((4_i64.wrapping_mul(l.v179))));
            l.v10 = (l.a2.wrapping_sub(1_i64));
            l.v9 = (l.v3.wrapping_add(272_i64));
            l.v16 = (l.v3.wrapping_add(280_i64));
            return Some(7);
        }
        7 => {
            return Some(if (l.v9 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(10);
        }
        10 => {
            l.v11 = (0_i64 as u64);
            l.v17 = ((l.v11 as i64) as u32);
            l.v18 = l.v16;
            l.v12 = l.v9;
            return Some(11);
        }
        11 => {
            l.v19 = (4_i64.wrapping_mul((l.v12.wrapping_add(7182_i64))));
            l.v20 = -1_i64;
            return Some(12);
        }
        12 => {
            return Some(if (l.v19 == 0_i64) { 13 } else { 19 });
        }
        13 => {
            l.v20 = (l.v12.wrapping_add(7182_i64));
            return Some(14);
        }
        14 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(9);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v12 = (l.v12.wrapping_add(((8_i64.wrapping_mul(l.v20)).wrapping_add(7184_i64))));
            return Some(11);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v21 = (((if ((l.v17 as i64) > (l.v12.wrapping_add(((4_i64.wrapping_mul(l.v20)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v17 as i64) < (l.v12.wrapping_add(((4_i64.wrapping_mul(l.v20)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v20 = (l.v20 as i64).wrapping_add(1_i64) as i64;
            l.v19 = (l.v19 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v21 as i64) == 1_i64) { 12 } else { 20 });
        }
        20 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(14);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if ((l.v12.wrapping_add(((648_i64.wrapping_mul(l.v20)).wrapping_add(648_i64)))) != 0_i64) { 24 } else { 59 });
        }
        24 => {
            l.v12 = (l.v12 as i64).wrapping_add(((648_i64.wrapping_mul(l.v20)).wrapping_add(8_i64)));
            return Some(if (((l.v12.wrapping_add(641_i64)) == 0_i64) && ((l.v12 == 0_i64) && ((l.v12.wrapping_add(642_i64)) == 0_i64))) { 25 } else { 58 });
        }
        25 => {
            return Some(if ((l.a2.wrapping_sub((l.v12.wrapping_add(496_i64)))) >= 65_i64) { 26 } else { 39 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v23 = (4_i64.wrapping_mul((l.v9.wrapping_add(7182_i64))));
            l.v12 = -1_i64;
            return Some(28);
        }
        28 => {
            return Some(if (l.v23 == 0_i64) { 29 } else { 34 });
        }
        29 => {
            l.v12 = (l.v9.wrapping_add(7182_i64));
            return Some(30);
        }
        30 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 31 } else { 32 });
        }
        31 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(32);
        }
        32 => {
            l.v9 = (l.v9.wrapping_add(((8_i64.wrapping_mul(l.v12)).wrapping_add(7184_i64))));
            return Some(27);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v24 = (((if ((l.v17 as i64) > (l.v9.wrapping_add(((4_i64.wrapping_mul(l.v12)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v17 as i64) < (l.v9.wrapping_add(((4_i64.wrapping_mul(l.v12)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v12 = (l.v12 as i64).wrapping_add(1_i64) as i64;
            l.v23 = (l.v23 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v24 as i64) == 1_i64) { 28 } else { 35 });
        }
        35 => {
            return Some(if ((l.v24 as i64) != 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(30);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = ((l.v9.wrapping_add(((648_i64.wrapping_mul(l.v12)).wrapping_add(504_i64)))), l.v10);
            l.v9 = (l.v3.wrapping_add(272_i64));
            l.v16 = (l.v3.wrapping_add(280_i64));
            l.v17 = ((l.v11 as i64) as u32);
            return Some(39);
        }
        39 => {
            return Some(if (l.v9 == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part1(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a81850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(454);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v12 = l.v16;
            l.v11 = (l.v9 as u64);
            return Some(43);
        }
        43 => {
            l.v25 = (4_i64.wrapping_mul(((l.v11 as i64).wrapping_add(7182_i64))));
            l.v26 = -1_i64;
            return Some(44);
        }
        44 => {
            return Some(if (l.v25 == 0_i64) { 45 } else { 51 });
        }
        45 => {
            l.v26 = ((l.v11 as i64).wrapping_add(7182_i64));
            return Some(46);
        }
        46 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(454);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v11 = (((l.v11 as i64).wrapping_add(((8_i64.wrapping_mul(l.v26)).wrapping_add(7184_i64)))) as u64);
            return Some(43);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v27 = (((if ((l.v17 as i64) > ((l.v11 as i64).wrapping_add(((4_i64.wrapping_mul(l.v26)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v17 as i64) < ((l.v11 as i64).wrapping_add(((4_i64.wrapping_mul(l.v26)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v26 = (l.v26 as i64).wrapping_add(1_i64) as i64;
            l.v25 = (l.v25 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v27 as i64) == 1_i64) { 44 } else { 52 });
        }
        52 => {
            return Some(if ((l.v27 as i64) != 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(46);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(if (((l.v11 as i64).wrapping_add(((648_i64.wrapping_mul(l.v26)).wrapping_add(504_i64)))) < l.v13) { 56 } else { 57 });
        }
        56 => {
            l.v13 = ((l.v11 as i64).wrapping_add(((648_i64.wrapping_mul(l.v26)).wrapping_add(504_i64))));
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if (l.v14 != l.v15) { 7 } else { 60 });
        }
        60 => {
            l.v14 = l.v178;
            l.v137 = l.v179;
            l.v154 = (l.v13.wrapping_add(1_i64));
            return Some(if ((l.v13.wrapping_add(1_i64)) > l.a2) { 61 } else { 63 });
        }
        61 => {
            return Some(383);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(68);
        }
        64 => {
            l.v137 = 0_i64;
            l.v154 = (l.v13.wrapping_add(1_i64));
            return Some(if ((l.v13.wrapping_add(1_i64)) > l.a2) { 65 } else { 67 });
        }
        65 => {
            return Some(383);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v68 = l.v137;
            l.v166 = l.v3;
            return Some(69);
        }
        69 => {
            return Some(if (2_i64 != 0_i64) { 70 } else { 382 });
        }
        70 => {
            let _ = sub_a81850(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v152 = l.v14;
            return Some(if (l.v68 == 0_i64) { 71 } else { 73 });
        }
        71 => {
            l.v68 = 0_i64;
            return Some(361);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v69 = (l.v14.wrapping_add(l.v68));
            l.v148 = l.v183;
            l.v70 = l.v184;
            l.v10 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(if true { 75 } else { 108 });
        }
        75 => {
            l.v71 = ((l.v3.wrapping_add(272_i64)) as u64);
            return Some(if ((l.v71 as i64) == 0_i64) { 76 } else { 81 });
        }
        76 => {
            return Some(if ((l.v10 & 1_i64) != 0_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(327);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(361);
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part2(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a81e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v72 = ((l.v3.wrapping_add(280_i64)) as u64);
            return Some(82);
        }
        82 => {
            l.v73 = (0_i64 as u32);
            l.v74 = (l.v3.wrapping_add(280_i64));
            l.v9 = (l.v3.wrapping_add(272_i64));
            return Some(83);
        }
        83 => {
            l.v75 = (4_i64.wrapping_mul((l.v9.wrapping_add(7182_i64))));
            l.v11 = (-1_i64 as u64);
            return Some(84);
        }
        84 => {
            return Some(if (l.v75 == 0_i64) { 85 } else { 90 });
        }
        85 => {
            l.v11 = ((l.v9.wrapping_add(7182_i64)) as u64);
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(109);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(96);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v76 = (((if ((l.v73 as i64) > (l.v9.wrapping_add(((4_i64.wrapping_mul((l.v11 as i64))).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v73 as i64) < (l.v9.wrapping_add(((4_i64.wrapping_mul((l.v11 as i64))).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v11 = (l.v11 as i64).wrapping_add(1_i64) as u64;
            l.v75 = (l.v75 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v76 as i64) == 1_i64) { 84 } else { 91 });
        }
        91 => {
            return Some(if ((l.v76 as i64) != 0_i64) { 92 } else { 98 });
        }
        92 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(108);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v9 = (l.v9.wrapping_add(((8_i64.wrapping_mul((l.v11 as i64))).wrapping_add(7184_i64))));
            return Some(83);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if ((l.v9.wrapping_add(((648_i64.wrapping_mul((l.v11 as i64))).wrapping_add(648_i64)))) != 1_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(108);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v9 = (l.v9 as i64).wrapping_add(((648_i64.wrapping_mul((l.v11 as i64))).wrapping_add(8_i64)));
            return Some(if (((l.v9.wrapping_add(641_i64)) != 0_i64) || ((l.v9 != 0_i64) || (((l.v9.wrapping_add(642_i64)) != 0_i64) || ((l.v9.wrapping_add(496_i64)) >= l.v154)))) { 102 } else { 104 });
        }
        102 => {
            return Some(108);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = (((((l.v172 as u64) >> 24) as u8) as i64), 2_i64);
            let _ = sub_a81e10(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v10 = (((((l.v10 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (l.v14 == l.v69) { 105 } else { 107 });
        }
        105 => {
            l.v71 = ((l.v3.wrapping_add(272_i64)) as u64);
            l.v72 = ((l.v3.wrapping_add(280_i64)) as u64);
            return Some(116);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(74);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if (l.v14 != l.v69) { 110 } else { 112 });
        }
        110 => {
            return Some(82);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if ((l.v10 & 1_i64) == 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(361);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v10 = (((((l.v10 as i64) >> 8) << 8) | (((if ((l.v71 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v77 = (l.v3.wrapping_add(288_i64));
            l.v9 = (((((l.v9 as i64) >> 8) << 8) | (((if (((l.v71 as i64) != 0_i64) && (l.v77 != 0_i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(if (l.v9 != 1_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(327);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.ptra = ((l.v3.wrapping_add(392_i64)) as u8);
            l.v10 = (l.v3.wrapping_add(8_i64));
            l.v78 = ((l.v3.wrapping_add(16_i64)) as u64);
            l.v79 = 0_i64;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part3(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if true { 121 } else { 182 });
        }
        121 => {
            return Some(if (l.v79 != 0_i64) { 122 } else { 127 });
        }
        122 => {
            return Some(if ((l.v72 as i64) < (l.v79.wrapping_add(7182_i64))) { 123 } else { 125 });
        }
        123 => {
            return Some(147);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(151);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(if ((l.v72 as i64) == 0_i64) { 128 } else { 130 });
        }
        128 => {
            l.v79 = (l.v71 as i64);
            return Some(145);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v79 = (l.v71 as i64);
            return Some(if (((l.v72 as i64) & 7_i64) == 0_i64) { 131 } else { 139 });
        }
        131 => {
            l.v82 = ((l.v72 as i64) as u64);
            return Some(if ((l.v72 as i64) < 8_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(145);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v79 = ((((((((l.v79.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v82 = ((l.v82 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v82 as i64) != 0_i64) { 135 } else { 137 });
        }
        137 => {
            return Some(145);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v81 = 0_i64;
            return Some(140);
        }
        140 => {
            l.v79 = (l.v79.wrapping_add(7184_i64));
            l.v81 = (l.v81 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v72 as i64) & 7_i64) != l.v81) { 140 } else { 141 });
        }
        141 => {
            l.v82 = (((l.v72 as i64).wrapping_sub(l.v81)) as u64);
            return Some(if ((l.v72 as i64) >= 8_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(136);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v72 = (0_i64 as u64);
            l.v71 = (0_i64 as u64);
            return Some(if ((l.v79.wrapping_add(7182_i64)) != 0_i64) { 146 } else { 149 });
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v9 = l.v79;
            l.v80 = ((l.v72 as i64) as u64);
            return Some(156);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v9 = l.v79;
            return Some(if (l.v79 == 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(153);
        }
        153 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(154);
        }
        154 => {
            l.v71 = (l.v71 as i64).wrapping_add(1_i64) as u64;
            l.v80 = ((l.v79.wrapping_add(7180_i64)) as u64);
            l.v79 = l.v79;
            return Some(if ((l.v80 as i64) >= (l.v9.wrapping_add(7182_i64))) { 150 } else { 155 });
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(if ((l.v71 as i64) == 0_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(182);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v11 = ((l.v9.wrapping_add(((8_i64.wrapping_mul((l.v80 as i64))).wrapping_add(7192_i64)))) as u64);
            return Some(if (((l.v71 as i64) & 7_i64) == 0_i64) { 160 } else { 168 });
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part4(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a8c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v84 = ((l.v71 as i64) as u64);
            return Some(if ((l.v71 as i64) < 8_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(174);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v79 = ((((((((l.v11 as i64).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v11 = ((l.v79.wrapping_add(7184_i64)) as u64);
            l.v84 = ((l.v84 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v84 as i64) != 0_i64) { 164 } else { 166 });
        }
        166 => {
            return Some(174);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v83 = 0_i64;
            return Some(169);
        }
        169 => {
            l.v79 = (l.v11 as i64);
            l.v11 = (((l.v11 as i64).wrapping_add(7184_i64)) as u64);
            l.v83 = (l.v83 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v71 as i64) & 7_i64) != l.v83) { 169 } else { 170 });
        }
        170 => {
            l.v84 = (((l.v71 as i64).wrapping_sub(l.v83)) as u64);
            return Some(if ((l.v71 as i64) >= 8_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(165);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v72 = (0_i64 as u64);
            l.v77 = (l.v77 as i64).wrapping_sub(1_i64) as i64;
            l.v85 = (648_i64.wrapping_mul((l.v80 as i64)));
            return Some(if ((l.v9.wrapping_add(((648_i64.wrapping_mul((l.v80 as i64))).wrapping_add(648_i64)))) == 1_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(186);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v71 = (0_i64 as u64);
            return Some(if (l.v77 == 0_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(327);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(120);
        }
        182 => {
            l.v72 = (((l.v80 as i64).wrapping_add(1_i64)) as u64);
            l.v79 = l.v9;
            l.v77 = (l.v77 as i64).wrapping_sub(1_i64) as i64;
            l.v85 = (648_i64.wrapping_mul((l.v80 as i64)));
            return Some(if ((l.v9.wrapping_add(((648_i64.wrapping_mul((l.v80 as i64))).wrapping_add(648_i64)))) != 1_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(178);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(if ((l.v9.wrapping_add((l.v85.wrapping_add(649_i64)))) != 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(178);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v86 = (l.v9.wrapping_add((l.v85.wrapping_add(8_i64))));
            l.v87 = ((l.v86.wrapping_add(488_i64)) as u64);
            return Some(if ((l.v87 as i64) >= (l.v78 as i64)) { 190 } else { 192 });
        }
        190 => {
            return Some(191);
        }
        191 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(192);
        }
        192 => {
            l.v9 = (200_i64.wrapping_mul((l.v87 as i64)));
            return Some(if ((l.v10.wrapping_add(((200_i64.wrapping_mul((l.v87 as i64))).wrapping_add(192_i64)))) != 1_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(178);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v88 = ((l.v86.wrapping_add(632_i64)) as i32);
            l.v89 = malloc(&[0_i64]);
            return Some(if (l.v89 == 0_i64) { 196 } else { 198 });
        }
        196 => {
            l.v136 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_a8c310(&[0_i64]);
            return None;
        }
        197 => {
            return Some(198);
        }
        198 => {
            let _ = (l.v89, (l.v88 as i64));
            let _ = ((l.v169 as i64), 4_i64);
            let _ = (((l.v169 as i64).wrapping_add(1_i64)), l.v89);
            let _ = ((l.v170 as i64), 1_i64);
            return Some(if (l.v77 == 0_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(325);
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part5(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v92 = (1_i64 as u64);
            return Some(202);
        }
        202 => {
            return Some(if (2_i64 != 0_i64) { 203 } else { 260 });
        }
        203 => {
            l.v78 = ((l.v3.wrapping_add(16_i64)) as u64);
            return Some(204);
        }
        204 => {
            return Some(if (2_i64 != 0_i64) { 205 } else { 244 });
        }
        205 => {
            return Some(if ((l.v72 as i64) < (l.v79.wrapping_add(7182_i64))) { 206 } else { 211 });
        }
        206 => {
            l.v93 = ((l.v72 as i64) as u64);
            l.v94 = l.v79;
            l.v72 = (l.v72 as i64).wrapping_add(1_i64) as u64;
            l.v77 = (l.v77 as i64).wrapping_sub(1_i64) as i64;
            l.v9 = (648_i64.wrapping_mul((l.v93 as i64)));
            return Some(if ((l.v79.wrapping_add((l.v9.wrapping_add(648_i64)))) != 1_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(237);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(244);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v90 = (((((l.v90 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v95 = (0_i64 as u64);
            return Some(212);
        }
        212 => {
            l.v94 = l.v79;
            return Some(if (l.v79 == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(153);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v11 = ((l.v95 as i64) as u64);
            l.v96 = (l.v90 as i8);
            l.v95 = (l.v95 as i64).wrapping_add(1_i64) as u64;
            l.v97 = (l.v79.wrapping_add(7180_i64));
            l.v90 = (l.v90.wrapping_add(1_i64));
            l.v79 = l.v79;
            return Some(if (l.v97 >= (l.v94.wrapping_add(7182_i64))) { 212 } else { 216 });
        }
        216 => {
            return Some(if ((l.v95 as i64) == 0_i64) { 217 } else { 222 });
        }
        217 => {
            l.v79 = l.v94;
            l.v72 = ((l.v97.wrapping_add(1_i64)) as u64);
            l.v77 = (l.v77 as i64).wrapping_sub(1_i64) as i64;
            l.v9 = (648_i64.wrapping_mul(l.v97));
            return Some(if ((l.v94.wrapping_add((l.v9.wrapping_add(648_i64)))) != 1_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(237);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(244);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v90 = (l.v94.wrapping_add(((8_i64.wrapping_mul(l.v97)).wrapping_add(7192_i64))));
            return Some(if (((l.v95 as i64) & 7_i64) != 0_i64) { 223 } else { 231 });
        }
        223 => {
            l.v98 = ((l.v96 as i64) & 7_i64);
            l.v99 = 0_i64;
            return Some(224);
        }
        224 => {
            l.v79 = l.v90;
            l.v90 = (l.v90.wrapping_add(7184_i64));
            l.v99 = (l.v99 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v98 != l.v99) { 224 } else { 225 });
        }
        225 => {
            l.v95 = ((l.v95 as i64).wrapping_sub(l.v99) as u64);
            return Some(if ((l.v11 as i64) >= 7_i64) { 226 } else { 230 });
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v11 = (((((((l.v90.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v79 = ((l.v11 as i64).wrapping_add(7184_i64));
            l.v90 = (l.v79.wrapping_add(7184_i64));
            l.v95 = ((l.v95 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v95 as i64) != 0_i64) { 227 } else { 229 });
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(235);
        }
        231 => {
            return Some(if ((l.v11 as i64) >= 7_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(228);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v72 = (0_i64 as u64);
            l.v77 = (l.v77 as i64).wrapping_sub(1_i64) as i64;
            l.v9 = (648_i64.wrapping_mul(l.v97));
            return Some(if ((l.v94.wrapping_add((l.v9.wrapping_add(648_i64)))) != 1_i64) { 236 } else { 242 });
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(if (l.v77 == 0_i64) { 238 } else { 240 });
        }
        238 => {
            return Some(261);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part6(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(204);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(244);
        }
        243 => {
            return Some(204);
        }
        244 => {
            return Some(if ((l.v94.wrapping_add((l.v9.wrapping_add(649_i64)))) != 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(237);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v100 = (l.v9.wrapping_add((l.v94.wrapping_add(8_i64))));
            l.v87 = ((l.v100.wrapping_add(488_i64)) as u64);
            return Some(if ((l.v87 as i64) >= (l.v78 as i64)) { 248 } else { 250 });
        }
        248 => {
            return Some(191);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v9 = (200_i64.wrapping_mul((l.v87 as i64)));
            return Some(if (((l.v3.wrapping_add(8_i64)).wrapping_add(((200_i64.wrapping_mul((l.v87 as i64))).wrapping_add(192_i64)))) != 1_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(237);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v101 = ((l.v100.wrapping_add(632_i64)) as i32);
            return Some(if ((l.v92 as i64) == (l.v169 as i64)) { 254 } else { 255 });
        }
        254 => {
            let _ = sub_1a3c40(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v89 = ((l.v169 as i64).wrapping_add(1_i64));
            return Some(255);
        }
        255 => {
            let _ = ((l.v89.wrapping_add(0_i64)), (l.v101 as i64));
            l.v170 = ((l.v92 as i64) as f64);
            return Some(if (l.v77 != 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(202);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(260);
        }
        259 => {
            return Some(202);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v89 = ((l.v169 as i64).wrapping_add(1_i64));
            l.v10 = (l.v169 as i64);
            return Some(if ((l.v92 as i64) >= 2_i64) { 262 } else { 321 });
        }
        262 => {
            l.v181 = (l.v169 as i64);
            l.v10 = 0_i64;
            l.v139 = ((l.v169 as i64).wrapping_add(1_i64));
            return Some(263);
        }
        263 => {
            l.v145 = l.v10;
            l.v153 = (l.v10.wrapping_add(1_i64));
            return Some(if ((l.v10.wrapping_add(1_i64)) < (l.v92 as i64)) { 264 } else { 316 });
        }
        264 => {
            l.v9 = (l.v10.wrapping_add(1_i64));
            return Some(265);
        }
        265 => {
            l.v109 = (l.v3.wrapping_add(272_i64));
            return Some(if (l.v109 == 0_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(267);
        }
        267 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(268);
        }
        268 => {
            l.v110 = (l.v9.wrapping_add(1_i64));
            l.v10 = (l.v3.wrapping_add(280_i64));
            l.v11 = (l.v10 as u64);
            l.v111 = (l.v3.wrapping_add(272_i64));
            return Some(269);
        }
        269 => {
            l.v112 = (4_i64.wrapping_mul((l.v111.wrapping_add(7182_i64))));
            l.v90 = -1_i64;
            return Some(270);
        }
        270 => {
            return Some(if (l.v112 == 0_i64) { 271 } else { 277 });
        }
        271 => {
            l.v90 = (l.v111.wrapping_add(7182_i64));
            return Some(272);
        }
        272 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 273 } else { 275 });
        }
        273 => {
            return Some(267);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v111 = (l.v111.wrapping_add(((8_i64.wrapping_mul(l.v90)).wrapping_add(7184_i64))));
            return Some(269);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v113 = (((if ((l.v89.wrapping_add(l.v145)) > (l.v111.wrapping_add(((4_i64.wrapping_mul(l.v90)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v89.wrapping_add(l.v145)) < (l.v111.wrapping_add(((4_i64.wrapping_mul(l.v90)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v90 = (l.v90 as i64).wrapping_add(1_i64) as i64;
            l.v112 = (l.v112 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v113 as i64) == 1_i64) { 270 } else { 278 });
        }
        278 => {
            return Some(if ((l.v113 as i64) != 0_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(272);
        }
        _ => None,
    }
}

// split-helper 8/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part7(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a86310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a88460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v114 = (l.v111.wrapping_add(((648_i64.wrapping_mul(l.v90)).wrapping_add(8_i64))));
            l.v115 = ((l.v89.wrapping_add(l.v9)) as u32);
            return Some(282);
        }
        282 => {
            l.v11 = ((4_i64.wrapping_mul((l.v109.wrapping_add(7182_i64)))) as u64);
            l.v116 = -1_i64;
            return Some(283);
        }
        283 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 284 } else { 289 });
        }
        284 => {
            l.v116 = (l.v109.wrapping_add(7182_i64));
            return Some(285);
        }
        285 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 286 } else { 287 });
        }
        286 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(287);
        }
        287 => {
            l.v109 = (l.v109.wrapping_add(((8_i64.wrapping_mul(l.v116)).wrapping_add(7184_i64))));
            return Some(282);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v90 = (((((l.v90 as i64) >> 8) << 8) | ((((if ((l.v115 as i64) > (l.v109.wrapping_add(((4_i64.wrapping_mul(l.v116)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v115 as i64) < (l.v109.wrapping_add(((4_i64.wrapping_mul(l.v116)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.v116 = (l.v116 as i64).wrapping_add(1_i64) as i64;
            l.v11 = ((l.v11 as i64).wrapping_sub(4_i64) as u64);
            return Some(if (l.v90 == 1_i64) { 283 } else { 290 });
        }
        290 => {
            return Some(if (l.v90 != 0_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(285);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v149 = l.v110;
            l.v117 = ((l.v92 as i64) as u64);
            l.v10 = (648_i64.wrapping_mul(l.v116));
            l.v118 = l.v114;
            l.v119 = (l.v109.wrapping_add(((648_i64.wrapping_mul(l.v116)).wrapping_add(8_i64))));
            return Some(if ((l.v114 == 0_i64) || (l.v119 == 0_i64)) { 294 } else { 314 });
        }
        294 => {
            l.v120 = ((l.v114.wrapping_add(488_i64)) as u64);
            l.v121 = ((l.v3.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v120 as i64) >= (l.v121 as i64)) { 295 } else { 296 });
        }
        295 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(296);
        }
        296 => {
            l.v122 = (l.v10.wrapping_add((l.v109.wrapping_add(8_i64))));
            return Some(if ((l.v122.wrapping_add(488_i64)) >= (l.v121 as i64)) { 297 } else { 298 });
        }
        297 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v122.wrapping_add(488_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(298);
        }
        298 => {
            let _ = sub_a88460(&[0_i64]);
            return Some(if ((l.v169 as i64) != 0_i64) { 299 } else { 313 });
        }
        299 => {
            return Some(if (l.v118 != 0_i64) { 300 } else { 305 });
        }
        300 => {
            l.v91 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v3.wrapping_add(392_i64)) != 0_i64) { 301 } else { 304 });
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v107 = (l.v122.wrapping_add(632_i64));
            l.v123 = (((l.v170 as i64).wrapping_mul(((l.v91 as i64).wrapping_mul(((l.v171 as i64).wrapping_add(((0.001_f64).to_bits() as i64))))))) as f64);
            l.v106 = l.v3;
            l.v104 = ((((l.v169 as i64).wrapping_add(1_i64)).wrapping_mul(((l.v91 as i64).wrapping_mul(((l.v171 as i64).wrapping_add(((0.001_f64).to_bits() as i64))))))) as f64);
            l.v105 = ((l.v123 as i64) as f64);
            l.v108 = 1_i64;
            return Some(303);
        }
        303 => {
            let _ = sub_a86310(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(304);
        }
        304 => {
            return Some(312);
        }
        305 => {
            return Some(if (l.v119 == 0_i64) { 306 } else { 308 });
        }
        306 => {
            l.v102 = (l.v114.wrapping_add(632_i64));
            l.v103 = ((l.v122.wrapping_add(632_i64)) as u32);
            l.v168 = (((l.v169 as i64).wrapping_add(1_i64)) as f64);
            l.v160 = ((((l.v171 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.001_f64).to_bits() as i64))) as f64);
            l.v180 = ((l.v170 as i64) as i128);
            let _ = sub_a86310(&[0_i64, 0_i64, 0_i64, (({ let _ = (0_i64, [((l.v169 as i64).wrapping_add(1_i64))]); 0_i64 }).wrapping_mul((l.v160 as i64))), (0_i64.wrapping_mul((l.v160 as i64)))]);
            l.v104 = (((l.v168 as i64).wrapping_mul((l.v160 as i64))) as f64);
            l.v105 = (((l.v160 as i64).wrapping_mul((l.v180 as i64))) as f64);
            l.v106 = l.v3;
            l.v107 = (l.v103 as i64);
            l.v108 = (l.ptra as i64);
            return Some(303);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v122 = l.v114;
            l.v91 = (((-1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v3.wrapping_add(392_i64)) != 0_i64) { 309 } else { 311 });
        }
        309 => {
            return Some(302);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v92 = ((l.v117 as i64) as u64);
            l.v9 = l.v149;
            l.v89 = l.v139;
            return Some(if (l.v149 != (l.v117 as i64)) { 265 } else { 315 });
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v10 = l.v153;
            return Some(if (l.v153 != (l.v92 as i64)) { 263 } else { 317 });
        }
        317 => {
            return Some(if (l.v181 != 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(325);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part8(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7a260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(326);
        }
        321 => {
            return Some(if ((l.v169 as i64) == 0_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(327);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            let _ = free(&[0_i64]);
            return Some(326);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v124 = l.v179;
            l.v152 = l.v178;
            return Some(if (l.v179 != 0_i64) { 328 } else { 359 });
        }
        328 => {
            l.v125 = (l.v3.wrapping_add(272_i64));
            l.v137 = l.v179;
            return Some(if (l.v125 != 0_i64) { 329 } else { 358 });
        }
        329 => {
            l.v126 = (l.v178.wrapping_add((4_i64.wrapping_mul(l.v179))));
            l.v127 = l.v178;
            return Some(330);
        }
        330 => {
            l.v10 = l.v127;
            l.v9 = (l.v3.wrapping_add(280_i64));
            return Some(331);
        }
        331 => {
            l.v11 = ((4_i64.wrapping_mul((l.v125.wrapping_add(7182_i64)))) as u64);
            l.v128 = -1_i64;
            return Some(332);
        }
        332 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 333 } else { 339 });
        }
        333 => {
            l.v128 = (l.v125.wrapping_add(7182_i64));
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 334 } else { 336 });
        }
        334 => {
            return Some(351);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v125 = (l.v125.wrapping_add(((8_i64.wrapping_mul(l.v128)).wrapping_add(7184_i64))));
            return Some(331);
        }
        338 => {
            return Some(339);
        }
        339 => {
            l.v129 = (((if (l.v10 > (l.v125.wrapping_add(((4_i64.wrapping_mul(l.v128)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v10 < (l.v125.wrapping_add(((4_i64.wrapping_mul(l.v128)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v128 = (l.v128 as i64).wrapping_add(1_i64) as i64;
            l.v11 = ((l.v11 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v129 as i64) == 1_i64) { 332 } else { 340 });
        }
        340 => {
            return Some(if ((l.v129 as i64) != 0_i64) { 341 } else { 346 });
        }
        341 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(351);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(337);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v10 = (648_i64.wrapping_mul(l.v128));
            l.v9 = l.v154;
            return Some(if ((l.v125.wrapping_add(((648_i64.wrapping_mul(l.v128)).wrapping_add(504_i64)))) == l.v154) { 347 } else { 350 });
        }
        347 => {
            l.v130 = (l.v125.wrapping_add((l.v10.wrapping_add(8_i64))));
            return Some(if (l.v130 == 0_i64) { 348 } else { 349 });
        }
        348 => {
            let _ = sub_a7a260(&[0_i64]);
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(if (0_i64 != l.v126) { 353 } else { 357 });
        }
        353 => {
            l.v125 = (l.v3.wrapping_add(272_i64));
            return Some(if (l.v125 != 0_i64) { 354 } else { 356 });
        }
        354 => {
            return Some(330);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(352);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v68 = l.v124;
            return Some(360);
        }
        359 => {
            l.v137 = 0_i64;
            l.v68 = 0_i64;
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part9(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            l.v131 = l.v183;
            l.v150 = l.v184;
            return Some(if (l.v184 != 0_i64) { 362 } else { 375 });
        }
        362 => {
            l.v132 = 0_i64;
            return Some(363);
        }
        363 => {
            l.v133 = (l.v131.wrapping_add(((10_i64.wrapping_mul(l.v132)).wrapping_add(1_i64))));
            l.v134 = (l.v131.wrapping_add(((10_i64.wrapping_mul(l.v132)).wrapping_add(2_i64))));
            return Some(if (l.v134 != 0_i64) { 364 } else { 371 });
        }
        364 => {
            l.v135 = (l.v133.wrapping_add(4_i64));
            return Some(365);
        }
        365 => {
            return Some(if ((l.v135.wrapping_sub(4_i64)) != 0_i64) { 366 } else { 367 });
        }
        366 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v135.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(367);
        }
        367 => {
            return Some(if ((l.v135.wrapping_sub(1_i64)) > 0_i64) { 368 } else { 369 });
        }
        368 => {
            let _ = free(&[0_i64]);
            return Some(369);
        }
        369 => {
            l.v135 = (l.v135 as i64).wrapping_add(6_i64);
            l.v134 = (l.v134 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v134 != 0_i64) { 365 } else { 370 });
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(if ((l.v131.wrapping_add((10_i64.wrapping_mul(l.v132)))) != 0_i64) { 372 } else { 373 });
        }
        372 => {
            let _ = free(&[0_i64]);
            return Some(373);
        }
        373 => {
            l.v132 = (l.v132 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v132 != l.v150) { 363 } else { 374 });
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(if (l.v182 != 0_i64) { 376 } else { 377 });
        }
        376 => {
            let _ = free(&[0_i64]);
            return Some(377);
        }
        377 => {
            l.v154 = (l.v154 as i64).wrapping_add(1_i64) as i64;
            l.v3 = l.v166;
            l.v14 = l.v152;
            return Some(if (l.v154 <= l.a2) { 378 } else { 380 });
        }
        378 => {
            return Some(69);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(382);
        }
        381 => {
            return Some(69);
        }
        382 => {
            return Some(383);
        }
        383 => {
            let _ = ((l.v3.wrapping_add(320_i64)), l.a2);
            l.v28 = l.v137;
            return Some(if (((l.v3.wrapping_add(392_i64)) == 0_i64) && ((l.v3.wrapping_add(394_i64)) != 0_i64)) { 384 } else { 419 });
        }
        384 => {
            return Some(if (l.v137 == 0_i64) { 385 } else { 387 });
        }
        385 => {
            return Some(491);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v29 = (l.v3.wrapping_add(272_i64));
            return Some(if (l.v29 == 0_i64) { 388 } else { 390 });
        }
        388 => {
            return Some(491);
        }
        389 => {
            return Some(390);
        }
        390 => {
            l.v30 = l.v14;
            return Some(391);
        }
        391 => {
            l.v31 = (l.v3.wrapping_add(280_i64));
            return Some(392);
        }
        392 => {
            l.v32 = (4_i64.wrapping_mul((l.v29.wrapping_add(7182_i64))));
            l.v33 = -1_i64;
            return Some(393);
        }
        393 => {
            return Some(if (l.v32 == 0_i64) { 394 } else { 400 });
        }
        394 => {
            l.v33 = (l.v29.wrapping_add(7182_i64));
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 395 } else { 397 });
        }
        395 => {
            return Some(412);
        }
        396 => {
            return Some(397);
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v29 = (l.v29.wrapping_add(((8_i64.wrapping_mul(l.v33)).wrapping_add(7184_i64))));
            return Some(392);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part10(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a85d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v34 = (((if (l.v30 > (l.v29.wrapping_add(((4_i64.wrapping_mul(l.v33)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v30 < (l.v29.wrapping_add(((4_i64.wrapping_mul(l.v33)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v33 = (l.v33 as i64).wrapping_add(1_i64) as i64;
            l.v32 = (l.v32 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v34 as i64) == 1_i64) { 393 } else { 401 });
        }
        401 => {
            return Some(if ((l.v34 as i64) != 0_i64) { 402 } else { 407 });
        }
        402 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 403 } else { 405 });
        }
        403 => {
            return Some(412);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(398);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(if ((l.v29.wrapping_add(((648_i64.wrapping_mul(l.v33)).wrapping_add(648_i64)))) == 1_i64) { 408 } else { 411 });
        }
        408 => {
            l.v35 = ((648_i64.wrapping_mul(l.v33)).wrapping_add((l.v29.wrapping_add(8_i64))));
            return Some(if (((l.v35.wrapping_add(641_i64)) == 0_i64) && ((l.v35 == 0_i64) && ((l.v35.wrapping_add(642_i64)) == 0_i64))) { 409 } else { 410 });
        }
        409 => {
            let _ = sub_a85d60(&[0_i64]);
            return Some(410);
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(if (0_i64 != (l.v14.wrapping_add(l.v28))) { 414 } else { 418 });
        }
        414 => {
            l.v29 = (l.v3.wrapping_add(272_i64));
            return Some(if (l.v29 != 0_i64) { 415 } else { 417 });
        }
        415 => {
            return Some(391);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(413);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(if (l.v137 == 0_i64) { 420 } else { 422 });
        }
        420 => {
            return Some(491);
        }
        421 => {
            return Some(422);
        }
        422 => {
            l.v36 = (l.v3.wrapping_add(272_i64));
            return Some(if (l.v36 == 0_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(491);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v37 = (l.v14.wrapping_add(l.v28));
            l.v38 = l.v14;
            l.v165 = l.v3;
            l.v151 = l.v14;
            l.v162 = l.v37;
            return Some(426);
        }
        426 => {
            l.v39 = (l.v3.wrapping_add(280_i64));
            return Some(427);
        }
        427 => {
            l.v40 = (4_i64.wrapping_mul((l.v36.wrapping_add(7182_i64))));
            l.v41 = -1_i64;
            return Some(428);
        }
        428 => {
            return Some(if (l.v40 == 0_i64) { 429 } else { 435 });
        }
        429 => {
            l.v41 = (l.v36.wrapping_add(7182_i64));
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 430 } else { 432 });
        }
        430 => {
            return Some(484);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            l.v36 = (l.v36.wrapping_add(((8_i64.wrapping_mul(l.v41)).wrapping_add(7184_i64))));
            return Some(427);
        }
        434 => {
            return Some(435);
        }
        435 => {
            l.v42 = (((if (l.v38 > (l.v36.wrapping_add(((4_i64.wrapping_mul(l.v41)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v38 < (l.v36.wrapping_add(((4_i64.wrapping_mul(l.v41)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v41 = (l.v41 as i64).wrapping_add(1_i64) as i64;
            l.v40 = (l.v40 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v42 as i64) == 1_i64) { 428 } else { 436 });
        }
        436 => {
            return Some(if ((l.v42 as i64) != 0_i64) { 437 } else { 442 });
        }
        437 => {
            l.v22 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v22 as i64) != 0_i64) { 438 } else { 440 });
        }
        438 => {
            return Some(484);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part11(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a4140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(433);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v43 = (l.v36.wrapping_add(((648_i64.wrapping_mul(l.v41)).wrapping_add(312_i64))));
            return Some(if (l.v43 == 0_i64) { 443 } else { 445 });
        }
        443 => {
            return Some(484);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v44 = ((648_i64.wrapping_mul(l.v41)).wrapping_add((l.v36.wrapping_add(8_i64))));
            let _ = ((l.v180 as i64), (l.v44.wrapping_add(36_i64)));
            l.v45 = (l.v44.wrapping_add(37_i64));
            let _ = ((l.v44.wrapping_add(36_i64)), 0_i64);
            let _ = ((l.v44.wrapping_add(37_i64)), 8_i64);
            let _ = ((l.v44.wrapping_add(38_i64)), 0_i64);
            l.v46 = (8_i64.wrapping_mul(l.v43));
            l.v47 = (l.v45.wrapping_add((5_i64.wrapping_mul(l.v46))));
            l.v48 = (l.v45.wrapping_add(40_i64));
            l.v49 = (((5_i64.wrapping_mul(l.v46)).wrapping_sub(40_i64)) as u64);
            l.ptr = l.v45;
            l.v50 = (l.v45.wrapping_add(48_i64));
            l.v138 = l.v38;
            l.v167 = l.v47;
            return Some(446);
        }
        446 => {
            return Some(if (2_i64 != 0_i64) { 447 } else { 474 });
        }
        447 => {
            l.v51 = (l.v48.wrapping_sub(40_i64));
            return Some(if (l.v51 != -1_i64) { 448 } else { 472 });
        }
        448 => {
            l.v52 = (l.v48.wrapping_sub(32_i64));
            l.v53 = ((l.v48.wrapping_sub(24_i64)) as u64);
            l.v54 = ((l.v48.wrapping_sub(16_i64)) as i128);
            return Some(if ((l.v3.wrapping_add(392_i64)) == 0_i64) { 449 } else { 451 });
        }
        449 => {
            return Some(458);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v55 = (l.v38 as u32);
            l.v146 = ((l.v48.wrapping_sub(24_i64)) as u64);
            return Some(if ((l.v53 as i64) != 0_i64) { 452 } else { 466 });
        }
        452 => {
            l.v141 = (l.v38 as u32);
            l.v155 = ((l.v48.wrapping_sub(16_i64)) as i128);
            l.v56 = (l.v48.wrapping_sub(32_i64));
            l.v57 = ((l.v48.wrapping_sub(24_i64)) as u64);
            l.v58 = malloc(&[0_i64]);
            return Some(if (l.v58 == 0_i64) { 453 } else { 455 });
        }
        453 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(454);
        }
        454 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(455);
        }
        455 => {
            l.v143 = l.v58;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v52 = l.v56;
            l.v38 = l.v138;
            l.v47 = l.v167;
            l.v54 = ((l.v155 as i64) as i128);
            l.v55 = ((l.v141 as i64) as u32);
            l.v59 = l.v165;
            l.v60 = (l.v165.wrapping_add(24_i64));
            return Some(if (l.v60 != (l.v165.wrapping_add(22_i64))) { 456 } else { 465 });
        }
        456 => {
            return Some(457);
        }
        457 => {
            l.v61 = (l.v59.wrapping_add(23_i64));
            l.v62 = (56_i64.wrapping_mul(l.v60));
            let _ = ((l.v61.wrapping_add(l.v62)), -9223372036854775795_i64);
            l.v53 = ((l.v146 as i64) as u64);
            let _ = ((l.v61.wrapping_add((l.v62.wrapping_add(8_i64)))), (l.v146 as i64));
            let _ = ((l.v61.wrapping_add((l.v62.wrapping_add(16_i64)))), l.v143);
            let _ = ((l.v61.wrapping_add((l.v62.wrapping_add(24_i64)))), (l.v146 as i64));
            let _ = ((l.v61.wrapping_add((l.v62.wrapping_add(32_i64)))), (l.v54 as i64));
            let _ = ((l.v61.wrapping_add((l.v62.wrapping_add(48_i64)))), (l.v55 as i64));
            let _ = ((l.v59.wrapping_add(24_i64)), (l.v60.wrapping_add(1_i64)));
            l.v3 = l.v59;
            return Some(458);
        }
        458 => {
            l.v63 = (l.v38 as u32);
            l.v64 = (l.v3.wrapping_add(216_i64));
            return Some(if (l.v64 == (l.v3.wrapping_add(200_i64))) { 459 } else { 460 });
        }
        459 => {
            l.v147 = ((l.v53 as i64) as u64);
            l.v159 = l.v52;
            l.v157 = ((l.v54 as i64) as i128);
            l.v144 = (l.v38 as u32);
            let _ = sub_1a3f20(&[(0_i64.wrapping_add(200_i64))]);
            l.v63 = ((l.v144 as i64) as u32);
            l.v54 = ((l.v157 as i64) as i128);
            l.v52 = l.v159;
            l.v53 = ((l.v147 as i64) as u64);
            l.v47 = l.v167;
            l.v38 = l.v138;
            return Some(460);
        }
        460 => {
            l.v65 = (l.v48.wrapping_sub(40_i64));
            l.v66 = (l.v3.wrapping_add(208_i64));
            l.v45 = (48_i64.wrapping_mul(l.v64));
            let _ = ((l.v66.wrapping_add(l.v45)), l.v51);
            let _ = ((l.v66.wrapping_add((l.v45.wrapping_add(8_i64)))), l.v52);
            let _ = ((l.v66.wrapping_add((l.v45.wrapping_add(16_i64)))), (l.v53 as i64));
            let _ = ((l.v66.wrapping_add((l.v45.wrapping_add(24_i64)))), (l.v54 as i64));
            let _ = ((l.v66.wrapping_add((l.v45.wrapping_add(40_i64)))), (l.v63 as i64));
            let _ = ((l.v3.wrapping_add(216_i64)), (l.v64.wrapping_add(1_i64)));
            l.v48 = (l.v48 as i64).wrapping_add(40_i64);
            l.v49 = ((l.v49 as i64).wrapping_sub(40_i64) as u64);
            l.v50 = (l.v50 as i64).wrapping_add(5_i64);
            return Some(if ((l.v65.wrapping_add(40_i64)) == l.v47) { 461 } else { 463 });
        }
        461 => {
            return Some(481);
        }
        462 => {
            return Some(463);
        }
        463 => {
            return Some(446);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(470);
        }
        466 => {
            l.v143 = 1_i64;
            l.v59 = l.v3;
            l.v60 = (l.v3.wrapping_add(192_i64));
            return Some(if (l.v60 != (l.v59.wrapping_add(22_i64))) { 467 } else { 469 });
        }
        467 => {
            return Some(457);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            l.v158 = l.v52;
            l.v156 = ((l.v54 as i64) as i128);
            l.v142 = ((l.v55 as i64) as u32);
            let _ = sub_1a4140(&[(0_i64.wrapping_add(22_i64)), 0_i64, 0_i64]);
            l.v55 = ((l.v142 as i64) as u32);
            l.v54 = ((l.v156 as i64) as i128);
            l.v52 = l.v158;
            l.v47 = l.v167;
            l.v38 = l.v138;
            return Some(457);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(474);
        }
        473 => {
            return Some(446);
        }
        474 => {
            return Some(if (l.v47 != l.v48) { 475 } else { 480 });
        }
        475 => {
            l.v67 = (({ let _d = 40_i64; if _d == 0 { 0_i64 } else { (l.v49 as i64).wrapping_div(_d) } }) as u64);
            return Some(476);
        }
        476 => {
            return Some(if ((l.v50.wrapping_sub(1_i64)) != 0_i64) { 477 } else { 478 });
        }
        477 => {
            let _ = free(&[0_i64]);
            l.v38 = l.v138;
            return Some(478);
        }
        478 => {
            l.v50 = (l.v50 as i64).wrapping_add(5_i64);
            l.v67 = (l.v67 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v67 as i64) != 0_i64) { 476 } else { 479 });
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0xa8adf0 | source=crates/kr-entity/src/sys.rs:898 | blocks=480..494
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8adf0_part12(l: &mut LocalsA8ADF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            l.v14 = l.v151;
            l.v37 = l.v162;
            return Some(if ((l.v180 as i64) != 0_i64) { 482 } else { 483 });
        }
        482 => {
            let _ = free(&[l.ptr]);
            l.v38 = l.v138;
            return Some(483);
        }
        483 => {
            return Some(484);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(if (0_i64 != l.v37) { 486 } else { 490 });
        }
        486 => {
            l.v36 = (l.v3.wrapping_add(272_i64));
            return Some(if (l.v36 != 0_i64) { 487 } else { 489 });
        }
        487 => {
            return Some(426);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(485);
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(if (l.v177 != 0_i64) { 492 } else { 493 });
        }
        492 => {
            let _ = free(&[0_i64]);
            return Some(493);
        }
        493 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa8adf0 | size=5400B | source=crates/kr-entity/src/sys.rs:898
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:892 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a8adf0(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut l = LocalsA8ADF0 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        ptra: 0_u8,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i32,
        v102: 0_i64,
        v103: 0_u32,
        v104: 0.0_f64,
        v105: 0.0_f64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i8,
        v114: 0_i64,
        v115: 0_u32,
        v116: 0_i64,
        v117: 0_u64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_u64,
        v122: 0_i64,
        v123: 0.0_f64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i8,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0.0_f64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v141: 0_u32,
        v142: 0_u32,
        v143: 0_i64,
        v144: 0_u32,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_u64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0.0_f64,
        v162: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0.0_f64,
        v169: 0_i128,
        v17: 0_u32,
        v170: 0.0_f64,
        v171: 0.0_f64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0.0_f64,
        v175: 0.0_f64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i8,
        v22: false,
        v23: 0_i64,
        v24: 0_i8,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i8,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i8,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: false,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i128,
        v55: 0_u32,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u32,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0.0_f64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_u64,
        v73: 0_u32,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i8,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0.0_f64,
        v80: 0_u64,
        v81: 0_i64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_i32,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0.0_f64,
        v92: 0_u64,
        v93: 0_u64,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_i8,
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
            0 => sub_a8adf0_part0(&mut l, _pc),
            1 => sub_a8adf0_part1(&mut l, _pc),
            2 => sub_a8adf0_part2(&mut l, _pc),
            3 => sub_a8adf0_part3(&mut l, _pc),
            4 => sub_a8adf0_part4(&mut l, _pc),
            5 => sub_a8adf0_part5(&mut l, _pc),
            6 => sub_a8adf0_part6(&mut l, _pc),
            7 => sub_a8adf0_part7(&mut l, _pc),
            8 => sub_a8adf0_part8(&mut l, _pc),
            9 => sub_a8adf0_part9(&mut l, _pc),
            10 => sub_a8adf0_part10(&mut l, _pc),
            11 => sub_a8adf0_part11(&mut l, _pc),
            12 => sub_a8adf0_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=358 | chunks=9
#[allow(dead_code)]
struct LocalsA889A0 {
    a1: i64,
    a2: u32,
    a3: i64,
    a4: i8,
    a5: i64,
    a6: f64,
    a7: f64,
    a8: f64,
    a9: f64,
    v10: u64,
    v100: i32,
    v101: i64,
    v102: u64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i128,
    v108: i128,
    v109: u64,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: u64,
    v114: u64,
    v115: u64,
    v116: i64,
    v117: u64,
    v118: u64,
    v119: i8,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i32,
    v124: i64,
    v125: u64,
    v126: i64,
    v127: i64,
    v128: i128,
    v129: i128,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: u64,
    v135: i64,
    v136: i64,
    v137: i8,
    v138: i64,
    v139: u64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i8,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i8,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i8,
    v150: i64,
    v151: f64,
    v152: u32,
    v153: bool,
    v154: f64,
    v155: f64,
    v156: i64,
    v157: i64,
    v158: f64,
    v159: i64,
    v16: bool,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i8,
    v166: i64,
    v167: i64,
    v168: f64,
    v169: f64,
    v17: i64,
    v170: u64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i128,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v19: i128,
    v20: f64,
    v21: i64,
    v22: i128,
    v23: f64,
    v24: f64,
    v25: i8,
    v26: i8,
    v27: i8,
    v28: f64,
    v29: i64,
    v30: i64,
    v31: i8,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: u64,
    v39: i64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: u64,
    v44: i64,
    v45: i32,
    v46: i128,
    v47: i128,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: u32,
    v56: f64,
    v57: f64,
    v58: u64,
    v59: u64,
    v60: i64,
    v61: u64,
    v62: u64,
    v63: i8,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i32,
    v68: i128,
    v69: i128,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: u64,
    v77: i64,
    v78: u32,
    v79: u64,
    v80: f64,
    v81: u64,
    v82: u64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i8,
    v87: u64,
    v88: u64,
    v89: i64,
    v9: u64,
    v90: u64,
    v91: i64,
    v92: u64,
    v93: u64,
    v94: u64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: i64,
}

// split-helper 1/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part0(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a80580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v9 = ((l.a1.wrapping_add(272_i64)) as u64);
            return Some(if ((l.v9 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v10 = ((l.a1.wrapping_add(280_i64)) as u64);
            l.v11 = ((l.v10 as i64) as u64);
            l.v12 = (l.a1.wrapping_add(272_i64));
            return Some(4);
        }
        4 => {
            l.v13 = (4_i64.wrapping_mul((l.v12.wrapping_add(7182_i64))));
            l.v14 = -1_i64;
            return Some(5);
        }
        5 => {
            return Some(if (l.v13 == 0_i64) { 6 } else { 12 });
        }
        6 => {
            l.v14 = (l.v12.wrapping_add(7182_i64));
            return Some(7);
        }
        7 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 8 } else { 10 });
        }
        8 => {
            return None;
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v12 = (l.v12.wrapping_add(((8_i64.wrapping_mul(l.v14)).wrapping_add(7184_i64))));
            return Some(4);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v15 = (((if ((l.a2 as i64) > (l.v12.wrapping_add(((4_i64.wrapping_mul(l.v14)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.a2 as i64) < (l.v12.wrapping_add(((4_i64.wrapping_mul(l.v14)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as i64;
            l.v13 = (l.v13 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v15 as i64) == 1_i64) { 5 } else { 13 });
        }
        13 => {
            return Some(if ((l.v15 as i64) != 0_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(7);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if ((l.v12.wrapping_add(((648_i64.wrapping_mul(l.v14)).wrapping_add(648_i64)))) != 1_i64) { 17 } else { 19 });
        }
        17 => {
            return None;
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if (((648_i64.wrapping_mul(l.v14)).wrapping_add((l.v12.wrapping_add(649_i64)))) != 0_i64) { 20 } else { 22 });
        }
        20 => {
            return None;
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v17 = l.a5;
            return Some(if ((l.a5 == 0_i64) || ((((l.v17.wrapping_add(194_i64)).wrapping_add(0_i64)) != 0_i64) || (((l.v17.wrapping_add(77_i64)).wrapping_add(1_i64)) == 0_i64))) { 23 } else { 25 });
        }
        23 => {
            return None;
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = (((l.v19 as i64).wrapping_add(0_i64)), (l.a1.wrapping_add(352_i64)));
            l.v20 = ((_mm_cmplt_sd(&[0_i64, (l.v19 as i64)]).wrapping_add(0_i64)) as f64);
            l.v21 = (((!(l.v20 as i64)) & 4629841154425225216_i64) | (((l.v19 as i64).wrapping_add(0_i64)) & (l.v20 as i64)));
            return Some(if (l.v21 < ((1.0_f64).to_bits() as i64)) { 26 } else { 27 });
        }
        26 => {
            let _ = ((l.v182.wrapping_add(0_i64)), 4607182418800017408_i64);
            let _ = (l.v185, l.v21);
            let _ = (l.v177, l.v182);
            let _ = ((l.v177.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v177.wrapping_add(16_i64)), l.v185);
            let _ = ((l.v177.wrapping_add(24_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(27);
        }
        27 => {
            let _ = (((l.v22 as i64).wrapping_add(0_i64)), (l.a1.wrapping_add(344_i64)));
            l.v23 = ((_mm_cmplt_sd(&[0_i64, (l.v22 as i64)]).wrapping_add(0_i64)) as f64);
            l.v24 = (({ let _d = ({ let _d = (((!(l.v23 as i64)) & 4607182418800017408_i64) | (((l.v22 as i64).wrapping_add(0_i64)) & (l.v23 as i64))); if _d == 0 { 0_i64 } else { ((1000.0_f64).to_bits() as i64).wrapping_div(_d) } }); if _d == 0 { 0_i64 } else { fmin(&[l.v21, fmax(&[((1.0_f64).to_bits() as i64), (l.a7 as i64)])]).wrapping_div(_d) } }) as f64);
            l.v25 = ((l.a1.wrapping_add(392_i64)) as i8);
            l.v152 = ((l.a2 as i64) as u32);
            l.v159 = l.a1;
            l.v158 = ((l.a8 as i64) as f64);
            return Some(if ((l.v25 as i64) == 0_i64) { 28 } else { 33 });
        }
        28 => {
            l.v26 = ((l.a1.wrapping_add(393_i64)) as i8);
            l.v27 = (1_i64 as i8);
            l.v28 = ((l.a6 as i64) as f64);
            return Some(if ((l.a4 as i64) != 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(41);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(38);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if ((l.a4 as i64) == 0_i64) { 34 } else { 40 });
        }
        34 => {
            l.v168 = ((l.v24 as i64) as f64);
            l.v29 = l.a5;
            l.v30 = l.a3;
            l.v154 = ((l.a6 as i64) as f64);
            l.v31 = (sub_a80580(&[l.a1, (l.a2 as i64), 0_i64, 0_i64]) as i8);
            l.v28 = ((l.v154 as i64) as f64);
            l.a8 = ((l.v158 as i64) as f64);
            l.a1 = l.v159;
            l.a2 = ((l.v152 as i64) as u32);
            return Some(if ((l.v31 as i64) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return None;
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.a3 = l.v30;
            l.a5 = l.v29;
            l.v26 = ((l.v159.wrapping_add(393_i64)) as i8);
            l.v24 = ((l.v168 as i64) as f64);
            return Some(38);
        }
        38 => {
            l.v27 = (((l.v25 as i64) ^ 1_i64) as i8);
            return Some(41);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part1(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v26 = ((l.a1.wrapping_add(393_i64)) as i8);
            l.v27 = (1_i64 as i8);
            l.v28 = ((l.a6 as i64) as f64);
            return Some(41);
        }
        41 => {
            let _ = ((l.a1.wrapping_add(393_i64)), (l.v27 as i64));
            l.v32 = (l.a1.wrapping_add(288_i64));
            l.v33 = 0_i64;
            l.v34 = (0_i64 as u64);
            l.v171 = l.a5;
            l.v165 = ((l.v26 as i64) as i8);
            l.v35 = 0_i64;
            return Some(42);
        }
        42 => {
            l.v153 = (1_i64 != 0_i64);
            return Some(if (l.v32 == 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(166);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if ((l.v34 as i64) != 0_i64) { 46 } else { 51 });
        }
        46 => {
            return Some(if ((l.v10 as i64) >= ((l.v34 as i64).wrapping_add(7182_i64))) { 47 } else { 49 });
        }
        47 => {
            return Some(71);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(83);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if ((l.v10 as i64) == 0_i64) { 52 } else { 54 });
        }
        52 => {
            l.v34 = ((l.v9 as i64) as u64);
            return Some(69);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v34 = ((l.v9 as i64) as u64);
            return Some(if (((l.v10 as i64) & 7_i64) == 0_i64) { 55 } else { 63 });
        }
        55 => {
            l.v40 = ((l.v10 as i64) as u64);
            return Some(if ((l.v10 as i64) < 8_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(69);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v34 = ((((((((((l.v34 as i64).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v40 = ((l.v40 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v40 as i64) != 0_i64) { 59 } else { 61 });
        }
        61 => {
            return Some(69);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v39 = 0_i64;
            return Some(64);
        }
        64 => {
            l.v34 = (((l.v34 as i64).wrapping_add(7184_i64)) as u64);
            l.v39 = (l.v39 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v10 as i64) & 7_i64) != l.v39) { 64 } else { 65 });
        }
        65 => {
            l.v40 = (((l.v10 as i64).wrapping_sub(l.v39)) as u64);
            return Some(if ((l.v10 as i64) >= 8_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(60);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v9 = (0_i64 as u64);
            l.v10 = (0_i64 as u64);
            return Some(if (((l.v34 as i64).wrapping_add(7182_i64)) == 0_i64) { 70 } else { 82 });
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if true { 73 } else { 80 });
        }
        73 => {
            l.v37 = ((l.v34 as i64) as u64);
            return Some(if ((l.v34 as i64) == 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(80);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as u64;
            l.v38 = (((l.v34 as i64).wrapping_add(7180_i64)) as u64);
            l.v34 = ((l.v34 as i64) as u64);
            return Some(if ((l.v38 as i64) < ((l.v37 as i64).wrapping_add(7182_i64))) { 77 } else { 79 });
        }
        77 => {
            return Some(84);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(72);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part2(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a775e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a87240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v37 = ((l.v34 as i64) as u64);
            l.v38 = ((l.v10 as i64) as u64);
            return Some(84);
        }
        84 => {
            return Some(if ((l.v9 as i64) == 0_i64) { 85 } else { 87 });
        }
        85 => {
            l.v10 = (((l.v38 as i64).wrapping_add(1_i64)) as u64);
            l.v34 = ((l.v37 as i64) as u64);
            return Some(103);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v41 = ((l.v37 as i64).wrapping_add(((8_i64.wrapping_mul((l.v38 as i64))).wrapping_add(7192_i64))));
            return Some(if (((l.v9 as i64) & 7_i64) != 0_i64) { 88 } else { 98 });
        }
        88 => {
            l.v42 = 0_i64;
            return Some(89);
        }
        89 => {
            l.v34 = (l.v41 as u64);
            l.v41 = (l.v41.wrapping_add(7184_i64));
            l.v42 = (l.v42 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v9 as i64) & 7_i64) != l.v42) { 89 } else { 90 });
        }
        90 => {
            l.v43 = (((l.v9 as i64).wrapping_sub(l.v42)) as u64);
            return Some(if ((l.v9 as i64) < 8_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(102);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v34 = ((((((((l.v41.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v41 = ((l.v34 as i64).wrapping_add(7184_i64));
            l.v43 = ((l.v43 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v43 as i64) != 0_i64) { 94 } else { 96 });
        }
        96 => {
            return Some(102);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v43 = ((l.v9 as i64) as u64);
            return Some(if ((l.v9 as i64) >= 8_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(95);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v10 = (0_i64 as u64);
            return Some(103);
        }
        103 => {
            l.v32 = (l.v32 as i64).wrapping_sub(1_i64) as i64;
            l.v36 = (648_i64.wrapping_mul((l.v38 as i64)));
            l.v9 = (0_i64 as u64);
            return Some(if (((l.v37 as i64).wrapping_add((l.v36.wrapping_add(648_i64)))) != 1_i64) { 42 } else { 104 });
        }
        104 => {
            l.v169 = ((l.v24 as i64) as f64);
            l.v155 = ((l.v28 as i64) as f64);
            l.v163 = l.a3;
            l.v44 = ((l.v37 as i64).wrapping_add((l.v36.wrapping_add(8_i64))));
            l.v45 = (((l.v37 as i64).wrapping_add((l.v36.wrapping_add(640_i64)))) as i32);
            return Some(if ((l.v45 as i64) == (l.a2 as i64)) { 105 } else { 106 });
        }
        105 => {
            l.v46 = (((l.v37 as i64).wrapping_add((l.v36.wrapping_add(520_i64)))) as i128);
            l.v47 = (((l.v37 as i64).wrapping_add((l.v36.wrapping_add(536_i64)))) as i128);
            let _ = ((l.v177.wrapping_add(32_i64)), ((l.v37 as i64).wrapping_add((l.v36.wrapping_add(552_i64)))));
            let _ = ((l.v177.wrapping_add(16_i64)), (l.v47 as i64));
            let _ = (l.v177, (l.v46 as i64));
            return Some(109);
        }
        106 => {
            let _ = sub_a775e0(&[0_i64, (0_i64.wrapping_add((l.v36.wrapping_add(8_i64)))), 0_i64]);
            return Some(if ((l.v177.wrapping_add(48_i64)) > 0_i64) { 107 } else { 108 });
        }
        107 => {
            let _ = free(&[(0_i64.wrapping_add(56_i64))]);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = sub_a87240(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v44.wrapping_add(216_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v44.wrapping_add(224_i64))]); 0_i64 })]);
            l.v187 = (((((l.v187 as i64) >> 32) << 32) | (((l.v45 as i64) as u32) as i64)));
            let _ = ((l.v185.wrapping_add(24_i64)), l.v177);
            let _ = ((l.v185.wrapping_add(40_i64)), (l.v177.wrapping_add(16_i64)));
            let _ = (l.v186, (l.v177.wrapping_add(32_i64)));
            l.v48 = l.v185;
            return Some(if (l.v185 != -1_i64) { 110 } else { 165 });
        }
        110 => {
            l.v49 = malloc(&[0_i64]);
            return Some(if (l.v49 != 0_i64) { 111 } else { 163 });
        }
        111 => {
            l.v51 = l.v49;
            let _ = ((l.v49.wrapping_add(9_i64)), l.v187);
            l.v52 = ((l.v185.wrapping_add(8_i64)) as i128);
            l.v53 = ((l.v185.wrapping_add(24_i64)) as i128);
            l.v54 = ((l.v185.wrapping_add(40_i64)) as i128);
            let _ = ((l.v49.wrapping_add(56_i64)), l.v186);
            let _ = ((l.v49.wrapping_add(40_i64)), (l.v54 as i64));
            let _ = ((l.v49.wrapping_add(24_i64)), (l.v53 as i64));
            let _ = ((l.v49.wrapping_add(8_i64)), (l.v52 as i64));
            let _ = (l.v49, l.v48);
            l.v174 = 4_i64;
            l.v175 = l.v49;
            l.v176 = 1_i64;
            l.v160 = 1_i64;
            l.v55 = ((l.v152 as i64) as u32);
            l.a3 = l.v163;
            l.v56 = ((l.v158 as i64) as f64);
            l.v57 = ((l.v155 as i64) as f64);
            l.v24 = ((l.v169 as i64) as f64);
            return Some(if (l.v32 == 0_i64) { 112 } else { 115 });
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v35 = l.v175;
            l.v153 = ((if (l.v174 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v33 = l.v160;
            l.v28 = ((l.v57 as i64) as f64);
            return Some(166);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if (2_i64 != 0_i64) { 117 } else { 162 });
        }
        117 => {
            return Some(if ((l.v10 as i64) < ((l.v34 as i64).wrapping_add(7182_i64))) { 118 } else { 119 });
        }
        118 => {
            l.v58 = ((l.v10 as i64) as u64);
            l.v59 = ((l.v34 as i64) as u64);
            l.v10 = (l.v10 as i64).wrapping_add(1_i64) as u64;
            return Some(141);
        }
        119 => {
            l.v50 = (((((l.v50 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v61 = (0_i64 as u64);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part3(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a775e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a87240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v59 = ((l.v34 as i64) as u64);
            return Some(if ((l.v34 as i64) == 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(81);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v62 = ((l.v61 as i64) as u64);
            l.v63 = (l.v50 as i8);
            l.v61 = (l.v61 as i64).wrapping_add(1_i64) as u64;
            l.v58 = (((l.v34 as i64).wrapping_add(7180_i64)) as u64);
            l.v50 = (((((l.v50 as i64) >> 32) << 32) | (((l.v50.wrapping_add(1_i64)) as u32) as i64)));
            l.v34 = ((l.v34 as i64) as u64);
            return Some(if ((l.v58 as i64) >= ((l.v59 as i64).wrapping_add(7182_i64))) { 120 } else { 124 });
        }
        124 => {
            return Some(if ((l.v61 as i64) != 0_i64) { 125 } else { 139 });
        }
        125 => {
            l.v50 = ((l.v59 as i64).wrapping_add(((8_i64.wrapping_mul((l.v58 as i64))).wrapping_add(7192_i64))));
            return Some(if (((l.v61 as i64) & 7_i64) != 0_i64) { 126 } else { 134 });
        }
        126 => {
            l.v64 = ((l.v63 as i64) & 7_i64);
            l.v65 = 0_i64;
            return Some(127);
        }
        127 => {
            l.v34 = (l.v50 as u64);
            l.v50 = (l.v50.wrapping_add(7184_i64));
            l.v65 = (l.v65 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v64 != l.v65) { 127 } else { 128 });
        }
        128 => {
            l.v61 = ((l.v61 as i64).wrapping_sub(l.v65) as u64);
            return Some(if ((l.v62 as i64) >= 7_i64) { 129 } else { 133 });
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v34 = ((((((((l.v50.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v50 = ((l.v34 as i64).wrapping_add(7184_i64));
            l.v61 = ((l.v61 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v61 as i64) != 0_i64) { 130 } else { 132 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(138);
        }
        134 => {
            return Some(if ((l.v62 as i64) >= 7_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(131);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v10 = (0_i64 as u64);
            return Some(140);
        }
        139 => {
            l.v34 = ((l.v59 as i64) as u64);
            l.v10 = (((l.v58 as i64).wrapping_add(1_i64)) as u64);
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v32 = (l.v32 as i64).wrapping_sub(1_i64) as i64;
            l.v60 = (648_i64.wrapping_mul((l.v58 as i64)));
            return Some(if (((l.v59 as i64).wrapping_add((l.v60.wrapping_add(648_i64)))) == 1_i64) { 142 } else { 156 });
        }
        142 => {
            l.v66 = ((l.v59 as i64).wrapping_add((l.v60.wrapping_add(8_i64))));
            l.v67 = (((l.v59 as i64).wrapping_add((l.v60.wrapping_add(640_i64)))) as i32);
            return Some(if ((l.v67 as i64) == (l.v55 as i64)) { 143 } else { 144 });
        }
        143 => {
            l.v68 = (((l.v59 as i64).wrapping_add((l.v60.wrapping_add(520_i64)))) as i128);
            l.v69 = (((l.v59 as i64).wrapping_add((l.v60.wrapping_add(536_i64)))) as i128);
            let _ = ((l.v182.wrapping_add(4_i64)), ((l.v59 as i64).wrapping_add((l.v60.wrapping_add(552_i64)))));
            let _ = ((l.v182.wrapping_add(2_i64)), (l.v69 as i64));
            let _ = (l.v182, (l.v68 as i64));
            return Some(147);
        }
        144 => {
            let _ = sub_a775e0(&[0_i64, (0_i64.wrapping_add((l.v60.wrapping_add(8_i64)))), 0_i64]);
            return Some(if (l.v183 > 0_i64) { 145 } else { 146 });
        }
        145 => {
            let _ = free(&[0_i64]);
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = sub_a87240(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v66.wrapping_add(216_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v66.wrapping_add(224_i64))]); 0_i64 })]);
            l.v178 = (((((l.v178 as i64) >> 32) << 32) | (((l.v67 as i64) as u32) as i64)));
            let _ = qmemcpy(&[(l.v177.wrapping_add(24_i64)), l.v182, 48_i64]);
            l.v70 = l.v177;
            l.v179 = ((l.v177.wrapping_add(8_i64)) as i128);
            let _ = qmemcpy(&[l.v180, l.v182, 0_i64]);
            l.v181 = l.v178;
            l.v55 = ((l.v152 as i64) as u32);
            l.a3 = l.v163;
            l.v56 = ((l.v158 as i64) as f64);
            l.v57 = ((l.v155 as i64) as f64);
            l.v24 = ((l.v169 as i64) as f64);
            return Some(if (l.v177 == -1_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(113);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v71 = l.v160;
            return Some(if (l.v160 == l.v174) { 151 } else { 152 });
        }
        151 => {
            let _ = sub_1a3c40(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v24 = ((l.v169 as i64) as f64);
            l.v57 = ((l.v155 as i64) as f64);
            l.v56 = ((l.v158 as i64) as f64);
            l.a3 = l.v163;
            l.v55 = ((l.v152 as i64) as u32);
            l.v51 = l.v175;
            return Some(152);
        }
        152 => {
            l.v72 = (80_i64.wrapping_mul(l.v160));
            let _ = ((l.v51.wrapping_add(l.v72)), l.v70);
            l.v73 = (l.v180 as i128);
            l.v74 = ((l.v180.wrapping_add(2_i64)) as i128);
            l.v75 = ((l.v180.wrapping_add(4_i64)) as i128);
            let _ = ((l.v51.wrapping_add((l.v72.wrapping_add(8_i64)))), (l.v179 as i64));
            let _ = ((l.v51.wrapping_add((l.v72.wrapping_add(24_i64)))), (l.v73 as i64));
            let _ = ((l.v51.wrapping_add((l.v72.wrapping_add(40_i64)))), (l.v74 as i64));
            let _ = ((l.v51.wrapping_add((l.v72.wrapping_add(56_i64)))), (l.v75 as i64));
            let _ = ((l.v51.wrapping_add((l.v72.wrapping_add(72_i64)))), l.v181);
            l.v160 = (l.v160 as i64).wrapping_add(1_i64) as i64;
            l.v176 = (l.v71.wrapping_add(1_i64));
            return Some(if (l.v32 == 0_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(113);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(160);
        }
        156 => {
            return Some(if (l.v32 == 0_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(113);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part4(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a81e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(116);
        }
        161 => {
            return Some(116);
        }
        162 => {
            return Some(163);
        }
        163 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(164);
        }
        164 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(165);
        }
        165 => {
            l.v33 = 0_i64;
            l.a3 = l.v163;
            l.v28 = ((l.v155 as i64) as f64);
            l.v24 = ((l.v169 as i64) as f64);
            return Some(166);
        }
        166 => {
            l.v76 = (9223372036854775807_i64 as u64);
            return Some(if ((l.v28 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 167 } else { 168 });
        }
        167 => {
            l.v76 = ((l.v28 as i64) as u64);
            return Some(168);
        }
        168 => {
            let _ = sub_a81e10(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v77 = l.v159;
            l.v78 = ((l.v152 as i64) as u32);
            let _ = ((l.v159.wrapping_add(393_i64)), (l.v165 as i64));
            l.v79 = ((l.v159.wrapping_add(272_i64)) as u64);
            l.v80 = ((l.v158 as i64) as f64);
            l.v172 = l.v35;
            return Some(if ((l.v79 as i64) == 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(339);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v81 = ((l.v159.wrapping_add(280_i64)) as u64);
            l.v82 = ((l.v81 as i64) as u64);
            l.v83 = (l.v159.wrapping_add(272_i64));
            return Some(172);
        }
        172 => {
            l.v84 = (4_i64.wrapping_mul((l.v83.wrapping_add(7182_i64))));
            l.v85 = -1_i64;
            return Some(173);
        }
        173 => {
            return Some(if (l.v84 == 0_i64) { 174 } else { 180 });
        }
        174 => {
            l.v85 = (l.v83.wrapping_add(7182_i64));
            return Some(175);
        }
        175 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(321);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v83 = (l.v83.wrapping_add(((8_i64.wrapping_mul(l.v85)).wrapping_add(7184_i64))));
            return Some(172);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v86 = (((if ((l.v152 as i64) > (l.v83.wrapping_add(((4_i64.wrapping_mul(l.v85)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v152 as i64) < (l.v83.wrapping_add(((4_i64.wrapping_mul(l.v85)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v85 = (l.v85 as i64).wrapping_add(1_i64) as i64;
            l.v84 = (l.v84 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v86 as i64) == 1_i64) { 173 } else { 181 });
        }
        181 => {
            return Some(if ((l.v86 as i64) != 0_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(175);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(if ((l.v83.wrapping_add(((648_i64.wrapping_mul(l.v85)).wrapping_add(649_i64)))) != 0_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(321);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v87 = (((648_i64.wrapping_mul(l.v85)).wrapping_add((l.v83.wrapping_add(496_i64)))) as u64);
            l.v88 = ((l.v159.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v87 as i64) >= (l.v88 as i64)) { 188 } else { 190 });
        }
        188 => {
            return Some(164);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v166 = (l.v159.wrapping_add(8_i64));
            return Some(if ((l.v166.wrapping_add(((200_i64.wrapping_mul((l.v87 as i64))).wrapping_add(192_i64)))) != 1_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(321);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v89 = (l.v159.wrapping_add(288_i64));
            return Some(if (l.v89 == 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(321);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v90 = (0_i64 as u64);
            return Some(197);
        }
        197 => {
            return Some(if true { 198 } else { 247 });
        }
        198 => {
            return Some(if ((l.v90 as i64) == 0_i64) { 199 } else { 212 });
        }
        199 => {
            return Some(if ((l.v81 as i64) != 0_i64) { 200 } else { 210 });
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part5(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            l.v90 = ((l.v79 as i64) as u64);
            return Some(if (((l.v81 as i64) & 7_i64) != 0_i64) { 201 } else { 204 });
        }
        201 => {
            l.v91 = 0_i64;
            return Some(202);
        }
        202 => {
            l.v90 = (((l.v90 as i64).wrapping_add(7184_i64)) as u64);
            l.v91 = (l.v91 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v81 as i64) & 7_i64) != l.v91) { 202 } else { 203 });
        }
        203 => {
            l.v92 = (((l.v81 as i64).wrapping_sub(l.v91)) as u64);
            return Some(205);
        }
        204 => {
            l.v92 = ((l.v81 as i64) as u64);
            return Some(205);
        }
        205 => {
            return Some(if ((l.v81 as i64) >= 8_i64) { 206 } else { 209 });
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v90 = ((((((((((l.v90 as i64).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v92 = ((l.v92 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v92 as i64) != 0_i64) { 207 } else { 208 });
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(211);
        }
        210 => {
            l.v90 = ((l.v79 as i64) as u64);
            return Some(211);
        }
        211 => {
            l.v79 = (0_i64 as u64);
            l.v81 = (0_i64 as u64);
            return Some(212);
        }
        212 => {
            return Some(if ((l.v81 as i64) >= ((l.v90 as i64).wrapping_add(7182_i64))) { 213 } else { 223 });
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(if true { 215 } else { 222 });
        }
        215 => {
            l.v93 = ((l.v90 as i64) as u64);
            return Some(if ((l.v90 as i64) == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(81);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v79 = (l.v79 as i64).wrapping_add(1_i64) as u64;
            l.v94 = (((l.v90 as i64).wrapping_add(7180_i64)) as u64);
            l.v90 = ((l.v90 as i64) as u64);
            return Some(if ((l.v94 as i64) < ((l.v93 as i64).wrapping_add(7182_i64))) { 219 } else { 221 });
        }
        219 => {
            return Some(224);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(214);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v93 = ((l.v90 as i64) as u64);
            l.v94 = ((l.v81 as i64) as u64);
            return Some(224);
        }
        224 => {
            return Some(if ((l.v79 as i64) != 0_i64) { 225 } else { 235 });
        }
        225 => {
            l.v95 = ((l.v93 as i64).wrapping_add(((8_i64.wrapping_mul((l.v94 as i64))).wrapping_add(7192_i64))));
            return Some(if (((l.v79 as i64) & 7_i64) != 0_i64) { 226 } else { 229 });
        }
        226 => {
            l.v96 = l.v89;
            l.v97 = 0_i64;
            return Some(227);
        }
        227 => {
            l.v90 = (l.v95 as u64);
            l.v95 = (l.v95.wrapping_add(7184_i64));
            l.v97 = (l.v97 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v79 as i64) & 7_i64) != l.v97) { 227 } else { 228 });
        }
        228 => {
            l.v98 = (((l.v79 as i64).wrapping_sub(l.v97)) as u64);
            l.v89 = l.v96;
            return Some(230);
        }
        229 => {
            l.v98 = ((l.v79 as i64) as u64);
            return Some(230);
        }
        230 => {
            return Some(if ((l.v79 as i64) >= 8_i64) { 231 } else { 234 });
        }
        231 => {
            return Some(232);
        }
        232 => {
            l.v90 = ((((((((l.v95.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v95 = ((l.v90 as i64).wrapping_add(7184_i64));
            l.v98 = ((l.v98 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v98 as i64) != 0_i64) { 232 } else { 233 });
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v81 = (0_i64 as u64);
            return Some(236);
        }
        235 => {
            l.v81 = (((l.v94 as i64).wrapping_add(1_i64)) as u64);
            l.v90 = ((l.v93 as i64) as u64);
            return Some(236);
        }
        236 => {
            l.v89 = (l.v89 as i64).wrapping_sub(1_i64) as i64;
            l.v99 = (648_i64.wrapping_mul((l.v94 as i64)));
            l.v100 = (((l.v93 as i64).wrapping_add(((648_i64.wrapping_mul((l.v94 as i64))).wrapping_add(640_i64)))) as i32);
            return Some(if (((l.v100 as i64) != (l.v152 as i64)) && ((((l.v93 as i64).wrapping_add((l.v99.wrapping_add(648_i64)))) != 0_i64) && (((l.v93 as i64).wrapping_add((l.v99.wrapping_add(649_i64)))) == 0_i64))) { 237 } else { 243 });
        }
        237 => {
            l.v101 = ((l.v93 as i64).wrapping_add((l.v99.wrapping_add(8_i64))));
            l.v102 = (((l.v93 as i64).wrapping_add((l.v99.wrapping_add(496_i64)))) as u64);
            return Some(if ((l.v102 as i64) >= (l.v88 as i64)) { 238 } else { 239 });
        }
        238 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(239);
        }
        239 => {
            return Some(if ((l.v166.wrapping_add(((200_i64.wrapping_mul((l.v102 as i64))).wrapping_add(192_i64)))) == 1_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part6(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a775e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(247);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v79 = (0_i64 as u64);
            return Some(if (l.v89 == 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(321);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(197);
        }
        247 => {
            l.v170 = ((l.v81 as i64) as u64);
            l.v103 = l.v89;
            l.v156 = (l.v159.wrapping_add(16_i64));
            l.v161 = l.v33;
            let _ = sub_a775e0(&[0_i64, 0_i64, 0_i64]);
            l.v104 = (l.v101.wrapping_add(488_i64));
            return Some(if ((l.v185.wrapping_add(48_i64)) > 0_i64) { 248 } else { 249 });
        }
        248 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(249);
        }
        249 => {
            l.v105 = malloc(&[0_i64]);
            return Some(if (l.v105 != 0_i64) { 250 } else { 356 });
        }
        250 => {
            l.v107 = (l.v185 as i128);
            l.v108 = ((l.v185.wrapping_add(16_i64)) as i128);
            let _ = ((l.v105.wrapping_add(2_i64)), (l.v185.wrapping_add(32_i64)));
            let _ = ((l.v105.wrapping_add(1_i64)), (l.v108 as i64));
            let _ = (l.v105, (l.v107 as i64));
            let _ = ((l.v105.wrapping_add(12_i64)), (l.v100 as i64));
            let _ = ((l.v105.wrapping_add(7_i64)), l.v104);
            let _ = ((l.v179 as i64), 4_i64);
            let _ = (((l.v179 as i64).wrapping_add(1_i64)), l.v105);
            let _ = ((l.v180.wrapping_add(0_i64)), 1_i64);
            l.v78 = ((l.v152 as i64) as u32);
            l.v77 = l.v159;
            l.v80 = ((l.v158 as i64) as f64);
            l.v109 = (l.v156 as u64);
            return Some(if (l.v103 != 0_i64) { 251 } else { 290 });
        }
        251 => {
            l.v110 = l.v103;
            l.v164 = l.v105;
            l.v111 = 1_i64;
            l.v33 = l.v161;
            return Some(252);
        }
        252 => {
            l.v112 = l.v111;
            l.v113 = ((l.v170 as i64) as u64);
            return Some(253);
        }
        253 => {
            return Some(if true { 254 } else { 284 });
        }
        254 => {
            return Some(if ((l.v113 as i64) >= ((l.v90 as i64).wrapping_add(7182_i64))) { 255 } else { 272 });
        }
        255 => {
            l.v116 = l.v110;
            l.v106 = (((((l.v106 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v117 = (0_i64 as u64);
            return Some(256);
        }
        256 => {
            l.v115 = ((l.v90 as i64) as u64);
            return Some(if ((l.v90 as i64) == 0_i64) { 257 } else { 259 });
        }
        257 => {
            return Some(81);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v118 = ((l.v117 as i64) as u64);
            l.v119 = (l.v106 as i8);
            l.v117 = (l.v117 as i64).wrapping_add(1_i64) as u64;
            l.v114 = (((l.v90 as i64).wrapping_add(7180_i64)) as u64);
            l.v106 = (l.v106.wrapping_add(1_i64));
            l.v90 = ((l.v90 as i64) as u64);
            return Some(if ((l.v114 as i64) >= ((l.v115 as i64).wrapping_add(7182_i64))) { 256 } else { 260 });
        }
        260 => {
            return Some(if ((l.v117 as i64) != 0_i64) { 261 } else { 270 });
        }
        261 => {
            l.v106 = ((l.v115 as i64).wrapping_add(((8_i64.wrapping_mul((l.v114 as i64))).wrapping_add(7192_i64))));
            return Some(if (((l.v117 as i64) & 7_i64) != 0_i64) { 262 } else { 265 });
        }
        262 => {
            l.v120 = ((l.v119 as i64) & 7_i64);
            l.v121 = 0_i64;
            return Some(263);
        }
        263 => {
            l.v90 = (l.v106 as u64);
            l.v106 = (l.v106.wrapping_add(7184_i64));
            l.v121 = (l.v121 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v120 != l.v121) { 263 } else { 264 });
        }
        264 => {
            l.v117 = ((l.v117 as i64).wrapping_sub(l.v121) as u64);
            l.v109 = (l.v156 as u64);
            return Some(265);
        }
        265 => {
            l.v110 = l.v116;
            return Some(if ((l.v118 as i64) >= 7_i64) { 266 } else { 269 });
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v90 = ((((((((l.v106.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v106 = ((l.v90 as i64).wrapping_add(7184_i64));
            l.v117 = ((l.v117 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v117 as i64) != 0_i64) { 267 } else { 268 });
        }
        268 => {
            return Some(269);
        }
        269 => {
            l.v113 = (0_i64 as u64);
            return Some(271);
        }
        270 => {
            l.v90 = ((l.v115 as i64) as u64);
            l.v110 = l.v116;
            l.v113 = (((l.v114 as i64).wrapping_add(1_i64)) as u64);
            return Some(271);
        }
        271 => {
            return Some(273);
        }
        272 => {
            l.v114 = ((l.v113 as i64) as u64);
            l.v115 = ((l.v90 as i64) as u64);
            l.v113 = (l.v113 as i64).wrapping_add(1_i64) as u64;
            return Some(273);
        }
        273 => {
            l.v110 = (l.v110 as i64).wrapping_sub(1_i64) as i64;
            l.v122 = (648_i64.wrapping_mul((l.v114 as i64)));
            l.v123 = (((l.v115 as i64).wrapping_add(((648_i64.wrapping_mul((l.v114 as i64))).wrapping_add(640_i64)))) as i32);
            return Some(if (((l.v123 as i64) != (l.v78 as i64)) && ((((l.v115 as i64).wrapping_add((l.v122.wrapping_add(648_i64)))) != 0_i64) && (((l.v115 as i64).wrapping_add((l.v122.wrapping_add(649_i64)))) == 0_i64))) { 274 } else { 280 });
        }
        274 => {
            l.v124 = ((l.v115 as i64).wrapping_add((l.v122.wrapping_add(8_i64))));
            l.v125 = (((l.v115 as i64).wrapping_add((l.v122.wrapping_add(496_i64)))) as u64);
            return Some(if ((l.v125 as i64) >= (l.v109 as i64)) { 275 } else { 276 });
        }
        275 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(276);
        }
        276 => {
            return Some(if ((l.v166.wrapping_add(((200_i64.wrapping_mul((l.v125 as i64))).wrapping_add(192_i64)))) == 1_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(284);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part7(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a775e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a86310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a88460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if (l.v110 == 0_i64) { 281 } else { 283 });
        }
        281 => {
            l.v111 = l.v112;
            return Some(292);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(253);
        }
        284 => {
            l.v170 = ((l.v113 as i64) as u64);
            l.v173 = l.v110;
            let _ = sub_a775e0(&[0_i64, 0_i64, 0_i64]);
            l.v126 = (l.v124.wrapping_add(488_i64));
            return Some(if ((l.v177.wrapping_add(48_i64)) > 0_i64) { 285 } else { 286 });
        }
        285 => {
            let _ = free(&[(0_i64.wrapping_add(56_i64))]);
            return Some(286);
        }
        286 => {
            let _ = qmemcpy(&[l.v182, l.v177, 0_i64]);
            l.v110 = l.v173;
            return Some(if (l.v112 == (l.v179 as i64)) { 287 } else { 288 });
        }
        287 => {
            let _ = sub_1a3c40(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v110 = l.v173;
            l.v164 = ((l.v179 as i64).wrapping_add(1_i64));
            return Some(288);
        }
        288 => {
            l.v127 = (l.v112.wrapping_shl((6_i64 as u32)));
            l.v128 = (l.v182 as i128);
            l.v129 = ((l.v182.wrapping_add(2_i64)) as i128);
            let _ = ((l.v164.wrapping_add((l.v127.wrapping_add(32_i64)))), (l.v182.wrapping_add(4_i64)));
            let _ = ((l.v164.wrapping_add((l.v127.wrapping_add(16_i64)))), (l.v129 as i64));
            let _ = ((l.v164.wrapping_add(l.v127)), (l.v128 as i64));
            let _ = ((l.v164.wrapping_add((l.v127.wrapping_add(48_i64)))), (l.v123 as i64));
            let _ = ((l.v164.wrapping_add((l.v127.wrapping_add(56_i64)))), l.v126);
            let _ = ((l.v180.wrapping_add(0_i64)), (l.v112.wrapping_add(1_i64)));
            l.v78 = ((l.v152 as i64) as u32);
            l.v77 = l.v159;
            l.v80 = ((l.v158 as i64) as f64);
            l.v109 = (l.v156 as u64);
            l.v111 = (l.v112.wrapping_add(1_i64));
            return Some(if (l.v110 != 0_i64) { 252 } else { 289 });
        }
        289 => {
            return Some(291);
        }
        290 => {
            l.v111 = 1_i64;
            l.v33 = l.v161;
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v130 = ((l.v179 as i64).wrapping_add(1_i64));
            l.v167 = (l.v179 as i64);
            l.v131 = (((l.v179 as i64).wrapping_add(1_i64)).wrapping_add((l.v111.wrapping_shl((6_i64 as u32)))));
            l.v157 = ((l.v179 as i64).wrapping_add(1_i64));
            return Some(293);
        }
        293 => {
            l.v132 = (l.v77.wrapping_add(272_i64));
            return Some(if (l.v132 == 0_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(295);
        }
        295 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(296);
        }
        296 => {
            l.v133 = (l.v130.wrapping_add(64_i64));
            l.v134 = ((l.v130.wrapping_add(56_i64)) as u64);
            l.v135 = (l.v77.wrapping_add(280_i64));
            return Some(297);
        }
        297 => {
            return Some(if true { 298 } else { 311 });
        }
        298 => {
            l.v136 = (4_i64.wrapping_mul((l.v132.wrapping_add(7182_i64))));
            l.v106 = -1_i64;
            return Some(299);
        }
        299 => {
            return Some(if (l.v136 == 0_i64) { 300 } else { 302 });
        }
        300 => {
            l.v106 = (l.v132.wrapping_add(7182_i64));
            return Some(307);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v137 = (((if ((l.v78 as i64) > (l.v132.wrapping_add(((4_i64.wrapping_mul(l.v106)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v78 as i64) < (l.v132.wrapping_add(((4_i64.wrapping_mul(l.v106)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v106 = (l.v106 as i64).wrapping_add(1_i64) as i64;
            l.v136 = (l.v136 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v137 as i64) == 1_i64) { 299 } else { 303 });
        }
        303 => {
            return Some(if ((l.v137 as i64) == 0_i64) { 304 } else { 306 });
        }
        304 => {
            return Some(311);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(295);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v132 = (l.v132.wrapping_add(((8_i64.wrapping_mul(l.v106)).wrapping_add(7184_i64))));
            return Some(297);
        }
        311 => {
            l.v138 = (648_i64.wrapping_mul(l.v106));
            l.v139 = ((l.v77.wrapping_add(16_i64)) as u64);
            l.v35 = l.v172;
            return Some(if ((l.v132.wrapping_add((l.v138.wrapping_add(496_i64)))) >= (l.v139 as i64)) { 312 } else { 313 });
        }
        312 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v132.wrapping_add((l.v138.wrapping_add(496_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(313);
        }
        313 => {
            return Some(if ((l.v134 as i64) >= (l.v139 as i64)) { 314 } else { 315 });
        }
        314 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(315);
        }
        315 => {
            let _ = sub_a88460(&[0_i64]);
            return Some(if ((l.v177.wrapping_add(0_i64)) != 0_i64) { 316 } else { 317 });
        }
        316 => {
            let _ = sub_a86310(&[0_i64, 0_i64, 0_i64, ((0_i64.wrapping_add(8_i64)).wrapping_mul(((l.v177.wrapping_add(24_i64)).wrapping_add(((0.001_f64).to_bits() as i64))))), ((0_i64.wrapping_add(16_i64)).wrapping_mul(((l.v177.wrapping_add(24_i64)).wrapping_add(((0.001_f64).to_bits() as i64)))))]);
            return Some(317);
        }
        317 => {
            l.v130 = l.v133;
            l.v78 = ((l.v152 as i64) as u32);
            l.v77 = l.v159;
            l.v80 = ((l.v158 as i64) as f64);
            return Some(if (l.v133 != l.v131) { 293 } else { 318 });
        }
        318 => {
            return Some(if (l.v167 != 0_i64) { 319 } else { 320 });
        }
        319 => {
            let _ = free(&[0_i64]);
            l.v80 = ((l.v158 as i64) as f64);
            l.v77 = l.v159;
            l.v78 = ((l.v152 as i64) as u32);
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0xa889a0 | source=crates/kr-entity/src/sys.rs:924 | blocks=320..358
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a889a0_part8(l: &mut LocalsA889A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a89cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v140 = (l.v77.wrapping_add(272_i64));
            return Some(if (l.v140 != 0_i64) { 322 } else { 338 });
        }
        322 => {
            l.v141 = (l.v77.wrapping_add(320_i64));
            l.v142 = ((l.v77.wrapping_add(394_i64)) as i8);
            l.v143 = (l.v77.wrapping_add(280_i64));
            return Some(323);
        }
        323 => {
            l.v144 = (4_i64.wrapping_mul((l.v140.wrapping_add(7182_i64))));
            l.v145 = -1_i64;
            return Some(324);
        }
        324 => {
            return Some(if (l.v144 == 0_i64) { 325 } else { 331 });
        }
        325 => {
            l.v145 = (l.v140.wrapping_add(7182_i64));
            return Some(326);
        }
        326 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 327 } else { 329 });
        }
        327 => {
            return Some(339);
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.v140 = (l.v140.wrapping_add(((8_i64.wrapping_mul(l.v145)).wrapping_add(7184_i64))));
            return Some(323);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v146 = (((if ((l.v78 as i64) > (l.v140.wrapping_add(((4_i64.wrapping_mul(l.v145)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v78 as i64) < (l.v140.wrapping_add(((4_i64.wrapping_mul(l.v145)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v145 = (l.v145 as i64).wrapping_add(1_i64) as i64;
            l.v144 = (l.v144 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v146 as i64) == 1_i64) { 324 } else { 332 });
        }
        332 => {
            return Some(if ((l.v146 as i64) != 0_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(326);
        }
        334 => {
            return Some(335);
        }
        335 => {
            let _ = ((l.v140.wrapping_add(((648_i64.wrapping_mul(l.v145)).wrapping_add(632_i64)))), (l.v80 as i64));
            return Some(if ((l.v142 as i64) != 0_i64) { 336 } else { 337 });
        }
        336 => {
            let _ = ((l.v140.wrapping_add(((648_i64.wrapping_mul(l.v145)).wrapping_add(504_i64)))), l.v141);
            return Some(337);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if (l.v33 != 0_i64) { 340 } else { 353 });
        }
        340 => {
            l.v147 = 0_i64;
            l.v162 = l.v33;
            return Some(341);
        }
        341 => {
            l.v148 = (l.v35.wrapping_add(((80_i64.wrapping_mul(l.v147)).wrapping_add(8_i64))));
            l.v149 = (l.v35.wrapping_add(((80_i64.wrapping_mul(l.v147)).wrapping_add(16_i64))));
            return Some(if (l.v149 != 0_i64) { 342 } else { 349 });
        }
        342 => {
            l.v150 = (l.v148.wrapping_add(4_i64));
            return Some(343);
        }
        343 => {
            return Some(if ((l.v150.wrapping_sub(4_i64)) != 0_i64) { 344 } else { 345 });
        }
        344 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v150.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(345);
        }
        345 => {
            return Some(if ((l.v150.wrapping_sub(1_i64)) > 0_i64) { 346 } else { 347 });
        }
        346 => {
            let _ = free(&[0_i64]);
            return Some(347);
        }
        347 => {
            l.v150 = (l.v150 as i64).wrapping_add(6_i64);
            l.v149 = (l.v149 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v149 != 0_i64) { 343 } else { 348 });
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v35 = l.v172;
            return Some(if ((l.v172.wrapping_add((80_i64.wrapping_mul(l.v147)))) != 0_i64) { 350 } else { 351 });
        }
        350 => {
            let _ = free(&[0_i64]);
            return Some(351);
        }
        351 => {
            l.v147 = (l.v147 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v147 != l.v162) { 341 } else { 352 });
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(if (!((l.v153 as i64) != 0_i64)) { 354 } else { 355 });
        }
        354 => {
            let _ = free(&[0_i64]);
            return Some(355);
        }
        355 => {
            return Some(357);
        }
        356 => {
            l.v151 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_a89cf0(&[0_i64]);
            return Some(357);
        }
        357 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa889a0 | size=4942B | source=crates/kr-entity/src/sys.rs:924
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:919 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a889a0(mut a1: i64, mut a2: u32, mut a3: i64, mut a4: i8, mut a5: i64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64) {
    let mut l = LocalsA889A0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        v10: 0_u64,
        v100: 0_i32,
        v101: 0_i64,
        v102: 0_u64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_u64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_u64,
        v115: 0_u64,
        v116: 0_i64,
        v117: 0_u64,
        v118: 0_u64,
        v119: 0_i8,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i32,
        v124: 0_i64,
        v125: 0_u64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_u64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i8,
        v138: 0_i64,
        v139: 0_u64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i8,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i8,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i8,
        v150: 0_i64,
        v151: 0.0_f64,
        v152: 0_u32,
        v153: false,
        v154: 0.0_f64,
        v155: 0.0_f64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0.0_f64,
        v159: 0_i64,
        v16: false,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i8,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0.0_f64,
        v169: 0.0_f64,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i128,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v19: 0_i128,
        v20: 0.0_f64,
        v21: 0_i64,
        v22: 0_i128,
        v23: 0.0_f64,
        v24: 0.0_f64,
        v25: 0_i8,
        v26: 0_i8,
        v27: 0_i8,
        v28: 0.0_f64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i8,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_i32,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_u32,
        v56: 0.0_f64,
        v57: 0.0_f64,
        v58: 0_u64,
        v59: 0_u64,
        v60: 0_i64,
        v61: 0_u64,
        v62: 0_u64,
        v63: 0_i8,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i32,
        v68: 0_i128,
        v69: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_u32,
        v79: 0_u64,
        v80: 0.0_f64,
        v81: 0_u64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i8,
        v87: 0_u64,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_u64,
        v91: 0_i64,
        v92: 0_u64,
        v93: 0_u64,
        v94: 0_u64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a889a0_part0(&mut l, _pc),
            1 => sub_a889a0_part1(&mut l, _pc),
            2 => sub_a889a0_part2(&mut l, _pc),
            3 => sub_a889a0_part3(&mut l, _pc),
            4 => sub_a889a0_part4(&mut l, _pc),
            5 => sub_a889a0_part5(&mut l, _pc),
            6 => sub_a889a0_part6(&mut l, _pc),
            7 => sub_a889a0_part7(&mut l, _pc),
            8 => sub_a889a0_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xa87480 | source=crates/kr-entity/src/sys.rs:1141 | blocks=273 | chunks=7
#[allow(dead_code)]
struct LocalsA87480 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i128,
    a7: i128,
    a8: f64,
    ptr: i64,
    v10: u64,
    v100: u64,
    v101: u64,
    v102: u64,
    v103: i64,
    v104: u64,
    v105: i64,
    v106: u64,
    v107: i64,
    v108: u64,
    v109: i64,
    v11: f64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i8,
    v126: i64,
    v127: i128,
    v128: f64,
    v129: i128,
    v13: u64,
    v130: f64,
    v131: i128,
    v132: i64,
    v133: f64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: f64,
    v138: u64,
    v139: i64,
    v14: u64,
    v140: i64,
    v141: u32,
    v142: i64,
    v144: f64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: u64,
    v15: u64,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v159: f64,
    v16: i64,
    v160: i128,
    v161: i64,
    v162: i64,
    v163: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: u64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: bool,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: u64,
    v37: u64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i128,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i128,
    v53: i128,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: u64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: f64,
    v62: u64,
    v63: u64,
    v64: u64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: u32,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: u64,
    v74: i64,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: u64,
    v79: i64,
    v8: i64,
    v80: u64,
    v81: u64,
    v82: i64,
    v83: i128,
    v84: i128,
    v85: u64,
    v86: i64,
    v87: u64,
    v88: i64,
    v89: f64,
    v9: i64,
    v90: u64,
    v91: u64,
    v92: i64,
    v93: i64,
    v94: i128,
    v95: i128,
    v96: u64,
    v97: i64,
    v98: i128,
    v99: i128,
}

// split-helper 1/7 | addr=0xa87480 | source=crates/kr-entity/src/sys.rs:1141 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a87480_part0(l: &mut LocalsA87480, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v149 = (((l.a6 as i64).wrapping_add(0_i64)) as u64);
            l.v157 = l.a4;
            return Some(if (((l.a1.wrapping_add(392_i64)) == 0_i64) && (l.a3 != 0_i64)) { 1 } else { 272 });
        }
        1 => {
            l.v8 = l.a2;
            l.v9 = (l.a2.wrapping_add((5_i64.wrapping_mul(l.a3))));
            l.v10 = (-9223372036854775801_i64 as u64);
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 267 });
        }
        3 => {
            return Some(if (l.v8 != (l.v10 as i64)) { 4 } else { 6 });
        }
        4 => {
            return Some(263);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v15 = ((l.v8.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v15 as i64) == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(263);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v16 = (l.v8.wrapping_add(2_i64));
            return Some(if (l.v16 != -9223372036854775806_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(263);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v17 = (l.v16.wrapping_add(16_i64));
            return Some(if ((l.v17 < 0_i64) && ((l.v16.wrapping_add(8_i64)) != 0_i64)) { 13 } else { 15 });
        }
        13 => {
            return Some(263);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(if ((l.v15 as i64) == 1_i64) { 16 } else { 20 });
        }
        16 => {
            l.v18 = 0_i64;
            return Some(17);
        }
        17 => {
            l.v23 = l.a1;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            return Some(18);
        }
        18 => {
            let _ = (((l.a7 as i64).wrapping_add(0_i64)), (l.v149 as i64));
            return Some(64);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v19 = (l.v16.wrapping_add(40_i64));
            return Some(if (l.v19 == -9223372036854775806_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(267);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.a4 = -9223372036854775808_i64;
            l.v20 = ((l.v19 ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v20 as i64) {
                0_i64 => 25, /* unrecovered variant at 0xa87480 */
                _ => 42, /* unrecovered default arm at 0xa87480 */
            });
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = (((l.a6 as i64).wrapping_add(0_i64)), (l.v16.wrapping_add(48_i64)));
            return Some(26);
        }
        26 => {
            l.v21 = ((l.a6 as i64).wrapping_add(0_i64));
            l.a4 = 9223372036854775807_i64;
            return Some(if (((l.a6 as i64).wrapping_add(0_i64)) > ((9.223372036854775e18_f64).to_bits() as i64)) { 27 } else { 28 });
        }
        27 => {
            l.v21 = 9223372036854775807_i64;
            return Some(28);
        }
        28 => {
            l.v18 = l.v21;
            return Some(29);
        }
        29 => {
            return Some(if ((l.v15 as i64) <= 2_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(17);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(48);
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = (((l.a6 as i64).wrapping_add(0_i64)), (l.v16.wrapping_add(48_i64)));
            return Some(26);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v18 = (l.v16.wrapping_add(56_i64));
            return Some(if ((l.v16.wrapping_add(48_i64)) != 0_i64) { 37 } else { 39 });
        }
        37 => {
            let _ = (((l.a6 as i64).wrapping_add(0_i64)), l.v18);
            return Some(26);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0xa87480 | source=crates/kr-entity/src/sys.rs:1141 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a87480_part1(l: &mut LocalsA87480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.a7 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v18, 0_i64]), 0_i64]) as i128);
            let _ = (((l.a6 as i64).wrapping_add(0_i64)), ((_mm_unpackhi_pd(&[(l.a7 as i64), (l.a7 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.a7 as i64).wrapping_add(0_i64)))));
            return Some(26);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(44);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v18 = 0_i64;
            return Some(if ((l.v15 as i64) <= 2_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(17);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v134 = l.v18;
            l.v22 = (l.v16.wrapping_add(16_i64));
            let _ = sub_a79c00(&[0_i64, (0_i64.wrapping_add(80_i64)), l.a3, l.a4, l.a5, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(if ((l.v15 as i64) == 3_i64) { 49 } else { 51 });
        }
        49 => {
            let _ = (((l.a7 as i64).wrapping_add(0_i64)), (l.v149 as i64));
            l.v17 = (((((l.v17 as i64) >> 32) << 32) | ((l.v22 as u32) as i64)));
            l.v23 = l.a1;
            l.v18 = l.v134;
            return Some(64);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v24 = (((l.v16.wrapping_add(120_i64)) ^ -9223372036854775808_i64) as u64);
            l.v23 = l.a1;
            return Some(if ((l.v24 as i64) == 4_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = (((l.a7 as i64).wrapping_add(0_i64)), (l.v16.wrapping_add(128_i64)));
            l.v17 = (((((l.v17 as i64) >> 32) << 32) | ((l.v22 as u32) as i64)));
            l.v18 = l.v134;
            return Some(63);
        }
        53 => {
            l.v17 = (((((l.v17 as i64) >> 32) << 32) | ((l.v22 as u32) as i64)));
            return Some(if ((l.v24 as i64) == 3_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = (((l.a6 as i64).wrapping_add(0_i64)), (l.v16.wrapping_add(128_i64)));
            let _ = (((l.a7 as i64).wrapping_add(0_i64)), (l.a6 as i64));
            l.v18 = l.v134;
            return Some(62);
        }
        55 => {
            l.v18 = l.v134;
            return Some(if ((l.v24 as i64) != 2_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(18);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v25 = ((l.v16.wrapping_add(136_i64)) as u64);
            return Some(if ((l.v16.wrapping_add(128_i64)) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = (((l.a7 as i64).wrapping_add(0_i64)), (l.v25 as i64));
            return Some(61);
        }
        60 => {
            l.a6 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v25 as i64), 0_i64]), 0_i64]) as i128);
            let _ = (((l.a7 as i64).wrapping_add(0_i64)), ((_mm_unpackhi_pd(&[(l.a6 as i64), (l.a6 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.a6 as i64).wrapping_add(0_i64)))));
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v26 = (l.v23.wrapping_add(272_i64));
            return Some(if (l.v26 != 0_i64) { 65 } else { 251 });
        }
        65 => {
            l.a4 = (l.v23.wrapping_add(280_i64));
            l.v27 = (l.v23.wrapping_add(272_i64));
            return Some(66);
        }
        66 => {
            l.v28 = (4_i64.wrapping_mul((l.v27.wrapping_add(7182_i64))));
            l.a3 = -1_i64;
            return Some(67);
        }
        67 => {
            return Some(if (l.v28 == 0_i64) { 68 } else { 74 });
        }
        68 => {
            l.a3 = (l.v27.wrapping_add(7182_i64));
            return Some(69);
        }
        69 => {
            l.v29 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(252);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v27 = (l.v27.wrapping_add(((8_i64.wrapping_mul(l.a3)).wrapping_add(7184_i64))));
            return Some(66);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.a5 = (((((l.a5 as i64) >> 8) << 8) | ((((if (l.v17 > (l.v27.wrapping_add(((4_i64.wrapping_mul(l.a3)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v17 < (l.v27.wrapping_add(((4_i64.wrapping_mul(l.a3)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.a3 = (l.a3 as i64).wrapping_add(1_i64) as i64;
            l.v28 = (l.v28 as i64).wrapping_sub(4_i64);
            return Some(if (l.a5 == 1_i64) { 67 } else { 75 });
        }
        75 => {
            return Some(if (l.a5 != 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(69);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.a4 = (648_i64.wrapping_mul(l.a3));
            return Some(if ((l.v27.wrapping_add(((648_i64.wrapping_mul(l.a3)).wrapping_add(648_i64)))) == 1_i64) { 79 } else { 250 });
        }
        79 => {
            l.v30 = (l.v27.wrapping_add((l.a4.wrapping_add(8_i64))));
            return Some(if ((l.v27.wrapping_add((l.a4.wrapping_add(651_i64)))) == 0_i64) { 80 } else { 249 });
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0xa87480 | source=crates/kr-entity/src/sys.rs:1141 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a87480_part2(l: &mut LocalsA87480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7a260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a80670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a81850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a81e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v154 = (l.v23.wrapping_add(280_i64));
            l.v153 = l.v26;
            l.v135 = l.v18;
            l.v144 = (((l.a7 as i64).wrapping_add(0_i64)) as f64);
            l.v141 = (l.v17 as u32);
            l.v36 = ((l.v27.wrapping_add((l.a4.wrapping_add(496_i64)))) as u64);
            l.v37 = ((l.v23.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v36 as i64) >= (l.v37 as i64)) { 81 } else { 82 });
        }
        81 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(82);
        }
        82 => {
            let _ = sub_a80670(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v23.wrapping_add(8_i64))]); 0_i64 }).wrapping_add((200_i64.wrapping_mul((l.v36 as i64)))))]);
            l.v38 = (l.v23.wrapping_add(320_i64));
            return Some(if (l.v38 <= (l.v30.wrapping_add(496_i64))) { 83 } else { 84 });
        }
        83 => {
            l.v38 = (l.v30.wrapping_add(496_i64));
            return Some(84);
        }
        84 => {
            return Some(if ((l.v23.wrapping_add(394_i64)) != 0_i64) { 85 } else { 86 });
        }
        85 => {
            l.v38 = (l.v30.wrapping_add(496_i64));
            return Some(86);
        }
        86 => {
            l.v155 = l.v38;
            l.v160 = ((l.v30.wrapping_add(512_i64)) as i128);
            l.v159 = ((l.v30.wrapping_add(528_i64)) as f64);
            l.v39 = (l.v30.wrapping_add(216_i64));
            l.v139 = l.v30;
            l.v40 = (l.v30.wrapping_add(224_i64));
            return Some(if (l.v40 != 0_i64) { 87 } else { 94 });
        }
        87 => {
            l.v41 = (l.v39.wrapping_add(4_i64));
            return Some(88);
        }
        88 => {
            return Some(if ((l.v41.wrapping_sub(4_i64)) != 0_i64) { 89 } else { 90 });
        }
        89 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v41.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(90);
        }
        90 => {
            return Some(if ((l.v41.wrapping_sub(1_i64)) > 0_i64) { 91 } else { 92 });
        }
        91 => {
            let _ = free(&[0_i64]);
            return Some(92);
        }
        92 => {
            l.v41 = (l.v41 as i64).wrapping_add(6_i64);
            l.v40 = (l.v40 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v40 != 0_i64) { 88 } else { 93 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v146 = l.v9;
            return Some(if ((l.v139.wrapping_add(208_i64)) != 0_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = free(&[0_i64]);
            return Some(96);
        }
        96 => {
            let _ = qmemcpy(&[(l.v139.wrapping_add(208_i64)), l.ptr, 24_i64]);
            let _ = ((l.v139.wrapping_add(496_i64)), l.v135);
            l.v42 = l.v162;
            l.v43 = l.v163;
            l.v44 = ((l.v139.wrapping_add(512_i64)) as i128);
            l.v45 = ((l.v139.wrapping_add(528_i64)) as i128);
            let _ = ((l.v139.wrapping_add(592_i64)), (l.v139.wrapping_add(544_i64)));
            let _ = ((l.v139.wrapping_add(576_i64)), (l.v45 as i64));
            let _ = ((l.v139.wrapping_add(560_i64)), (l.v44 as i64));
            let _ = sub_a724b0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v139.wrapping_add(216_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v139.wrapping_add(224_i64))]); 0_i64 }), (0_i64.wrapping_add(512_i64))]);
            l.v46 = ((l.v150 as i64) as i128);
            l.v47 = ((l.v151 as i64) as i128);
            let _ = ((l.v139.wrapping_add(544_i64)), (l.v152 as i64));
            let _ = ((l.v139.wrapping_add(528_i64)), (l.v47 as i64));
            l.v156 = (l.v139.wrapping_add(512_i64));
            let _ = ((l.v139.wrapping_add(512_i64)), (l.v46 as i64));
            let _ = (l.v147, (l.v139.wrapping_add(232_i64)));
            let _ = ((l.v139.wrapping_add(232_i64)), 0_i64);
            let _ = ((l.v139.wrapping_add(240_i64)), 8_i64);
            let _ = ((l.v139.wrapping_add(248_i64)), 0_i64);
            let _ = ((l.v147.wrapping_add(2_i64)), 0_i64);
            return Some(if (l.v43 != 0_i64) { 97 } else { 102 });
        }
        97 => {
            l.v48 = (408_i64.wrapping_mul(l.v43));
            l.v49 = 0_i64;
            l.v50 = 0_i64;
            return Some(98);
        }
        98 => {
            let _ = sub_a79e80(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v139.wrapping_add(216_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v139.wrapping_add(224_i64))]); 0_i64 })]);
            return Some(if (l.v50 == (l.v147.wrapping_add(0_i64))) { 99 } else { 100 });
        }
        99 => {
            let _ = sub_1a3f20(&[0_i64]);
            return Some(100);
        }
        100 => {
            l.v42 = (l.v42 as i64).wrapping_add(408_i64);
            l.v51 = (l.v147.wrapping_add(1_i64));
            l.v52 = ((l.v150 as i64) as i128);
            l.v53 = ((l.v151 as i64) as i128);
            let _ = (((l.v147.wrapping_add(1_i64)).wrapping_add((l.v49.wrapping_add(32_i64)))), (l.v152 as i64));
            let _ = ((l.v51.wrapping_add((l.v49.wrapping_add(16_i64)))), (l.v53 as i64));
            let _ = ((l.v51.wrapping_add(l.v49)), (l.v52 as i64));
            let _ = ((l.v147.wrapping_add(2_i64)), 0_i64);
            l.v49 = (l.v49 as i64).wrapping_add(48_i64);
            l.v48 = (l.v48 as i64).wrapping_sub(408_i64);
            return Some(if (l.v48 != 0_i64) { 98 } else { 101 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v54 = l.v139;
            let _ = qmemcpy(&[(l.v139.wrapping_add(232_i64)), l.v147, 24_i64]);
            return Some(if (l.v139 == 0_i64) { 103 } else { 167 });
        }
        103 => {
            let _ = sub_a7a260(&[0_i64]);
            l.v68 = l.a1;
            l.v9 = l.v146;
            return Some(if ((l.v139.wrapping_add(642_i64)) != 0_i64) { 104 } else { 105 });
        }
        104 => {
            l.v69 = ((l.v141 as i64) as u32);
            l.v70 = l.v153;
            return Some(147);
        }
        105 => {
            l.v109 = l.v157;
            l.v110 = l.v157;
            l.v69 = ((l.v141 as i64) as u32);
            l.v70 = l.v153;
            return Some(if ((l.v157 != 0_i64) && (((l.v110.wrapping_add(194_i64)).wrapping_add(0_i64)) == 0_i64)) { 106 } else { 146 });
        }
        106 => {
            l.v111 = l.v135;
            l.v112 = (l.v155.wrapping_sub(l.v135));
            return Some(if (((l.v155.wrapping_sub(l.v135)) <= 64_i64) && ((l.v155 > l.v135) && (((l.v110.wrapping_add(77_i64)).wrapping_add(1_i64)) != 0_i64))) { 107 } else { 145 });
        }
        107 => {
            let _ = ((l.a1.wrapping_add(393_i64)), 1_i64);
            l.v113 = ((l.v135.wrapping_add(1_i64)) as u64);
            l.v148 = ((l.v10 as i64) as u64);
            return Some(108);
        }
        108 => {
            l.v114 = l.v68;
            let _ = sub_a81850(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v115 = (l.v147.wrapping_add(1_i64));
            let _ = ((((((l.v152 as i64) as u64) >> 24) as u8) as i64), 2_i64);
            l.v140 = (l.v147.wrapping_add(2_i64));
            let _ = sub_a81e10(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v116 = (l.v114.wrapping_add(272_i64));
            return Some(if (l.v116 == 0_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(127);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v112 = (l.v114.wrapping_add(280_i64));
            return Some(112);
        }
        112 => {
            return Some(if true { 113 } else { 126 });
        }
        113 => {
            l.v117 = (4_i64.wrapping_mul((l.v116.wrapping_add(7182_i64))));
            l.v111 = -1_i64;
            return Some(114);
        }
        114 => {
            return Some(if (l.v117 == 0_i64) { 115 } else { 117 });
        }
        115 => {
            l.v111 = (l.v116.wrapping_add(7182_i64));
            return Some(122);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v70 = (((((l.v70 as i64) >> 8) << 8) | ((((if ((l.v141 as i64) > (l.v116.wrapping_add(((4_i64.wrapping_mul(l.v111)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v141 as i64) < (l.v116.wrapping_add(((4_i64.wrapping_mul(l.v111)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.v111 = (l.v111 as i64).wrapping_add(1_i64) as i64;
            l.v117 = (l.v117 as i64).wrapping_sub(4_i64);
            return Some(if (l.v70 == 1_i64) { 114 } else { 118 });
        }
        118 => {
            return Some(if (l.v70 == 0_i64) { 119 } else { 121 });
        }
        119 => {
            let _ = sub_a7a260(&[(0_i64.wrapping_add(((648_i64.wrapping_mul(l.v111)).wrapping_add(8_i64))))]);
            return Some(126);
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0xa87480 | source=crates/kr-entity/src/sys.rs:1141 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a87480_part3(l: &mut LocalsA87480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a85d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v29 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(126);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v116 = (l.v116.wrapping_add(((8_i64.wrapping_mul(l.v111)).wrapping_add(7184_i64))));
            return Some(112);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v138 = ((l.v113 as i64) as u64);
            return Some(if (l.v140 != 0_i64) { 128 } else { 141 });
        }
        128 => {
            l.v118 = 0_i64;
            l.v145 = l.v115;
            return Some(129);
        }
        129 => {
            l.v119 = (l.v115.wrapping_add(((10_i64.wrapping_mul(l.v118)).wrapping_add(1_i64))));
            l.v120 = (l.v115.wrapping_add(((10_i64.wrapping_mul(l.v118)).wrapping_add(2_i64))));
            return Some(if (l.v120 != 0_i64) { 130 } else { 137 });
        }
        130 => {
            l.v121 = (l.v119.wrapping_add(4_i64));
            return Some(131);
        }
        131 => {
            return Some(if ((l.v121.wrapping_sub(4_i64)) != 0_i64) { 132 } else { 133 });
        }
        132 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v121.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(133);
        }
        133 => {
            return Some(if ((l.v121.wrapping_sub(1_i64)) > 0_i64) { 134 } else { 135 });
        }
        134 => {
            let _ = free(&[0_i64]);
            return Some(135);
        }
        135 => {
            l.v121 = (l.v121 as i64).wrapping_add(6_i64);
            l.v120 = (l.v120 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v120 != 0_i64) { 131 } else { 136 });
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v115 = l.v145;
            return Some(if ((l.v145.wrapping_add((10_i64.wrapping_mul(l.v118)))) != 0_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = free(&[0_i64]);
            return Some(139);
        }
        139 => {
            l.v118 = (l.v118.wrapping_add(1_i64));
            return Some(if (l.v118 != l.v140) { 129 } else { 140 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(if ((l.v147.wrapping_add(0_i64)) != 0_i64) { 142 } else { 143 });
        }
        142 => {
            let _ = free(&[0_i64]);
            return Some(143);
        }
        143 => {
            l.v113 = (((l.v138 as i64).wrapping_add(1_i64)) as u64);
            l.v109 = l.v157;
            l.v68 = l.a1;
            l.v9 = l.v146;
            l.v10 = ((l.v148 as i64) as u64);
            return Some(if (((l.v138 as i64).wrapping_add(1_i64)) <= l.v155) { 108 } else { 144 });
        }
        144 => {
            l.v70 = (l.a1.wrapping_add(272_i64));
            l.v154 = (l.a1.wrapping_add(280_i64));
            let _ = ((l.a1.wrapping_add(393_i64)), 0_i64);
            l.v69 = ((l.v141 as i64) as u32);
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(if (l.v70 != 0_i64) { 148 } else { 166 });
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(if true { 150 } else { 165 });
        }
        150 => {
            l.v123 = (4_i64.wrapping_mul((l.v70.wrapping_add(7182_i64))));
            l.v124 = -1_i64;
            return Some(151);
        }
        151 => {
            return Some(if (l.v123 == 0_i64) { 152 } else { 154 });
        }
        152 => {
            l.v124 = (l.v70.wrapping_add(7182_i64));
            return Some(161);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v125 = (((if ((l.v69 as i64) > (l.v70.wrapping_add(((4_i64.wrapping_mul(l.v124)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v69 as i64) < (l.v70.wrapping_add(((4_i64.wrapping_mul(l.v124)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v124 = (l.v124 as i64).wrapping_add(1_i64) as i64;
            l.v123 = (l.v123 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v125 as i64) == 1_i64) { 151 } else { 155 });
        }
        155 => {
            return Some(if ((l.v125 as i64) == 0_i64) { 156 } else { 160 });
        }
        156 => {
            l.v126 = (648_i64.wrapping_mul(l.v124));
            l.v127 = (_mm_sub_pd(&[(l.v70.wrapping_add((l.v126.wrapping_add(520_i64)))), (l.v160 as i64)]) as i128);
            l.v128 = (((l.v70.wrapping_add((l.v126.wrapping_add(536_i64)))).wrapping_sub((l.v159 as i64))) as f64);
            l.v129 = (_mm_mul_pd(&[(l.v127 as i64), (l.v127 as i64)]) as i128);
            l.v130 = (((_mm_unpackhi_pd(&[(l.v129 as i64), (l.v129 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v129 as i64).wrapping_add(0_i64)))) as f64);
            let _ = (((l.v131 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v131 as i64).wrapping_add(0_i64)), sqrt(&[(((l.v128 as i64).wrapping_mul((l.v128 as i64))).wrapping_add((l.v130 as i64)))]));
            return Some(if (((l.v131 as i64).wrapping_add(0_i64)) > ((0.01_f64).to_bits() as i64)) { 157 } else { 158 });
        }
        157 => {
            l.v132 = (l.v70.wrapping_add((l.v126.wrapping_add(8_i64))));
            let _ = (((l.v127 as i64).wrapping_add(0_i64)), (((l.v127 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v127 as i64).wrapping_add(1_i64)), (((l.v127 as i64).wrapping_add(1_i64)).wrapping_neg()));
            let _ = ((l.v132.wrapping_add(16_i64)), 1_i64);
            let _ = ((l.v132.wrapping_add(24_i64)), (l.v127 as i64));
            let _ = ((l.v132.wrapping_add(40_i64)), ((l.v128 as i64).wrapping_neg()));
            let _ = ((l.v132.wrapping_add(48_i64)), 4636737291354636288_i64);
            return Some(158);
        }
        158 => {
            let _ = ((l.v68.wrapping_add(360_i64)), _mm_add_pd(&[_mm_unpacklo_pd(&[0_i64, _mm_and_pd(&[_mm_cmplt_sd(&[0_i64, (l.v131 as i64)]), 0_i64])]), (l.v68.wrapping_add(360_i64))]));
            l.v11 = ((_mm_cmpunord_sd(&[(l.v131 as i64), (l.v131 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v68.wrapping_add(376_i64)), (((!(l.v11 as i64)) & fmax(&[(l.v68.wrapping_add(376_i64)), ((l.v131 as i64).wrapping_add(0_i64))])) | ((l.v11 as i64) & (l.v68.wrapping_add(376_i64)))));
            let _ = sub_a85d60(&[0_i64]);
            return Some(236);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0xa87480 | source=crates/kr-entity/src/sys.rs:1141 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a87480_part4(l: &mut LocalsA87480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a748c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v29 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(165);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v70 = (l.v70.wrapping_add(((8_i64.wrapping_mul(l.v124)).wrapping_add(7184_i64))));
            return Some(149);
        }
        165 => {
            return Some(166);
        }
        166 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(167);
        }
        167 => {
            let _ = sub_a748c0(&[(0_i64.wrapping_add(344_i64)), 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(336_i64))]); 0_i64 })]);
            l.v55 = (l.v139.wrapping_add(416_i64));
            return Some(if (l.v55 != 0_i64) { 168 } else { 239 });
        }
        168 => {
            l.v56 = (l.v139.wrapping_add(408_i64));
            l.v57 = ((l.v139.wrapping_add(392_i64)) as u64);
            l.v58 = (l.v56.wrapping_add(l.v55));
            l.v59 = (l.v56.wrapping_sub(1_i64));
            l.v60 = ((l.v139.wrapping_add(400_i64)).wrapping_add(((80_i64.wrapping_mul(l.v58)).wrapping_sub(16_i64))));
            l.v61 = ((l.v144 as i64) as f64);
            l.v148 = ((l.v10 as i64) as u64);
            return Some(169);
        }
        169 => {
            l.v62 = ((l.v59.wrapping_add(l.v55)) as u64);
            l.v63 = (0_i64 as u64);
            return Some(if ((l.v59.wrapping_add(l.v55)) >= (l.v57 as i64)) { 170 } else { 171 });
        }
        170 => {
            l.v63 = ((l.v57 as i64) as u64);
            return Some(171);
        }
        171 => {
            return Some(if ((l.v60.wrapping_sub(((80_i64.wrapping_mul((l.v63 as i64))).wrapping_sub(16_i64)))) < (l.v61 as i64)) { 172 } else { 174 });
        }
        172 => {
            return Some(240);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v55 = (l.v55 as i64).wrapping_sub(1_i64) as i64;
            l.v29 = ((if ((l.v62 as i64) < (l.v57 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v64 = (0_i64 as u64);
            return Some(if (!((l.v29 as i64) != 0_i64)) { 175 } else { 176 });
        }
        175 => {
            l.v64 = ((l.v57 as i64) as u64);
            return Some(176);
        }
        176 => {
            let _ = ((l.v54.wrapping_add(52_i64)), l.v55);
            l.v65 = (l.v60.wrapping_sub((80_i64.wrapping_mul((l.v64 as i64)))));
            return Some(if (((l.v65.wrapping_sub(1_i64)).wrapping_sub(1_i64)) <= -3_i64) { 177 } else { 178 });
        }
        177 => {
            l.v66 = l.v54;
            l.v67 = l.v59;
            let _ = free(&[0_i64]);
            l.v59 = l.v67;
            l.v54 = l.v66;
            l.v10 = ((l.v148 as i64) as u64);
            l.v61 = ((l.v144 as i64) as f64);
            return Some(178);
        }
        178 => {
            l.v60 = (l.v60 as i64).wrapping_sub(80_i64);
            return Some(if (l.v55 != 0_i64) { 169 } else { 179 });
        }
        179 => {
            l.v55 = 0_i64;
            l.v71 = (l.v54.wrapping_add(31_i64));
            return Some(if (l.v71 == 0_i64) { 180 } else { 238 });
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v136 = 8_i64;
            return Some(182);
        }
        182 => {
            l.v75 = (l.v156 as i128);
            l.v76 = ((l.v156.wrapping_add(1_i64)) as i128);
            l.v77 = ((l.v156.wrapping_add(2_i64)) as i128);
            l.v152 = ((l.v77 as i64) as i128);
            l.v151 = ((l.v76 as i64) as i128);
            l.v150 = ((l.v75 as i64) as i128);
            l.v78 = ((l.v54.wrapping_add(49_i64)) as u64);
            return Some(if (l.v55 == (l.v78 as i64)) { 183 } else { 184 });
        }
        183 => {
            l.v122 = l.v71;
            let _ = sub_1a3f90(&[(0_i64.wrapping_add(49_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v71 = l.v122;
            l.v61 = ((l.v144 as i64) as f64);
            l.v78 = ((l.v54.wrapping_add(49_i64)) as u64);
            l.v55 = (l.v54.wrapping_add(52_i64));
            return Some(184);
        }
        184 => {
            l.v79 = (l.v54.wrapping_add(50_i64));
            l.v80 = ((l.v54.wrapping_add(51_i64)) as u64);
            l.v81 = (0_i64 as u64);
            return Some(if (((l.v80 as i64).wrapping_add(l.v55)) >= (l.v78 as i64)) { 185 } else { 186 });
        }
        185 => {
            l.v81 = ((l.v78 as i64) as u64);
            return Some(186);
        }
        186 => {
            l.v82 = (80_i64.wrapping_mul(((l.v80 as i64).wrapping_add((l.v55.wrapping_sub((l.v81 as i64)))))));
            let _ = ((l.v54.wrapping_add(52_i64)), (l.v55.wrapping_add(1_i64)));
            l.v83 = ((l.v150 as i64) as i128);
            l.v84 = ((l.v152 as i64) as i128);
            let _ = ((l.v79.wrapping_add((l.v82.wrapping_add(16_i64)))), (l.v151 as i64));
            let _ = ((l.v79.wrapping_add((l.v82.wrapping_add(32_i64)))), (l.v84 as i64));
            let _ = ((l.v79.wrapping_add(l.v82)), (l.v83 as i64));
            let _ = ((l.v79.wrapping_add((l.v82.wrapping_add(48_i64)))), (l.v61 as i64));
            let _ = ((l.v79.wrapping_add((l.v82.wrapping_add(56_i64)))), l.v71);
            let _ = ((l.v79.wrapping_add((l.v82.wrapping_add(64_i64)))), l.v136);
            let _ = ((l.v79.wrapping_add((l.v82.wrapping_add(72_i64)))), l.v71);
            return Some(if (l.v55 != -1_i64) { 187 } else { 199 });
        }
        187 => {
            l.v89 = (((l.v61 as i64).wrapping_add(((-1500.0_f64).to_bits() as i64))) as f64);
            l.v137 = (((l.v61 as i64).wrapping_add(((-1500.0_f64).to_bits() as i64))) as f64);
            return Some(188);
        }
        188 => {
            l.v90 = (0_i64 as u64);
            return Some(if ((l.v80 as i64) >= (l.v78 as i64)) { 189 } else { 190 });
        }
        189 => {
            l.v90 = ((l.v78 as i64) as u64);
            return Some(190);
        }
        190 => {
            return Some(if ((l.v89 as i64) <= (l.v79.wrapping_add(((80_i64.wrapping_mul(((l.v80 as i64).wrapping_sub((l.v90 as i64))))).wrapping_add(48_i64))))) { 191 } else { 193 });
        }
        191 => {
            return Some(198);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v91 = (0_i64 as u64);
            return Some(if (((l.v80 as i64).wrapping_add(1_i64)) >= (l.v78 as i64)) { 194 } else { 195 });
        }
        194 => {
            l.v91 = ((l.v78 as i64) as u64);
            return Some(195);
        }
        195 => {
            l.v92 = (((l.v80 as i64).wrapping_sub((l.v91 as i64))).wrapping_add(1_i64));
            let _ = ((l.v139.wrapping_add(408_i64)), l.v92);
            let _ = ((l.v139.wrapping_add(416_i64)), l.v55);
            l.v93 = (80_i64.wrapping_mul((l.v80 as i64)));
            return Some(if (((l.v79.wrapping_add((l.v93.wrapping_add(56_i64)))).wrapping_sub(1_i64)) <= -3_i64) { 196 } else { 197 });
        }
        196 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v79.wrapping_add((l.v93.wrapping_add(64_i64))))]); 0_i64 })]);
            l.v89 = ((l.v137 as i64) as f64);
            l.v61 = ((l.v144 as i64) as f64);
            return Some(197);
        }
        197 => {
            l.v80 = (l.v92 as u64);
            l.v29 = ((if (0_i64 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 188 } else { 198 });
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v85 = ((l.v139.wrapping_add(312_i64)) as u64);
            l.v86 = (l.v139.wrapping_add(336_i64));
            return Some(if (l.v86 != 0_i64) { 200 } else { 205 });
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0xa87480 | source=crates/kr-entity/src/sys.rs:1141 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a87480_part5(l: &mut LocalsA87480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1a40b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a816a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v87 = (((l.v86.wrapping_sub(1_i64)).wrapping_add((l.v139.wrapping_add(328_i64)))) as u64);
            l.v88 = 0_i64;
            return Some(if ((l.v87 as i64) >= (l.v85 as i64)) { 201 } else { 202 });
        }
        201 => {
            l.v88 = (l.v139.wrapping_add(312_i64));
            return Some(202);
        }
        202 => {
            l.v9 = l.v146;
            return Some(if (((l.v139.wrapping_add(320_i64)).wrapping_add(((56_i64.wrapping_mul(((l.v87 as i64).wrapping_sub(l.v88)))).wrapping_add(48_i64)))) >= (l.v61 as i64)) { 203 } else { 204 });
        }
        203 => {
            let _ = ((l.v139.wrapping_add(336_i64)), ((l.v86.wrapping_neg()).wrapping_neg()));
            return Some(204);
        }
        204 => {
            return Some(206);
        }
        205 => {
            l.v86 = 0_i64;
            l.v9 = l.v146;
            return Some(206);
        }
        206 => {
            l.v94 = (l.v156 as i128);
            l.v95 = ((l.v156.wrapping_add(1_i64)) as i128);
            l.v152 = ((l.v156.wrapping_add(2_i64)) as i128);
            l.v151 = ((l.v95 as i64) as i128);
            l.v150 = ((l.v94 as i64) as i128);
            return Some(if (l.v86 == (l.v85 as i64)) { 207 } else { 208 });
        }
        207 => {
            let _ = sub_1a40b0(&[(0_i64.wrapping_add(312_i64))]);
            l.v61 = ((l.v144 as i64) as f64);
            l.v85 = ((l.v139.wrapping_add(312_i64)) as u64);
            l.v86 = (l.v139.wrapping_add(336_i64));
            return Some(208);
        }
        208 => {
            let _ = ((l.v139.wrapping_add(336_i64)), (l.v86.wrapping_add(1_i64)));
            l.v96 = (((l.v139.wrapping_add(328_i64)).wrapping_add(l.v86)) as u64);
            l.v12 = (0_i64 as u64);
            return Some(if ((l.v96 as i64) >= (l.v85 as i64)) { 209 } else { 210 });
        }
        209 => {
            l.v12 = ((l.v85 as i64) as u64);
            return Some(210);
        }
        210 => {
            l.v97 = (l.v139.wrapping_add(320_i64));
            l.v13 = ((56_i64.wrapping_mul(((l.v96 as i64).wrapping_sub((l.v12 as i64))))) as u64);
            l.v98 = ((l.v150 as i64) as i128);
            l.v99 = ((l.v152 as i64) as i128);
            let _ = ((l.v97.wrapping_add(((l.v13 as i64).wrapping_add(16_i64)))), (l.v151 as i64));
            let _ = ((l.v97.wrapping_add(((l.v13 as i64).wrapping_add(32_i64)))), (l.v99 as i64));
            let _ = ((l.v97.wrapping_add((l.v13 as i64))), (l.v98 as i64));
            let _ = ((l.v97.wrapping_add(((l.v13 as i64).wrapping_add(48_i64)))), (l.v61 as i64));
            l.v14 = ((l.v139.wrapping_add(336_i64)) as u64);
            return Some(if ((l.v14 as i64) >= 21_i64) { 211 } else { 235 });
        }
        211 => {
            l.v13 = ((l.v139.wrapping_add(312_i64)) as u64);
            l.v100 = ((l.v139.wrapping_add(328_i64)) as u64);
            l.v12 = ((l.v139.wrapping_add(336_i64)) as u64);
            l.v101 = (((l.v12 as i64) & 3_i64) as u64);
            return Some(if (((l.v14 as i64) & 3_i64) != 0_i64) { 212 } else { 221 });
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(if (0_i64 >= (l.v13 as i64)) { 215 } else { 219 });
        }
        215 => {
            l.v100 = ((l.v100 as i64).wrapping_sub((l.v13 as i64)) as u64);
            l.v12 = (l.v12 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((((l.v101 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(222);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(214);
        }
        219 => {
            l.v12 = (l.v12 as i64).wrapping_sub(1_i64) as u64;
            l.v101 = (l.v101 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v101 as i64) != 0_i64) { 213 } else { 220 });
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(if ((l.v14 as i64) >= 24_i64) { 223 } else { 234 });
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v102 = (((l.v100 as i64).wrapping_add(1_i64)) as u64);
            l.v103 = 0_i64;
            return Some(if ((l.v102 as i64) >= (l.v13 as i64)) { 225 } else { 226 });
        }
        225 => {
            l.v103 = (l.v139.wrapping_add(312_i64));
            return Some(226);
        }
        226 => {
            l.v104 = ((((l.v102 as i64).wrapping_sub(l.v103)).wrapping_add(1_i64)) as u64);
            l.v105 = 0_i64;
            return Some(if ((l.v104 as i64) >= (l.v13 as i64)) { 227 } else { 228 });
        }
        227 => {
            l.v105 = (l.v139.wrapping_add(312_i64));
            return Some(228);
        }
        228 => {
            l.v106 = ((((l.v104 as i64).wrapping_sub(l.v105)).wrapping_add(1_i64)) as u64);
            l.v107 = 0_i64;
            return Some(if ((l.v106 as i64) >= (l.v13 as i64)) { 229 } else { 230 });
        }
        229 => {
            l.v107 = (l.v139.wrapping_add(312_i64));
            return Some(230);
        }
        230 => {
            l.v108 = ((((l.v106 as i64).wrapping_sub(l.v107)).wrapping_add(1_i64)) as u64);
            l.v14 = (0_i64 as u64);
            return Some(if ((l.v108 as i64) >= (l.v13 as i64)) { 231 } else { 232 });
        }
        231 => {
            l.v14 = ((l.v139.wrapping_add(312_i64)) as u64);
            return Some(232);
        }
        232 => {
            l.v100 = (((l.v108 as i64).wrapping_sub((l.v14 as i64))) as u64);
            l.v12 = ((l.v12 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v12 as i64) > 20_i64) { 224 } else { 233 });
        }
        233 => {
            return Some(234);
        }
        234 => {
            let _ = ((l.v139.wrapping_add(328_i64)), (l.v100 as i64));
            let _ = ((l.v139.wrapping_add(336_i64)), 20_i64);
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            let _ = sub_a816a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(263);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(244);
        }
        239 => {
            l.v55 = 0_i64;
            l.v61 = ((l.v144 as i64) as f64);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0xa87480 | source=crates/kr-entity/src/sys.rs:1141 | blocks=240..273
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a87480_part6(l: &mut LocalsA87480, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a88460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v71 = (l.v54.wrapping_add(31_i64));
            return Some(if (l.v71 == 0_i64) { 241 } else { 243 });
        }
        241 => {
            return Some(181);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v72 = (l.v54.wrapping_add(30_i64));
            l.v142 = l.v71;
            l.v73 = ((48_i64.wrapping_mul(l.v71)) as u64);
            l.v74 = malloc(&[(0_i64.wrapping_mul(l.v71))]);
            return Some(if (l.v74 == 0_i64) { 245 } else { 247 });
        }
        245 => {
            l.v133 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_a88460(&[0_i64]);
            return None;
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v136 = l.v74;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v61 = ((l.v144 as i64) as f64);
            l.v71 = l.v142;
            return Some(182);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v31 = ((l.v10 as i64) as u64);
            l.v32 = l.v9;
            l.v33 = (l.ptr.wrapping_add(1_i64));
            l.v34 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 253 } else { 260 });
        }
        253 => {
            l.v35 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(32_i64));
            return Some(254);
        }
        254 => {
            return Some(if ((l.v35.wrapping_sub(4_i64)) != 0_i64) { 255 } else { 256 });
        }
        255 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v35.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(256);
        }
        256 => {
            return Some(if ((l.v35.wrapping_sub(1_i64)) > 0_i64) { 257 } else { 258 });
        }
        257 => {
            let _ = free(&[0_i64]);
            return Some(258);
        }
        258 => {
            l.v35 = (l.v35 as i64).wrapping_add(6_i64);
            l.v34 = (l.v34 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v34 != 0_i64) { 254 } else { 259 });
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v9 = l.v32;
            l.v10 = ((l.v31 as i64) as u64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 261 } else { 262 });
        }
        261 => {
            let _ = free(&[0_i64]);
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v8 = (l.v8 as i64).wrapping_add(5_i64);
            return Some(if (l.v8 == l.v9) { 264 } else { 266 });
        }
        264 => {
            return None;
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(2);
        }
        267 => {
            l.v18 = (l.v16.wrapping_add(56_i64));
            return Some(if ((l.v18 < 0_i64) && ((l.v16.wrapping_add(48_i64)) == 0_i64)) { 268 } else { 270 });
        }
        268 => {
            return Some(40);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(29);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa87480 | size=4058B | source=crates/kr-entity/src/sys.rs:1141
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:1108 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a87480(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i128, mut a7: i128, mut a8: f64) {
    let mut l = LocalsA87480 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        ptr: 0_i64,
        v10: 0_u64,
        v100: 0_u64,
        v101: 0_u64,
        v102: 0_u64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_u64,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0.0_f64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i8,
        v126: 0_i64,
        v127: 0_i128,
        v128: 0.0_f64,
        v129: 0_i128,
        v13: 0_u64,
        v130: 0.0_f64,
        v131: 0_i128,
        v132: 0_i64,
        v133: 0.0_f64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0.0_f64,
        v138: 0_u64,
        v139: 0_i64,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_u32,
        v142: 0_i64,
        v144: 0.0_f64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_u64,
        v15: 0_u64,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v159: 0.0_f64,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: false,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0.0_f64,
        v62: 0_u64,
        v63: 0_u64,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_u32,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_u64,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_u64,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_i64,
        v89: 0.0_f64,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_u64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_i128,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a87480_part0(&mut l, _pc),
            1 => sub_a87480_part1(&mut l, _pc),
            2 => sub_a87480_part2(&mut l, _pc),
            3 => sub_a87480_part3(&mut l, _pc),
            4 => sub_a87480_part4(&mut l, _pc),
            5 => sub_a87480_part5(&mut l, _pc),
            6 => sub_a87480_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa89cf0 | size=943B | source=crates/kr-entity/src/sys.rs:1157
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:1157 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a89cf0(mut a1: i64, mut a2: i64) -> i64 {
    let mut ptr: i64 = 0_i64;
    let mut ptra: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: u128 = 0_u128;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: u128 = 0_u128;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: u128 = 0_u128;
    let mut v39: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i128 = 0_i128;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: u128 = 0_u128;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i8 = 0_i8;
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a80670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a816a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                result = -9223372036854775801_i64;
                _pc = if (a2 == -9223372036854775801_i64) { 1 } else { 49 };
            }
            1 => {
                v3 = ((a2.wrapping_add(3_i64)) as u64);
                _pc = if ((v3 as i64) != 0_i64) { 2 } else { 48 };
            }
            2 => {
                v4 = (a2.wrapping_add(2_i64));
                _pc = if (v4 == -9223372036854775806_i64) { 3 } else { 47 };
            }
            3 => {
                result = (v4.wrapping_add(16_i64));
                _pc = if ((result >= 0_i64) || ((v4.wrapping_add(8_i64)) == 0_i64)) { 4 } else { 46 };
            }
            4 => {
                v5 = (a1.wrapping_add(34_i64));
                _pc = if (v5 != 0_i64) { 5 } else { 45 };
            }
            5 => {
                v6 = (a1.wrapping_add(35_i64));
                _pc = 6;
            }
            6 => {
                v7 = (4_i64.wrapping_mul((v5.wrapping_add(7182_i64))));
                v8 = -1_i64;
                _pc = 7;
            }
            7 => {
                _pc = if (v7 == 0_i64) { 8 } else { 14 };
            }
            8 => {
                v8 = (v5.wrapping_add(7182_i64));
                _pc = 9;
            }
            9 => {
                _pc = if (0_i64 == 0_i64) { 10 } else { 12 };
            }
            10 => {
                return result;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v5 = (v5.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(7184_i64))));
                _pc = 6;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v9 = (((if (result > (v5.wrapping_add(((4_i64.wrapping_mul(v8)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (result < (v5.wrapping_add(((4_i64.wrapping_mul(v8)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
                v8 = (v8 as i64).wrapping_add(1_i64) as i64;
                v7 = (v7 as i64).wrapping_sub(4_i64);
                _pc = if ((v9 as i64) == 1_i64) { 7 } else { 15 };
            }
            15 => {
                _pc = if ((v9 as i64) != 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 9;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v11 = (648_i64.wrapping_mul(v8));
                v12 = ((v5.wrapping_add(((648_i64.wrapping_mul(v8)).wrapping_add(496_i64)))) as u64);
                v13 = ((a1.wrapping_add(2_i64)) as u64);
                _pc = if ((v12 as i64) >= (v13 as i64)) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                v14 = (v5.wrapping_add((v11.wrapping_add(8_i64))));
                let _ = sub_a80670(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((200_i64.wrapping_mul((v12 as i64)))))]);
                v45 = v4;
                _pc = if ((v3 as i64) <= 2_i64) { 21 } else { 22 };
            }
            21 => {
                v42 = 0_i64;
                v22 = (__PAIR128__(&[8_i64, 0_i64]) as u128);
                _pc = 23;
            }
            22 => {
                let _ = sub_a79c00(&[0_i64, (0_i64.wrapping_add(80_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                v22 = ((v46 as i64) as u128);
                v42 = (v47 as i64);
                _pc = 23;
            }
            23 => {
                ptr = (v14.wrapping_add(216_i64));
                v23 = (v14.wrapping_add(224_i64));
                _pc = if (v23 != 0_i64) { 24 } else { 31 };
            }
            24 => {
                v24 = (ptr.wrapping_add(4_i64));
                _pc = 25;
            }
            25 => {
                _pc = if ((v24.wrapping_sub(4_i64)) != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = free(&[({ let _ = (0_i64, [(v24.wrapping_sub(3_i64))]); 0_i64 })]);
                _pc = 27;
            }
            27 => {
                _pc = if ((v24.wrapping_sub(1_i64)) > 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[0_i64]);
                _pc = 29;
            }
            29 => {
                v24 = (v24 as i64).wrapping_add(6_i64);
                v23 = (v23 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v23 != 0_i64) { 25 } else { 30 };
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = if ((v14.wrapping_add(208_i64)) != 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = free(&[ptr]);
                _pc = 33;
            }
            33 => {
                let _ = ((v14.wrapping_add(208_i64)), (v22 as i64));
                let _ = ((v14.wrapping_add(224_i64)), v42);
                _pc = if (((v3 as i64) != 1_i64) && ((v45.wrapping_add(40_i64)) == -9223372036854775806_i64)) { 34 } else { 37 };
            }
            34 => {
                v25 = (v45.wrapping_add(56_i64));
                _pc = if ((v25 >= 0_i64) || ((v45.wrapping_add(48_i64)) != 0_i64)) { 35 } else { 36 };
            }
            35 => {
                let _ = ((v14.wrapping_add(496_i64)), v25);
                _pc = 36;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                v26 = v50;
                v27 = v51;
                v28 = ((v14.wrapping_add(512_i64)) as i128);
                v29 = ((v14.wrapping_add(528_i64)) as i128);
                let _ = ((v14.wrapping_add(592_i64)), (v14.wrapping_add(544_i64)));
                let _ = ((v14.wrapping_add(576_i64)), (v29 as i64));
                let _ = ((v14.wrapping_add(560_i64)), (v28 as i64));
                let _ = sub_a724b0(&[0_i64, ({ let _ = (0_i64, [((v22 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, (0_i64.wrapping_add(512_i64))]);
                v32 = ((v46 as i64) as u128);
                v33 = ((v47 as i64) as i128);
                let _ = ((v14.wrapping_add(544_i64)), (v48 as i64));
                let _ = ((v14.wrapping_add(528_i64)), (v33 as i64));
                let _ = ((v14.wrapping_add(512_i64)), (v32 as i64));
                ptra = (v14.wrapping_add(232_i64));
                v43 = ((v14.wrapping_add(232_i64)) as i128);
                let _ = ((v14.wrapping_add(232_i64)), 0_i64);
                let _ = ((v14.wrapping_add(240_i64)), 8_i64);
                let _ = ((v14.wrapping_add(248_i64)), 0_i64);
                v44 = 0_i64;
                _pc = if (v27 != 0_i64) { 38 } else { 43 };
            }
            38 => {
                v34 = (408_i64.wrapping_mul(v27));
                v35 = 0_i64;
                v36 = 0_i64;
                _pc = 39;
            }
            39 => {
                let _ = sub_a79e80(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v14.wrapping_add(216_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v14.wrapping_add(224_i64))]); 0_i64 })]);
                _pc = if (v36 == (v43 as i64)) { 40 } else { 41 };
            }
            40 => {
                let _ = sub_1a3f20(&[0_i64]);
                _pc = 41;
            }
            41 => {
                v26 = (v26 as i64).wrapping_add(408_i64);
                v37 = ((v43 as i64).wrapping_add(1_i64));
                v38 = ((v46 as i64) as u128);
                v39 = ((v47 as i64) as i128);
                let _ = ((((v43 as i64).wrapping_add(1_i64)).wrapping_add((v35.wrapping_add(32_i64)))), (v48 as i64));
                let _ = ((v37.wrapping_add((v35.wrapping_add(16_i64)))), (v39 as i64));
                let _ = ((v37.wrapping_add(v35)), (v38 as i64));
                v44 = 0_i64;
                v35 = (v35 as i64).wrapping_add(48_i64);
                v34 = (v34 as i64).wrapping_sub(408_i64);
                _pc = if (v34 != 0_i64) { 39 } else { 42 };
            }
            42 => {
                _pc = 43;
            }
            43 => {
                let _ = ((v14.wrapping_add(248_i64)), v44);
                let _ = (ptra, (v43 as i64));
                return sub_a816a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                return result;
            }
            50 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=442 | chunks=12
#[allow(dead_code)]
struct LocalsA7CA00 {
    a1: i64,
    a2: i64,
    a3: u32,
    a4: i64,
    a5: i64,
    i: i64,
    j: i64,
    k: i64,
    n: i64,
    ptr: i8,
    ptra: i64,
    ptrb: i64,
    ptrc: i64,
    ptrd: u64,
    v10: i64,
    v100: i64,
    v101: u64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i8,
    v108: i64,
    v109: u64,
    v11: i64,
    v110: i8,
    v111: i64,
    v112: i64,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: i128,
    v117: u64,
    v118: i32,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: u64,
    v122: i8,
    v123: i64,
    v124: i64,
    v125: i16,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: u64,
    v131: u64,
    v132: u32,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i32,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i8,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i16,
    v149: i64,
    v15: i8,
    v150: u64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: u64,
    v156: i8,
    v157: u32,
    v158: i32,
    v16: bool,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i128,
    v166: i128,
    v167: i64,
    v168: u64,
    v169: u64,
    v17: i64,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i64,
    v175: u64,
    v176: u64,
    v177: i128,
    v178: i128,
    v179: i64,
    v18: i64,
    v180: i8,
    v181: i8,
    v182: i64,
    v183: u32,
    v184: i16,
    v185: u32,
    v186: u32,
    v187: u32,
    v19: i64,
    v193: i64,
    v194: u32,
    v195: i64,
    v196: i64,
    v197: u64,
    v198: i64,
    v199: i8,
    v20: i64,
    v200: i8,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i8,
    v208: i8,
    v209: i32,
    v21: i64,
    v210: u64,
    v211: i64,
    v212: i8,
    v213: i64,
    v214: u64,
    v215: i8,
    v216: u16,
    v217: i64,
    v218: i128,
    v219: i64,
    v22: i64,
    v220: i128,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i64,
    v23: i128,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: u64,
    v29: i128,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i32,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: u64,
    v43: i8,
    v44: u64,
    v45: u64,
    v46: i8,
    v47: u64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i8,
    v53: u32,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i8,
    v59: i64,
    v6: i64,
    v60: i8,
    v61: i64,
    v62: i64,
    v63: i8,
    v64: i64,
    v65: i8,
    v66: u64,
    v67: u64,
    v68: u64,
    v69: i64,
    v70: u64,
    v71: u64,
    v72: u64,
    v73: u64,
    v74: u64,
    v75: i64,
    v76: i64,
    v77: i64,
    v79: i64,
    v80: u64,
    v81: i64,
    v82: u64,
    v83: i8,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: u64,
    v94: i64,
    v95: u64,
    v96: i128,
    v97: i64,
    v98: i8,
    v99: u64,
}

// split-helper 1/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part0(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            return Some(if ((l.a1.wrapping_add(392_i64)) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v5 = l.a1;
            l.v6 = (l.a1.wrapping_add(272_i64));
            return Some(if (l.v6 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v9 = (l.a1.wrapping_add(320_i64));
            l.v10 = (l.a1.wrapping_add(280_i64));
            l.v11 = l.v10;
            l.v12 = (l.a1.wrapping_add(272_i64));
            return Some(7);
        }
        7 => {
            l.v13 = (4_i64.wrapping_mul((l.v12.wrapping_add(7182_i64))));
            l.v14 = -1_i64;
            return Some(8);
        }
        8 => {
            return Some(if (l.v13 == 0_i64) { 9 } else { 15 });
        }
        9 => {
            l.v14 = (l.v12.wrapping_add(7182_i64));
            return Some(10);
        }
        10 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 11 } else { 13 });
        }
        11 => {
            return None;
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v12 = (l.v12.wrapping_add(((8_i64.wrapping_mul(l.v14)).wrapping_add(7184_i64))));
            return Some(7);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v15 = (((if ((l.a3 as i64) > (l.v12.wrapping_add(((4_i64.wrapping_mul(l.v14)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.a3 as i64) < (l.v12.wrapping_add(((4_i64.wrapping_mul(l.v14)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as i64;
            l.v13 = (l.v13 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v15 as i64) == 1_i64) { 8 } else { 16 });
        }
        16 => {
            return Some(if ((l.v15 as i64) != 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(10);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v193 = l.a2;
            return Some(if (l.a4 != -9223372036854775800_i64) { 20 } else { 22 });
        }
        20 => {
            l.v218 = (0_i64 as i128);
            l.ptr = (0_i64 as i8);
            l.v220 = (0_i64 as i128);
            let _ = (l.n, 0_i64);
            return Some(24);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v17 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v17 == 0_i64) { 23 } else { 61 });
        }
        23 => {
            l.v218 = (0_i64 as i128);
            l.v220 = (0_i64 as i128);
            let _ = (l.n, 0_i64);
            l.ptr = (0_i64 as i8);
            return Some(24);
        }
        24 => {
            l.v212 = (0_i64 as i8);
            l.v180 = (0_i64 as i8);
            l.v207 = (0_i64 as i8);
            l.v41 = (l.a1.wrapping_add(296_i64));
            return Some(if (l.v41 != 0_i64) { 25 } else { 59 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v48 = (l.v5.wrapping_add(38_i64));
            l.v49 = l.v41;
            return Some(27);
        }
        27 => {
            l.v50 = (8_i64.wrapping_mul((l.v49.wrapping_add(450_i64))));
            l.v51 = -1_i64;
            return Some(28);
        }
        28 => {
            return Some(if (l.v50 == 0_i64) { 29 } else { 35 });
        }
        29 => {
            l.v51 = (l.v49.wrapping_add(450_i64));
            return Some(30);
        }
        30 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(254);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v49 = (l.v49.wrapping_add(((8_i64.wrapping_mul(l.v51)).wrapping_add(456_i64))));
            return Some(27);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v52 = (((if (l.a2 > (l.v49.wrapping_add(((8_i64.wrapping_mul(l.v51)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.a2 < (l.v49.wrapping_add(((8_i64.wrapping_mul(l.v51)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v51 = (l.v51 as i64).wrapping_add(1_i64) as i64;
            l.v50 = (l.v50 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v52 as i64) == 1_i64) { 28 } else { 36 });
        }
        36 => {
            return Some(if ((l.v52 as i64) != 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(30);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v53 = ((l.v49.wrapping_add(((32_i64.wrapping_mul(l.v51)).wrapping_add(24_i64)))) as u32);
            return Some(if ((l.v53 as i64) != (l.a3 as i64)) { 40 } else { 58 });
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part1(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a78570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v54 = l.v10;
            l.v55 = l.v6;
            return Some(41);
        }
        41 => {
            l.v56 = (4_i64.wrapping_mul((l.v55.wrapping_add(7182_i64))));
            l.v57 = -1_i64;
            return Some(42);
        }
        42 => {
            return Some(if (l.v56 == 0_i64) { 43 } else { 49 });
        }
        43 => {
            l.v57 = (l.v55.wrapping_add(7182_i64));
            return Some(44);
        }
        44 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(254);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v55 = (l.v55.wrapping_add(((8_i64.wrapping_mul(l.v57)).wrapping_add(7184_i64))));
            return Some(41);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v58 = (((if ((l.v53 as i64) > (l.v55.wrapping_add(((4_i64.wrapping_mul(l.v57)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v53 as i64) < (l.v55.wrapping_add(((4_i64.wrapping_mul(l.v57)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v57 = (l.v57 as i64).wrapping_add(1_i64) as i64;
            l.v56 = (l.v56 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v58 as i64) == 1_i64) { 42 } else { 50 });
        }
        50 => {
            return Some(if ((l.v58 as i64) != 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(44);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(if ((l.v55.wrapping_add(((648_i64.wrapping_mul(l.v57)).wrapping_add(8_i64)))) == 1_i64) { 54 } else { 57 });
        }
        54 => {
            l.v59 = ((648_i64.wrapping_mul(l.v57)).wrapping_add((l.v55.wrapping_add(8_i64))));
            return Some(if ((l.v59.wrapping_add(8_i64)) == l.a2) { 55 } else { 56 });
        }
        55 => {
            let _ = (l.v59, 0_i64);
            let _ = ((l.v59.wrapping_add(643_i64)), 0_i64);
            let _ = ((l.v59.wrapping_add(496_i64)), l.v9);
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(254);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v185 = ((l.a3 as i64) as u32);
            l.v18 = (l.a4.wrapping_add(2_i64));
            l.v19 = (80_i64.wrapping_mul(l.v17));
            l.v20 = (80_i64.wrapping_mul(l.v17));
            l.v21 = l.v18;
            l.v194 = (l.a5 as u32);
            return Some(62);
        }
        62 => {
            return Some(if true { 63 } else { 72 });
        }
        63 => {
            return Some(if ((l.v21 == -1_i64) && ((l.v21.wrapping_add(3_i64)) == 1_i64)) { 64 } else { 68 });
        }
        64 => {
            l.v22 = (l.v21.wrapping_add(2_i64));
            return Some(if (l.v22 == 111_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(72);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v21 = (l.v21 as i64).wrapping_add(10_i64);
            l.v20 = (l.v20 as i64).wrapping_sub(80_i64);
            return Some(if (l.v20 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            let _ = (l.n, 0_i64);
            l.v220 = (0_i64 as i128);
            l.v218 = (0_i64 as i128);
            return Some(154);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(62);
        }
        72 => {
            l.v179 = l.v17;
            let _ = sub_a78570(&[0_i64, (0_i64.wrapping_add(5_i64)), 0_i64, 0_i64, l.a5, 0_i64]);
            l.v23 = (0_i64 as i128);
            let _ = (l.n, 0_i64);
            return Some(if ((l.v222.wrapping_add(0_i64)) != -2_i64) { 73 } else { 152 });
        }
        73 => {
            return Some(if ((l.v222.wrapping_add(0_i64)) == -9223372036854775801_i64) { 74 } else { 151 });
        }
        74 => {
            l.v202 = l.v10;
            l.v24 = (l.v222.wrapping_add(1_i64));
            l.v25 = (l.v222.wrapping_add(2_i64));
            l.v26 = (l.v222.wrapping_add(3_i64));
            return Some(if ((l.v222.wrapping_add(3_i64)) == 0_i64) { 75 } else { 77 });
        }
        75 => {
            l.v218 = (0_i64 as i128);
            let _ = (l.n, 0_i64);
            l.v220 = (0_i64 as i128);
            return Some(135);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v211 = (l.v222.wrapping_add(1_i64));
            l.v27 = (((l.v222.wrapping_add(2_i64)) ^ -9223372036854775808_i64) as u64);
            let _ = (l.n, 0_i64);
            return Some(match (l.v27 as i64) {
                0_i64 => 79, /* unrecovered variant at 0xa7ca00 */
                _ => 147, /* unrecovered default arm at 0xa7ca00 */
            });
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v29 = (_mm_loadl_epi64(&[((l.v222.wrapping_add(2_i64)).wrapping_add(8_i64))]) as i128);
            return Some(if (((((l.v29 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part2(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(91);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(149);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v29 = (_mm_cvtsi32_si128(&[((l.v222.wrapping_add(2_i64)).wrapping_add(8_i64))]) as i128);
            return Some(if ((2_i64.wrapping_mul(_mm_cvtsi128_si32(&[(l.v29 as i64)]))) > 4278190079_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(91);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = ((l.v29 as i64), (l.v29 as i64));
            return Some(149);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v28 = (((l.v222.wrapping_add(2_i64)).wrapping_add(16_i64)) as u64);
            return Some(if (((l.v222.wrapping_add(2_i64)).wrapping_add(8_i64)) == 0_i64) { 90 } else { 145 });
        }
        90 => {
            l.v165 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v28 as i64), 0_i64]), 0_i64]) as i128);
            l.v166 = (_mm_unpackhi_pd(&[(l.v165 as i64), (l.v165 as i64)]) as i128);
            let _ = (((l.v166 as i64).wrapping_add(0_i64)), (((l.v166 as i64).wrapping_add(0_i64)).wrapping_add(((l.v165 as i64).wrapping_add(0_i64)))));
            let _ = (l.n, (l.v166 as i64));
            return Some(91);
        }
        91 => {
            l.v201 = l.v9;
            l.v167 = l.v5;
            l.v218 = (0_i64 as i128);
            l.v220 = (0_i64 as i128);
            return Some(if ((l.v222.wrapping_add(3_i64)) == 1_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(132);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v168 = ((((l.v222.wrapping_add(2_i64)).wrapping_add(40_i64)) ^ -9223372036854775808_i64) as u64);
            l.v220 = (0_i64 as i128);
            return Some(match (l.v168 as i64) {
                0_i64 => 96, /* unrecovered variant at 0xa7ca00 */
                _ => 141, /* unrecovered default arm at 0xa7ca00 */
            });
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v170 = (_mm_loadl_epi64(&[((l.v222.wrapping_add(2_i64)).wrapping_add(48_i64))]) as i128);
            return Some(if (((((l.v170 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(108);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(143);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v170 = (_mm_cvtsi32_si128(&[((l.v222.wrapping_add(2_i64)).wrapping_add(48_i64))]) as i128);
            return Some(if ((2_i64.wrapping_mul(_mm_cvtsi128_si32(&[(l.v170 as i64)]))) > 4278190079_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(108);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = ((l.v170 as i64), (l.v170 as i64));
            return Some(143);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v169 = (((l.v222.wrapping_add(2_i64)).wrapping_add(56_i64)) as u64);
            return Some(if (((l.v222.wrapping_add(2_i64)).wrapping_add(48_i64)) == 0_i64) { 107 } else { 139 });
        }
        107 => {
            l.v171 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v169 as i64), 0_i64]), 0_i64]) as i128);
            l.v172 = (_mm_unpackhi_pd(&[(l.v171 as i64), (l.v171 as i64)]) as i128);
            let _ = (((l.v172 as i64).wrapping_add(0_i64)), (((l.v172 as i64).wrapping_add(0_i64)).wrapping_add(((l.v171 as i64).wrapping_add(0_i64)))));
            l.v220 = ((l.v172 as i64) as i128);
            return Some(108);
        }
        108 => {
            l.v173 = (0_i64 as i128);
            l.v218 = (0_i64 as i128);
            return Some(if ((l.v222.wrapping_add(3_i64)) < 3_i64) { 109 } else { 112 });
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v218 = ((l.v173 as i64) as i128);
            return Some(132);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v175 = ((((l.v222.wrapping_add(2_i64)).wrapping_add(80_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v175 as i64) {
                0_i64 => 114, /* unrecovered variant at 0xa7ca00 */
                _ => 129, /* unrecovered default arm at 0xa7ca00 */
            });
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v218 = (_mm_loadl_epi64(&[((l.v222.wrapping_add(2_i64)).wrapping_add(88_i64))]) as i128);
            return Some(if (((((l.v218 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 115 } else { 117 });
        }
        115 => {
            l.v173 = (0_i64 as i128);
            return Some(110);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(131);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v173 = (_mm_cvtsi32_si128(&[((l.v222.wrapping_add(2_i64)).wrapping_add(88_i64))]) as i128);
            return Some(if ((2_i64.wrapping_mul(_mm_cvtsi128_si32(&[(l.v173 as i64)]))) <= 4278190079_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part3(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a789a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = ((l.v173 as i64), (l.v173 as i64));
            return Some(110);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(131);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v176 = (((l.v222.wrapping_add(2_i64)).wrapping_add(96_i64)) as u64);
            return Some(if (((l.v222.wrapping_add(2_i64)).wrapping_add(88_i64)) != 0_i64) { 125 } else { 127 });
        }
        125 => {
            l.v173 = (0_i64 as i128);
            let _ = ((l.v173 as i64), (l.v176 as i64));
            return Some(110);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v177 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v176 as i64), 0_i64]), 0_i64]) as i128);
            l.v178 = (_mm_unpackhi_pd(&[(l.v177 as i64), (l.v177 as i64)]) as i128);
            let _ = (((l.v178 as i64).wrapping_add(0_i64)), (((l.v178 as i64).wrapping_add(0_i64)).wrapping_add(((l.v177 as i64).wrapping_add(0_i64)))));
            l.v218 = ((l.v178 as i64) as i128);
            return Some(131);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(110);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.ptrc = (l.v222.wrapping_add(2_i64));
            l.v174 = (l.v222.wrapping_add(2_i64));
            return Some(133);
        }
        133 => {
            let _ = sub_a789a0(&[0_i64]);
            l.v174 = (l.v174 as i64).wrapping_add(40_i64);
            l.v26 = (l.v26 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v26 != 0_i64) { 133 } else { 134 });
        }
        134 => {
            l.v5 = l.v167;
            l.v9 = l.v201;
            l.v25 = l.ptrc;
            l.v24 = l.v211;
            return Some(135);
        }
        135 => {
            l.v10 = l.v202;
            return Some(if (l.v24 != 0_i64) { 136 } else { 137 });
        }
        136 => {
            let _ = free(&[0_i64]);
            return Some(137);
        }
        137 => {
            return Some(153);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v170 = (0_i64 as i128);
            let _ = ((l.v170 as i64), (l.v169 as i64));
            return Some(143);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(108);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v220 = ((l.v170 as i64) as i128);
            return Some(108);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v29 = (0_i64 as i128);
            let _ = ((l.v29 as i64), (l.v28 as i64));
            return Some(149);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(91);
        }
        148 => {
            return Some(149);
        }
        149 => {
            let _ = (l.n, (l.v29 as i64));
            return Some(91);
        }
        150 => {
            return Some(151);
        }
        151 => {
            let _ = sub_a789a0(&[0_i64]);
            l.v23 = (0_i64 as i128);
            return Some(152);
        }
        152 => {
            l.v220 = ((l.v23 as i64) as i128);
            l.v218 = ((l.v23 as i64) as i128);
            return Some(153);
        }
        153 => {
            l.a5 = (l.v194 as i64);
            l.a2 = l.v193;
            l.v17 = l.v179;
            return Some(154);
        }
        154 => {
            l.v30 = l.v19;
            l.v31 = l.v18;
            l.v219 = l.v5;
            l.v196 = l.v9;
            l.v203 = l.v10;
            return Some(155);
        }
        155 => {
            return Some(if true { 156 } else { 165 });
        }
        156 => {
            return Some(if ((l.v31 == -1_i64) && ((l.v31.wrapping_add(3_i64)) == 2_i64)) { 157 } else { 161 });
        }
        157 => {
            l.v32 = (l.v31.wrapping_add(2_i64));
            return Some(if (l.v32 == 27500_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(165);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part4(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a78570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a789a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v31 = (l.v31 as i64).wrapping_add(10_i64);
            l.v30 = (l.v30 as i64).wrapping_sub(80_i64);
            return Some(if (l.v30 == 0_i64) { 162 } else { 164 });
        }
        162 => {
            l.v212 = (0_i64 as i8);
            return Some(178);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(155);
        }
        165 => {
            let _ = sub_a78570(&[0_i64, (0_i64.wrapping_add(5_i64)), 0_i64, 0_i64, l.a5, 0_i64]);
            return Some(if ((l.v222.wrapping_add(0_i64)) == -2_i64) { 166 } else { 167 });
        }
        166 => {
            l.v212 = (0_i64 as i8);
            return Some(177);
        }
        167 => {
            l.v42 = (((l.v222.wrapping_add(0_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if (((l.v222.wrapping_add(0_i64)) ^ -9223372036854775808_i64) == 4_i64) { 168 } else { 169 });
        }
        168 => {
            l.v43 = ((if (((l.v222.wrapping_add(1_i64)) & 9223372036854775807_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(176);
        }
        169 => {
            return Some(if ((l.v42 as i64) == 2_i64) { 170 } else { 171 });
        }
        170 => {
            l.v43 = (((if ((l.v222.wrapping_add(2_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) & ((((l.v222.wrapping_add(1_i64)) as u8) as i64) | (if ((l.v222.wrapping_add(2_i64)) >= 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(175);
        }
        171 => {
            return Some(if ((l.v42 as i64) == 1_i64) { 172 } else { 173 });
        }
        172 => {
            l.v43 = ((l.v222.wrapping_add(1_i64)) as i8);
            return Some(174);
        }
        173 => {
            l.v43 = (0_i64 as i8);
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            let _ = sub_a789a0(&[0_i64]);
            l.v212 = (((l.v43 as i64) & 1_i64) as i8);
            return Some(177);
        }
        177 => {
            l.a5 = (l.v194 as i64);
            l.a2 = l.v193;
            return Some(178);
        }
        178 => {
            l.v33 = l.v19;
            l.v34 = l.v18;
            return Some(179);
        }
        179 => {
            return Some(if true { 180 } else { 189 });
        }
        180 => {
            return Some(if ((l.v34 == -1_i64) && ((l.v34.wrapping_add(24_i64)) == 3_i64)) { 181 } else { 185 });
        }
        181 => {
            l.v35 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v34.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.a2 = l.v193;
            l.a5 = (l.v194 as i64);
            return Some(if ((l.v35 as i64) == 0_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(189);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v34 = (l.v34 as i64).wrapping_add(80_i64);
            l.v33 = (l.v33 as i64).wrapping_sub(80_i64);
            return Some(if (l.v33 == 0_i64) { 186 } else { 188 });
        }
        186 => {
            l.v180 = (0_i64 as i8);
            l.v5 = l.v219;
            return Some(191);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(179);
        }
        189 => {
            let _ = sub_a78570(&[0_i64, (0_i64.wrapping_add(40_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v222.wrapping_add(0_i64)) == -2_i64) { 190 } else { 193 });
        }
        190 => {
            l.v180 = (0_i64 as i8);
            l.a5 = (l.v194 as i64);
            l.v5 = l.v219;
            l.a2 = l.v193;
            return Some(191);
        }
        191 => {
            l.v9 = l.v196;
            l.v10 = l.v203;
            return Some(204);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v44 = (((l.v222.wrapping_add(0_i64)) ^ -9223372036854775808_i64) as u64);
            l.v5 = l.v219;
            l.v9 = l.v196;
            return Some(if (((l.v222.wrapping_add(0_i64)) ^ -9223372036854775808_i64) == 4_i64) { 194 } else { 195 });
        }
        194 => {
            l.v60 = ((if (((l.v222.wrapping_add(1_i64)) & 9223372036854775807_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(202);
        }
        195 => {
            return Some(if ((l.v44 as i64) != 2_i64) { 196 } else { 201 });
        }
        196 => {
            l.v10 = l.v203;
            return Some(if ((l.v44 as i64) == 1_i64) { 197 } else { 198 });
        }
        197 => {
            l.v181 = ((l.v222.wrapping_add(1_i64)) as i8);
            return Some(199);
        }
        198 => {
            l.v181 = (0_i64 as i8);
            return Some(199);
        }
        199 => {
            return Some(203);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part5(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a78570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a789a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v60 = (((if ((l.v222.wrapping_add(2_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) & ((((l.v222.wrapping_add(1_i64)) as u8) as i64) | (if ((l.v222.wrapping_add(2_i64)) >= 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(202);
        }
        202 => {
            l.v181 = ((l.v60 as i64) as i8);
            l.v10 = l.v203;
            return Some(203);
        }
        203 => {
            let _ = sub_a789a0(&[0_i64]);
            l.v180 = (((l.v181 as i64) & 1_i64) as i8);
            l.a5 = (l.v194 as i64);
            l.a2 = l.v193;
            return Some(204);
        }
        204 => {
            l.v37 = l.v19;
            l.v38 = l.v18;
            return Some(205);
        }
        205 => {
            return Some(if true { 206 } else { 215 });
        }
        206 => {
            return Some(if ((l.v38 == -1_i64) && ((l.v38.wrapping_add(3_i64)) == 4_i64)) { 207 } else { 211 });
        }
        207 => {
            l.v39 = (l.v38.wrapping_add(2_i64));
            return Some(if (l.v39 == 1952870259_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(215);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v38 = (l.v38 as i64).wrapping_add(10_i64);
            l.v37 = (l.v37 as i64).wrapping_sub(80_i64);
            return Some(if (l.v37 == 0_i64) { 212 } else { 214 });
        }
        212 => {
            l.v40 = 0_i64;
            return Some(230);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(205);
        }
        215 => {
            let _ = sub_a78570(&[0_i64, (0_i64.wrapping_add(5_i64)), 0_i64, 0_i64, l.a5, 0_i64]);
            return Some(if ((l.v222.wrapping_add(0_i64)) == -2_i64) { 216 } else { 218 });
        }
        216 => {
            l.v40 = 0_i64;
            return Some(229);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v45 = (((l.v222.wrapping_add(0_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if (((l.v222.wrapping_add(0_i64)) ^ -9223372036854775808_i64) == 4_i64) { 219 } else { 220 });
        }
        219 => {
            l.v45 = (9223372036854775807_i64 as u64);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | (((if (((l.v222.wrapping_add(1_i64)) & 9223372036854775807_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(227);
        }
        220 => {
            return Some(if ((l.v45 as i64) != 2_i64) { 221 } else { 226 });
        }
        221 => {
            return Some(if ((l.v45 as i64) == 1_i64) { 222 } else { 223 });
        }
        222 => {
            l.ptra = (l.v222.wrapping_add(1_i64));
            return Some(224);
        }
        223 => {
            l.ptra = 0_i64;
            return Some(224);
        }
        224 => {
            return Some(228);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((((if ((l.v222.wrapping_add(2_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) & ((((l.v222.wrapping_add(1_i64)) as u8) as i64) | (if ((l.v222.wrapping_add(2_i64)) >= 0_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64))) as u64);
            return Some(227);
        }
        227 => {
            l.ptra = (l.v45 as i64);
            return Some(228);
        }
        228 => {
            let _ = sub_a789a0(&[0_i64]);
            l.v40 = l.ptra;
            l.v40 = (((((l.v40 as i64) >> 8) << 8) | (((l.ptra & 1_i64) as u8) as i64)));
            return Some(229);
        }
        229 => {
            l.a5 = (l.v194 as i64);
            l.a2 = l.v193;
            return Some(230);
        }
        230 => {
            l.ptr = (l.v40 as i8);
            return Some(231);
        }
        231 => {
            return Some(if ((l.v18 != -1_i64) || (((l.v18.wrapping_add(24_i64)) != 2_i64) || ((l.v18.wrapping_add(16_i64)) != 25710_i64))) { 232 } else { 239 });
        }
        232 => {
            l.v18 = (l.v18 as i64).wrapping_add(80_i64);
            l.v19 = (l.v19 as i64).wrapping_sub(80_i64);
            return Some(if (l.v19 == 0_i64) { 233 } else { 238 });
        }
        233 => {
            l.v207 = (0_i64 as i8);
            l.a3 = ((l.v185 as i64) as u32);
            l.v41 = (l.v5.wrapping_add(37_i64));
            return Some(if (l.v41 != 0_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(26);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(254);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(231);
        }
        239 => {
            let _ = sub_a78570(&[0_i64, (0_i64.wrapping_add(40_i64)), 0_i64, 0_i64, l.a5, 0_i64]);
            l.a3 = ((l.v185 as i64) as u32);
            return Some(if ((l.v222.wrapping_add(0_i64)) == -2_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part6(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a789a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v207 = (0_i64 as i8);
            return Some(250);
        }
        241 => {
            l.v46 = ((l.v222.wrapping_add(1_i64)) as i8);
            l.v47 = (((l.v222.wrapping_add(0_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if (((l.v222.wrapping_add(0_i64)) ^ -9223372036854775808_i64) == 4_i64) { 242 } else { 243 });
        }
        242 => {
            l.v46 = ((if (((l.v222.wrapping_add(1_i64)) & 9223372036854775807_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(249);
        }
        243 => {
            return Some(if ((l.v47 as i64) == 2_i64) { 244 } else { 245 });
        }
        244 => {
            l.v46 = (((if ((l.v222.wrapping_add(2_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) & ((((l.v222.wrapping_add(1_i64)) as u8) as i64) | (if ((l.v222.wrapping_add(2_i64)) >= 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(248);
        }
        245 => {
            return Some(if ((l.v47 as i64) != 1_i64) { 246 } else { 247 });
        }
        246 => {
            l.v46 = (0_i64 as i8);
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(249);
        }
        249 => {
            let _ = sub_a789a0(&[0_i64]);
            l.v207 = (((l.v46 as i64) & 1_i64) as i8);
            return Some(250);
        }
        250 => {
            l.a5 = (((((l.a5 as i64) >> 8) << 8) | (((l.v194 as i64) as u8) as i64)));
            l.a2 = l.v193;
            l.v41 = (l.v5.wrapping_add(37_i64));
            return Some(if (l.v41 != 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(26);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v62 = (4_i64.wrapping_mul((l.v6.wrapping_add(7182_i64))));
            l.v61 = -1_i64;
            return Some(255);
        }
        255 => {
            return Some(if (l.v62 == 0_i64) { 256 } else { 261 });
        }
        256 => {
            l.v61 = (l.v6.wrapping_add(7182_i64));
            return Some(257);
        }
        257 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 258 } else { 259 });
        }
        258 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(259);
        }
        259 => {
            l.v6 = (l.v6.wrapping_add(((8_i64.wrapping_mul(l.v61)).wrapping_add(7184_i64))));
            return Some(254);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v63 = (((if ((l.a3 as i64) > (l.v6.wrapping_add(((4_i64.wrapping_mul(l.v61)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.a3 as i64) < (l.v6.wrapping_add(((4_i64.wrapping_mul(l.v61)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v61 = (l.v61 as i64).wrapping_add(1_i64) as i64;
            l.v62 = (l.v62 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v63 as i64) == 1_i64) { 255 } else { 262 });
        }
        262 => {
            return Some(if ((l.v63 as i64) != 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(257);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v64 = ((648_i64.wrapping_mul(l.v61)).wrapping_add((l.v6.wrapping_add(8_i64))));
            l.v65 = ((l.v180 as i64) as i8);
            l.v195 = l.v41;
            return Some(if ((l.v180 as i64) != 0_i64) { 266 } else { 294 });
        }
        266 => {
            let _ = (l.v64, 1_i64);
            let _ = ((l.v64.wrapping_add(8_i64)), l.a2);
            let _ = ((l.v64.wrapping_add(643_i64)), l.a5);
            return Some(if ((l.v64.wrapping_add(336_i64)) != 0_i64) { 267 } else { 268 });
        }
        267 => {
            let _ = ((l.v64.wrapping_add(336_i64)), 0_i64);
            return Some(268);
        }
        268 => {
            let _ = ((l.v64.wrapping_add(328_i64)), 0_i64);
            return Some(if ((l.v64.wrapping_add(448_i64)) != 0_i64) { 269 } else { 270 });
        }
        269 => {
            let _ = ((l.v64.wrapping_add(448_i64)), 0_i64);
            return Some(270);
        }
        270 => {
            let _ = ((l.v64.wrapping_add(440_i64)), 0_i64);
            l.v66 = ((l.v64.wrapping_add(416_i64)) as u64);
            l.v204 = 408_i64;
            return Some(if ((l.v66 as i64) != 0_i64) { 271 } else { 291 });
        }
        271 => {
            l.v186 = ((l.a3 as i64) as u32);
            l.v219 = l.v5;
            l.v67 = ((l.v64.wrapping_add(408_i64)) as u64);
            l.v68 = ((l.v64.wrapping_add(392_i64)) as u64);
            l.v69 = (l.v64.wrapping_add(400_i64));
            l.v70 = ((l.v68 as i64) as u64);
            return Some(if ((l.v67 as i64) < (l.v68 as i64)) { 272 } else { 273 });
        }
        272 => {
            l.v70 = (0_i64 as u64);
            return Some(273);
        }
        273 => {
            l.v71 = (((l.v68 as i64).wrapping_sub(((l.v67 as i64).wrapping_sub((l.v70 as i64))))) as u64);
            l.v72 = ((((l.v67 as i64).wrapping_sub((l.v70 as i64))).wrapping_add((l.v66 as i64))) as u64);
            l.v197 = ((l.v66 as i64) as u64);
            l.v214 = ((l.v71 as i64) as u64);
            l.v73 = (((l.v66 as i64).wrapping_sub((l.v71 as i64))) as u64);
            return Some(if ((l.v66 as i64) > (l.v71 as i64)) { 274 } else { 275 });
        }
        274 => {
            l.v72 = ((l.v64.wrapping_add(392_i64)) as u64);
            return Some(275);
        }
        275 => {
            return Some(if ((l.v66 as i64) < (l.v71 as i64)) { 276 } else { 277 });
        }
        276 => {
            l.v73 = (0_i64 as u64);
            return Some(277);
        }
        277 => {
            let _ = ((l.v64.wrapping_add(416_i64)), 0_i64);
            l.v74 = (((l.v72 as i64).wrapping_sub(((l.v67 as i64).wrapping_sub((l.v70 as i64))))) as u64);
            return Some(if ((l.v74 as i64) != 0_i64) { 278 } else { 283 });
        }
        278 => {
            l.v76 = (((80_i64.wrapping_mul((l.v67 as i64))).wrapping_sub((80_i64.wrapping_mul((l.v70 as i64))))).wrapping_add((l.v69.wrapping_add(64_i64))));
            return Some(279);
        }
        279 => {
            return Some(if ((l.v76.wrapping_sub(1_i64)) != 0_i64) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part7(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = free(&[0_i64]);
            l.a2 = l.v193;
            return Some(281);
        }
        281 => {
            l.v76 = (l.v76 as i64).wrapping_add(10_i64);
            l.v74 = (l.v74 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v74 as i64) != 0_i64) { 279 } else { 282 });
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(if ((l.v214 as i64) >= (l.v197 as i64)) { 284 } else { 285 });
        }
        284 => {
            l.v9 = 0_i64;
            l.v5 = l.v219;
            l.a3 = ((l.v186 as i64) as u32);
            return Some(290);
        }
        285 => {
            l.v75 = (l.v69.wrapping_add(64_i64));
            l.v5 = l.v219;
            l.a3 = ((l.v186 as i64) as u32);
            return Some(286);
        }
        286 => {
            return Some(if ((l.v75.wrapping_sub(1_i64)) != 0_i64) { 287 } else { 288 });
        }
        287 => {
            let _ = free(&[0_i64]);
            l.a2 = l.v193;
            return Some(288);
        }
        288 => {
            l.v75 = (l.v75 as i64).wrapping_add(10_i64);
            l.v73 = (l.v73 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v73 as i64) != 0_i64) { 286 } else { 289 });
        }
        289 => {
            l.v9 = 0_i64;
            return Some(290);
        }
        290 => {
            l.v41 = l.v195;
            l.v65 = ((l.v180 as i64) as i8);
            return Some(292);
        }
        291 => {
            l.v9 = 0_i64;
            return Some(292);
        }
        292 => {
            return Some(296);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if ((l.v64 != 0_i64) && ((l.v64.wrapping_add(8_i64)) == l.a2)) { 295 } else { 297 });
        }
        295 => {
            let _ = (l.v64, 0_i64);
            let _ = ((l.v64.wrapping_add(643_i64)), 0_i64);
            l.v204 = 496_i64;
            return Some(296);
        }
        296 => {
            let _ = ((l.v64.wrapping_add(l.v204)), l.v9);
            return Some(297);
        }
        297 => {
            return Some(if (l.v41 == 0_i64) { 298 } else { 303 });
        }
        298 => {
            l.v88 = malloc(&[0_i64]);
            return Some(if (l.v88 != 0_i64) { 299 } else { 301 });
        }
        299 => {
            let _ = ((l.v88.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v5.wrapping_add(37_i64)), l.v88);
            let _ = ((l.v5.wrapping_add(38_i64)), 0_i64);
            let _ = ((l.v88.wrapping_add(225_i64)), 1_i64);
            l.a2 = l.v193;
            let _ = ((l.v88.wrapping_add(45_i64)), l.v193);
            let _ = (l.v88, (l.n.wrapping_add(0_i64)));
            let _ = ((l.v88.wrapping_add(1_i64)), ((l.v220 as i64).wrapping_add(0_i64)));
            let _ = ((l.v88.wrapping_add(2_i64)), (_mm_load_si128(&[(l.v218 as i64)]).wrapping_add(0_i64)));
            let _ = ((l.v88.wrapping_add(6_i64)), (l.a3 as i64));
            let _ = ((l.v88.wrapping_add(28_i64)), (l.v212 as i64));
            let _ = ((l.v88.wrapping_add(29_i64)), (l.v65 as i64));
            let _ = ((l.v88.wrapping_add(30_i64)), (l.ptr as i64));
            let _ = ((l.v88.wrapping_add(31_i64)), (l.v207 as i64));
            return Some(437);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(339);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v77 = (l.v5.wrapping_add(38_i64));
            l.i = l.v41;
            return Some(304);
        }
        304 => {
            return Some(if true { 305 } else { 322 });
        }
        305 => {
            l.v79 = (l.i.wrapping_add(360_i64));
            l.v80 = ((l.i.wrapping_add(450_i64)) as u64);
            l.v81 = (8_i64.wrapping_mul((l.i.wrapping_add(450_i64))));
            l.v82 = (-1_i64 as u64);
            return Some(307);
        }
        306 => {
            l.i = (l.i.wrapping_add(((8_i64.wrapping_mul((l.v82 as i64))).wrapping_add(456_i64))));
            return Some(304);
        }
        307 => {
            return Some(if (l.v81 == 0_i64) { 308 } else { 310 });
        }
        308 => {
            l.v82 = ((l.i.wrapping_add(450_i64)) as u64);
            return Some(318);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v83 = (((if (l.a2 > (l.v79.wrapping_add(((8_i64.wrapping_mul((l.v82 as i64))).wrapping_add(8_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.a2 < (l.v79.wrapping_add(((8_i64.wrapping_mul((l.v82 as i64))).wrapping_add(8_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v82 = (l.v82 as i64).wrapping_add(1_i64) as u64;
            l.v81 = (l.v81 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v83 as i64) == 1_i64) { 307 } else { 311 });
        }
        311 => {
            return Some(if ((l.v83 as i64) == 0_i64) { 312 } else { 317 });
        }
        312 => {
            l.v84 = (32_i64.wrapping_mul((l.v82 as i64)));
            let _ = ((l.i.wrapping_add(l.v84)), (l.n.wrapping_add(0_i64)));
            let _ = ((l.i.wrapping_add((l.v84.wrapping_add(8_i64)))), ((l.v220 as i64).wrapping_add(0_i64)));
            let _ = ((l.i.wrapping_add((l.v84.wrapping_add(16_i64)))), (_mm_load_si128(&[(l.v218 as i64)]).wrapping_add(0_i64)));
            let _ = ((l.i.wrapping_add((l.v84.wrapping_add(24_i64)))), (l.a3 as i64));
            let _ = ((l.i.wrapping_add((l.v84.wrapping_add(28_i64)))), (l.v212 as i64));
            let _ = ((l.i.wrapping_add((l.v84.wrapping_add(29_i64)))), (l.v180 as i64));
            let _ = ((l.i.wrapping_add((l.v84.wrapping_add(30_i64)))), (l.ptr as i64));
            let _ = ((l.i.wrapping_add((l.v84.wrapping_add(31_i64)))), (l.v207 as i64));
            l.v85 = (l.v5.wrapping_add(27_i64));
            return Some(if (l.v85 == (l.v5.wrapping_add(25_i64))) { 313 } else { 315 });
        }
        313 => {
            return Some(439);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(441);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(322);
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part8(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(304);
        }
        322 => {
            return Some(if ((l.v80 as i64) < 11_i64) { 323 } else { 328 });
        }
        323 => {
            l.v89 = (l.v79.wrapping_add((8_i64.wrapping_mul((l.v82 as i64)))));
            return Some(if ((l.v80 as i64) <= (l.v82 as i64)) { 324 } else { 325 });
        }
        324 => {
            let _ = (l.v89, l.a2);
            return Some(326);
        }
        325 => {
            let _ = memmove(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v79.wrapping_add(((8_i64.wrapping_mul((l.v82 as i64))).wrapping_add(8_i64))))]); 0_i64 }), 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(8_i64.wrapping_mul(((l.v80 as i64).wrapping_sub((l.v82 as i64)))))]); 0_i64 })]);
            let _ = ((l.i.wrapping_add(((8_i64.wrapping_mul((l.v82 as i64))).wrapping_add(360_i64)))), l.v193);
            let _ = memmove(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add((32_i64.wrapping_mul(((l.v82 as i64).wrapping_add(1_i64))))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add((32_i64.wrapping_mul((l.v82 as i64)))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(32_i64.wrapping_mul(((l.v80 as i64).wrapping_sub((l.v82 as i64)))))]); 0_i64 })]);
            l.a2 = l.v193;
            return Some(326);
        }
        326 => {
            l.v90 = (32_i64.wrapping_mul((l.v82 as i64)));
            let _ = ((l.i.wrapping_add(l.v90)), (l.n.wrapping_add(0_i64)));
            let _ = ((l.i.wrapping_add((l.v90.wrapping_add(8_i64)))), ((l.v220 as i64).wrapping_add(0_i64)));
            let _ = ((l.i.wrapping_add((l.v90.wrapping_add(16_i64)))), (_mm_load_si128(&[(l.v218 as i64)]).wrapping_add(0_i64)));
            let _ = ((l.i.wrapping_add((l.v90.wrapping_add(24_i64)))), (l.a3 as i64));
            let _ = ((l.i.wrapping_add((l.v90.wrapping_add(28_i64)))), (l.v212 as i64));
            let _ = ((l.i.wrapping_add((l.v90.wrapping_add(29_i64)))), (l.v180 as i64));
            let _ = ((l.i.wrapping_add((l.v90.wrapping_add(30_i64)))), (l.ptr as i64));
            let _ = ((l.i.wrapping_add((l.v90.wrapping_add(31_i64)))), (l.v207 as i64));
            let _ = ((l.i.wrapping_add(450_i64)), ((l.v80 as i64).wrapping_add(1_i64)));
            return Some(437);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v225 = (l.v5.wrapping_add(38_i64));
            return Some(if ((l.v82 as i64) >= 5_i64) { 329 } else { 336 });
        }
        329 => {
            return Some(if ((l.v82 as i64) == 5_i64) { 330 } else { 331 });
        }
        330 => {
            l.v215 = (0_i64 as i8);
            l.v198 = 5_i64;
            return Some(335);
        }
        331 => {
            return Some(if ((l.v82 as i64) == 6_i64) { 332 } else { 333 });
        }
        332 => {
            l.v198 = 5_i64;
            l.v215 = (1_i64 as i8);
            l.v82 = (0_i64 as u64);
            return Some(334);
        }
        333 => {
            l.v82 = ((l.v82 as i64).wrapping_sub(7_i64) as u64);
            l.v198 = 6_i64;
            l.v215 = (1_i64 as i8);
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(337);
        }
        336 => {
            l.v198 = 4_i64;
            l.v215 = (0_i64 as i8);
            return Some(337);
        }
        337 => {
            l.v91 = malloc(&[0_i64]);
            return Some(if (l.v91 == 0_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(339);
        }
        339 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(340);
        }
        340 => {
            l.v92 = l.v91;
            l.v219 = l.v5;
            let _ = ((l.v91.wrapping_add(44_i64)), 0_i64);
            l.v93 = (((l.i.wrapping_add(450_i64)).wrapping_add((!l.v198))) as u64);
            let _ = ((l.v91.wrapping_add(225_i64)), (l.v93 as i64));
            return Some(if ((l.v93 as i64) >= 12_i64) { 341 } else { 342 });
        }
        341 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(342);
        }
        342 => {
            l.v205 = (l.i.wrapping_add(((8_i64.wrapping_mul(l.v198)).wrapping_add(360_i64))));
            l.v226 = (32_i64.wrapping_mul(l.v198));
            l.v94 = (l.v79.wrapping_add(((8_i64.wrapping_mul(l.v198)).wrapping_add(8_i64))));
            l.v95 = ((l.v93 as i64) as u64);
            let _ = memcpy(&[(0_i64.wrapping_add(180_i64)), 0_i64, (0_i64.wrapping_mul((l.v93 as i64)))]);
            let _ = memcpy(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add((32_i64.wrapping_mul((l.v198.wrapping_add(1_i64))))))]); 0_i64 }), (0_i64.wrapping_mul((l.v95 as i64)))]);
            let _ = ((l.i.wrapping_add(450_i64)), l.v198);
            l.v96 = ((l.i.wrapping_add(l.v226)) as i128);
            let _ = (((l.v222.wrapping_add(1_i64)).wrapping_add(7_i64)), (l.i.wrapping_add((l.v226.wrapping_add(15_i64)))));
            let _ = (l.v222, (l.v96 as i64));
            l.v97 = l.v92;
            return Some(if ((l.v215 as i64) == 0_i64) { 343 } else { 344 });
        }
        343 => {
            l.v97 = l.i;
            return Some(344);
        }
        344 => {
            l.v98 = ((l.i.wrapping_add((l.v226.wrapping_add(31_i64)))) as i8);
            l.v99 = ((l.v97.wrapping_add(225_i64)) as u64);
            l.v100 = (l.v97.wrapping_add(((4_i64.wrapping_mul((l.v82 as i64))).wrapping_add(180_i64))));
            return Some(if ((l.v99 as i64) <= (l.v82 as i64)) { 345 } else { 346 });
        }
        345 => {
            l.a2 = l.v193;
            let _ = (l.v100, l.v193);
            return Some(347);
        }
        346 => {
            l.v216 = ((l.v97.wrapping_add(225_i64)) as u16);
            l.v99 = ((((((l.v99 as i64) >> 32) << 32) | ((((l.v99 as i64).wrapping_sub((l.v82 as i64))) as u32) as i64))) as u64);
            l.v199 = ((l.i.wrapping_add((l.v226.wrapping_add(31_i64)))) as i8);
            let _ = memmove(&[(0_i64.wrapping_add(((4_i64.wrapping_mul((l.v82 as i64))).wrapping_add(184_i64)))), 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(8_i64.wrapping_mul((l.v99 as i64)))]); 0_i64 })]);
            let _ = ((l.v97.wrapping_add(((4_i64.wrapping_mul((l.v82 as i64))).wrapping_add(180_i64)))), l.v193);
            l.v101 = ((32_i64.wrapping_mul((l.v99 as i64))) as u64);
            l.v99 = ((((((l.v99 as i64) >> 16) << 16) | (((l.v216 as i64) as u16) as i64))) as u64);
            let _ = memmove(&[(0_i64.wrapping_add(((16_i64.wrapping_mul((l.v82 as i64))).wrapping_add(16_i64)))), (0_i64.wrapping_add((16_i64.wrapping_mul((l.v82 as i64))))), 0_i64]);
            l.v98 = ((l.v199 as i64) as i8);
            l.a2 = l.v193;
            return Some(347);
        }
        347 => {
            l.v102 = (16_i64.wrapping_mul((l.v82 as i64)));
            let _ = ((l.v97.wrapping_add(l.v102)), (l.n.wrapping_add(0_i64)));
            let _ = ((l.v97.wrapping_add((l.v102.wrapping_add(4_i64)))), ((l.v220 as i64).wrapping_add(0_i64)));
            let _ = ((l.v97.wrapping_add((l.v102.wrapping_add(8_i64)))), ((l.v218 as i64).wrapping_add(0_i64)));
            let _ = ((l.v97.wrapping_add((l.v102.wrapping_add(12_i64)))), (l.a3 as i64));
            let _ = ((((l.v97.wrapping_add((l.v102.wrapping_add(14_i64)))) as u8) as i64), (l.v212 as i64));
            let _ = ((((((l.v97.wrapping_add((l.v102.wrapping_add(14_i64)))) as u64) >> 8) as u8) as i64), (l.v180 as i64));
            let _ = ((((l.v97.wrapping_add((l.v102.wrapping_add(15_i64)))) as u8) as i64), (l.ptr as i64));
            let _ = ((((((l.v97.wrapping_add((l.v102.wrapping_add(15_i64)))) as u64) >> 8) as u8) as i64), (l.v207 as i64));
            let _ = ((l.v97.wrapping_add(225_i64)), ((l.v99 as i64).wrapping_add(1_i64)));
            let _ = ((l.v224.wrapping_add(15_i64)), ((l.v222.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v224.wrapping_add(0_i64)), _mm_load_si128(&[l.v222]));
            l.v5 = l.v219;
            return Some(if ((l.v98 as i64) == 2_i64) { 348 } else { 350 });
        }
        348 => {
            return Some(437);
        }
        349 => {
            return Some(350);
        }
        350 => {
            let _ = ((l.v223.wrapping_add(15_i64)), (l.v224.wrapping_add(15_i64)));
            let _ = (l.v223, _mm_load_si128(&[l.v224]));
            l.v103 = (l.i.wrapping_add(352_i64));
            l.v104 = 0_i64;
            return Some(if (l.v103 == 0_i64) { 351 } else { 361 });
        }
        351 => {
            l.v143 = l.v205;
            return Some(352);
        }
        352 => {
            l.v144 = ((l.v98 as i64) as i8);
            l.v145 = malloc(&[0_i64]);
            return Some(if (l.v145 == 0_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(354);
        }
        354 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(355);
        }
        355 => {
            let _ = ((l.v145.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v145.wrapping_add(225_i64)), 0_i64);
            let _ = ((l.v145.wrapping_add(57_i64)), l.v195);
            l.v146 = l.v225;
            l.v147 = (l.v225.wrapping_add(1_i64));
            l.a2 = l.v193;
            return Some(if (l.v225 == -1_i64) { 356 } else { 357 });
        }
        356 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(357);
        }
        357 => {
            let _ = ((l.v195.wrapping_add(352_i64)), l.v145);
            let _ = ((l.v195.wrapping_add(448_i64)), 0_i64);
            let _ = ((l.v5.wrapping_add(37_i64)), l.v145);
            let _ = ((l.v5.wrapping_add(38_i64)), l.v147);
            return Some(if (l.v104 != l.v146) { 358 } else { 359 });
        }
        358 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(359);
        }
        359 => {
            let _ = ((l.v145.wrapping_add(225_i64)), 1_i64);
            let _ = ((l.v145.wrapping_add(45_i64)), l.v143);
            let _ = (l.v145, l.v223);
            let _ = ((l.v145.wrapping_add(15_i64)), _mm_loadu_si128(&[(l.v223.wrapping_add(15_i64))]));
            let _ = ((l.v145.wrapping_add(31_i64)), (l.v144 as i64));
            let _ = ((l.v145.wrapping_add(58_i64)), l.v92);
            let _ = ((l.v92.wrapping_add(44_i64)), l.v145);
            let _ = ((l.v92.wrapping_add(224_i64)), 1_i64);
            return Some(437);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part9(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            l.v105 = l.v92;
            l.v106 = l.v205;
            l.v107 = ((l.v98 as i64) as i8);
            l.v187 = ((l.a3 as i64) as u32);
            return Some(362);
        }
        362 => {
            return Some(if true { 363 } else { 420 });
        }
        363 => {
            l.v108 = (l.i.wrapping_add(448_i64));
            l.i = l.v103;
            l.v109 = ((l.v103.wrapping_add(450_i64)) as u64);
            let _ = (((l.v218 as i64).wrapping_add(0_i64)), l.v105);
            let _ = (((l.v220 as i64).wrapping_add(0_i64)), (l.v107 as i64));
            l.v213 = l.v106;
            let _ = ((l.n.wrapping_add(0_i64)), (l.v109 as i64));
            return Some(if ((l.v109 as i64) < 11_i64) { 364 } else { 366 });
        }
        364 => {
            return Some(420);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v217 = l.v104;
            return Some(if (l.v108 >= 5_i64) { 367 } else { 374 });
        }
        367 => {
            return Some(if (l.v108 == 5_i64) { 368 } else { 369 });
        }
        368 => {
            l.v110 = (0_i64 as i8);
            l.ptrb = 5_i64;
            l.v182 = 5_i64;
            return Some(373);
        }
        369 => {
            return Some(if (l.v108 == 6_i64) { 370 } else { 371 });
        }
        370 => {
            l.v110 = (1_i64 as i8);
            l.v182 = 5_i64;
            l.ptrb = 0_i64;
            return Some(372);
        }
        371 => {
            l.ptrb = (l.v108.wrapping_sub(7_i64));
            l.v110 = (1_i64 as i8);
            l.v182 = 6_i64;
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(375);
        }
        374 => {
            l.ptrb = l.v108;
            l.v182 = 4_i64;
            l.v110 = (0_i64 as i8);
            return Some(375);
        }
        375 => {
            l.v111 = malloc(&[0_i64]);
            return Some(if (l.v111 == 0_i64) { 376 } else { 378 });
        }
        376 => {
            return Some(354);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v112 = l.v111;
            l.v208 = ((l.v110 as i64) as i8);
            let _ = ((l.v111.wrapping_add(44_i64)), 0_i64);
            l.v113 = (((l.i.wrapping_add(450_i64)).wrapping_add((!l.v182))) as u64);
            let _ = ((l.v111.wrapping_add(225_i64)), (l.v113 as i64));
            return Some(if ((l.v113 as i64) >= 12_i64) { 379 } else { 380 });
        }
        379 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(380);
        }
        380 => {
            l.v92 = l.v111;
            l.v206 = (l.i.wrapping_add(((8_i64.wrapping_mul(l.v182)).wrapping_add(360_i64))));
            l.v114 = (32_i64.wrapping_mul(l.v182));
            l.v115 = (l.v182.wrapping_add(1_i64));
            let _ = memcpy(&[(0_i64.wrapping_add(180_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add((360_i64.wrapping_add((8_i64.wrapping_mul(l.v115))))))]); 0_i64 }), (0_i64.wrapping_mul((l.v113 as i64)))]);
            let _ = memcpy(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add((32_i64.wrapping_mul(l.v115))))]); 0_i64 }), (0_i64.wrapping_mul((l.v113 as i64)))]);
            let _ = ((l.i.wrapping_add(450_i64)), l.v182);
            l.v116 = (_mm_loadu_si128(&[(l.i.wrapping_add(l.v114))]) as i128);
            let _ = (((l.v222.wrapping_add(1_i64)).wrapping_add(7_i64)), (l.i.wrapping_add((l.v114.wrapping_add(15_i64)))));
            let _ = (l.v222, (l.v116 as i64));
            l.v117 = ((l.v112.wrapping_add(225_i64)) as u64);
            l.v118 = (((l.v117 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v117 as i64) > 11_i64) { 381 } else { 382 });
        }
        381 => {
            let _ = sub_172550(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(382);
        }
        382 => {
            return Some(if (((((l.n.wrapping_add(0_i64)) as u32) as i64).wrapping_sub(l.v182)) != (l.v118 as i64)) { 383 } else { 384 });
        }
        383 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(384);
        }
        384 => {
            l.v200 = ((l.i.wrapping_add((l.v114.wrapping_add(31_i64)))) as i8);
            let _ = memcpy(&[(0_i64.wrapping_add(228_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add(((8_i64.wrapping_mul(l.v182)).wrapping_add(464_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(8_i64.wrapping_mul((l.v118 as i64)))]); 0_i64 })]);
            l.v119 = ((l.v118 as i64) & 3_i64);
            return Some(if ((l.v117 as i64) < 3_i64) { 385 } else { 390 });
        }
        385 => {
            l.v120 = 0_i64;
            l.v121 = (l.ptrb as u64);
            l.v122 = ((l.v208 as i64) as i8);
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v129 = (l.v112.wrapping_add(((4_i64.wrapping_mul(l.v120)).wrapping_add(228_i64))));
            let _ = ((l.v129.wrapping_add(352_i64)), l.v112);
            let _ = ((l.v129.wrapping_add(448_i64)), 0_i64);
            l.v119 = (l.v119 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v119 != 0_i64) { 386 } else { 388 });
        }
        388 => {
            return Some(396);
        }
        389 => {
            return Some(390);
        }
        390 => {
            l.v123 = ((l.v118 as i64) & 28_i64);
            l.v120 = 0_i64;
            l.v121 = (l.ptrb as u64);
            l.v122 = ((l.v208 as i64) as i8);
            return Some(391);
        }
        391 => {
            l.v124 = (l.v112.wrapping_add(((4_i64.wrapping_mul(l.v120)).wrapping_add(228_i64))));
            let _ = ((l.v124.wrapping_add(352_i64)), l.v112);
            l.v125 = (l.v120 as i16);
            let _ = ((l.v124.wrapping_add(448_i64)), l.v120);
            l.v126 = (l.v112.wrapping_add(((4_i64.wrapping_mul(l.v120)).wrapping_add(232_i64))));
            let _ = ((l.v126.wrapping_add(352_i64)), l.v112);
            let _ = ((l.v126.wrapping_add(448_i64)), (l.v120.wrapping_add(1_i64)));
            l.v127 = (l.v112.wrapping_add(((4_i64.wrapping_mul(l.v120)).wrapping_add(236_i64))));
            let _ = ((l.v127.wrapping_add(352_i64)), l.v112);
            let _ = ((l.v127.wrapping_add(448_i64)), (l.v120.wrapping_add(2_i64)));
            l.v128 = (l.v112.wrapping_add(((4_i64.wrapping_mul(l.v120)).wrapping_add(240_i64))));
            l.v120 = (l.v120 as i64).wrapping_add(4_i64);
            let _ = ((l.v128.wrapping_add(352_i64)), l.v112);
            let _ = ((l.v128.wrapping_add(448_i64)), ((l.v125 as i64).wrapping_add(3_i64)));
            return Some(if (l.v120 != l.v123) { 391 } else { 392 });
        }
        392 => {
            return Some(if (l.v119 != 0_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(387);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(396);
        }
        396 => {
            let _ = qmemcpy(&[l.v224, l.v222, 31_i64]);
            return Some(if ((l.v122 as i64) == 0_i64) { 397 } else { 398 });
        }
        397 => {
            l.v112 = l.i;
            return Some(398);
        }
        398 => {
            l.v130 = ((l.v112.wrapping_add(225_i64)) as u64);
            l.v131 = (((l.v121 as i64).wrapping_add(1_i64)) as u64);
            l.v132 = (((l.v130 as i64).wrapping_sub((l.v121 as i64))) as u32);
            return Some(if ((l.v130 as i64) <= (l.v121 as i64)) { 399 } else { 400 });
        }
        399 => {
            let _ = ((l.v112.wrapping_add(((4_i64.wrapping_mul((l.v121 as i64))).wrapping_add(180_i64)))), l.v213);
            l.v134 = (16_i64.wrapping_mul((l.v121 as i64)));
            let _ = (((l.v112.wrapping_add((l.v134.wrapping_add(7_i64)))).wrapping_add(1_i64)), (l.v223.wrapping_add(15_i64)));
            let _ = ((l.v112.wrapping_add(l.v134)), _mm_load_si128(&[l.v223]));
            let _ = ((((((l.v112.wrapping_add((l.v134.wrapping_add(15_i64)))) as u64) >> 8) as u8) as i64), ((l.v220 as i64).wrapping_add(0_i64)));
            return Some(401);
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part10(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v209 = (((l.v130 as i64).wrapping_sub((l.v121 as i64))) as i32);
            let _ = ((l.n.wrapping_add(0_i64)), (8_i64.wrapping_mul(((l.v130 as i64).wrapping_sub((l.v121 as i64))))));
            l.v183 = (((l.v130 as i64).wrapping_sub((l.v121 as i64))) as u32);
            let _ = memmove(&[(0_i64.wrapping_add(((4_i64.wrapping_mul((l.v131 as i64))).wrapping_add(180_i64)))), (0_i64.wrapping_add(((4_i64.wrapping_mul((l.v121 as i64))).wrapping_add(180_i64)))), (0_i64.wrapping_add(0_i64))]);
            let _ = ((l.v112.wrapping_add(((4_i64.wrapping_mul(l.ptrb)).wrapping_add(180_i64)))), l.v213);
            l.v133 = (16_i64.wrapping_mul(l.ptrb));
            let _ = memmove(&[(0_i64.wrapping_add((16_i64.wrapping_mul((l.v131 as i64))))), (0_i64.wrapping_add((16_i64.wrapping_mul(l.ptrb)))), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(32_i64.wrapping_mul((l.v209 as i64)))]); 0_i64 })]);
            let _ = ((l.v112.wrapping_add(l.v133)), l.v223);
            let _ = (((l.v112.wrapping_add((l.v133.wrapping_add(7_i64)))).wrapping_add(1_i64)), _mm_loadu_si128(&[(l.v223.wrapping_add(15_i64))]));
            let _ = ((((((l.v112.wrapping_add((l.v133.wrapping_add(15_i64)))) as u64) >> 8) as u8) as i64), ((l.v220 as i64).wrapping_add(0_i64)));
            let _ = memmove(&[(0_i64.wrapping_add(((4_i64.wrapping_mul(l.ptrb)).wrapping_add(236_i64)))), (0_i64.wrapping_add(((4_i64.wrapping_mul((l.v131 as i64))).wrapping_add(228_i64)))), (0_i64.wrapping_add(0_i64))]);
            l.v132 = ((l.v183 as i64) as u32);
            l.v121 = (l.ptrb as u64);
            return Some(401);
        }
        401 => {
            l.a3 = ((l.v187 as i64) as u32);
            l.a2 = l.v193;
            l.v98 = ((l.v200 as i64) as i8);
            l.v135 = ((l.v130 as i64).wrapping_add(2_i64));
            let _ = ((l.v112.wrapping_add(((4_i64.wrapping_mul((l.v121 as i64))).wrapping_add(232_i64)))), ((l.v218 as i64).wrapping_add(0_i64)));
            let _ = ((l.v112.wrapping_add(225_i64)), ((l.v130 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v131 as i64) < ((l.v130 as i64).wrapping_add(2_i64))) { 402 } else { 413 });
        }
        402 => {
            l.v136 = (((((l.v130 as i64).wrapping_sub((l.v121 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v136 as i64) != 0_i64) { 403 } else { 408 });
        }
        403 => {
            l.j = 0_i64;
            return Some(404);
        }
        404 => {
            return Some(if (l.j != (l.v136 as i64)) { 405 } else { 407 });
        }
        405 => {
            l.v138 = (l.v112.wrapping_add(((4_i64.wrapping_mul((l.v121 as i64))).wrapping_add((232_i64.wrapping_add((4_i64.wrapping_mul(l.j))))))));
            let _ = ((l.v138.wrapping_add(352_i64)), l.v112);
            return Some(404);
        }
        406 => {
            let _ = ((l.v138.wrapping_add(448_i64)), ((l.v131 as i64).wrapping_add(0_i64)));
            return Some(404);
        }
        407 => {
            l.v131 = ((l.v131 as i64).wrapping_add(l.j) as u64);
            return Some(408);
        }
        408 => {
            return Some(if ((l.v132 as i64) >= 3_i64) { 409 } else { 412 });
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v139 = (l.v112.wrapping_add(((4_i64.wrapping_mul((l.v131 as i64))).wrapping_add(228_i64))));
            let _ = ((l.v139.wrapping_add(352_i64)), l.v112);
            let _ = ((l.v139.wrapping_add(448_i64)), (l.v131 as i64));
            l.v140 = (l.v112.wrapping_add(((4_i64.wrapping_mul((l.v131 as i64))).wrapping_add(232_i64))));
            let _ = ((l.v140.wrapping_add(352_i64)), l.v112);
            let _ = ((l.v140.wrapping_add(448_i64)), ((l.v131 as i64).wrapping_add(1_i64)));
            l.v141 = (l.v112.wrapping_add(((4_i64.wrapping_mul((l.v131 as i64))).wrapping_add(236_i64))));
            let _ = ((l.v141.wrapping_add(352_i64)), l.v112);
            let _ = ((l.v141.wrapping_add(448_i64)), ((l.v131 as i64).wrapping_add(2_i64)));
            l.v142 = (l.v112.wrapping_add(((4_i64.wrapping_mul((l.v131 as i64))).wrapping_add(240_i64))));
            let _ = ((l.v142.wrapping_add(352_i64)), l.v112);
            let _ = ((l.v142.wrapping_add(448_i64)), ((l.v131 as i64).wrapping_add(3_i64)));
            l.v131 = ((l.v131 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v131 as i64) != l.v135) { 410 } else { 411 });
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(413);
        }
        413 => {
            let _ = ((l.v227.wrapping_add(15_i64)), (l.v224.wrapping_add(15_i64)));
            let _ = (l.v227, _mm_load_si128(&[l.v224]));
            return Some(if ((l.v200 as i64) == 2_i64) { 414 } else { 416 });
        }
        414 => {
            return Some(436);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v104 = (l.v217.wrapping_add(1_i64));
            let _ = ((l.v223.wrapping_add(15_i64)), (l.v227.wrapping_add(15_i64)));
            let _ = (l.v223, _mm_load_si128(&[l.v227]));
            l.v103 = (l.i.wrapping_add(352_i64));
            l.v105 = l.v92;
            l.v143 = l.v206;
            l.v106 = l.v206;
            l.v107 = ((l.v200 as i64) as i8);
            l.v5 = l.v219;
            return Some(if (l.v103 == 0_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(352);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(362);
        }
        420 => {
            l.v148 = (((l.v109 as i64).wrapping_add(1_i64)) as i16);
            l.v149 = (l.v108.wrapping_add(1_i64));
            return Some(if (l.v108 >= (l.v109 as i64)) { 421 } else { 422 });
        }
        421 => {
            let _ = ((l.v103.wrapping_add(((8_i64.wrapping_mul(l.v108)).wrapping_add(360_i64)))), l.v106);
            l.v154 = (32_i64.wrapping_mul(l.v108));
            let _ = ((l.i.wrapping_add((l.v154.wrapping_add(15_i64)))), (l.v223.wrapping_add(15_i64)));
            let _ = ((l.i.wrapping_add(l.v154)), _mm_load_si128(&[l.v223]));
            let _ = ((l.i.wrapping_add((l.v154.wrapping_add(31_i64)))), (l.v107 as i64));
            return Some(423);
        }
        422 => {
            l.v184 = (((l.v109 as i64).wrapping_add(1_i64)) as i16);
            l.ptrd = ((8_i64.wrapping_mul(l.v149)) as u64);
            l.v150 = (((l.v109 as i64).wrapping_sub(l.v108)) as u64);
            l.v210 = ((8_i64.wrapping_mul(((l.v109 as i64).wrapping_sub(l.v108)))) as u64);
            let _ = memmove(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.ptrd as i64).wrapping_add((l.v103.wrapping_add(360_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v103.wrapping_add(((8_i64.wrapping_mul(l.v108)).wrapping_add(360_i64))))]); 0_i64 }), 0_i64]);
            l.v151 = (8_i64.wrapping_mul(l.v108));
            let _ = ((l.i.wrapping_add((l.v151.wrapping_add(360_i64)))), l.v213);
            l.v152 = (32_i64.wrapping_mul(l.v108));
            let _ = memmove(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add((32_i64.wrapping_mul(l.v149))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add(l.v152))]); 0_i64 }), (0_i64.wrapping_mul((l.v150 as i64)))]);
            let _ = ((l.i.wrapping_add(l.v152)), l.v223);
            let _ = ((l.i.wrapping_add((l.v152.wrapping_add(15_i64)))), _mm_loadu_si128(&[(l.v223.wrapping_add(15_i64))]));
            let _ = ((l.i.wrapping_add((l.v152.wrapping_add(31_i64)))), ((l.v220 as i64).wrapping_add(0_i64)));
            l.v153 = (l.i.wrapping_add((l.v151.wrapping_add(472_i64))));
            l.a3 = ((l.v187 as i64) as u32);
            let _ = memmove(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.i.wrapping_add(((l.ptrd as i64).wrapping_add(456_i64))))]); 0_i64 }), 0_i64]);
            l.v148 = ((l.v184 as i64) as i16);
            l.v109 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v105 = ((l.v218 as i64).wrapping_add(0_i64));
            l.a2 = l.v193;
            return Some(423);
        }
        423 => {
            l.v155 = (((l.v109 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.i.wrapping_add(((8_i64.wrapping_mul(l.v108)).wrapping_add(464_i64)))), l.v105);
            let _ = ((l.i.wrapping_add(450_i64)), (l.v148 as i64));
            return Some(if (l.v149 < ((l.v109 as i64).wrapping_add(2_i64))) { 424 } else { 435 });
        }
        424 => {
            l.v156 = ((((l.v109 as i64).wrapping_sub(l.v108)).wrapping_add(1_i64)) as i8);
            l.v157 = (((l.v109 as i64).wrapping_sub(l.v108)) as u32);
            l.v158 = (((l.v156 as i64) & 3_i64) as i32);
            return Some(if ((l.v158 as i64) != 0_i64) { 425 } else { 430 });
        }
        425 => {
            l.k = 0_i64;
            return Some(426);
        }
        426 => {
            return Some(if (l.k != (l.v158 as i64)) { 427 } else { 429 });
        }
        427 => {
            l.v160 = (l.i.wrapping_add(((8_i64.wrapping_mul(l.v108)).wrapping_add((464_i64.wrapping_add((8_i64.wrapping_mul(l.k))))))));
            let _ = ((l.v160.wrapping_add(352_i64)), l.i);
            return Some(426);
        }
        428 => {
            let _ = ((l.v160.wrapping_add(448_i64)), (0_i64.wrapping_add(l.v149)));
            return Some(426);
        }
        429 => {
            l.v149 = (l.v149 as i64).wrapping_add(l.k);
            return Some(430);
        }
        430 => {
            return Some(if ((l.v157 as i64) >= 3_i64) { 431 } else { 434 });
        }
        431 => {
            return Some(432);
        }
        432 => {
            l.v161 = (l.i.wrapping_add(((8_i64.wrapping_mul(l.v149)).wrapping_add(456_i64))));
            let _ = ((l.v161.wrapping_add(352_i64)), l.i);
            let _ = ((l.v161.wrapping_add(448_i64)), l.v149);
            l.v162 = (l.i.wrapping_add(((8_i64.wrapping_mul(l.v149)).wrapping_add(464_i64))));
            let _ = ((l.v162.wrapping_add(352_i64)), l.i);
            let _ = ((l.v162.wrapping_add(448_i64)), (l.v149.wrapping_add(1_i64)));
            l.v163 = (l.i.wrapping_add(((8_i64.wrapping_mul(l.v149)).wrapping_add(472_i64))));
            let _ = ((l.v163.wrapping_add(352_i64)), l.i);
            let _ = ((l.v163.wrapping_add(448_i64)), (l.v149.wrapping_add(2_i64)));
            l.v164 = (l.i.wrapping_add(((8_i64.wrapping_mul(l.v149)).wrapping_add(480_i64))));
            let _ = ((l.v164.wrapping_add(352_i64)), l.i);
            let _ = ((l.v164.wrapping_add(448_i64)), (l.v149.wrapping_add(3_i64)));
            l.v149 = (l.v149 as i64).wrapping_add(4_i64);
            return Some(if (l.v149 != (l.v155 as i64)) { 432 } else { 433 });
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(436);
        }
        436 => {
            l.v5 = l.v219;
            return Some(437);
        }
        437 => {
            let _ = (0_i64.wrapping_add(39_i64));
            l.v85 = (l.v5.wrapping_add(27_i64));
            return Some(if (l.v85 == (l.v5.wrapping_add(25_i64))) { 438 } else { 440 });
        }
        438 => {
            return Some(439);
        }
        439 => {
            let _ = sub_1a3f20(&[(0_i64.wrapping_add(25_i64))]);
            l.a2 = l.v193;
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0xa7ca00 | source=crates/kr-entity/src/sys.rs:1318 | blocks=440..442
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a7ca00_part11(l: &mut LocalsA7CA00, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            l.v86 = (l.v5.wrapping_add(26_i64));
            l.v87 = (48_i64.wrapping_mul(l.v85));
            let _ = ((l.v86.wrapping_add(l.v87)), -9223372036854775805_i64);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(8_i64)))), l.a2);
            let _ = ((l.v86.wrapping_add((l.v87.wrapping_add(16_i64)))), (l.a3 as i64));
            let _ = ((l.v5.wrapping_add(27_i64)), (l.v85.wrapping_add(1_i64)));
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa7ca00 | size=6941B | source=crates/kr-entity/src/sys.rs:1318
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:1318 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a7ca00(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: i64, mut a5: i64) {
    let mut l = LocalsA7CA00 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        n: 0_i64,
        ptr: 0_i8,
        ptra: 0_i64,
        ptrb: 0_i64,
        ptrc: 0_i64,
        ptrd: 0_u64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i8,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_i8,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i128,
        v117: 0_u64,
        v118: 0_i32,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_u64,
        v122: 0_i8,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i16,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_u64,
        v132: 0_u32,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i32,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i8,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i16,
        v149: 0_i64,
        v15: 0_i8,
        v150: 0_u64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_u64,
        v156: 0_i8,
        v157: 0_u32,
        v158: 0_i32,
        v16: false,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i64,
        v168: 0_u64,
        v169: 0_u64,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_u64,
        v177: 0_i128,
        v178: 0_i128,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i8,
        v181: 0_i8,
        v182: 0_i64,
        v183: 0_u32,
        v184: 0_i16,
        v185: 0_u32,
        v186: 0_u32,
        v187: 0_u32,
        v19: 0_i64,
        v193: 0_i64,
        v194: 0_u32,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_u64,
        v198: 0_i64,
        v199: 0_i8,
        v20: 0_i64,
        v200: 0_i8,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i8,
        v208: 0_i8,
        v209: 0_i32,
        v21: 0_i64,
        v210: 0_u64,
        v211: 0_i64,
        v212: 0_i8,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i8,
        v216: 0_u16,
        v217: 0_i64,
        v218: 0_i128,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i128,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v23: 0_i128,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_u64,
        v29: 0_i128,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i32,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_i8,
        v44: 0_u64,
        v45: 0_u64,
        v46: 0_i8,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i8,
        v53: 0_u32,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i8,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i8,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i8,
        v64: 0_i64,
        v65: 0_i8,
        v66: 0_u64,
        v67: 0_u64,
        v68: 0_u64,
        v69: 0_i64,
        v70: 0_u64,
        v71: 0_u64,
        v72: 0_u64,
        v73: 0_u64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v79: 0_i64,
        v80: 0_u64,
        v81: 0_i64,
        v82: 0_u64,
        v83: 0_i8,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_u64,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_i128,
        v97: 0_i64,
        v98: 0_i8,
        v99: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a7ca00_part0(&mut l, _pc),
            1 => sub_a7ca00_part1(&mut l, _pc),
            2 => sub_a7ca00_part2(&mut l, _pc),
            3 => sub_a7ca00_part3(&mut l, _pc),
            4 => sub_a7ca00_part4(&mut l, _pc),
            5 => sub_a7ca00_part5(&mut l, _pc),
            6 => sub_a7ca00_part6(&mut l, _pc),
            7 => sub_a7ca00_part7(&mut l, _pc),
            8 => sub_a7ca00_part8(&mut l, _pc),
            9 => sub_a7ca00_part9(&mut l, _pc),
            10 => sub_a7ca00_part10(&mut l, _pc),
            11 => sub_a7ca00_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=304 | chunks=8
#[allow(dead_code)]
struct Locals1063020 {
    a1: i64,
    a10: f64,
    a11: f64,
    a2: i64,
    a3: u32,
    a4: u32,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: i128,
    a9: i128,
    ptr: i64,
    src: i8,
    srca: u8,
    srcb: i8,
    srcc: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: f64,
    v104: f64,
    v105: f64,
    v106: f64,
    v107: f64,
    v108: f64,
    v109: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: f64,
    v116: f64,
    v117: i128,
    v118: i128,
    v119: i8,
    v12: f64,
    v120: u64,
    v121: i128,
    v122: i64,
    v123: u64,
    v124: f64,
    v125: i128,
    v126: i128,
    v127: f64,
    v128: i128,
    v129: f64,
    v130: f64,
    v131: i128,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: f64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: bool,
    v14: f64,
    v140: i32,
    v141: u64,
    v142: i128,
    v143: i128,
    v144: f64,
    v145: i64,
    v146: f64,
    v147: f64,
    v148: i8,
    v149: f64,
    v15: f64,
    v150: u64,
    v151: i128,
    v152: i64,
    v153: u64,
    v154: f64,
    v155: i128,
    v156: i128,
    v157: f64,
    v158: i128,
    v159: f64,
    v16: i128,
    v160: f64,
    v161: i128,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: f64,
    v166: i8,
    v167: f64,
    v168: f64,
    v169: f64,
    v17: f64,
    v170: f64,
    v171: f64,
    v172: f64,
    v173: i128,
    v174: u64,
    v175: f64,
    v176: f64,
    v177: i64,
    v178: i64,
    v179: f64,
    v18: i128,
    v180: i64,
    v181: f64,
    v182: f64,
    v183: f64,
    v184: f64,
    v185: f64,
    v186: f64,
    v187: f64,
    v188: f64,
    v189: i64,
    v19: i128,
    v190: f64,
    v191: i64,
    v192: u32,
    v193: u32,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: f64,
    v199: f64,
    v20: i64,
    v200: f64,
    v201: i32,
    v202: f64,
    v203: i64,
    v204: f64,
    v205: f64,
    v206: i64,
    v207: u32,
    v21: i64,
    v214: f64,
    v215: i64,
    v216: f64,
    v217: f64,
    v218: f64,
    v219: i64,
    v220: f64,
    v221: f64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: f64,
    v227: i64,
    v228: i128,
    v229: f64,
    v23: u32,
    v230: i128,
    v231: f64,
    v232: f64,
    v233: i64,
    v234: i64,
    v235: i128,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: f64,
    v24: u64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i128,
    v245: i64,
    v246: u64,
    v247: i64,
    v248: u64,
    v249: f64,
    v25: i64,
    v250: f64,
    v251: f64,
    v252: f64,
    v253: f64,
    v254: i64,
    v255: i64,
    v256: f64,
    v257: f64,
    v258: f64,
    v259: i128,
    v26: i64,
    v260: i128,
    v261: i128,
    v262: i128,
    v263: i128,
    v264: i128,
    v265: i128,
    v266: i64,
    v267: f64,
    v268: i128,
    v269: f64,
    v27: u64,
    v28: i128,
    v29: f64,
    v30: f64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i128,
    v35: f64,
    v36: i128,
    v37: u32,
    v38: f64,
    v40: u32,
    v41: i64,
    v42: i64,
    v43: f64,
    v44: f64,
    v45: f64,
    v46: f64,
    v47: f64,
    v48: f64,
    v49: f64,
    v50: f64,
    v51: f64,
    v52: f64,
    v53: f64,
    v54: f64,
    v55: f64,
    v56: i8,
    v57: i64,
    v58: bool,
    v59: i128,
    v60: i128,
    v61: f64,
    v62: i128,
    v63: f64,
    v64: i128,
    v65: i128,
    v67: i64,
    v68: u64,
    v69: u64,
    v70: bool,
    v71: i128,
    v72: u64,
    v73: i64,
    v74: u64,
    v75: u64,
    v76: i64,
    v77: i64,
    v78: u64,
    v79: u64,
    v80: i64,
    v81: u64,
    v82: u64,
    v83: u64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i128,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: f64,
    v94: f64,
    v95: i128,
    v96: i128,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/8 | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1063020_part0(l: &mut Locals1063020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_10734b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a93240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v22 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v39 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64, 0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64, 0_i64, 0_i64, 0_i64]); 0_i64 });
            l.v12 = (((((l.a9 as i64).wrapping_add(0_i64)).wrapping_mul(((l.a9 as i64).wrapping_add(0_i64)))).wrapping_add((((l.a8 as i64).wrapping_add(0_i64)).wrapping_mul(((l.a8 as i64).wrapping_add(0_i64)))))) as f64);
            l.v14 = ((((l.a10 as i64).wrapping_mul((l.a10 as i64))).wrapping_add((l.v12 as i64))) as f64);
            return Some(if ((l.v14 as i64) == ((0.0_f64).to_bits() as i64)) { 1 } else { 3 });
        }
        1 => {
            l._ret = sub_10734b0(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v12 = (fmax(&[((0.0_f64).to_bits() as i64), (l.a11 as i64)]) as f64);
            l.v15 = (fmin(&[((5000.0_f64).to_bits() as i64), (l.v12 as i64)]) as f64);
            return Some(if ((l.v15 as i64) == ((0.0_f64).to_bits() as i64)) { 4 } else { 6 });
        }
        4 => {
            l._ret = sub_10734b0(&[l.a1, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v233 = l.a1;
            l.v16 = (0_i64 as i128);
            let _ = (((l.v16 as i64).wrapping_add(0_i64)), sqrt(&[(l.v14 as i64)]));
            l.v17 = (({ let _d = ((l.v16 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.a10 as i64).wrapping_div(_d) } }) as f64);
            l.v18 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(l.a8 as i64), (l.a9 as i64)]), _mm_unpacklo_pd(&[(l.v16 as i64), (l.v16 as i64)])]) as i128);
            l.v19 = (_mm_unpackhi_pd(&[(l.v18 as i64), (l.v18 as i64)]) as i128);
            l.v20 = (l.a2.wrapping_add(5032_i64));
            l.v234 = l.a2;
            l.v21 = (l.a2.wrapping_add(5040_i64));
            l.v243 = ((l.v18 as i64) as i128);
            let _ = (((l.v18 as i64).wrapping_add(0_i64)), (((l.v18 as i64).wrapping_add(0_i64)).wrapping_mul((l.v15 as i64))));
            l.v261 = ((l.v18 as i64) as i128);
            l.v265 = ((l.v19 as i64) as i128);
            let _ = (((l.v19 as i64).wrapping_add(0_i64)), (((l.v19 as i64).wrapping_add(0_i64)).wrapping_mul((l.v15 as i64))));
            l.v260 = ((l.v19 as i64) as i128);
            l.v226 = ((l.v17 as i64) as f64);
            l.v239 = (((l.v17 as i64).wrapping_mul((l.v15 as i64))) as f64);
            let _ = ((l.v215.wrapping_add(0_i64)), ((l.v18 as i64).wrapping_add(0_i64)));
            let _ = ((l.v215.wrapping_add(1_i64)), ((l.v19 as i64).wrapping_add(0_i64)));
            let _ = ((l.v215.wrapping_add(2_i64)), ((l.v17 as i64).wrapping_mul((l.v15 as i64))));
            let _ = (0_i64, (l.v21.wrapping_add(288_i64)));
            let _ = ((l.v219.wrapping_add(0_i64)), (l.a5 as i64));
            let _ = ((l.v219.wrapping_add(1_i64)), (l.a6 as i64));
            l.v220 = ((l.a7 as i64) as f64);
            let _ = ((l.v197.wrapping_add(16_i64)), (l.a7 as i64));
            let _ = ((l.v197.wrapping_add(8_i64)), (l.a6 as i64));
            let _ = (l.v197, (l.a5 as i64));
            l.v202 = ((l.v15 as i64) as f64);
            let _ = v22(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.src = (0_i64 as i8);
            l.v23 = (0_i64 as u32);
            l.v31 = l.v197;
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v33 = (l.v197.wrapping_add(16_i64));
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), (l.v239 as i64));
            l.v35 = (((l.v260 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), ((l.v261 as i64).wrapping_add(0_i64)));
            l.v37 = ((l.v23 as i64) as u32);
            l.v238 = l.v21;
            return Some(if ((l.v23 as i64) != 0_i64) { 7 } else { 84 });
        }
        7 => {
            l.v205 = ((l.v197.wrapping_add(((l.v261 as i64).wrapping_add(0_i64)))) as f64);
            l.v216 = (((l.v197.wrapping_add(8_i64)).wrapping_add(((l.v260 as i64).wrapping_add(0_i64)))) as f64);
            l.v38 = (((l.v197.wrapping_add(16_i64)).wrapping_add((l.v239 as i64))) as f64);
            l.v232 = (((l.v197.wrapping_add(16_i64)).wrapping_add((l.v239 as i64))) as f64);
            let _ = (0_i64, (l.v21.wrapping_add(32_i64)));
            l.v201 = (2_i64 as i32);
            l.v40 = (0_i64 as u32);
            l.v204 = ((l.v202 as i64) as f64);
            return Some(8);
        }
        8 => {
            return Some(if ((l.src as i64) != 0_i64) { 9 } else { 21 });
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(if true { 11 } else { 20 });
        }
        11 => {
            l.v41 = v39(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(if (l.v41 != 0_i64) { 12 } else { 16 });
        }
        12 => {
            l.v42 = l.v41;
            return Some(if (((l.v41.wrapping_add(312_i64)) == 1_i64) && (((l.v41.wrapping_add(351_i64)) == 0_i64) && ((l.v41.wrapping_add(354_i64)) != 1_i64))) { 13 } else { 15 });
        }
        13 => {
            return Some(20);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if (0_i64 >= (l.v37 as i64)) { 17 } else { 19 });
        }
        17 => {
            return Some(30);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(10);
        }
        20 => {
            return Some(34);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if true { 23 } else { 33 });
        }
        23 => {
            l.v41 = v39(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(if (l.v41 != 0_i64) { 24 } else { 28 });
        }
        24 => {
            l.v42 = l.v41;
            return Some(if (((l.v41.wrapping_add(312_i64)) == 1_i64) && ((l.v41.wrapping_add(351_i64)) == 0_i64)) { 25 } else { 27 });
        }
        25 => {
            return Some(33);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(if (0_i64 >= (l.v37 as i64)) { 29 } else { 32 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v33 = (l.v197.wrapping_add(16_i64));
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v31 = l.v197;
            l.v50 = ((l.v202 as i64) as f64);
            return Some(78);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(22);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v40 = (l.v40 as i64).wrapping_add(1_i64) as u32;
            l.v33 = (l.v197.wrapping_add(16_i64));
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v31 = l.v197;
            return Some(if ((l.v42.wrapping_add(48_i64)) != 0_i64) { 35 } else { 42 });
        }
        35 => {
            l.v43 = ((l.v42.wrapping_add(112_i64)) as f64);
            l.v44 = ((l.v42.wrapping_add(120_i64)) as f64);
            l.v45 = ((l.v42.wrapping_add(128_i64)) as f64);
            l.v46 = ((l.v42.wrapping_add(136_i64)) as f64);
            l.v47 = ((l.v42.wrapping_add(152_i64)) as f64);
            l.v48 = ((l.v42.wrapping_add(144_i64)) as f64);
            l.v49 = ((l.v42.wrapping_add(168_i64)) as f64);
            let _ = qmemcpy(&[l.v215, l.v197, 0_i64]);
            let _ = ((l.v219.wrapping_add(0_i64)), (l.v205 as i64));
            let _ = ((l.v219.wrapping_add(1_i64)), (l.v216 as i64));
            l.v220 = ((l.v232 as i64) as f64);
            return Some(if ((sub_a93240(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) & 1_i64) != 0_i64) { 36 } else { 40 });
        }
        36 => {
            l.v50 = ((l.v202 as i64) as f64);
            l.v38 = (((l.v38 as i64).wrapping_mul((l.v202 as i64))) as f64);
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v36 as i64).wrapping_add(1_i64)), ((1.0_f64).to_bits() as i64));
            l.v35 = (((0.0_f64).to_bits() as i64) as f64);
            l.v33 = (l.v197.wrapping_add(16_i64));
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v31 = l.v197;
            return Some(37);
        }
        37 => {
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), (l.v204 as i64));
            return Some(if ((l.v204 as i64) > (l.v38 as i64)) { 38 } else { 39 });
        }
        38 => {
            l.v217 = ((l.v42.wrapping_add(104_i64)) as f64);
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), (l.v42.wrapping_add(308_i64)));
            l.v218 = (((l.v34 as i64).wrapping_add(0_i64)) as f64);
            l.v201 = (0_i64 as i32);
            l.v204 = ((l.v38 as i64) as f64);
            l.v214 = ((l.v35 as i64) as f64);
            l.v235 = ((l.v36 as i64) as i128);
            return Some(39);
        }
        39 => {
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1063020_part1(l: &mut Locals1063020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v33 = (l.v197.wrapping_add(16_i64));
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v31 = l.v197;
            l.v50 = ((l.v202 as i64) as f64);
            return Some(41);
        }
        41 => {
            return Some(75);
        }
        42 => {
            l.v51 = ((l.v42.wrapping_add(136_i64)) as f64);
            l.v52 = ((l.v42.wrapping_add(112_i64)) as f64);
            l.v53 = ((l.v42.wrapping_add(120_i64)) as f64);
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v52 as i64).wrapping_sub((l.v51 as i64))));
            let _ = (((l.v28 as i64).wrapping_add(0_i64)), (l.v42.wrapping_add(152_i64)));
            l.v54 = ((l.v42.wrapping_add(128_i64)) as f64);
            l.v55 = ((l.v42.wrapping_add(144_i64)) as f64);
            let _ = (((l.v228 as i64).wrapping_add(0_i64)), ((l.v52 as i64).wrapping_sub((l.v51 as i64))));
            let _ = (((l.v228 as i64).wrapping_add(1_i64)), ((l.v53 as i64).wrapping_sub(((l.v28 as i64).wrapping_add(0_i64)))));
            l.v229 = (((l.v54 as i64).wrapping_sub((l.v55 as i64))) as f64);
            l.v35 = (((l.v53 as i64).wrapping_add(((l.v28 as i64).wrapping_add(0_i64)))) as f64);
            let _ = (((l.v230 as i64).wrapping_add(0_i64)), ((l.v52 as i64).wrapping_add((l.v51 as i64))));
            let _ = (((l.v230 as i64).wrapping_add(1_i64)), (l.v35 as i64));
            l.v231 = (((l.v54 as i64).wrapping_add((l.v55 as i64))) as f64);
            let _ = qmemcpy(&[l.v227, l.v197, 0_i64]);
            let _ = (l.v215, (l.v243 as i64));
            let _ = ((l.v215.wrapping_add(2_i64)), (l.v226 as i64));
            l.v56 = (0_i64 as i8);
            l.v38 = ((0_i64.wrapping_neg()) as f64);
            l.v24 = (0_i64 as u64);
            l.v36 = (0_i64 as i128);
            l.v50 = ((l.v202 as i64) as f64);
            l.v29 = (0_i64 as f64);
            l.v30 = (((0.000000001_f64).to_bits() as i64) as f64);
            return Some(43);
        }
        43 => {
            return Some(if (2_i64 != 0_i64) { 44 } else { 74 });
        }
        44 => {
            l.v57 = 3_i64;
            return Some(if ((l.v24 as i64) >= 4_i64) { 45 } else { 46 });
        }
        45 => {
            l.v57 = (l.v24 as i64);
            return Some(46);
        }
        46 => {
            l.v25 = (l.v24 as i64);
            return Some(47);
        }
        47 => {
            return Some(if true { 48 } else { 67 });
        }
        48 => {
            return Some(if (l.v57 == l.v25) { 49 } else { 57 });
        }
        49 => {
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v38 as i64) < ((0.0_f64).to_bits() as i64)) { 50 } else { 52 });
        }
        50 => {
            return Some(76);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v36 = (0_i64 as i128);
            let _ = (l.v219, 0_i64);
            l.v220 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v56 as i64) & 1_i64) != 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = ((l.v219.wrapping_add(l.v41)), (0_i64.wrapping_add((if ((l.v215.wrapping_add(l.v41)) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))));
            l.v36 = (l.v219 as i128);
            l.v35 = ((l.v220 as i64) as f64);
            return Some(55);
        }
        54 => {
            l.v35 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(55);
        }
        55 => {
            return Some(37);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v24 = ((l.v25.wrapping_add(1_i64)) as u64);
            return Some(if (fabs(&[(l.v215.wrapping_add(l.v25))]) >= ((0.000000001_f64).to_bits() as i64)) { 58 } else { 60 });
        }
        58 => {
            return Some(67);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v35 = ((l.v227.wrapping_add(l.v25)) as f64);
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v228 as i64).wrapping_add(l.v25)));
            return Some(if (((l.v34 as i64).wrapping_add(0_i64)) <= (l.v35 as i64)) { 61 } else { 65 });
        }
        61 => {
            l.v58 = ((if ((l.v35 as i64) <= ((l.v230 as i64).wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v58 as i64) != 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(47);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(76);
        }
        66 => {
            return Some(47);
        }
        67 => {
            let _ = (((l.v59 as i64).wrapping_add(0_i64)), ((l.v228 as i64).wrapping_add(l.v25)));
            let _ = (((l.v59 as i64).wrapping_add(1_i64)), ((l.v230 as i64).wrapping_add(l.v25)));
            l.v60 = (_mm_div_pd(&[_mm_sub_pd(&[(l.v59 as i64), _mm_unpacklo_pd(&[(l.v227.wrapping_add(l.v25)), (l.v227.wrapping_add(l.v25))])]), _mm_unpacklo_pd(&[(l.v215.wrapping_add(l.v25)), (l.v215.wrapping_add(l.v25))])]) as i128);
            l.v61 = ((_mm_unpackhi_pd(&[(l.v60 as i64), (l.v60 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v62 as i64).wrapping_add(1_i64)), ((l.v60 as i64).wrapping_add(1_i64)));
            let _ = (((l.v62 as i64).wrapping_add(0_i64)), fmax(&[((l.v60 as i64).wrapping_add(0_i64)), (l.v61 as i64)]));
            l.v63 = (fmin(&[(l.v61 as i64), ((l.v60 as i64).wrapping_add(0_i64))]) as f64);
            return Some(if ((l.v63 as i64) > (l.v38 as i64)) { 68 } else { 69 });
        }
        68 => {
            l.v41 = l.v25;
            return Some(69);
        }
        69 => {
            l.v56 = (((l.v56 as i64) | (if ((l.v63 as i64) > (l.v38 as i64)) { 1_i64 } else { 0_i64 })) as i8);
            l.v35 = (fmax(&[(l.v63 as i64), (l.v38 as i64)]) as f64);
            let _ = (((l.v64 as i64).wrapping_add(1_i64)), ((l.v36 as i64).wrapping_add(1_i64)));
            let _ = (((l.v64 as i64).wrapping_add(0_i64)), fmin(&[((l.v36 as i64).wrapping_add(0_i64)), ((l.v62 as i64).wrapping_add(0_i64))]));
            l.v65 = (_mm_cmpunord_sd(&[(l.v62 as i64), (l.v62 as i64)]) as i128);
            l.v34 = (_mm_andn_pd(&[(l.v65 as i64), (l.v64 as i64)]) as i128);
            l.v28 = (_mm_or_pd(&[_mm_and_pd(&[(l.v65 as i64), (l.v36 as i64)]), (l.v34 as i64)]) as i128);
            l.v38 = ((l.v35 as i64) as f64);
            l.v36 = ((l.v28 as i64) as i128);
            return Some(if ((l.v35 as i64) <= ((l.v28 as i64).wrapping_add(0_i64))) { 70 } else { 72 });
        }
        70 => {
            return Some(43);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(74);
        }
        73 => {
            return Some(43);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(if ((l.v40 as i64) < (l.v37 as i64)) { 8 } else { 77 });
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(if ((l.v266.wrapping_add(0_i64)) != 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(88);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1063020_part2(l: &mut Locals1063020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v67 = l.v234;
            return Some(91);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v201 = (2_i64 as i32);
            l.v50 = ((l.v202 as i64) as f64);
            l.v204 = ((l.v202 as i64) as f64);
            return Some(if ((l.v266.wrapping_add(0_i64)) == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(82);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v50 = (((l.v50 as i64).wrapping_mul((l.v267 as i64))) as f64);
            l.v67 = l.v234;
            return Some(if ((l.v204 as i64) > (l.v50 as i64)) { 89 } else { 90 });
        }
        89 => {
            l.v214 = ((l.v269 as i64) as f64);
            l.v201 = (0_i64 as i32);
            l.v218 = (((0.0_f64).to_bits() as i64) as f64);
            l.v217 = (((-1.0_f64).to_bits() as i64) as f64);
            l.v235 = ((l.v268 as i64) as i128);
            l.v204 = ((l.v50 as i64) as f64);
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v240 = 0_i64;
            l.v241 = 0_i64;
            l.v242 = 0_i64;
            l.v68 = ((l.v67.wrapping_add(1032_i64)) as u64);
            l.v69 = ((l.v68 as i64) as u64);
            l.v70 = ((if ((l.v68 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v68 as i64) != 0_i64) { 92 } else { 93 });
        }
        92 => {
            l.v69 = ((l.v67.wrapping_add(1048_i64)) as u64);
            return Some(93);
        }
        93 => {
            l.v203 = l.v20;
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), (l.v67.wrapping_add(1464_i64)));
            l.v232 = (((l.v71 as i64).wrapping_add(0_i64)) as f64);
            l.v72 = ((l.v67.wrapping_add(1040_i64)) as u64);
            l.v73 = (l.v67.wrapping_add(768_i64));
            l.v74 = ((l.v67.wrapping_add(776_i64)) as u64);
            l.srca = ((l.v67.wrapping_add(1154_i64)) as u8);
            l.v206 = 8_i64;
            l.v75 = (0_i64 as u64);
            l.v76 = 0_i64;
            return Some(94);
        }
        94 => {
            l.v77 = l.v203;
            return Some(95);
        }
        95 => {
            return Some(if ((l.v69 as i64) != 0_i64) { 96 } else { 170 });
        }
        96 => {
            return Some(if (!((l.v70 as i64) != 0_i64)) { 97 } else { 98 });
        }
        97 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(98);
        }
        98 => {
            return Some(if ((l.v75 as i64) != 0_i64) { 99 } else { 104 });
        }
        99 => {
            return Some(if ((l.v72 as i64) < ((l.v75 as i64).wrapping_add(7182_i64))) { 100 } else { 102 });
        }
        100 => {
            return Some(124);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(128);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(if ((l.v72 as i64) == 0_i64) { 105 } else { 107 });
        }
        105 => {
            l.v75 = ((l.v68 as i64) as u64);
            return Some(122);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v75 = ((l.v68 as i64) as u64);
            return Some(if (((l.v72 as i64) & 7_i64) == 0_i64) { 108 } else { 116 });
        }
        108 => {
            l.v81 = ((l.v72 as i64) as u64);
            return Some(if ((l.v72 as i64) < 8_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(122);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v75 = ((((((((((l.v75 as i64).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v81 = ((l.v81 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v81 as i64) != 0_i64) { 112 } else { 114 });
        }
        114 => {
            return Some(122);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v80 = 0_i64;
            return Some(117);
        }
        117 => {
            l.v75 = (((l.v75 as i64).wrapping_add(7184_i64)) as u64);
            l.v80 = (l.v80 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v72 as i64) & 7_i64) != l.v80) { 117 } else { 118 });
        }
        118 => {
            l.v81 = (((l.v72 as i64).wrapping_sub(l.v80)) as u64);
            return Some(if ((l.v72 as i64) >= 8_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(113);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1063020_part3(l: &mut Locals1063020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a4d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a5080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a4140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a775e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v68 = (0_i64 as u64);
            l.v72 = (0_i64 as u64);
            return Some(if (((l.v75 as i64).wrapping_add(7182_i64)) != 0_i64) { 123 } else { 126 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v78 = ((l.v75 as i64) as u64);
            l.v79 = ((l.v72 as i64) as u64);
            return Some(132);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v78 = ((l.v75 as i64) as u64);
            return Some(if ((l.v75 as i64) == 0_i64) { 129 } else { 130 });
        }
        129 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(130);
        }
        130 => {
            l.v68 = (l.v68 as i64).wrapping_add(1_i64) as u64;
            l.v79 = (((l.v75 as i64).wrapping_add(7180_i64)) as u64);
            l.v75 = ((l.v75 as i64) as u64);
            return Some(if ((l.v79 as i64) >= ((l.v78 as i64).wrapping_add(7182_i64))) { 127 } else { 131 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(if ((l.v68 as i64) != 0_i64) { 133 } else { 148 });
        }
        133 => {
            l.v25 = ((l.v78 as i64).wrapping_add(((8_i64.wrapping_mul((l.v79 as i64))).wrapping_add(7192_i64))));
            return Some(if (((l.v68 as i64) & 7_i64) != 0_i64) { 134 } else { 142 });
        }
        134 => {
            l.v26 = 0_i64;
            return Some(135);
        }
        135 => {
            l.v75 = (l.v25 as u64);
            l.v25 = (l.v25.wrapping_add(7184_i64));
            l.v26 = (l.v26.wrapping_add(1_i64));
            return Some(if (((l.v68 as i64) & 7_i64) != l.v26) { 135 } else { 136 });
        }
        136 => {
            l.v82 = (((l.v68 as i64).wrapping_sub(l.v26)) as u64);
            return Some(if ((l.v68 as i64) >= 8_i64) { 137 } else { 141 });
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v75 = ((((((((l.v25.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v25 = ((l.v75 as i64).wrapping_add(7184_i64));
            l.v82 = ((l.v82 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v82 as i64) != 0_i64) { 138 } else { 140 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(146);
        }
        142 => {
            l.v82 = ((l.v68 as i64) as u64);
            return Some(if ((l.v68 as i64) >= 8_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(139);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v72 = (0_i64 as u64);
            return Some(149);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v72 = (((l.v79 as i64).wrapping_add(1_i64)) as u64);
            l.v75 = ((l.v78 as i64) as u64);
            return Some(149);
        }
        149 => {
            l.v69 = (l.v69 as i64).wrapping_sub(1_i64) as u64;
            l.v24 = ((648_i64.wrapping_mul((l.v79 as i64))) as u64);
            l.v70 = (1_i64 != 0_i64);
            l.v68 = (0_i64 as u64);
            return Some(if (((l.v78 as i64).wrapping_add(((l.v24 as i64).wrapping_add(648_i64)))) == 1_i64) { 150 } else { 169 });
        }
        150 => {
            l.v25 = ((l.v78 as i64).wrapping_add(((l.v24 as i64).wrapping_add(8_i64))));
            l.v83 = (((l.v78 as i64).wrapping_add(((l.v24 as i64).wrapping_add(496_i64)))) as u64);
            return Some(if ((l.v83 as i64) >= (l.v74 as i64)) { 151 } else { 152 });
        }
        151 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(152);
        }
        152 => {
            l.v24 = ((l.v73.wrapping_add(((200_i64.wrapping_mul((l.v83 as i64))).wrapping_add(192_i64)))) as u64);
            l.v68 = (0_i64 as u64);
            return Some(if ((l.v24 as i64) != 0_i64) { 153 } else { 167 });
        }
        153 => {
            l.v68 = (0_i64 as u64);
            return Some(if (((l.srca as i64) | (if ((l.v24 as i64) == 1_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 154 } else { 166 });
        }
        154 => {
            l.v84 = l.v76;
            l.v248 = ((l.v74 as i64) as u64);
            l.v225 = l.v73;
            l.v85 = (l.v73.wrapping_add((200_i64.wrapping_mul((l.v83 as i64)))));
            l.v237 = l.v25;
            let _ = sub_a775e0(&[0_i64, 0_i64, 0_i64]);
            l.v257 = ((l.v219.wrapping_add(1_i64)) as f64);
            l.v258 = ((l.v219.wrapping_add(0_i64)) as f64);
            l.v256 = ((l.v220 as i64) as f64);
            l.v216 = ((l.v221 as i64) as f64);
            l.v247 = l.v222;
            l.v86 = l.v223;
            l.v236 = l.v224;
            let _ = (((l.v87 as i64).wrapping_add(0_i64)), sub_13a4d40(&[0_i64]));
            l.v259 = ((l.v87 as i64) as i128);
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), sub_13a5080(&[0_i64, 0_i64, 0_i64, 0_i64]));
            l.v92 = (l.v85.wrapping_add(40_i64));
            l.ptr = l.v86;
            return Some(if (l.v92 != 0_i64) { 155 } else { 162 });
        }
        155 => {
            l.v93 = (((l.v71 as i64).wrapping_add(0_i64)) as f64);
            l.v24 = ((l.v85.wrapping_add(32_i64)) as u64);
            l.v25 = (408_i64.wrapping_mul(l.v92));
            l.v94 = (((l.v259 as i64).wrapping_add(0_i64)) as f64);
            l.v95 = (_mm_and_pd(&[(l.v259 as i64), 0_i64]) as i128);
            l.v96 = (_mm_and_pd(&[(l.v71 as i64), 0_i64]) as i128);
            l.v76 = l.v84;
            l.v97 = (56_i64.wrapping_mul(l.v84));
            l.v98 = (l.v86.wrapping_add(2_i64));
            l.v99 = 0_i64;
            l.v26 = 0_i64;
            l.v33 = (l.v197.wrapping_add(16_i64));
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v31 = l.v197;
            l.v73 = l.v225;
            l.v100 = l.v206;
            let _ = (((l.v28 as i64).wrapping_add(0_i64)), ((0.5_f64).to_bits() as i64));
            l.v101 = l.v237;
            l.v102 = l.v236;
            l.v264 = ((l.v71 as i64) as i128);
            l.v246 = ((l.v24 as i64) as u64);
            l.v245 = l.v25;
            l.v263 = ((l.v95 as i64) as i128);
            l.v262 = ((l.v96 as i64) as i128);
            return Some(156);
        }
        156 => {
            return Some(if (l.v102 == l.v26) { 157 } else { 158 });
        }
        157 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(158);
        }
        158 => {
            l.v207 = ((l.v101.wrapping_add(632_i64)) as u32);
            l.v104 = ((l.v98.wrapping_sub(2_i64)) as f64);
            l.v105 = (l.v98 as f64);
            l.v106 = (((l.v98.wrapping_sub(1_i64)).wrapping_add((l.v257 as i64))) as f64);
            l.v107 = ((((l.v24 as i64).wrapping_add((l.v99.wrapping_add(368_i64)))).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            l.v108 = (((l.v24 as i64).wrapping_add((l.v99.wrapping_add(360_i64)))) as f64);
            l.v216 = (((l.v24 as i64).wrapping_add((l.v99.wrapping_add(376_i64)))) as f64);
            return Some(if (l.v76 == l.v240) { 159 } else { 160 });
        }
        159 => {
            l.v255 = l.v76;
            l.v254 = l.v26;
            l.v253 = ((l.v105 as i64) as f64);
            l.v252 = ((l.v107 as i64) as f64);
            l.v251 = ((l.v106 as i64) as f64);
            l.v250 = ((l.v108 as i64) as f64);
            l.v249 = ((l.v104 as i64) as f64);
            let _ = sub_1a4140(&[0_i64, 0_i64, 0_i64]);
            l.v104 = ((l.v249 as i64) as f64);
            l.v108 = ((l.v250 as i64) as f64);
            l.v106 = ((l.v251 as i64) as f64);
            l.v107 = ((l.v252 as i64) as f64);
            l.v105 = ((l.v253 as i64) as f64);
            l.v26 = l.v254;
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), ((l.v262 as i64).wrapping_add(0_i64)));
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), ((l.v263 as i64).wrapping_add(0_i64)));
            l.v25 = l.v245;
            l.v24 = ((l.v246 as i64) as u64);
            l.v93 = (((l.v264 as i64).wrapping_add(0_i64)) as f64);
            l.v94 = (((l.v259 as i64).wrapping_add(0_i64)) as f64);
            l.v102 = l.v236;
            l.v101 = l.v237;
            let _ = (((l.v28 as i64).wrapping_add(0_i64)), ((0.5_f64).to_bits() as i64));
            l.v76 = l.v255;
            l.v73 = l.v225;
            l.v31 = l.v197;
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v33 = (l.v197.wrapping_add(16_i64));
            l.v100 = l.v241;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1063020_part4(l: &mut Locals1063020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), (((l.v94 as i64).wrapping_mul((l.v105 as i64))).wrapping_add((((l.v93 as i64).wrapping_mul((l.v104 as i64))).wrapping_add((l.v258 as i64))))));
            l.v103 = ((((l.v105 as i64).wrapping_mul((l.v93 as i64))).wrapping_add(((l.v256 as i64).wrapping_sub(((l.v104 as i64).wrapping_mul((l.v94 as i64))))))) as f64);
            l.v50 = (((l.v106 as i64).wrapping_add((l.v107 as i64))) as f64);
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), (((l.v96 as i64).wrapping_add(0_i64)).wrapping_mul((l.v108 as i64))));
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), (l.v107 as i64));
            l.v35 = ((((((l.v95 as i64).wrapping_add(0_i64)).wrapping_mul((l.v216 as i64))).wrapping_add((((l.v96 as i64).wrapping_add(0_i64)).wrapping_mul((l.v108 as i64))))).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            l.v30 = (((l.v108 as i64).wrapping_mul(((l.v95 as i64).wrapping_add(0_i64)))) as f64);
            l.v29 = (((((l.v216 as i64).wrapping_mul(((l.v96 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v108 as i64).wrapping_mul(((l.v95 as i64).wrapping_add(0_i64)))))).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            l.v27 = ((l.v207 as i64) as u64);
            let _ = ((l.v100.wrapping_add(l.v97)), (l.v207 as i64));
            let _ = ((l.v100.wrapping_add((l.v97.wrapping_add(4_i64)))), l.v26);
            let _ = ((l.v100.wrapping_add((l.v97.wrapping_add(8_i64)))), ((l.v34 as i64).wrapping_add(0_i64)));
            let _ = ((l.v100.wrapping_add((l.v97.wrapping_add(16_i64)))), (l.v50 as i64));
            let _ = ((l.v100.wrapping_add((l.v97.wrapping_add(24_i64)))), (l.v103 as i64));
            let _ = ((l.v100.wrapping_add((l.v97.wrapping_add(32_i64)))), (l.v35 as i64));
            let _ = ((l.v100.wrapping_add((l.v97.wrapping_add(40_i64)))), ((l.v71 as i64).wrapping_add(0_i64)));
            let _ = ((l.v100.wrapping_add((l.v97.wrapping_add(48_i64)))), (l.v29 as i64));
            l.v242 = 0_i64;
            l.v97 = (l.v97 as i64).wrapping_add(56_i64);
            l.v98 = (l.v98 as i64).wrapping_add(6_i64);
            l.v99 = (l.v99 as i64).wrapping_add(408_i64);
            l.v26 = (l.v26.wrapping_add(1_i64));
            return Some(if (l.v25 != l.v99) { 156 } else { 161 });
        }
        161 => {
            return Some(163);
        }
        162 => {
            l.v33 = (l.v197.wrapping_add(16_i64));
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v31 = l.v197;
            l.v73 = l.v225;
            l.v76 = l.v84;
            l.v100 = l.v206;
            return Some(163);
        }
        163 => {
            l.v206 = l.v100;
            l.v70 = (1_i64 != 0_i64);
            l.v68 = (0_i64 as u64);
            l.v74 = ((l.v248 as i64) as u64);
            return Some(if ((l.v247.wrapping_sub(1_i64)) <= -3_i64) { 164 } else { 165 });
        }
        164 => {
            l.v109 = l.v76;
            let _ = free(&[l.ptr]);
            l.v76 = l.v109;
            l.v73 = l.v225;
            l.v31 = l.v197;
            l.v32 = (l.v197.wrapping_add(8_i64));
            l.v33 = (l.v197.wrapping_add(16_i64));
            l.v68 = (0_i64 as u64);
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(94);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(95);
        }
        170 => {
            l.v110 = l.v240;
            l.v111 = l.v241;
            return Some(if (l.v76 != 0_i64) { 171 } else { 212 });
        }
        171 => {
            l.v112 = (l.v241.wrapping_add((56_i64.wrapping_mul(l.v76))));
            l.v113 = 0_i64;
            l.srcb = (0_i64 as i8);
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), (0_i64.wrapping_neg()));
            l.v35 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v24 = (0_i64 as u64);
            let _ = (((l.v28 as i64).wrapping_add(0_i64)), ((-1.0_f64).to_bits() as i64));
            l.v25 = 0_i64;
            l.v50 = (0_i64 as f64);
            l.v29 = (((0.000000001_f64).to_bits() as i64) as f64);
            l.v26 = l.v241;
            l.v114 = l.v238;
            return Some(172);
        }
        172 => {
            return Some(if true { 173 } else { 211 });
        }
        173 => {
            l.v73 = l.v26;
            l.v115 = ((l.v26.wrapping_add(3_i64)) as f64);
            l.v116 = ((l.v26.wrapping_add(6_i64)) as f64);
            l.v117 = ((l.v26.wrapping_add(2_i64)) as i128);
            l.v118 = ((l.v26.wrapping_add(2_i64)) as i128);
            l.v26 = (l.v26 as i64).wrapping_add(14_i64);
            l.v228 = (_mm_sub_pd(&[(l.v117 as i64), (l.v118 as i64)]) as i128);
            l.v229 = (((l.v115 as i64).wrapping_sub((l.v116 as i64))) as f64);
            l.v230 = (_mm_add_pd(&[(l.v117 as i64), (l.v118 as i64)]) as i128);
            l.v231 = (((l.v115 as i64).wrapping_add((l.v116 as i64))) as f64);
            let _ = ((l.v227.wrapping_add(0_i64)), l.v31);
            let _ = ((l.v227.wrapping_add(1_i64)), l.v32);
            let _ = ((l.v227.wrapping_add(2_i64)), l.v33);
            let _ = (l.v215, (l.v243 as i64));
            let _ = ((l.v215.wrapping_add(2_i64)), (l.v226 as i64));
            l.v119 = (0_i64 as i8);
            l.v30 = ((0_i64.wrapping_neg()) as f64);
            l.v120 = (0_i64 as u64);
            l.v121 = (0_i64 as i128);
            return Some(174);
        }
        174 => {
            l.v122 = 3_i64;
            return Some(if ((l.v120 as i64) >= 4_i64) { 175 } else { 176 });
        }
        175 => {
            l.v122 = (l.v120 as i64);
            return Some(176);
        }
        176 => {
            l.v123 = ((l.v120 as i64) as u64);
            return Some(177);
        }
        177 => {
            return Some(if (l.v122 != (l.v123 as i64)) { 178 } else { 193 });
        }
        178 => {
            l.v120 = (((l.v123 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (fabs(&[(l.v215.wrapping_add((l.v123 as i64)))]) >= ((0.000000001_f64).to_bits() as i64)) { 179 } else { 186 });
        }
        179 => {
            let _ = (((l.v125 as i64).wrapping_add(0_i64)), ((l.v228 as i64).wrapping_add((l.v123 as i64))));
            let _ = (((l.v125 as i64).wrapping_add(1_i64)), ((l.v230 as i64).wrapping_add((l.v123 as i64))));
            l.v126 = (_mm_div_pd(&[_mm_sub_pd(&[(l.v125 as i64), _mm_unpacklo_pd(&[(l.v227.wrapping_add((l.v123 as i64))), (l.v227.wrapping_add((l.v123 as i64)))])]), _mm_unpacklo_pd(&[(l.v215.wrapping_add((l.v123 as i64))), (l.v215.wrapping_add((l.v123 as i64)))])]) as i128);
            l.v127 = ((_mm_unpackhi_pd(&[(l.v126 as i64), (l.v126 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v128 as i64).wrapping_add(1_i64)), ((l.v126 as i64).wrapping_add(1_i64)));
            let _ = (((l.v128 as i64).wrapping_add(0_i64)), fmax(&[((l.v126 as i64).wrapping_add(0_i64)), (l.v127 as i64)]));
            l.v129 = (fmin(&[(l.v127 as i64), ((l.v126 as i64).wrapping_add(0_i64))]) as f64);
            return Some(if ((l.v129 as i64) > (l.v30 as i64)) { 180 } else { 181 });
        }
        180 => {
            l.v27 = ((l.v123 as i64) as u64);
            return Some(181);
        }
        181 => {
            l.v119 = (((l.v119 as i64) | (if ((l.v129 as i64) > (l.v30 as i64)) { 1_i64 } else { 0_i64 })) as i8);
            l.v130 = (fmax(&[(l.v129 as i64), (l.v30 as i64)]) as f64);
            let _ = (((l.v131 as i64).wrapping_add(1_i64)), ((l.v121 as i64).wrapping_add(1_i64)));
            let _ = (((l.v131 as i64).wrapping_add(0_i64)), fmin(&[((l.v121 as i64).wrapping_add(0_i64)), ((l.v128 as i64).wrapping_add(0_i64))]));
            l.v132 = (_mm_cmpunord_sd(&[(l.v128 as i64), (l.v128 as i64)]) as i128);
            l.v133 = (_mm_or_pd(&[_mm_and_pd(&[(l.v132 as i64), (l.v121 as i64)]), _mm_andn_pd(&[(l.v132 as i64), (l.v131 as i64)])]) as i128);
            l.v30 = ((l.v130 as i64) as f64);
            l.v121 = ((l.v133 as i64) as i128);
            return Some(if ((l.v130 as i64) > ((l.v133 as i64).wrapping_add(0_i64))) { 182 } else { 184 });
        }
        182 => {
            return Some(195);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(174);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v124 = ((l.v227.wrapping_add((l.v123 as i64))) as f64);
            return Some(if (((l.v228 as i64).wrapping_add((l.v123 as i64))) <= (l.v124 as i64)) { 187 } else { 191 });
        }
        187 => {
            l.v58 = ((if ((l.v124 as i64) <= ((l.v230 as i64).wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v58 as i64) != 0_i64) { 188 } else { 190 });
        }
        188 => {
            return Some(177);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(195);
        }
        192 => {
            return Some(177);
        }
        193 => {
            return Some(if ((l.v30 as i64) < ((0.0_f64).to_bits() as i64)) { 194 } else { 197 });
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v77 = l.v203;
            return Some(207);
        }
        196 => {
            return Some(197);
        }
        197 => {
            let _ = (l.v219, 0_i64);
            l.v220 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v119 as i64) & 1_i64) != 0_i64) { 198 } else { 202 });
        }
        198 => {
            let _ = ((l.v219.wrapping_add((l.v27 as i64))), (0_i64.wrapping_add((if ((l.v215.wrapping_add((l.v27 as i64))) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))));
            l.v134 = (l.v219 as i128);
            l.v135 = ((l.v220 as i64) as f64);
            l.v77 = l.v203;
            return Some(if ((l.v204 as i64) > (l.v30 as i64)) { 199 } else { 201 });
        }
        199 => {
            return Some(204);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1063020_part5(l: &mut Locals1063020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(206);
        }
        202 => {
            l.v134 = (0_i64 as i128);
            l.v135 = (((0.0_f64).to_bits() as i64) as f64);
            l.v77 = l.v203;
            return Some(if ((l.v204 as i64) > (l.v30 as i64)) { 203 } else { 205 });
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v201 = (0_i64 as i32);
            l.v218 = (((0.0_f64).to_bits() as i64) as f64);
            l.v27 = ((((((l.v27 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.srcb = (1_i64 as i8);
            l.v206 = (((((l.v206 as i64) >> 32) << 32) | ((l.v73 as u32) as i64)));
            l.v113 = 0_i64;
            l.v217 = (((-1.0_f64).to_bits() as i64) as f64);
            l.v204 = ((l.v30 as i64) as f64);
            l.v214 = ((l.v135 as i64) as f64);
            l.v235 = ((l.v134 as i64) as i128);
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(if (l.v26 == l.v112) { 208 } else { 210 });
        }
        208 => {
            return Some(213);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(172);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v113 = 0_i64;
            l.srcb = (0_i64 as i8);
            l.v114 = l.v238;
            return Some(213);
        }
        213 => {
            return Some(if (l.v110 != 0_i64) { 214 } else { 215 });
        }
        214 => {
            let _ = free(&[0_i64]);
            return Some(215);
        }
        215 => {
            l.v136 = l.v234;
            l.v137 = (l.v234.wrapping_add(4216_i64));
            return Some(if (l.v137 != 0_i64) { 216 } else { 266 });
        }
        216 => {
            l.v136 = (l.v234.wrapping_add(4208_i64));
            l.v138 = (l.v136.wrapping_add((4616_i64.wrapping_mul(l.v137))));
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), ((2.45_f64).to_bits() as i64));
            l.v35 = (((11.0_f64).to_bits() as i64) as f64);
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v28 as i64).wrapping_add(0_i64)), (0_i64.wrapping_neg()));
            l.v50 = (((0.0_f64).to_bits() as i64) as f64);
            l.v24 = (0_i64 as u64);
            l.v29 = (((-1.0_f64).to_bits() as i64) as f64);
            l.v25 = 0_i64;
            l.v30 = (0_i64 as f64);
            l.v26 = (l.a4 as i64);
            l.v73 = (l.a3 as i64);
            return Some(217);
        }
        217 => {
            l.v136 = (l.v136 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v73 & 1_i64) != 0_i64) { 218 } else { 228 });
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(if true { 220 } else { 227 });
        }
        220 => {
            l.v140 = ((l.v136.wrapping_sub(88_i64)) as i32);
            return Some(if (((l.v140 as i64) != l.v26) && (((l.v136.wrapping_sub(66_i64)) != 0_i64) && ((l.v136.wrapping_sub(1232_i64)) > ((0.0_f64).to_bits() as i64)))) { 221 } else { 223 });
        }
        221 => {
            return Some(227);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v139 = ((if (l.v136 == l.v138) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v136 = (l.v136 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v139 as i64) != 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(267);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(219);
        }
        227 => {
            l.v141 = ((l.v136.wrapping_sub(4616_i64)) as u64);
            return Some(235);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(if (((l.v136.wrapping_sub(66_i64)) != 1_i64) || ((l.v136.wrapping_sub(1232_i64)) <= ((0.0_f64).to_bits() as i64))) { 230 } else { 234 });
        }
        230 => {
            l.v139 = ((if (l.v136 == l.v138) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v136 = (l.v136 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v139 as i64) != 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(267);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(229);
        }
        234 => {
            l.v141 = ((l.v136.wrapping_sub(4616_i64)) as u64);
            l.v140 = (((l.v136.wrapping_sub(4616_i64)).wrapping_add(4528_i64)) as i32);
            return Some(235);
        }
        235 => {
            let _ = (((l.v142 as i64).wrapping_add(0_i64)), ((l.v141 as i64).wrapping_add(3576_i64)));
            let _ = (((l.v143 as i64).wrapping_add(0_i64)), ((l.v141 as i64).wrapping_add(3624_i64)));
            l.v144 = ((_mm_cmplt_sd(&[0_i64, (l.v143 as i64)]).wrapping_add(0_i64)) as f64);
            l.v145 = (((!(l.v144 as i64)) & 4612699328343546266_i64) | (((l.v143 as i64).wrapping_add(0_i64)) & (l.v144 as i64)));
            let _ = (((l.v143 as i64).wrapping_add(0_i64)), (_mm_cmplt_sd(&[0_i64, (l.v142 as i64)]).wrapping_add(0_i64)));
            let _ = (((l.v143 as i64).wrapping_add(0_i64)), (((!((l.v143 as i64).wrapping_add(0_i64))) & 4622382067542392832_i64) | (((l.v142 as i64).wrapping_add(0_i64)) & ((l.v143 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v142 as i64).wrapping_add(0_i64)), ((l.v141 as i64).wrapping_add(3472_i64)));
            l.v146 = (((l.v141 as i64).wrapping_add(3480_i64)) as f64);
            l.v147 = (((l.v141 as i64).wrapping_add(3488_i64)) as f64);
            let _ = (((l.v228 as i64).wrapping_add(0_i64)), (((l.v142 as i64).wrapping_add(0_i64)).wrapping_sub(l.v145)));
            let _ = (((l.v228 as i64).wrapping_add(1_i64)), (l.v146 as i64));
            l.v229 = (((l.v147 as i64).wrapping_sub(l.v145)) as f64);
            let _ = (((l.v230 as i64).wrapping_add(0_i64)), (l.v145.wrapping_add(((l.v142 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v230 as i64).wrapping_add(1_i64)), (((l.v143 as i64).wrapping_add(0_i64)).wrapping_add((l.v146 as i64))));
            l.v231 = ((l.v145.wrapping_add((l.v147 as i64))) as f64);
            let _ = qmemcpy(&[l.v227, l.v197, 0_i64]);
            let _ = (l.v215, (l.v243 as i64));
            let _ = ((l.v215.wrapping_add(2_i64)), (l.v226 as i64));
            l.v148 = (0_i64 as i8);
            l.v149 = ((0_i64.wrapping_neg()) as f64);
            l.v150 = (0_i64 as u64);
            l.v151 = (0_i64 as i128);
            return Some(236);
        }
        236 => {
            l.v152 = 3_i64;
            return Some(if ((l.v150 as i64) >= 4_i64) { 237 } else { 238 });
        }
        237 => {
            l.v152 = (l.v150 as i64);
            return Some(238);
        }
        238 => {
            l.v153 = ((l.v150 as i64) as u64);
            return Some(239);
        }
        239 => {
            return Some(if (l.v152 != (l.v153 as i64)) { 240 } else { 255 });
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1063020_part6(l: &mut Locals1063020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_10734b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        240 => {
            l.v150 = (((l.v153 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (fabs(&[(l.v215.wrapping_add((l.v153 as i64)))]) >= ((0.000000001_f64).to_bits() as i64)) { 241 } else { 248 });
        }
        241 => {
            let _ = (((l.v155 as i64).wrapping_add(0_i64)), ((l.v228 as i64).wrapping_add((l.v153 as i64))));
            let _ = (((l.v155 as i64).wrapping_add(1_i64)), ((l.v230 as i64).wrapping_add((l.v153 as i64))));
            l.v156 = (_mm_div_pd(&[_mm_sub_pd(&[(l.v155 as i64), _mm_unpacklo_pd(&[(l.v227.wrapping_add((l.v153 as i64))), (l.v227.wrapping_add((l.v153 as i64)))])]), _mm_unpacklo_pd(&[(l.v215.wrapping_add((l.v153 as i64))), (l.v215.wrapping_add((l.v153 as i64)))])]) as i128);
            l.v157 = ((_mm_unpackhi_pd(&[(l.v156 as i64), (l.v156 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v158 as i64).wrapping_add(1_i64)), ((l.v156 as i64).wrapping_add(1_i64)));
            let _ = (((l.v158 as i64).wrapping_add(0_i64)), fmax(&[((l.v156 as i64).wrapping_add(0_i64)), (l.v157 as i64)]));
            l.v159 = (fmin(&[(l.v157 as i64), ((l.v156 as i64).wrapping_add(0_i64))]) as f64);
            return Some(if ((l.v159 as i64) > (l.v149 as i64)) { 242 } else { 243 });
        }
        242 => {
            l.v141 = ((l.v153 as i64) as u64);
            return Some(243);
        }
        243 => {
            l.v148 = (((l.v148 as i64) | (if ((l.v159 as i64) > (l.v149 as i64)) { 1_i64 } else { 0_i64 })) as i8);
            l.v160 = (fmax(&[(l.v159 as i64), (l.v149 as i64)]) as f64);
            let _ = (((l.v161 as i64).wrapping_add(1_i64)), ((l.v151 as i64).wrapping_add(1_i64)));
            let _ = (((l.v161 as i64).wrapping_add(0_i64)), fmin(&[((l.v151 as i64).wrapping_add(0_i64)), ((l.v158 as i64).wrapping_add(0_i64))]));
            l.v162 = (_mm_cmpunord_sd(&[(l.v158 as i64), (l.v158 as i64)]) as i128);
            l.v163 = (_mm_or_pd(&[_mm_and_pd(&[(l.v162 as i64), (l.v151 as i64)]), _mm_andn_pd(&[(l.v162 as i64), (l.v161 as i64)])]) as i128);
            l.v149 = ((l.v160 as i64) as f64);
            l.v151 = ((l.v163 as i64) as i128);
            return Some(if ((l.v160 as i64) > ((l.v163 as i64).wrapping_add(0_i64))) { 244 } else { 246 });
        }
        244 => {
            return Some(257);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(236);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v154 = ((l.v227.wrapping_add((l.v153 as i64))) as f64);
            return Some(if (((l.v228 as i64).wrapping_add((l.v153 as i64))) <= (l.v154 as i64)) { 249 } else { 253 });
        }
        249 => {
            l.v58 = ((if ((l.v154 as i64) <= ((l.v230 as i64).wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v58 as i64) != 0_i64) { 250 } else { 252 });
        }
        250 => {
            return Some(239);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(257);
        }
        254 => {
            return Some(239);
        }
        255 => {
            return Some(if ((l.v149 as i64) < ((0.0_f64).to_bits() as i64)) { 256 } else { 259 });
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v26 = (l.a4 as i64);
            l.v73 = (l.a3 as i64);
            return Some(217);
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = (l.v219, 0_i64);
            l.v220 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v148 as i64) & 1_i64) != 0_i64) { 260 } else { 261 });
        }
        260 => {
            let _ = ((l.v219.wrapping_add((l.v141 as i64))), (0_i64.wrapping_add((if ((l.v215.wrapping_add((l.v141 as i64))) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))));
            l.v164 = (l.v219 as i128);
            l.v165 = ((l.v220 as i64) as f64);
            return Some(262);
        }
        261 => {
            l.v164 = (0_i64 as i128);
            l.v165 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(262);
        }
        262 => {
            l.v26 = (l.a4 as i64);
            l.v73 = (l.a3 as i64);
            return Some(if ((l.v204 as i64) > (l.v149 as i64)) { 263 } else { 264 });
        }
        263 => {
            l.v201 = (1_i64 as i32);
            l.v218 = (((0.0_f64).to_bits() as i64) as f64);
            l.v113 = 0_i64;
            l.v217 = (((-1.0_f64).to_bits() as i64) as f64);
            l.v203 = (((((l.v203 as i64) >> 32) << 32) | (((l.v140 as i64) as u32) as i64)));
            l.v204 = ((l.v149 as i64) as f64);
            l.v214 = ((l.v165 as i64) as f64);
            l.v235 = ((l.v164 as i64) as i128);
            return Some(264);
        }
        264 => {
            return Some(if (l.v136 != l.v138) { 217 } else { 265 });
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v166 = (({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = (0_i64.wrapping_add(0_i64)); ({ let _ = (0_i64.wrapping_add(0_i64)); ({ let _ = 0_i64; ({ let _ = (0_i64.wrapping_add(0_i64)); ({ let _ = (0_i64.wrapping_add(0_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) }) }) }) }) }) }) }) }) as i8);
            l.v170 = ((l.v197.wrapping_add(16_i64)) as f64);
            l.v171 = ((l.v197.wrapping_add(8_i64)) as f64);
            l.v172 = (l.v197 as f64);
            return Some(if (((l.v166 as i64) != 0_i64) && (({ let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = (0_i64.wrapping_add(8_i64)); ({ let _ = (0_i64.wrapping_add(16_i64)); ({ let _ = (0_i64.wrapping_add(0_i64)); ({ let _ = (0_i64.wrapping_add(0_i64)); 0_i64 }) }) }) }) }) }) }) }); ({ let _ = ({ l.v169 = (l.v197 as f64); (l.v169 as i64) }); ({ let _ = ({ l.v168 = ((l.v197.wrapping_add(8_i64)) as f64); (l.v168 as i64) }); ({ let _ = ({ l.v167 = ((l.v197.wrapping_add(16_i64)) as f64); (l.v167 as i64) }); ((((l.v219.wrapping_add(0_i64)) as u32) as i64) == 1_i64) }) }) }) }) && ({ let _ = ({ l.v170 = (((((l.v221 as i64).wrapping_sub((l.v197.wrapping_add(16_i64)))).wrapping_mul(((l.v221 as i64).wrapping_sub((l.v197.wrapping_add(16_i64)))))).wrapping_add(((((l.v220 as i64).wrapping_sub((l.v197.wrapping_add(8_i64)))).wrapping_mul(((l.v220 as i64).wrapping_sub((l.v197.wrapping_add(8_i64)))))).wrapping_add((((l.v219.wrapping_add(1_i64)).wrapping_sub(l.v197)).wrapping_mul(((l.v219.wrapping_add(1_i64)).wrapping_sub(l.v197)))))))) as f64); (l.v170 as i64) }); ({ let _ = ({ l.v172 = (sqrt(&[(l.v170 as i64)]) as f64); (l.v172 as i64) }); ({ let _ = ({ l.v171 = ((l.v204 as i64) as f64); (l.v171 as i64) }); ((l.v204 as i64) > (l.v172 as i64)) }) }) }))) { 268 } else { 269 });
        }
        268 => {
            let _ = (((l.v173 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v173 as i64).wrapping_add(1_i64)), ((1.0_f64).to_bits() as i64));
            l.v235 = ((l.v173 as i64) as i128);
            l.srcb = (0_i64 as i8);
            l.v218 = (((0.0_f64).to_bits() as i64) as f64);
            l.v217 = (((-1.0_f64).to_bits() as i64) as f64);
            l.v174 = (7_i64 as u64);
            l.v113 = 0_i64;
            l.v201 = ((((((l.v201 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            l.v204 = ((l.v172 as i64) as f64);
            l.v214 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(273);
        }
        269 => {
            l.v174 = (6_i64 as u64);
            return Some(if ((l.v201 as i64) == 2_i64) { 270 } else { 272 });
        }
        270 => {
            l._ret = sub_10734b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v175 = (malloc(&[0_i64]) as f64);
            return Some(if ((l.v175 as i64) == ((0.0_f64).to_bits() as i64)) { 274 } else { 275 });
        }
        274 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(275);
        }
        275 => {
            l.v176 = ((l.v175 as i64) as f64);
            l.v177 = malloc(&[0_i64]);
            return Some(if (l.v177 == 0_i64) { 276 } else { 278 });
        }
        276 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(295);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v178 = l.v177;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v179 as i64), 1_i64);
            return Some(if ((((l.srcb as i64) & 1_i64) != 0_i64) && (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64)) { 279 } else { 297 });
        }
        279 => {
            l.v191 = 10_i64;
            l.v192 = (l.v206 as u32);
            l.v181 = ((l.v197.wrapping_add(16_i64)) as f64);
            l.v182 = ((l.v197.wrapping_add(8_i64)) as f64);
            l.v183 = (l.v197 as f64);
            return Some(if (l.v206 >= 1000_i64) { 280 } else { 283 });
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x1063020 | source=crates/kr-entity/src/sys.rs:1474 | blocks=280..304
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1063020_part7(l: &mut Locals1063020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1064bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e6a920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ff6a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v193 = (l.v206 as u32);
            return Some(281);
        }
        281 => {
            l.v192 = (({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v193 as i64).wrapping_div(_d) } }) as u32);
            let _ = (((l.v218 as i64).wrapping_add((l.v191.wrapping_add(4_i64)))), _mm_cvtsi128_si32(&[_mm_insert_epi16(&[({ let _ = _mm_cvtsi32_si128(&[(0_i64.wrapping_add((2_i64.wrapping_mul(((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v193 as i64).wrapping_rem(_d) } }))).wrapping_shr((19_i64 as u32)))))))]); ({ let _ = (0_i64.wrapping_add((2_i64.wrapping_mul((({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v193 as i64).wrapping_rem(_d) } }).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v193 as i64).wrapping_rem(_d) } }))).wrapping_shr((16_i64 as u32))).wrapping_shr((3_i64 as u32))))))))))); 1_i64 }) })])]));
            l.v191 = (l.v191 as i64).wrapping_sub(4_i64);
            l.v58 = ((if ((l.v193 as i64) <= (0_i64.wrapping_add(11_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            // v193 /= 0x2710u;
            return Some(if (!((l.v58 as i64) != 0_i64)) { 281 } else { 282 });
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(if ((l.v192 as i64) > 9_i64) { 284 } else { 285 });
        }
        284 => {
            let _ = (((l.v218 as i64).wrapping_add((l.v191.wrapping_add(6_i64)))), (0_i64.wrapping_add((2_i64.wrapping_mul(({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v192 as i64).wrapping_rem(_d) } }))))));
            l.v191 = (l.v191 as i64).wrapping_sub(2_i64);
            l.v192 = (((5243_i64.wrapping_mul(((l.v192 as i64).wrapping_shr((2_i64 as u32))))).wrapping_shr((17_i64 as u32))) as u32);
            return Some(285);
        }
        285 => {
            return Some(if ((l.v206 == 0_i64) || ((l.v192 as i64) != 0_i64)) { 286 } else { 287 });
        }
        286 => {
            l.srcc = ((l.v218 as i64).wrapping_add((l.v191.wrapping_add(7_i64))));
            let _ = (((l.v218 as i64).wrapping_add((l.v191.wrapping_add(7_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(((l.v192 as i64) & 15_i64))).wrapping_add(1_i64)))));
            l.v113 = (11_i64.wrapping_sub(l.v191));
            return Some(291);
        }
        287 => {
            l.v113 = (10_i64.wrapping_sub(l.v191));
            l.v180 = 1_i64;
            return Some(if (l.v191 == 10_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(299);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.srcc = (l.v219.wrapping_add(l.v191));
            return Some(291);
        }
        291 => {
            l.v194 = malloc(&[0_i64]);
            return Some(if (l.v194 != 0_i64) { 292 } else { 294 });
        }
        292 => {
            l.v180 = l.v194;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(298);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = sub_1064bc0(&[0_i64, 0_i64]);
            return None;
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v113 = 0_i64;
            l.v180 = 1_i64;
            return Some(298);
        }
        298 => {
            l.v181 = ((l.v197.wrapping_add(16_i64)) as f64);
            l.v182 = ((l.v197.wrapping_add(8_i64)) as f64);
            l.v183 = (l.v197 as f64);
            return Some(299);
        }
        299 => {
            l.v184 = (((l.v183 as i64).wrapping_add((((l.v243 as i64).wrapping_add(0_i64)).wrapping_mul((l.v204 as i64))))) as f64);
            l.v185 = (((l.v182 as i64).wrapping_add((((l.v265 as i64).wrapping_add(0_i64)).wrapping_mul((l.v204 as i64))))) as f64);
            l.v186 = (((l.v181 as i64).wrapping_add(((l.v226 as i64).wrapping_mul((l.v204 as i64))))) as f64);
            return Some(if (((l.v201 as i64) & 1_i64) != 0_i64) { 300 } else { 301 });
        }
        300 => {
            l.v200 = ((l.v186 as i64) as f64);
            l.v199 = ((l.v185 as i64) as f64);
            l.v198 = ((l.v184 as i64) as f64);
            let _ = sub_ff6a80(&[0_i64, 0_i64]);
            l.v184 = ((l.v198 as i64) as f64);
            l.v185 = ((l.v199 as i64) as f64);
            l.v186 = ((l.v200 as i64) as f64);
            l.v179 = ((l.v219.wrapping_add(1_i64)) as f64);
            l.v187 = ((l.v219.wrapping_add(0_i64)) as f64);
            l.v188 = ((l.v220 as i64) as f64);
            return Some(302);
        }
        301 => {
            l.v187 = (((0.0_f64).to_bits() as i64) as f64);
            l.v188 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(302);
        }
        302 => {
            l.v189 = l.v233;
            let _ = ((l.v176 as i64), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(8_i64)), 3_i64);
            let _ = (((l.v176 as i64).wrapping_add(16_i64)), 257_i64);
            let _ = (((l.v176 as i64).wrapping_add(48_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(56_i64)), 4_i64);
            let _ = (((l.v176 as i64).wrapping_add(64_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(72_i64)), (l.v204 as i64));
            let _ = (((l.v176 as i64).wrapping_add(96_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(104_i64)), 1_i64);
            let _ = (((l.v176 as i64).wrapping_add(112_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(120_i64)), (l.v184 as i64));
            let _ = (((l.v176 as i64).wrapping_add(144_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(152_i64)), 1_i64);
            let _ = (((l.v176 as i64).wrapping_add(160_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(168_i64)), (l.v185 as i64));
            let _ = (((l.v176 as i64).wrapping_add(192_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(200_i64)), 1_i64);
            let _ = (((l.v176 as i64).wrapping_add(208_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(216_i64)), (l.v186 as i64));
            let _ = (((l.v176 as i64).wrapping_add(240_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(248_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(256_i64)), 2_i64);
            l.v190 = (((l.v235 as i64).wrapping_add(1_i64)) as f64);
            let _ = (((l.v176 as i64).wrapping_add(264_i64)), ((l.v235 as i64).wrapping_add(0_i64)));
            let _ = (((l.v176 as i64).wrapping_add(288_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(296_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(304_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(312_i64)), (l.v190 as i64));
            let _ = (((l.v176 as i64).wrapping_add(336_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(344_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(352_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(360_i64)), (l.v214 as i64));
            let _ = (((l.v176 as i64).wrapping_add(384_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(392_i64)), 4_i64);
            let _ = (((l.v176 as i64).wrapping_add(400_i64)), 3_i64);
            let _ = (((l.v176 as i64).wrapping_add(408_i64)), (l.v174 as i64));
            let _ = (((l.v176 as i64).wrapping_add(416_i64)), l.v178);
            let _ = (((l.v176 as i64).wrapping_add(424_i64)), (l.v174 as i64));
            let _ = (((l.v176 as i64).wrapping_add(432_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(440_i64)), 3_i64);
            let _ = (((l.v176 as i64).wrapping_add(448_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(456_i64)), (l.v217 as i64));
            let _ = (((l.v176 as i64).wrapping_add(480_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(488_i64)), 9_i64);
            let _ = (((l.v176 as i64).wrapping_add(496_i64)), 2_i64);
            let _ = (((l.v176 as i64).wrapping_add(504_i64)), (l.v218 as i64));
            let _ = (((l.v176 as i64).wrapping_add(528_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(536_i64)), 6_i64);
            let _ = (((l.v176 as i64).wrapping_add(544_i64)), 3_i64);
            let _ = (((l.v176 as i64).wrapping_add(552_i64)), l.v113);
            let _ = (((l.v176 as i64).wrapping_add(560_i64)), l.v180);
            let _ = (((l.v176 as i64).wrapping_add(568_i64)), l.v113);
            let _ = (((l.v176 as i64).wrapping_add(576_i64)), 0_i64);
            let _ = (((l.v176 as i64).wrapping_add(584_i64)), 6_i64);
            let _ = (((l.v176 as i64).wrapping_add(592_i64)), 3_i64);
            let _ = (((l.v176 as i64).wrapping_add(600_i64)), (l.v187 as i64));
            let _ = (((l.v176 as i64).wrapping_add(608_i64)), (l.v179 as i64));
            let _ = (((l.v176 as i64).wrapping_add(616_i64)), (l.v188 as i64));
            let _ = ((l.v219.wrapping_add(0_i64)), 13_i64);
            let _ = ((l.v219.wrapping_add(1_i64)), (l.v176 as i64));
            let _ = ((l.v220 as i64), 13_i64);
            l._ret = sub_e6a920(&[0_i64, 0_i64]);
            return None;
        }
        303 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1063020 | size=7064B | source=crates/kr-entity/src/sys.rs:1474
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1063020(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: u32, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: i128, mut a9: i128, mut a10: f64, mut a11: f64) -> i64 {
    let mut l = Locals1063020 {
        a1,
        a10,
        a11,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        ptr: 0_i64,
        src: 0_i8,
        srca: 0_u8,
        srcb: 0_i8,
        srcc: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0.0_f64,
        v104: 0.0_f64,
        v105: 0.0_f64,
        v106: 0.0_f64,
        v107: 0.0_f64,
        v108: 0.0_f64,
        v109: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0.0_f64,
        v116: 0.0_f64,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0_i8,
        v12: 0.0_f64,
        v120: 0_u64,
        v121: 0_i128,
        v122: 0_i64,
        v123: 0_u64,
        v124: 0.0_f64,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0.0_f64,
        v128: 0_i128,
        v129: 0.0_f64,
        v130: 0.0_f64,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0.0_f64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: false,
        v14: 0.0_f64,
        v140: 0_i32,
        v141: 0_u64,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0.0_f64,
        v145: 0_i64,
        v146: 0.0_f64,
        v147: 0.0_f64,
        v148: 0_i8,
        v149: 0.0_f64,
        v15: 0.0_f64,
        v150: 0_u64,
        v151: 0_i128,
        v152: 0_i64,
        v153: 0_u64,
        v154: 0.0_f64,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0.0_f64,
        v158: 0_i128,
        v159: 0.0_f64,
        v16: 0_i128,
        v160: 0.0_f64,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0.0_f64,
        v166: 0_i8,
        v167: 0.0_f64,
        v168: 0.0_f64,
        v169: 0.0_f64,
        v17: 0.0_f64,
        v170: 0.0_f64,
        v171: 0.0_f64,
        v172: 0.0_f64,
        v173: 0_i128,
        v174: 0_u64,
        v175: 0.0_f64,
        v176: 0.0_f64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0.0_f64,
        v18: 0_i128,
        v180: 0_i64,
        v181: 0.0_f64,
        v182: 0.0_f64,
        v183: 0.0_f64,
        v184: 0.0_f64,
        v185: 0.0_f64,
        v186: 0.0_f64,
        v187: 0.0_f64,
        v188: 0.0_f64,
        v189: 0_i64,
        v19: 0_i128,
        v190: 0.0_f64,
        v191: 0_i64,
        v192: 0_u32,
        v193: 0_u32,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0.0_f64,
        v199: 0.0_f64,
        v20: 0_i64,
        v200: 0.0_f64,
        v201: 0_i32,
        v202: 0.0_f64,
        v203: 0_i64,
        v204: 0.0_f64,
        v205: 0.0_f64,
        v206: 0_i64,
        v207: 0_u32,
        v21: 0_i64,
        v214: 0.0_f64,
        v215: 0_i64,
        v216: 0.0_f64,
        v217: 0.0_f64,
        v218: 0.0_f64,
        v219: 0_i64,
        v220: 0.0_f64,
        v221: 0.0_f64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0.0_f64,
        v227: 0_i64,
        v228: 0_i128,
        v229: 0.0_f64,
        v23: 0_u32,
        v230: 0_i128,
        v231: 0.0_f64,
        v232: 0.0_f64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i128,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0.0_f64,
        v24: 0_u64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i128,
        v245: 0_i64,
        v246: 0_u64,
        v247: 0_i64,
        v248: 0_u64,
        v249: 0.0_f64,
        v25: 0_i64,
        v250: 0.0_f64,
        v251: 0.0_f64,
        v252: 0.0_f64,
        v253: 0.0_f64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0.0_f64,
        v257: 0.0_f64,
        v258: 0.0_f64,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i128,
        v264: 0_i128,
        v265: 0_i128,
        v266: 0_i64,
        v267: 0.0_f64,
        v268: 0_i128,
        v269: 0.0_f64,
        v27: 0_u64,
        v28: 0_i128,
        v29: 0.0_f64,
        v30: 0.0_f64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i128,
        v35: 0.0_f64,
        v36: 0_i128,
        v37: 0_u32,
        v38: 0.0_f64,
        v40: 0_u32,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0.0_f64,
        v44: 0.0_f64,
        v45: 0.0_f64,
        v46: 0.0_f64,
        v47: 0.0_f64,
        v48: 0.0_f64,
        v49: 0.0_f64,
        v50: 0.0_f64,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0_i8,
        v57: 0_i64,
        v58: false,
        v59: 0_i128,
        v60: 0_i128,
        v61: 0.0_f64,
        v62: 0_i128,
        v63: 0.0_f64,
        v64: 0_i128,
        v65: 0_i128,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_u64,
        v70: false,
        v71: 0_i128,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_u64,
        v80: 0_i64,
        v81: 0_u64,
        v82: 0_u64,
        v83: 0_u64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i128,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0.0_f64,
        v94: 0.0_f64,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1063020_part0(&mut l, _pc),
            1 => sub_1063020_part1(&mut l, _pc),
            2 => sub_1063020_part2(&mut l, _pc),
            3 => sub_1063020_part3(&mut l, _pc),
            4 => sub_1063020_part4(&mut l, _pc),
            5 => sub_1063020_part5(&mut l, _pc),
            6 => sub_1063020_part6(&mut l, _pc),
            7 => sub_1063020_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=773 | chunks=20
#[allow(dead_code)]
struct LocalsA81E10 {
    a1: i64,
    a2: u32,
    a3: u64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    a8: i64,
    dest: i128,
    i: i64,
    p_dest: i64,
    ptr: i64,
    si128: i128,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i8,
    v102: i8,
    v103: i8,
    v104: i64,
    v105: f64,
    v106: i64,
    v107: u64,
    v108: i128,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i128,
    v117: i128,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: u8,
    v121: i64,
    v122: u32,
    v124: i8,
    v125: i8,
    v126: u8,
    v127: i8,
    v128: i128,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i8,
    v134: i64,
    v135: i128,
    v137: i8,
    v138: i64,
    v139: i128,
    v14: i64,
    v140: i64,
    v141: i128,
    v142: i128,
    v143: u32,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i8,
    v150: i128,
    v151: i64,
    v152: i64,
    v153: u64,
    v154: u64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: u8,
    v16: bool,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: u64,
    v166: i64,
    v167: u64,
    v168: i64,
    v169: u64,
    v17: i64,
    v170: u32,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: u64,
    v180: i64,
    v181: u128,
    v182: i128,
    v183: i128,
    v184: i128,
    v185: i128,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i128,
    v19: u64,
    v190: i128,
    v191: f64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: u64,
    v199: f64,
    v20: i64,
    v200: i64,
    v201: u64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: u64,
    v207: i64,
    v208: i64,
    v209: u8,
    v21: i64,
    v210: u64,
    v211: i64,
    v212: i64,
    v213: u64,
    v214: i64,
    v215: i64,
    v216: i128,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i32,
    v220: i64,
    v221: i128,
    v222: i128,
    v223: i128,
    v224: f64,
    v225: i128,
    v226: i128,
    v227: f64,
    v228: i64,
    v229: i128,
    v23: i128,
    v230: i128,
    v231: i64,
    v232: i128,
    v233: f64,
    v234: i128,
    v235: f64,
    v236: f64,
    v237: f64,
    v238: f64,
    v239: i64,
    v24: i64,
    v240: u64,
    v241: u64,
    v242: i64,
    v243: i64,
    v244: f64,
    v245: f64,
    v246: f64,
    v247: f64,
    v248: f64,
    v249: i128,
    v25: i64,
    v250: f64,
    v251: i128,
    v252: f64,
    v253: f64,
    v254: f64,
    v255: i64,
    v256: i128,
    v257: f64,
    v258: f64,
    v259: i64,
    v26: bool,
    v260: i64,
    v261: i64,
    v262: u64,
    v263: i32,
    v264: i32,
    v265: i32,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: u8,
    v27: u32,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: u64,
    v276: i64,
    v277: u64,
    v278: i128,
    v279: i128,
    v28: i64,
    v280: u64,
    v281: i128,
    v283: i64,
    v284: i32,
    v285: i64,
    v286: i8,
    v287: i64,
    v29: bool,
    v290: bool,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: f64,
    v297: i64,
    v298: f64,
    v299: f64,
    v30: i32,
    v300: i8,
    v301: i64,
    v302: f64,
    v303: i64,
    v304: i64,
    v305: i32,
    v306: f64,
    v307: i64,
    v308: f64,
    v309: i8,
    v31: i64,
    v310: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: f64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v326: i128,
    v329: i64,
    v33: i64,
    v331: i128,
    v333: i64,
    v334: f64,
    v335: f64,
    v336: f64,
    v337: f64,
    v338: f64,
    v339: f64,
    v34: i64,
    v342: i64,
    v343: f64,
    v344: i32,
    v345: i32,
    v346: i16,
    v347: i64,
    v348: i64,
    v349: i32,
    v35: i64,
    v351: i64,
    v352: i64,
    v353: f64,
    v354: f64,
    v355: f64,
    v356: u64,
    v357: u64,
    v358: i64,
    v359: i128,
    v36: i64,
    v360: i64,
    v361: i128,
    v362: i128,
    v363: i128,
    v364: i128,
    v365: i128,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: f64,
    v372: i8,
    v373: i64,
    v374: i64,
    v376: i64,
    v377: i64,
    v378: i128,
    v379: u64,
    v38: i64,
    v380: i8,
    v381: i64,
    v382: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i32,
    v388: i64,
    v389: i64,
    v39: u64,
    v390: i32,
    v391: i64,
    v392: i32,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i128,
    v400: i64,
    v401: i8,
    v402: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i128,
    v41: i64,
    v410: i128,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: u64,
    v416: i128,
    v417: i128,
    v418: i128,
    v419: i32,
    v42: i64,
    v420: u32,
    v421: i8,
    v422: i128,
    v423: i128,
    v424: i64,
    v43: i128,
    v44: i128,
    v46: u64,
    v47: i128,
    v49: i8,
    v50: i64,
    v51: u128,
    v52: u64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i128,
    v58: i128,
    v59: i64,
    v60: i64,
    v61: u64,
    v62: i128,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i32,
    v68: i64,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i32,
    v76: f64,
    v77: i64,
    v78: i64,
    v79: i32,
    v8: i64,
    v80: i64,
    v81: f64,
    v82: i64,
    v83: i64,
    v84: i32,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: u64,
    v92: u64,
    v93: u8,
    v94: u8,
    v95: u64,
    v96: u8,
    v97: u64,
    v98: i8,
    v99: i8,
}

// split-helper 1/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part0(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v311;
            // __m512i v321;
            // __m256i v327;
            // __m256i v328;
            // __m256i v332;
            // __m256i v340;
            // __m256i v341;
            // __m256i v350;
            // __m256i v375;
            // __m256i v383;
            // __m256i v404;
            l.v8 = (l.a1.wrapping_add(272_i64));
            return Some(if (l.v8 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v9 = ((l.a3 as i64) as u64);
            l.v10 = l.a1;
            l.v300 = ((l.a1.wrapping_add(393_i64)) as i8);
            l.v11 = (l.a1.wrapping_add(280_i64));
            l.v12 = (l.a1.wrapping_add(272_i64));
            return Some(4);
        }
        4 => {
            l.v13 = (4_i64.wrapping_mul((l.v12.wrapping_add(7182_i64))));
            l.v14 = -1_i64;
            return Some(5);
        }
        5 => {
            return Some(if (l.v13 == 0_i64) { 6 } else { 12 });
        }
        6 => {
            l.v14 = (l.v12.wrapping_add(7182_i64));
            return Some(7);
        }
        7 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 8 } else { 10 });
        }
        8 => {
            return None;
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v12 = (l.v12.wrapping_add(((8_i64.wrapping_mul(l.v14)).wrapping_add(7184_i64))));
            return Some(4);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v15 = (((if ((l.a2 as i64) > (l.v12.wrapping_add(((4_i64.wrapping_mul(l.v14)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.a2 as i64) < (l.v12.wrapping_add(((4_i64.wrapping_mul(l.v14)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as i64;
            l.v13 = (l.v13 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v15 as i64) == 1_i64) { 5 } else { 13 });
        }
        13 => {
            return Some(if ((l.v15 as i64) != 0_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(7);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v17 = (648_i64.wrapping_mul(l.v14));
            l.v18 = ((l.v12.wrapping_add(((648_i64.wrapping_mul(l.v14)).wrapping_add(496_i64)))) as u64);
            l.v19 = ((l.v10.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v18 as i64) >= (l.v19 as i64)) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(18);
        }
        18 => {
            l.v20 = (l.v12.wrapping_add((l.v17.wrapping_add(8_i64))));
            l.v21 = ((l.v10.wrapping_add(1_i64)).wrapping_add((200_i64.wrapping_mul((l.v18 as i64)))));
            l.v22 = ((((((5_i64.wrapping_mul((((((5_i64.wrapping_mul(((((461845907_i64.wrapping_mul((((-862048943_i64.wrapping_mul((l.v10.wrapping_add(97_i64)))) as u32).rotate_left(15_i64 as u32) as i64))) ^ 2654435769_i64) as u32).rotate_left(13_i64 as u32) as i64))).wrapping_sub(430675100_i64)) ^ (461845907_i64.wrapping_mul((((-862048943_i64.wrapping_mul((l.a2 as i64))) as u32).rotate_left(15_i64 as u32) as i64)))) as u32).rotate_left(13_i64 as u32) as i64))).wrapping_sub(430675100_i64)) ^ (461845907_i64.wrapping_mul((((-862048943_i64.wrapping_mul((l.a3 as i64))) as u32).rotate_left(15_i64 as u32) as i64)))) as u32).rotate_left(13_i64 as u32) as i64) as i32);
            let _ = ((0_i64.wrapping_add(4_i64)), _mm_loadu_si128(&[(l.v12.wrapping_add((l.v17.wrapping_add(552_i64))))]));
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.v12.wrapping_add((l.v17.wrapping_add(536_i64))))]));
            let _ = (0_i64, _mm_loadu_si128(&[(l.v12.wrapping_add((l.v17.wrapping_add(520_i64))))]));
            l.v419 = ((l.a2 as i64) as i32);
            l.v415 = ((l.a3 as i64) as u64);
            l.v420 = (((-1028477387_i64.wrapping_mul(((-2048144789_i64.wrapping_mul((((5_i64.wrapping_mul((l.v22 as i64))).wrapping_sub(430675100_i64)) ^ ((((5_i64.wrapping_mul((l.v22 as i64))).wrapping_sub(430675100_i64)).wrapping_shr((16_i64 as u32))) ^ 3_i64)))) ^ ((-2048144789_i64.wrapping_mul((((5_i64.wrapping_mul((l.v22 as i64))).wrapping_sub(430675100_i64)) ^ ((((5_i64.wrapping_mul((l.v22 as i64))).wrapping_sub(430675100_i64)).wrapping_shr((16_i64 as u32))) ^ 3_i64)))).wrapping_shr((13_i64 as u32)))))) ^ ((-1028477387_i64.wrapping_mul(((-2048144789_i64.wrapping_mul((((5_i64.wrapping_mul((l.v22 as i64))).wrapping_sub(430675100_i64)) ^ ((((5_i64.wrapping_mul((l.v22 as i64))).wrapping_sub(430675100_i64)).wrapping_shr((16_i64 as u32))) ^ 3_i64)))) ^ ((-2048144789_i64.wrapping_mul((((5_i64.wrapping_mul((l.v22 as i64))).wrapping_sub(430675100_i64)) ^ ((((5_i64.wrapping_mul((l.v22 as i64))).wrapping_sub(430675100_i64)).wrapping_shr((16_i64 as u32))) ^ 3_i64)))).wrapping_shr((13_i64 as u32)))))).wrapping_shr((16_i64 as u32)))) as u32);
            l.v23 = ((l.a8.wrapping_add(1_i64)) as i128);
            l.v409 = (l.a8 as i128);
            l.v410 = ((l.v23 as i64) as i128);
            l.v411 = (l.a8.wrapping_add(4_i64));
            l.v412 = (l.v10.wrapping_add(6_i64));
            l.v413 = l.a4;
            l.v414 = l.a5;
            l.v416 = (0_i64 as i128);
            l.v417 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v418 = ((0_i64.wrapping_add(4_i64)) as i128);
            l.v421 = (((l.v300 as i64) ^ 1_i64) as i8);
            l.v406 = 0_i64;
            l.v407 = 0_i64;
            l.v408 = 0_i64;
            l.v24 = l.a6;
            l.v25 = -1_i64;
            l.v26 = (1_i64 != 0_i64);
            l.v318 = 0_i64;
            l.v319 = l.v10;
            let _ = (((l.v326 as i64).wrapping_add(0_i64)), (l.a3 as i64));
            return Some(if ((l.v24 != 0_i64) && (((l.v24.wrapping_add(194_i64)).wrapping_add(0_i64)) == 0_i64)) { 19 } else { 378 });
        }
        19 => {
            l.v355 = ((l.a7 as i64) as f64);
            l.v28 = ((l.v24.wrapping_add(77_i64)).wrapping_add(1_i64));
            return Some(if (l.v28 != -1_i64) { 20 } else { 27 });
        }
        20 => {
            return Some(if (l.v28 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            l.v292 = -1_i64;
            l.v27 = ((l.a2 as i64) as u32);
            return Some(508);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(244);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v30 = (((l.v24.wrapping_add(78_i64)).wrapping_add(2_i64)) as i32);
            l.v303 = l.v24;
            l.v31 = ((l.v24.wrapping_add(78_i64)).wrapping_add(0_i64));
            return Some(if (l.v31 != 0_i64) { 28 } else { 38 });
        }
        28 => {
            return Some(if (l.v31 == (0_i64.wrapping_add(1_i64))) { 29 } else { 33 });
        }
        29 => {
            l.v32 = malloc(&[0_i64]);
            return Some(if (l.v32 == 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(214);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v33 = l.v32;
            let _ = ((l.v32.wrapping_add(1_i64)), 1_i64);
            l.v31 = (l.v32.wrapping_add(2_i64));
            let _ = (((l.v303.wrapping_add(78_i64)).wrapping_add(0_i64)), l.v31);
            let _ = (l.v33, 2_i64);
            return Some(37);
        }
        33 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(244);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = ((l.v348.wrapping_add(0_i64)), l.v28);
            let _ = ((l.v348.wrapping_add(1_i64)), l.v31);
            l.v349 = ((l.v30 as i64) as i32);
            l.v34 = l.v303;
            l.v35 = ((l.v303.wrapping_add(80_i64)).wrapping_add(1_i64));
            return Some(if (((l.v303.wrapping_add(80_i64)).wrapping_add(1_i64)) != 0_i64) { 39 } else { 44 });
        }
        39 => {
            l.v301 = l.v21;
            return Some(if (((l.v303.wrapping_add(74_i64)).wrapping_add(1_i64)) != 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part1(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d2750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_681d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e7d040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e7d200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9f110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(80);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(96);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v293 = ((l.v303.wrapping_add(80_i64)).wrapping_add(1_i64));
            let _ = sub_e7d040(&[0_i64, ((0_i64.wrapping_add(84_i64)).wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v49 = ((l.v401 as i64) as i8);
            return Some(if ((l.v401 as i64) != -1_i64) { 45 } else { 47 });
        }
        45 => {
            l.v351 = l.v405;
            let _ = (0_i64, 0_i64);
            let _ = qmemcpy(&[l.v310, l.v402, 7_i64]);
            l.v50 = (l.ptr.wrapping_add(0_i64));
            l.v51 = ((l.ptr.wrapping_add(1_i64)) as u128);
            return Some(56);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v301 = l.v21;
            l.v71 = (l.ptr.wrapping_add(0_i64));
            let _ = sub_13d0720(&[0_i64]);
            let _ = sub_13d99b0(&[0_i64, ((0_i64.wrapping_add(84_i64)).wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v49 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 48 } else { 61 });
        }
        48 => {
            l.v351 = l.v322;
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            let _ = ((((l.v310.wrapping_add(0_i64)) as u32) as i64), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v310.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            l.v50 = (0_i64.wrapping_add(1_i64));
            l.v72 = (0_i64.wrapping_add(3_i64));
            l.v73 = (0_i64.wrapping_add(2_i64));
            let _ = sub_13cdfd0(&[0_i64]);
            l.v51 = (__PAIR128__(&[l.v72, l.v73]) as u128);
            return Some(if (l.v71 != -1_i64) { 49 } else { 53 });
        }
        49 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v10 = l.v319;
            return Some(if ((l.v29 as i64) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = free(&[0_i64]);
            return Some(51);
        }
        51 => {
            return Some(55);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v10 = l.v319;
            return Some(55);
        }
        55 => {
            l.v21 = l.v301;
            return Some(56);
        }
        56 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v310.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v310.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v50);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v51 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v49 as i64));
            l.si128 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            let _ = ((0_i64.wrapping_add(4_i64)), _mm_load_si128(&[0_i64]));
            let _ = ((0_i64.wrapping_add(6_i64)), (l.si128 as i64));
            l.v322 = l.v351;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), 1610612768_i64);
            let _ = (((l.dest as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_13d2750(&[0_i64, 0_i64]) == 0_i64) { 57 } else { 59 });
        }
        57 => {
            let _ = ((l.v313.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(0_i64));
            l.v9 = ((0_i64.wrapping_add(2_i64)) as u64);
            let _ = sub_e71e80(&[0_i64]);
            l.v27 = ((l.a2 as i64) as u32);
            l.v34 = l.v303;
            return Some(114);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(61);
        }
        61 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = sub_e7d200(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 62 } else { 371 });
        }
        62 => {
            let _ = sub_13d0720(&[(0_i64.wrapping_add(1_i64))]);
            let _ = sub_13d99b0(&[0_i64, ((0_i64.wrapping_add(84_i64)).wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v49 = ((l.v372 as i64) as i8);
            l.v10 = l.v319;
            return Some(if ((l.v372 as i64) == -1_i64) { 63 } else { 370 });
        }
        63 => {
            let _ = qmemcpy(&[0_i64, l.v374, 24_i64]);
            let _ = sub_e9f110(&[0_i64, 0_i64, (0_i64.wrapping_add(4_i64)), 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 64 } else { 368 });
        }
        64 => {
            l.v121 = (0_i64.wrapping_add(0_i64));
            l.v122 = ((0_i64.wrapping_add(4_i64)) as u32);
            let _ = sub_e9f110(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(4_i64)), 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 65 } else { 367 });
        }
        65 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 66 } else { 366 });
        }
        66 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 67 } else { 365 });
        }
        67 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 68 } else { 364 });
        }
        68 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 69 } else { 363 });
        }
        69 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 70 } else { 362 });
        }
        70 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 71 } else { 361 });
        }
        71 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v49 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 72 } else { 360 });
        }
        72 => {
            let _ = sub_13d0720(&[0_i64]);
            let _ = sub_681d30(&[(0_i64.wrapping_add(82_i64))]);
            let _ = (((l.v303.wrapping_add(83_i64)).wrapping_add(0_i64)), (l.v374.wrapping_add(4_i64)));
            let _ = ((l.v303.wrapping_add(82_i64)), _mm_loadu_si128(&[l.v374]));
            l.v128 = (0_i64 as i128);
            l.v129 = (0_i64.wrapping_add(2_i64));
            return Some(if (l.v293 != 0_i64) { 73 } else { 78 });
        }
        73 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v130 = l.v293;
            return Some(if (l.v293 != -1_i64) { 74 } else { 77 });
        }
        74 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 75 } else { 76 });
        }
        75 => {
            let _ = free(&[0_i64]);
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v34 = l.v303;
            let _ = ((l.v303.wrapping_add(1288_i64)), (l.v128 as i64));
            let _ = (((l.v303.wrapping_add(81_i64)).wrapping_add(1_i64)), l.v129);
            l.v35 = ((l.v303.wrapping_add(80_i64)).wrapping_add(1_i64));
            return Some(if (((l.v303.wrapping_add(74_i64)).wrapping_add(1_i64)) != 0_i64) { 79 } else { 95 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part2(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d2750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e95370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea11a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v36 = ((l.v34.wrapping_add(75_i64)).wrapping_add(0_i64));
            l.v37 = ((l.v34.wrapping_add(75_i64)).wrapping_add(1_i64));
            l.v38 = (l.v301.wrapping_add(104_i64));
            l.v39 = (sub_5891a0(&[0_i64, 0_i64, 0_i64]) as u64);
            l.v41 = ((l.v34.wrapping_add(73_i64)).wrapping_add(0_i64));
            l.v42 = ((l.v34.wrapping_add(73_i64)).wrapping_add(1_i64));
            l.v43 = (_mm_cvtsi32_si128(&[((l.v39 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v44 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v43 as i64), (l.v43 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(81);
        }
        81 => {
            return Some(if true { 82 } else { 94 });
        }
        82 => {
            l.v46 = ((l.v42 & (l.v39 as i64)) as u64);
            l.v47 = (_mm_loadu_si128(&[(l.v41.wrapping_add((l.v46 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v47 as i64), (l.v44 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 84 } else { 90 });
        }
        83 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(81);
        }
        84 => {
            return Some(85);
        }
        85 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (l.v38 == (l.v41.wrapping_sub(((32_i64.wrapping_mul((l.v42 & ((l.v46 as i64).wrapping_add(0_i64))))).wrapping_sub(32_i64))))) { 86 } else { 88 });
        }
        86 => {
            l.v294 = l.v38;
            return Some(184);
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 0_i64) { 85 } else { 89 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v47 as i64), -1_i64])]) != 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(94);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v39 = ((l.i.wrapping_add(((l.v46 as i64).wrapping_add(16_i64)))) as u64);
            return Some(81);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v131 = l.v35;
            l.v132 = (l.v34.wrapping_add(84_i64));
            let _ = sub_e95370(&[0_i64, (0_i64.wrapping_add(84_i64)), (0_i64.wrapping_add(72_i64)), 0_i64]);
            l.v133 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) != -1_i64) { 97 } else { 99 });
        }
        97 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v333);
            let _ = (0_i64, 0_i64);
            l.v359 = ((((((l.v359 as i64) >> 32) << 32) | ((((l.dest as i64).wrapping_add(1_i64)) as u32) as i64))) as i128);
            let _ = (((l.v359 as i64).wrapping_add(3_i64)), ((l.dest as i64).wrapping_add(1_i64)));
            l.v134 = ((l.dest as i64).wrapping_add(1_i64));
            l.v135 = ((l.v331 as i64) as i128);
            return Some(112);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = (0_i64, ((l.dest as i64).wrapping_add(1_i64)));
            l.v137 = (((l.dest as i64).wrapping_add(8_i64)) as i8);
            return Some(if (((l.dest as i64).wrapping_add(8_i64)) == 7_i64) { 100 } else { 101 });
        }
        100 => {
            l.v138 = (l.v331 as i64);
            return Some(105);
        }
        101 => {
            let _ = sub_13d99b0(&[0_i64, ({ let _ = (0_i64.wrapping_add(0_i64)); ({ let _ = 0_i64; 0_i64 }) })]);
            l.v133 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 102 } else { 104 });
        }
        102 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v322);
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            l.v359 = ((((((l.v359 as i64) >> 32) << 32) | (((0_i64.wrapping_add(1_i64)) as u32) as i64))) as i128);
            let _ = (((l.v359 as i64).wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            l.v134 = (0_i64.wrapping_add(1_i64));
            l.v34 = l.v303;
            l.v135 = ((0_i64.wrapping_add(2_i64)) as i128);
            return Some(154);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v138 = (0_i64.wrapping_add(1_i64));
            return Some(105);
        }
        105 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v138.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = (l.v310, l.v138);
            let _ = sub_ea11a0(&[0_i64, 0_i64, 0_i64]);
            l.v133 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 106 } else { 156 });
        }
        106 => {
            let _ = (((l.v359 as i64).wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            l.v359 = ((((((l.v359 as i64) >> 32) << 32) | (((0_i64.wrapping_add(1_i64)) as u32) as i64))) as i128);
            l.v134 = (0_i64.wrapping_add(1_i64));
            l.v139 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v329);
            let _ = sub_13cdfd0(&[0_i64]);
            l.v140 = (l.v310.wrapping_add(0_i64));
            l.v135 = ((l.v139 as i64) as i128);
            return Some(if ((l.v310.wrapping_add(0_i64)) != -1_i64) { 107 } else { 110 });
        }
        107 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = free(&[0_i64]);
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v29 = ((if ((l.v137 as i64) == 7_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v34 = l.v303;
            return Some(if ((l.v29 as i64) != 0_i64) { 111 } else { 153 });
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v359 as i64).wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v359 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v134);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v135 as i64));
            l.v141 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            let _ = ((0_i64.wrapping_add(4_i64)), _mm_load_si128(&[0_i64]));
            let _ = ((0_i64.wrapping_add(6_i64)), (l.v141 as i64));
            l.v322 = (0_i64.wrapping_add(0_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v133 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), 1610612768_i64);
            let _ = (((l.dest as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_13d2750(&[0_i64, 0_i64]) == 0_i64) { 113 } else { 151 });
        }
        113 => {
            let _ = ((l.v313.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(0_i64));
            l.v9 = ((0_i64.wrapping_add(2_i64)) as u64);
            let _ = sub_e71e80(&[0_i64]);
            l.v10 = l.v319;
            l.v27 = ((l.a2 as i64) as u32);
            l.v21 = l.v301;
            return Some(114);
        }
        114 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v119 = (l.v348.wrapping_add(0_i64));
            return Some(if ((l.v348.wrapping_add(0_i64)) != -1_i64) { 115 } else { 119 });
        }
        115 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 116 } else { 118 });
        }
        116 => {
            l.v118 = 1_i64;
            return Some(501);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v118 = 1_i64;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part3(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v118);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v292);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v313.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v9 as i64));
            l.v142 = ((l.v21.wrapping_add(8_i64)) as i128);
            let _ = ((l.v310.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(1_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = (0_i64, (l.v142 as i64));
            l.v143 = ((((l.v34.wrapping_add(193_i64)).wrapping_add(3_i64)).wrapping_add(1_i64)) as u32);
            let _ = (((l.v34.wrapping_add(193_i64)).wrapping_add(3_i64)), (l.v143 as i64));
            return Some(if (((l.v143 as i64) <= 8_i64) && (0_i64 > 1_i64)) { 121 } else { 126 });
        }
        121 => {
            let _ = (((l.dest as i64).wrapping_add(0_i64)), (l.v34.wrapping_add(2_i64)));
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), l.v310);
            let _ = (((l.v331 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(6_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(7_i64)), 0_i64);
            l.v322 = 9_i64;
            l.v324 = 0_i64;
            l.p_dest = (l.dest as i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 9_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(5_i64)), 27_i64);
            l.v323 = 2967822401537_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = (0_i64, 0_i64);
            return Some(123);
        }
        123 => {
            l.v145 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 124 } else { 125 });
        }
        124 => {
            l.v145 = 0_i64;
            return Some(125);
        }
        125 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            l.v118 = (0_i64.wrapping_add(0_i64));
            return Some(126);
        }
        126 => {
            return Some(if (l.v118 != 3_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(147);
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = (((l.v34.wrapping_add(194_i64)).wrapping_add(0_i64)), 1_i64);
            l.v146 = ((l.v34.wrapping_add(84_i64)).wrapping_add(0_i64));
            return Some(if (((l.v146.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(514);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v147 = (l.v146.wrapping_add(4_i64));
            return Some(if (l.v147 == 0_i64) { 133 } else { 134 });
        }
        133 => {
            l.v147 = (l.v146.wrapping_add(3_i64));
            return Some(134);
        }
        134 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 135 } else { 139 });
        }
        135 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(141);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(140);
        }
        139 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 7_i64);
            return Some(140);
        }
        140 => {
            let _ = sub_e71e80(&[0_i64]);
            return Some(141);
        }
        141 => {
            l.v148 = ((l.v34.wrapping_add(84_i64)).wrapping_add(0_i64));
            return Some(if (((l.v148.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(514);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v149 = (l.v148.wrapping_add(4_i64));
            return Some(if (l.v149 == 0_i64) { 145 } else { 146 });
        }
        145 => {
            l.v149 = (l.v148.wrapping_add(3_i64));
            return Some(146);
        }
        146 => {
            let _ = sub_1e48bd0(&[0_i64, 0_i64, 0_i64]);
            return Some(147);
        }
        147 => {
            return Some(if ((((l.v34.wrapping_add(0_i64)) == 0_i64) || ((l.v34.wrapping_add(0_i64)) == 1_i64)) && ((l.v34.wrapping_add(1_i64)) != 0_i64)) { 148 } else { 149 });
        }
        148 => {
            let _ = free(&[((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(149);
        }
        149 => {
            l.v150 = (_mm_loadu_si128(&[0_i64]) as i128);
            let _ = ((l.v34.wrapping_add(1_i64)), _mm_loadu_si128(&[(0_i64.wrapping_add(2_i64))]));
            let _ = (l.v34, (l.v150 as i64));
            l.v292 = -1_i64;
            return Some(508);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(60);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            let _ = sub_e78350(&[(0_i64.wrapping_add(1_i64))]);
            return Some(112);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v272 = (l.v310.wrapping_add(0_i64));
            l.v273 = (l.v310.wrapping_add(1_i64));
            let _ = ((l.v313.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            return Some(if ((l.v137 as i64) != 7_i64) { 157 } else { 158 });
        }
        157 => {
            let _ = sub_e78350(&[(0_i64.wrapping_add(1_i64))]);
            return Some(158);
        }
        158 => {
            l.v34 = l.v303;
            l.v294 = (l.v301.wrapping_add(104_i64));
            l.v274 = (sub_5891a0(&[((0_i64.wrapping_add(75_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(75_i64)).wrapping_add(1_i64)), 0_i64]) as u64);
            return Some(if (((l.v303.wrapping_add(74_i64)).wrapping_add(0_i64)) == 0_i64) { 159 } else { 160 });
        }
        159 => {
            let _ = (0_i64, (l.v274 as i64));
            let _ = sub_1c1990(&[(0_i64.wrapping_add(73_i64)), (0_i64.wrapping_add(75_i64))]);
            l.v274 = (0_i64 as u64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part4(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v55 = ((l.v303.wrapping_add(73_i64)).wrapping_add(0_i64));
            l.v276 = ((l.v303.wrapping_add(73_i64)).wrapping_add(1_i64));
            l.v277 = (((l.v274 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v278 = (_mm_cvtsi32_si128(&[((l.v274 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v279 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v278 as i64), (l.v278 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v54 = 0_i64;
            let _ = (0_i64, 0_i64);
            return Some(161);
        }
        161 => {
            return Some(if true { 162 } else { 359 });
        }
        162 => {
            l.v280 = ((l.v276 & (l.v274 as i64)) as u64);
            l.v281 = (_mm_loadu_si128(&[(l.v55.wrapping_add((l.v280 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v281 as i64), (l.v279 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 164 } else { 346 });
        }
        163 => {
            let _ = (0_i64, 16_i64);
            return Some(161);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if true { 166 } else { 173 });
        }
        166 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v283 = (l.v55.wrapping_add((-2_i64.wrapping_mul((l.v276 & (0_i64.wrapping_add((l.v280 as i64))))))));
            let _ = ((((0_i64 as u64) >> 32) as i64), (((l.v294 as u64) >> 32) as i64));
            return Some(if (l.v294 == ((l.v283.wrapping_add(-2_i64)).wrapping_add(0_i64))) { 167 } else { 169 });
        }
        167 => {
            return Some(173);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v284 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v284 = ((((((l.v284 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v284 as i64));
            return Some(if ((l.v284 as i64) == 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(347);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(165);
        }
        173 => {
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v283.wrapping_add(-1_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, _mm_loadu_si128(&[(l.v283.wrapping_sub(24_i64))]));
            let _ = (((l.v283.wrapping_add(-2_i64)).wrapping_add(1_i64)), l.v272);
            let _ = (((l.v283.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v273);
            let _ = (((l.v283.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v313.wrapping_add(0_i64)));
            l.v285 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 174 } else { 179 });
        }
        174 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v285 != -1_i64) { 175 } else { 178 });
        }
        175 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 176 } else { 177 });
        }
        176 => {
            let _ = free(&[0_i64]);
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if (((l.v34.wrapping_add(74_i64)).wrapping_add(1_i64)) == 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(182);
        }
        182 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(183);
        }
        183 => {
            l.v35 = l.v131;
            l.v36 = ((l.v34.wrapping_add(75_i64)).wrapping_add(0_i64));
            l.v37 = ((l.v34.wrapping_add(75_i64)).wrapping_add(1_i64));
            l.v38 = (l.v301.wrapping_add(104_i64));
            return Some(184);
        }
        184 => {
            l.v52 = (sub_5891a0(&[0_i64, 0_i64, 0_i64]) as u64);
            l.v55 = ((l.v34.wrapping_add(73_i64)).wrapping_add(0_i64));
            l.v56 = ((l.v34.wrapping_add(73_i64)).wrapping_add(1_i64));
            l.v57 = (_mm_cvtsi32_si128(&[((l.v52 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v58 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v57 as i64), (l.v57 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v59 = 0_i64;
            l.v60 = l.v301;
            return Some(185);
        }
        185 => {
            return Some(if true { 186 } else { 194 });
        }
        186 => {
            l.v61 = ((l.v56 & (l.v52 as i64)) as u64);
            l.v62 = (_mm_loadu_si128(&[(l.v55.wrapping_add((l.v61 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v62 as i64), (l.v58 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(194);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v62 as i64), -1_i64])]) != 0_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(182);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v52 = ((l.v59.wrapping_add(((l.v61 as i64).wrapping_add(16_i64)))) as u64);
            l.v59 = (l.v59 as i64).wrapping_add(16_i64);
            return Some(185);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(if true { 196 } else { 203 });
        }
        196 => {
            l.v64 = l.v35;
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v65 = (l.v55.wrapping_add((-2_i64.wrapping_mul((l.v56 & ((l.v61 as i64).wrapping_add(0_i64)))))));
            return Some(if (l.v294 == ((l.v65.wrapping_add(-2_i64)).wrapping_add(0_i64))) { 197 } else { 199 });
        }
        197 => {
            return Some(203);
        }
        198 => {
            return Some(199);
        }
        199 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v35 = l.v64;
            return Some(if (0_i64 == 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part5(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(190);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(195);
        }
        203 => {
            l.v66 = ((l.v65.wrapping_add(-2_i64)).wrapping_add(1_i64));
            return Some(if (l.v66 != -1_i64) { 204 } else { 208 });
        }
        204 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(244);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v307 = l.v66;
            l.v67 = (((l.v65.wrapping_add(-1_i64)).wrapping_add(2_i64)) as i32);
            l.v68 = ((l.v65.wrapping_add(-1_i64)).wrapping_add(0_i64));
            return Some(if (l.v68 != 0_i64) { 209 } else { 220 });
        }
        209 => {
            return Some(if (l.v68 == (0_i64.wrapping_add(1_i64))) { 210 } else { 215 });
        }
        210 => {
            l.v69 = malloc(&[0_i64]);
            return Some(if (l.v69 != 0_i64) { 211 } else { 213 });
        }
        211 => {
            l.v70 = l.v69;
            let _ = ((l.v69.wrapping_add(1_i64)), 1_i64);
            l.v68 = (l.v69.wrapping_add(2_i64));
            let _ = (((l.v65.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v68);
            let _ = (l.v70, 2_i64);
            return Some(221);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(215);
        }
        215 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v29 as i64) != 0_i64)) { 216 } else { 218 });
        }
        216 => {
            return Some(221);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(244);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v74 = l.v64;
            return Some(if (l.v64 != -1_i64) { 222 } else { 228 });
        }
        222 => {
            return Some(if (l.v74 == 0_i64) { 223 } else { 224 });
        }
        223 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(224);
        }
        224 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(244);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v75 = (((l.v34.wrapping_add(81_i64)).wrapping_add(2_i64)) as i32);
            l.v76 = ((l.v34.wrapping_add(81_i64)) as f64);
            l.v295 = l.v68;
            return Some(if ((l.v76 as i64) != ((0.0_f64).to_bits() as i64)) { 229 } else { 239 });
        }
        229 => {
            return Some(if ((l.v76 as i64) == 1_i64) { 230 } else { 234 });
        }
        230 => {
            l.v77 = malloc(&[0_i64]);
            return Some(if (l.v77 == 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(214);
        }
        232 => {
            return Some(233);
        }
        233 => {
            let _ = ((l.v77.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v76 as i64), (l.v77.wrapping_add(2_i64)));
            let _ = (((l.v34.wrapping_add(81_i64)).wrapping_add(0_i64)), (l.v77.wrapping_add(2_i64)));
            let _ = (l.v77, 2_i64);
            return Some(238);
        }
        234 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 235 } else { 237 });
        }
        235 => {
            return Some(244);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v78 = ((l.v34.wrapping_add(82_i64)).wrapping_add(0_i64));
            return Some(if (l.v78 != -1_i64) { 240 } else { 246 });
        }
        _ => None,
    }
}

// split-helper 7/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part6(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let __readfs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e7d200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9f110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (l.v78 == 0_i64) { 241 } else { 242 });
        }
        241 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(242);
        }
        242 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(244);
        }
        244 => {
            let _ = BUG(&[]);
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v343 = ((((((l.v343 as i64) >> 32) << 32) | (((l.v75 as i64) as u32) as i64))) as f64);
            let _ = ((l.v347.wrapping_add(0_i64)), l.v74);
            l.v79 = (((l.v34.wrapping_add(83_i64)).wrapping_add(0_i64)) as i32);
            l.v80 = ((l.v34.wrapping_add(82_i64)).wrapping_add(1_i64));
            let _ = ((((l.v313.wrapping_add(0_i64)) as u32) as i64), (l.v67 as i64));
            l.v305 = ((l.v79 as i64) as i32);
            return Some(if (l.v80 != 0_i64) { 247 } else { 257 });
        }
        247 => {
            return Some(if (l.v80 == (0_i64.wrapping_add(1_i64))) { 248 } else { 252 });
        }
        248 => {
            l.v81 = ((l.v76 as i64) as f64);
            l.v82 = l.v78;
            l.v83 = malloc(&[0_i64]);
            return Some(if (l.v83 == 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(214);
        }
        250 => {
            return Some(251);
        }
        251 => {
            let _ = ((l.v83.wrapping_add(1_i64)), 1_i64);
            l.v80 = (l.v83.wrapping_add(2_i64));
            let _ = (((l.v34.wrapping_add(82_i64)).wrapping_add(1_i64)), (l.v83.wrapping_add(2_i64)));
            let _ = (l.v83, 2_i64);
            l.v78 = l.v82;
            l.v76 = ((l.v81 as i64) as f64);
            l.v60 = l.v301;
            l.v79 = ((l.v305 as i64) as i32);
            return Some(256);
        }
        252 => {
            l.v29 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 253 } else { 255 });
        }
        253 => {
            return Some(244);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v84 = ((l.v415 as i64) as i32);
            l.v356 = ((l.v415 as i64) as u64);
            l.v366 = l.v411;
            l.v365 = ((l.v410 as i64) as i128);
            l.v364 = ((l.v409 as i64) as i128);
            l.v344 = ((l.v419 as i64) as i32);
            l.v9 = ((l.v60.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v9 as i64) != 0_i64) { 258 } else { 262 });
        }
        258 => {
            l.v315 = ((l.v76 as i64) as f64);
            l.v85 = l.v78;
            l.src = (l.v60.wrapping_add(8_i64));
            l.v86 = malloc(&[0_i64]);
            return Some(if (l.v86 == 0_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(580);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v87 = l.v86;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            l.v78 = l.v85;
            l.v76 = ((l.v315 as i64) as f64);
            l.v79 = ((l.v305 as i64) as i32);
            return Some(263);
        }
        262 => {
            l.v87 = (0_i64.wrapping_add(1_i64));
            return Some(263);
        }
        263 => {
            l.v357 = ((l.v9 as i64) as u64);
            let _ = ((l.v358.wrapping_add(0_i64)), l.v87);
            let _ = ((l.v358.wrapping_add(1_i64)), (l.v9 as i64));
            l.v371 = (((l.v84 as i64).wrapping_mul(((33.33333333333334_f64).to_bits() as i64))) as f64);
            l.src = __readfsqword(&[4294965392_i64]);
            let _ = __writefsqword(&[4294965392_i64, l.v406]);
            l.v385 = (l.v356 as i64);
            l.v88 = l.v307;
            let _ = ((l.v386.wrapping_add(0_i64)), l.v307);
            let _ = ((l.v386.wrapping_add(1_i64)), l.v295);
            l.v387 = ((l.v313.wrapping_add(0_i64)) as i32);
            l.v388 = (l.v364 as i64);
            let _ = ((l.v352.wrapping_add(0_i64)), l.v78);
            let _ = ((l.v389.wrapping_add(0_i64)), l.v78);
            let _ = ((l.v389.wrapping_add(1_i64)), l.v80);
            l.v390 = ((l.v79 as i64) as i32);
            l.v89 = (l.v347.wrapping_add(0_i64));
            let _ = ((l.v391.wrapping_add(0_i64)), (l.v347.wrapping_add(0_i64)));
            let _ = ((l.v391.wrapping_add(1_i64)), (l.v76 as i64));
            l.v392 = ((((l.v343 as i64) as u32) as i64) as i32);
            l.v393 = (l.v20.wrapping_add(208_i64));
            l.v394 = l.v348;
            l.v395 = (l.v344 as i64);
            l.v396 = (l.v357 as i64);
            l.v397 = (l.v355 as i64);
            l.v90 = l.v303;
            l.v91 = (((l.v303.wrapping_add(83_i64)).wrapping_add(1_i64)) as u64);
            l.v92 = (((l.v303.wrapping_add(4_i64)).wrapping_add(1_i64)) as u64);
            l.v93 = (((l.v303.wrapping_add(85_i64)).wrapping_add(0_i64)) as u8);
            l.v94 = (((l.v303.wrapping_add(85_i64)).wrapping_add(1_i64)) as u8);
            l.v95 = (__readfsqword(&[0_i64]) as u64);
            let _ = (((0_i64.wrapping_add(3_i64)).wrapping_add(1_i64)), ({ let _ = (__readfs(&[0_i64]), [4294964241_i64]); 0_i64 }));
            let _ = ((0_i64.wrapping_add(2_i64)), ({ let _ = (__readfs(&[0_i64]), [4294964232_i64]); 0_i64 }));
            let _ = (0_i64, ({ let _ = (__readfs(&[0_i64]), [4294964216_i64]); 0_i64 }));
            l.v96 = (__readfsbyte(&[4294964257_i64]) as u8);
            let _ = __writefsqword(&[4294964216_i64, (l.v371 as i64)]);
            let _ = __writefsqword(&[4294964224_i64, 0_i64]);
            let _ = __writefsqword(&[4294964232_i64, (l.v303.wrapping_add(6_i64))]);
            let _ = __writefsqword(&[4294964240_i64, (l.v91 as i64)]);
            let _ = __writefsqword(&[4294964248_i64, (l.v92 as i64)]);
            let _ = __writefsbyte(&[4294964256_i64, (l.v93 as i64)]);
            let _ = __writefsbyte(&[4294964257_i64, (l.v94 as i64)]);
            l.v343 = ((((((l.v343 as i64) >> 8) << 8) | (((l.v96 as i64) as u8) as i64))) as f64);
            return Some(if ((l.v96 as i64) == 255_i64) { 264 } else { 265 });
        }
        264 => {
            let _ = sub_225610(&[0_i64]);
            return Some(265);
        }
        265 => {
            let _ = qmemcpy(&[l.v360, (0_i64.wrapping_add(2_i64)), 25_i64]);
            l.v359 = (0_i64 as i128);
            l.v345 = ((((l.v95 as i64).wrapping_sub(3080_i64)).wrapping_add(42_i64)) as i32);
            let _ = ((l.v315 as i64), ((l.v95 as i64).wrapping_sub(3080_i64)));
            l.v346 = ((((l.v95 as i64).wrapping_sub(3080_i64)).wrapping_add(46_i64)) as i16);
            l.v97 = (9223372036854775807_i64 as u64);
            return Some(if (((l.v303.wrapping_add(3_i64)).wrapping_add(1_i64)) < 0_i64) { 266 } else { 267 });
        }
        266 => {
            l.v97 = (((l.v303.wrapping_add(3_i64)).wrapping_add(1_i64)) as u64);
            return Some(267);
        }
        267 => {
            let _ = ((l.v313.wrapping_add(0_i64)), __readfsqword(&[4294964304_i64]));
            let _ = __writefsqword(&[4294964304_i64, (l.v97 as i64)]);
            l.v305 = ((((((l.v305 as i64) >> 8) << 8) | ((__readfsbyte(&[4294965404_i64]) as u8) as i64))) as i32);
            let _ = __writefsbyte(&[4294965404_i64, ((l.v303.wrapping_add(85_i64)).wrapping_add(2_i64))]);
            let _ = sub_13d99b0(&[0_i64, ((0_i64.wrapping_add(84_i64)).wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v98 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 268 } else { 276 });
        }
        268 => {
            l.v312 = l.v342;
            let _ = (0_i64, 0_i64);
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            let _ = sub_13cdfd0(&[0_i64]);
            l.v99 = (1_i64 as i8);
            return Some(if (l.v307 == -1_i64) { 269 } else { 270 });
        }
        269 => {
            l.v27 = ((l.a2 as i64) as u32);
            return Some(274);
        }
        270 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v27 = ((l.a2 as i64) as u32);
            return Some(if ((l.v29 as i64) != 0_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(329);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(332);
        }
        275 => {
            return Some(276);
        }
        276 => {
            let _ = qmemcpy(&[l.v398, (0_i64.wrapping_add(1_i64)), 24_i64]);
            l.v100 = (0_i64.wrapping_add(1_i64));
            let _ = sub_e9f110(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(3_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 277 } else { 322 });
        }
        277 => {
            l.v307 = l.v100;
            let _ = sub_e7d200(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 278 } else { 280 });
        }
        278 => {
            l.v102 = ((0_i64.wrapping_add(0_i64)) as i8);
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            l.v312 = l.v322;
            l.v103 = (1_i64 as i8);
            l.v99 = (1_i64 as i8);
            return Some(285);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part7(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e7d200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e9f110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v120 = (((((l.v366 as u64) >> 24) as u8) as i64) as u8);
            return Some(if (((((l.v366 as u64) >> 24) as u8) as i64) == 2_i64) { 281 } else { 286 });
        }
        281 => {
            let _ = sub_e7d200(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 282 } else { 284 });
        }
        282 => {
            l.v103 = (0_i64 as i8);
            return Some(456);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v102 = ((0_i64.wrapping_add(0_i64)) as i8);
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            l.v312 = l.v322;
            l.v99 = (1_i64 as i8);
            l.v103 = (0_i64 as i8);
            return Some(285);
        }
        285 => {
            l.v27 = ((l.a2 as i64) as u32);
            return Some(310);
        }
        286 => {
            let _ = (((l.v363 as i64).wrapping_add(0_i64)), ((l.v364 as i64).wrapping_add(1_i64)));
            l.v296 = ((l.v364 as i64) as f64);
            l.v124 = (l.v366 as i8);
            l.v125 = (((((l.v366 as u64) >> 8) as u8) as i64) as i8);
            l.v126 = (((((l.v366 as u64) >> 16) as u8) as i64) as u8);
            let _ = (((l.v361 as i64).wrapping_add(0_i64)), ((l.v365 as i64).wrapping_add(1_i64)));
            let _ = (((l.v362 as i64).wrapping_add(0_i64)), (l.v365 as i64));
            let _ = sub_13d99b0(&[0_i64, ((0_i64.wrapping_add(84_i64)).wrapping_add(0_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v380 as i64) != -1_i64) { 287 } else { 289 });
        }
        287 => {
            l.v102 = ((l.v380 as i64) as i8);
            l.v312 = l.v384;
            let _ = (0_i64, 0_i64);
            let _ = (l.v291, l.v381);
            let _ = ((l.v291.wrapping_add(3_i64)), (l.v381.wrapping_add(3_i64)));
            l.v292 = l.v382;
            let _ = (l.v310, (l.v382.wrapping_add(8_i64)));
            return Some(452);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v317 = (((((l.v317 as i64) >> 8) << 8) | (((l.v125 as i64) as u8) as i64)));
            l.v318 = (((((l.v318 as i64) >> 8) << 8) | (((l.v124 as i64) as u8) as i64)));
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), (l.v382.wrapping_add(16_i64)));
            l.dest = (l.v382 as i128);
            l.v314 = l.v382;
            l.v316 = (((((l.v316 as i64) >> 32) << 32) | (((l.v382.wrapping_add(16_i64)) as u32) as i64)));
            let _ = sub_e9f110(&[0_i64, 0_i64, (0_i64.wrapping_add(16_i64)), 0_i64, 0_i64, 0_i64]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 290 } else { 308 });
        }
        290 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 291 } else { 307 });
        }
        291 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 292 } else { 306 });
        }
        292 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 293 } else { 305 });
        }
        293 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 294 } else { 304 });
        }
        294 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 295 } else { 303 });
        }
        295 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 296 } else { 302 });
        }
        296 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 297 } else { 301 });
        }
        297 => {
            let _ = sub_e9f110(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]);
            l.v127 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(450);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v102 = ((l.v127 as i64) as i8);
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            l.v312 = l.v322;
            l.v27 = ((l.a2 as i64) as u32);
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = sub_653b00(&[0_i64]);
            return Some(309);
        }
        309 => {
            l.v103 = (1_i64 as i8);
            l.v99 = (1_i64 as i8);
            return Some(310);
        }
        310 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v307 != -1_i64) { 311 } else { 314 });
        }
        311 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 312 } else { 313 });
        }
        312 => {
            let _ = free(&[0_i64]);
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v98 = ((l.v102 as i64) as i8);
            return Some(if ((l.v103 as i64) != 0_i64) { 315 } else { 318 });
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v89 = (l.v347.wrapping_add(0_i64));
            return Some(332);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v29 = ((if ((l.v99 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v34 = l.v303;
            l.v89 = (l.v347.wrapping_add(0_i64));
            l.v105 = ((l.v315 as i64) as f64);
            return Some(if ((l.v29 as i64) != 0_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(477);
        }
        _ => None,
    }
}

// split-helper 9/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part8(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(340);
        }
        322 => {
            l.v101 = ((0_i64.wrapping_add(0_i64)) as i8);
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            l.v312 = l.v322;
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            l.v27 = ((l.a2 as i64) as u32);
            return Some(if (l.v100 != -1_i64) { 323 } else { 326 });
        }
        323 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 324 } else { 325 });
        }
        324 => {
            let _ = free(&[0_i64]);
            return Some(325);
        }
        325 => {
            return Some(326);
        }
        326 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v99 = (1_i64 as i8);
            l.v98 = ((l.v101 as i64) as i8);
            return Some(if (l.v307 != -1_i64) { 327 } else { 331 });
        }
        327 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v88 = l.v307;
            return Some(if ((l.v29 as i64) != 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(329);
        }
        329 => {
            let _ = free(&[0_i64]);
            l.v99 = (1_i64 as i8);
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(332);
        }
        332 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v104 = (l.v352.wrapping_add(0_i64));
            return Some(if ((l.v352.wrapping_add(0_i64)) != -1_i64) { 333 } else { 336 });
        }
        333 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 334 } else { 335 });
        }
        334 => {
            let _ = free(&[0_i64]);
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v29 = ((if ((l.v99 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v34 = l.v303;
            l.v105 = ((l.v315 as i64) as f64);
            return Some(if ((l.v29 as i64) != 0_i64) { 337 } else { 339 });
        }
        337 => {
            return Some(477);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(340);
        }
        340 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v89 != -1_i64) { 341 } else { 344 });
        }
        341 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 342 } else { 343 });
        }
        342 => {
            let _ = free(&[0_i64]);
            return Some(343);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(477);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(if (l.v54 != 1_i64) { 348 } else { 352 });
        }
        348 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v281 as i64)]));
            return Some(if (0_i64 == 0_i64) { 349 } else { 351 });
        }
        349 => {
            l.v54 = 0_i64;
            return Some(358);
        }
        350 => {
            return Some(351);
        }
        351 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v276 & ((l.v280 as i64).wrapping_add(0_i64))));
            return Some(352);
        }
        352 => {
            l.v54 = _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v281 as i64), -1_i64])]);
            return Some(if (l.v54 != 0_i64) { 353 } else { 357 });
        }
        353 => {
            l.v286 = ((l.v55.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v286 as i64) >= 0_i64) { 354 } else { 355 });
        }
        354 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v55])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v286 = ((l.v55.wrapping_add(0_i64)) as i8);
            return Some(355);
        }
        355 => {
            let _ = (0_i64, (l.v276 & (0_i64.wrapping_sub(16_i64))));
            let _ = ((l.v55.wrapping_add(0_i64)), (l.v277 as i64));
            let _ = (((l.v55.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v277 as i64));
            let _ = ((l.v34.wrapping_add(74_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v34.wrapping_add(74_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v286 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v287 = (l.v55.wrapping_add((-2_i64.wrapping_mul(0_i64))));
            let _ = (((l.v287.wrapping_add(-2_i64)).wrapping_add(0_i64)), l.v294);
            let _ = (((l.v287.wrapping_add(-2_i64)).wrapping_add(1_i64)), l.v272);
            let _ = (((l.v287.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v273);
            l.v55 = (l.v313.wrapping_add(0_i64));
            let _ = (((l.v287.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v313.wrapping_add(0_i64)));
            return Some(180);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v54 = 1_i64;
            return Some(358);
        }
        358 => {
            l.v274 = ((0_i64.wrapping_add(((l.v280 as i64).wrapping_add(16_i64)))) as u64);
            l.v34 = l.v303;
            return Some(161);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part9(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a80670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(364);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(368);
        }
        368 => {
            let _ = ((l.v310.wrapping_add(3_i64)), ((l.dest as i64).wrapping_add(1_i64)));
            let _ = ((((l.v310.wrapping_add(0_i64)) as u32) as i64), ((l.dest as i64).wrapping_add(1_i64)));
            l.v50 = ((l.dest as i64).wrapping_add(1_i64));
            l.v51 = ((l.v331 as i64) as u128);
            let _ = (0_i64, 0_i64);
            l.v351 = l.v333;
            let _ = sub_653b00(&[0_i64]);
            let _ = sub_653b00(&[0_i64]);
            return Some(54);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v351 = l.v376;
            let _ = (0_i64, 0_i64);
            let _ = qmemcpy(&[l.v310, l.v373, 7_i64]);
            l.v50 = l.v374;
            l.v51 = ((l.v374.wrapping_add(2_i64)) as u128);
            return Some(372);
        }
        371 => {
            let _ = ((l.v310.wrapping_add(3_i64)), ((l.dest as i64).wrapping_add(1_i64)));
            let _ = ((((l.v310.wrapping_add(0_i64)) as u32) as i64), ((l.dest as i64).wrapping_add(1_i64)));
            l.v50 = ((l.dest as i64).wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            l.v351 = l.v333;
            l.v10 = l.v319;
            l.v51 = ((l.v331 as i64) as u128);
            return Some(372);
        }
        372 => {
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            l.v106 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 373 } else { 376 });
        }
        373 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 374 } else { 375 });
        }
        374 => {
            let _ = free(&[0_i64]);
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(55);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v317 = 0_i64;
            l.v27 = ((l.a2 as i64) as u32);
            return Some(379);
        }
        379 => {
            return Some(if (2_i64 != 0_i64) { 380 } else { 537 });
        }
        380 => {
            l.v24 = (l.v10.wrapping_add(35_i64));
            return Some(381);
        }
        381 => {
            l.v151 = (4_i64.wrapping_mul((l.v8.wrapping_add(7182_i64))));
            l.v152 = -1_i64;
            return Some(382);
        }
        382 => {
            return Some(if (l.v151 == 0_i64) { 383 } else { 389 });
        }
        383 => {
            l.v152 = (l.v8.wrapping_add(7182_i64));
            return Some(384);
        }
        384 => {
            l.v16 = ((if (l.v24 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v24 = (l.v24.wrapping_sub(1_i64));
            return Some(if ((l.v16 as i64) != 0_i64) { 385 } else { 387 });
        }
        385 => {
            return Some(510);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v8 = (l.v8.wrapping_add(((8_i64.wrapping_mul(l.v152)).wrapping_add(7184_i64))));
            return Some(381);
        }
        388 => {
            return Some(389);
        }
        389 => {
            l.a5 = (((((l.a5 as i64) >> 8) << 8) | ((((if ((l.v27 as i64) > (l.v8.wrapping_add(((4_i64.wrapping_mul(l.v152)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v27 as i64) < (l.v8.wrapping_add(((4_i64.wrapping_mul(l.v152)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.v152 = (l.v152 as i64).wrapping_add(1_i64) as i64;
            l.v151 = (l.v151 as i64).wrapping_sub(4_i64);
            return Some(if (l.a5 == 1_i64) { 382 } else { 390 });
        }
        390 => {
            return Some(if (l.a5 != 0_i64) { 391 } else { 393 });
        }
        391 => {
            return Some(384);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v153 = ((l.v8.wrapping_add(((648_i64.wrapping_mul(l.v152)).wrapping_add(496_i64)))) as u64);
            l.v154 = ((l.v10.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v153 as i64) >= (l.v154 as i64)) { 394 } else { 395 });
        }
        394 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(395);
        }
        395 => {
            let _ = sub_a80670(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((200_i64.wrapping_mul((l.v153 as i64)))))]);
            l.v155 = (l.v10.wrapping_add(34_i64));
            return Some(if (l.v155 == 0_i64) { 396 } else { 398 });
        }
        396 => {
            return Some(397);
        }
        397 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(398);
        }
        398 => {
            l.v156 = (l.v10.wrapping_add(35_i64));
            return Some(399);
        }
        399 => {
            l.v157 = (4_i64.wrapping_mul((l.v155.wrapping_add(7182_i64))));
            l.v158 = -1_i64;
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part10(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if (l.v157 == 0_i64) { 401 } else { 407 });
        }
        401 => {
            l.v158 = (l.v155.wrapping_add(7182_i64));
            return Some(402);
        }
        402 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 403 } else { 405 });
        }
        403 => {
            return Some(397);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v155 = (l.v155.wrapping_add(((8_i64.wrapping_mul(l.v158)).wrapping_add(7184_i64))));
            return Some(399);
        }
        406 => {
            return Some(407);
        }
        407 => {
            l.v159 = (((if ((l.v27 as i64) > (l.v155.wrapping_add(((4_i64.wrapping_mul(l.v158)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v27 as i64) < (l.v155.wrapping_add(((4_i64.wrapping_mul(l.v158)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as u8);
            l.v158 = (l.v158 as i64).wrapping_add(1_i64) as i64;
            l.v157 = (l.v157 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v159 as i64) == 1_i64) { 400 } else { 408 });
        }
        408 => {
            l.v160 = (l.v159 as i64);
            return Some(if ((l.v159 as i64) != 0_i64) { 409 } else { 411 });
        }
        409 => {
            return Some(402);
        }
        410 => {
            return Some(411);
        }
        411 => {
            l.v290 = ((l.v26 as i64) != 0_i64);
            l.v161 = (648_i64.wrapping_mul(l.v158));
            l.v162 = (l.v155.wrapping_add(((648_i64.wrapping_mul(l.v158)).wrapping_add(8_i64))));
            return Some(if (l.v25 == -1_i64) { 412 } else { 418 });
        }
        412 => {
            l.v170 = (((l.v155.wrapping_add(((648_i64.wrapping_mul(l.v158)).wrapping_add(644_i64)))).wrapping_add(1_i64)) as u32);
            let _ = ((l.v162.wrapping_add(636_i64)), (l.v170 as i64));
            l.v163 = l.v317;
            return Some(if ((l.v170 as i64) >= 10_i64) { 413 } else { 414 });
        }
        413 => {
            let _ = ((l.v162.wrapping_add(641_i64)), 1_i64);
            return Some(414);
        }
        414 => {
            return Some(if ((l.a8.wrapping_add(35_i64)) == 2_i64) { 415 } else { 416 });
        }
        415 => {
            let _ = ((l.v162.wrapping_add(496_i64)), ((l.v326 as i64).wrapping_add(0_i64)));
            return Some(416);
        }
        416 => {
            return Some(571);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v163 = l.v317;
            return Some(if ((l.v9 as i64) == 0_i64) { 419 } else { 421 });
        }
        419 => {
            return Some(583);
        }
        420 => {
            return Some(421);
        }
        421 => {
            l.v164 = (l.v313.wrapping_add(0_i64));
            l.v165 = (2_i64 as u64);
            return Some(422);
        }
        422 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v164);
            l.v167 = ((l.v164.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v167 as i64) > 20_i64) { 423 } else { 425 });
        }
        423 => {
            let _ = (((l.dest as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            l.v172 = 0_i64;
            return Some(432);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v168 = (l.v164.wrapping_add(3_i64));
            l.v169 = ((l.v168 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v168 >= 0_i64) { 426 } else { 427 });
        }
        426 => {
            l.v169 = (2_i64 as u64);
            return Some(427);
        }
        427 => {
            return Some(if ((l.v169 as i64) == 0_i64) { 428 } else { 437 });
        }
        428 => {
            return Some(if ((((l.v164.wrapping_add(4_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 429 } else { 431 });
        }
        429 => {
            return Some(441);
        }
        430 => {
            return Some(431);
        }
        431 => {
            let _ = (((l.dest as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            l.v172 = 0_i64;
            return Some(432);
        }
        432 => {
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 433 } else { 435 });
        }
        433 => {
            return Some(541);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(583);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(if (((l.v169 as i64) != 1_i64) && ((l.v164.wrapping_add(5_i64)) > 64_i64)) { 438 } else { 440 });
        }
        438 => {
            let _ = (((l.dest as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            l.v172 = 0_i64;
            return Some(432);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part11(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d07d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e7d200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e95a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea1490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea1f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(if (l.v168 < 0_i64) { 442 } else { 443 });
        }
        442 => {
            l.v166 = 8_i64;
            return Some(444);
        }
        443 => {
            l.v166 = (l.v164.wrapping_add(5_i64));
            return Some(444);
        }
        444 => {
            l.v165 = ((l.v165 as i64).wrapping_add((l.v166.wrapping_add(((l.v167 as i64).wrapping_add(4_i64))))) as u64);
            l.v164 = (l.v164 as i64).wrapping_add(6_i64);
            return Some(if (l.v164 != ((l.v313.wrapping_add(0_i64)).wrapping_add((48_i64.wrapping_mul((l.v9 as i64)))))) { 422 } else { 445 });
        }
        445 => {
            return Some(if ((l.v9 as i64) > 32_i64) { 446 } else { 535 });
        }
        446 => {
            l.v20 = 19_i64;
            l.v171 = malloc(&[0_i64]);
            return Some(if (l.v171 != 0_i64) { 447 } else { 449 });
        }
        447 => {
            let _ = (l.v171, _mm_loadu_si128(&[0_i64]));
            let _ = ((l.v171.wrapping_add(15_i64)), 1937335659_i64);
            return Some(540);
        }
        448 => {
            return Some(449);
        }
        449 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(450);
        }
        450 => {
            let _ = sub_e7d200(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 451 } else { 454 });
        }
        451 => {
            l.v102 = ((0_i64.wrapping_add(0_i64)) as i8);
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            l.v312 = l.v322;
            return Some(452);
        }
        452 => {
            l.v27 = ((l.a2 as i64) as u32);
            return Some(309);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            l.v103 = (1_i64 as i8);
            l.v90 = l.v303;
            return Some(456);
        }
        456 => {
            let _ = sub_13d07d0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 457 } else { 459 });
        }
        457 => {
            l.v102 = ((0_i64.wrapping_add(0_i64)) as i8);
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            l.v312 = l.v322;
            l.v99 = (0_i64 as i8);
            return Some(285);
        }
        458 => {
            return Some(459);
        }
        459 => {
            let _ = sub_ea1490(&[0_i64, ((0_i64.wrapping_add(84_i64)).wrapping_add(0_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v20.wrapping_add(216_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v20.wrapping_add(224_i64))]); 0_i64 })]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 460 } else { 462 });
        }
        460 => {
            l.v102 = ((0_i64.wrapping_add(0_i64)) as i8);
            l.v312 = l.v329;
            let _ = (0_i64, 0_i64);
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            l.v99 = (0_i64 as i8);
            return Some(285);
        }
        461 => {
            return Some(462);
        }
        462 => {
            let _ = ((0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(5_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(7_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (l.v322, (l.v344 as i64));
            let _ = (0_i64, l.v358);
            l.v323 = (l.v355 as i64);
            let _ = sub_ea1f20(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((l.dest as i64).wrapping_add(0_i64)) == -1_i64) { 463 } else { 472 });
        }
        463 => {
            return Some(if (((l.dest as i64).wrapping_add(8_i64)) == 7_i64) { 464 } else { 468 });
        }
        464 => {
            l.v400 = (0_i64.wrapping_add(0_i64));
            l.v399 = ((l.v331 as i64) as i128);
            let _ = sub_e95a80(&[0_i64, 0_i64]);
            l.v98 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 465 } else { 466 });
        }
        465 => {
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            return Some(467);
        }
        466 => {
            let _ = ((l.v291.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v291, (0_i64.wrapping_add(1_i64)));
            l.v292 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v310, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(4_i64)));
            l.v312 = l.v322;
            return Some(467);
        }
        467 => {
            let _ = sub_653b00(&[0_i64]);
            return Some(469);
        }
        468 => {
            let _ = sub_e78350(&[(0_i64.wrapping_add(1_i64))]);
            l.v292 = -1_i64;
            l.v98 = (-1_i64 as i8);
            return Some(469);
        }
        469 => {
            return Some(if ((l.v103 as i64) != 0_i64) { 470 } else { 471 });
        }
        470 => {
            let _ = sub_653b00(&[0_i64]);
            return Some(471);
        }
        471 => {
            return Some(476);
        }
        472 => {
            l.v98 = (((l.dest as i64).wrapping_add(0_i64)) as i8);
            l.v312 = l.v333;
            let _ = (0_i64, 0_i64);
            let _ = (l.v291, ((l.dest as i64).wrapping_add(1_i64)));
            let _ = ((l.v291.wrapping_add(3_i64)), ((l.dest as i64).wrapping_add(1_i64)));
            l.v292 = ((l.dest as i64).wrapping_add(1_i64));
            let _ = (l.v310, (l.v331 as i64));
            return Some(if ((l.v103 as i64) != 0_i64) { 473 } else { 475 });
        }
        473 => {
            l.v99 = (0_i64 as i8);
            l.v27 = ((l.a2 as i64) as u32);
            return Some(316);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v27 = ((l.a2 as i64) as u32);
            l.v34 = l.v303;
            l.v105 = ((l.v315 as i64) as f64);
            return Some(477);
        }
        477 => {
            let _ = __writefsbyte(&[4294965404_i64, (l.v305 as i64)]);
            l.v107 = (__readfsqword(&[4294964304_i64]) as u64);
            let _ = __writefsqword(&[4294964304_i64, (l.v313.wrapping_add(0_i64))]);
            let _ = (((l.v105 as i64).wrapping_add(25_i64)), (l.v360.wrapping_add(9_i64)));
            l.v108 = ((l.v359 as i64) as i128);
            let _ = (((l.v105 as i64).wrapping_add(16_i64)), _mm_load_si128(&[l.v360]));
            let _ = ((l.v105 as i64), (l.v108 as i64));
            let _ = __writefsbyte(&[4294964257_i64, (((l.v343 as i64) as u8) as i64)]);
            let _ = (((l.v105 as i64).wrapping_add(46_i64)), (l.v346 as i64));
            let _ = (((l.v105 as i64).wrapping_add(42_i64)), (l.v345 as i64));
            l.v109 = (((l.v34.wrapping_add(72_i64)).wrapping_add(1_i64)).wrapping_add(1_i64));
            let _ = (((l.v34.wrapping_add(72_i64)).wrapping_add(1_i64)), l.v109);
            l.v10 = l.v319;
            return Some(if (l.v109 != 0_i64) { 478 } else { 515 });
        }
        478 => {
            l.v110 = ((l.v34.wrapping_add(84_i64)).wrapping_add(0_i64));
            return Some(if (((l.v110.wrapping_add(2_i64)).wrapping_add(635_i64)) == 0_i64) { 479 } else { 513 });
        }
        479 => {
            l.v111 = (l.v110.wrapping_add(4_i64));
            return Some(if (l.v111 == 0_i64) { 480 } else { 481 });
        }
        _ => None,
    }
}

// split-helper 13/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part12(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ab70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e80c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v111 = (l.v110.wrapping_add(3_i64));
            return Some(481);
        }
        481 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_1e4ab70(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 482 } else { 483 });
        }
        482 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(483);
        }
        483 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) > (((l.v34.wrapping_add(4_i64)).wrapping_add(0_i64)).wrapping_shr((1_i64 as u32)))) { 484 } else { 486 });
        }
        484 => {
            return Some(516);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(487);
        }
        487 => {
            return Some(if ((l.v98 as i64) == -1_i64) { 488 } else { 496 });
        }
        488 => {
            l.v378 = (_mm_load_si128(&[l.v310]) as i128);
            let _ = __writefsqword(&[4294965392_i64, l.src]);
            l.v9 = (((l.v378 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v313.wrapping_add(0_i64)), ((l.v378 as i64).wrapping_add(0_i64)));
            l.v21 = l.v301;
            return Some(if ((l.v357 as i64) != 0_i64) { 489 } else { 490 });
        }
        489 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(490);
        }
        490 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v119 = (l.v348.wrapping_add(0_i64));
            return Some(if ((l.v348.wrapping_add(0_i64)) != -1_i64) { 491 } else { 495 });
        }
        491 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 492 } else { 494 });
        }
        492 => {
            l.v118 = -1_i64;
            return Some(501);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(507);
        }
        496 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v98 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v291);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v291.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v292);
            l.v116 = (_mm_load_si128(&[0_i64]) as i128);
            l.v117 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_load_si128(&[l.v310]));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v116 as i64));
            let _ = ((0_i64.wrapping_add(6_i64)), (l.v117 as i64));
            l.v322 = l.v312;
            let _ = __writefsqword(&[4294964304_i64, (l.v107 as i64)]);
            let _ = sub_e80c00(&[0_i64, 0_i64, ((0_i64.wrapping_add(3_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(4_i64)).wrapping_add(0_i64))]);
            let _ = __writefsqword(&[4294964304_i64, (l.v313.wrapping_add(0_i64))]);
            let _ = sub_e71e80(&[0_i64]);
            let _ = __writefsqword(&[4294965392_i64, l.src]);
            l.v9 = ((l.v379 as i64) as u64);
            l.v118 = l.v377;
            let _ = ((l.v313.wrapping_add(0_i64)), ((l.v378 as i64).wrapping_add(1_i64)));
            l.v292 = ((l.v378 as i64).wrapping_add(0_i64));
            return Some(if ((l.v357 as i64) != 0_i64) { 497 } else { 498 });
        }
        497 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(498);
        }
        498 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v119 = (l.v348.wrapping_add(0_i64));
            l.v21 = l.v301;
            return Some(if ((l.v348.wrapping_add(0_i64)) != -1_i64) { 499 } else { 503 });
        }
        499 => {
            l.v29 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 500 } else { 502 });
        }
        500 => {
            return Some(501);
        }
        501 => {
            let _ = free(&[0_i64]);
            return Some(502);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(if (l.v118 != -1_i64) { 504 } else { 506 });
        }
        504 => {
            return Some(120);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(508);
        }
        508 => {
            l.v318 = l.v407;
            l.v317 = l.v408;
            l.v8 = (l.v10.wrapping_add(34_i64));
            l.v26 = ((if (l.v406 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v25 = l.v292;
            return Some(if (l.v8 == 0_i64) { 509 } else { 511 });
        }
        509 => {
            return Some(510);
        }
        510 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, l.a5, l.a6]);
            return Some(511);
        }
        511 => {
            return Some(379);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(514);
        }
        514 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(515);
        }
        515 => {
            return Some(516);
        }
        516 => {
            l.v112 = ((l.v34.wrapping_add(84_i64)).wrapping_add(0_i64));
            return Some(if (((l.v112.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 517 } else { 519 });
        }
        517 => {
            return Some(514);
        }
        518 => {
            return Some(519);
        }
        519 => {
            l.v113 = (l.v112.wrapping_add(4_i64));
            return Some(if (l.v113 == 0_i64) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part13(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v113 = (l.v112.wrapping_add(3_i64));
            return Some(521);
        }
        521 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 522 } else { 532 });
        }
        522 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 523 } else { 531 });
        }
        523 => {
            return Some(524);
        }
        524 => {
            l.v114 = ((l.v34.wrapping_add(84_i64)).wrapping_add(0_i64));
            return Some(if (((l.v114.wrapping_add(2_i64)).wrapping_add(635_i64)) == 0_i64) { 525 } else { 529 });
        }
        525 => {
            l.v115 = (l.v114.wrapping_add(4_i64));
            return Some(if (l.v115 == 0_i64) { 526 } else { 527 });
        }
        526 => {
            l.v115 = (l.v114.wrapping_add(3_i64));
            return Some(527);
        }
        527 => {
            let _ = sub_1e48bd0(&[0_i64, 0_i64, 0_i64]);
            return Some(487);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(514);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(533);
        }
        532 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 7_i64);
            return Some(533);
        }
        533 => {
            let _ = sub_e71e80(&[0_i64]);
            return Some(524);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(537);
        }
        536 => {
            return Some(379);
        }
        537 => {
            return Some(if ((l.v165 as i64) > 512_i64) { 538 } else { 582 });
        }
        538 => {
            l.v20 = 15_i64;
            l.v171 = malloc(&[0_i64]);
            return Some(if (l.v171 != 0_i64) { 539 } else { 579 });
        }
        539 => {
            let _ = qmemcpy(&[l.v171, ("state too large".as_ptr() as i64), 15_i64]);
            return Some(540);
        }
        540 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v20);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v171);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v20);
            l.v163 = l.v317;
            return Some(541);
        }
        541 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((l.dest as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v331 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v173 = (l.v10.wrapping_add(30_i64));
            return Some(if (l.v173 == (l.v10.wrapping_add(28_i64))) { 542 } else { 543 });
        }
        542 => {
            let _ = sub_224400(&[(0_i64.wrapping_add(28_i64))]);
            return Some(543);
        }
        543 => {
            l.v174 = (l.v10.wrapping_add(29_i64));
            l.v161 = (3_i64.wrapping_mul(l.v173));
            l.v158 = l.v424;
            let _ = ((l.v174.wrapping_add(((8_i64.wrapping_mul(l.v161)).wrapping_add(16_i64)))), l.v424);
            let _ = ((l.v174.wrapping_add((8_i64.wrapping_mul(l.v161)))), _mm_loadu_si128(&[(l.v423 as i64)]));
            let _ = ((l.v10.wrapping_add(30_i64)), (l.v173.wrapping_add(1_i64)));
            l.v174 = (((((l.v174 as i64) >> 32) << 32) | ((((l.v162.wrapping_add(636_i64)).wrapping_add(1_i64)) as u32) as i64)));
            let _ = ((l.v162.wrapping_add(636_i64)), l.v174);
            return Some(if (l.v174 > 9_i64) { 544 } else { 554 });
        }
        544 => {
            let _ = ((l.v162.wrapping_add(641_i64)), 1_i64);
            l.v175 = (l.v313.wrapping_add(0_i64));
            return Some(if ((l.a8.wrapping_add(35_i64)) != 2_i64) { 545 } else { 547 });
        }
        545 => {
            return Some(558);
        }
        546 => {
            return Some(547);
        }
        547 => {
            return Some(548);
        }
        548 => {
            let _ = ((l.v162.wrapping_add(496_i64)), ((l.v326 as i64).wrapping_add(0_i64)));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 549 } else { 551 });
        }
        549 => {
            return Some(562);
        }
        550 => {
            return Some(551);
        }
        551 => {
            return Some(552);
        }
        552 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(562);
        }
        553 => {
            return Some(554);
        }
        554 => {
            l.v175 = (l.v313.wrapping_add(0_i64));
            return Some(if ((l.a8.wrapping_add(35_i64)) == 2_i64) { 555 } else { 557 });
        }
        555 => {
            return Some(548);
        }
        556 => {
            return Some(557);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 559 } else { 561 });
        }
        559 => {
            return Some(552);
        }
        _ => None,
    }
}

// split-helper 15/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part14(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a79e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a816a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            return Some(562);
        }
        562 => {
            l.v176 = (l.v175.wrapping_add(4_i64));
            return Some(563);
        }
        563 => {
            return Some(if ((l.v176.wrapping_sub(4_i64)) != 0_i64) { 564 } else { 565 });
        }
        564 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v176.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(565);
        }
        565 => {
            return Some(if ((l.v176.wrapping_sub(1_i64)) > 0_i64) { 566 } else { 567 });
        }
        566 => {
            let _ = free(&[0_i64]);
            return Some(567);
        }
        567 => {
            l.v176 = (l.v176 as i64).wrapping_add(6_i64);
            l.v9 = (l.v9 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v9 as i64) != 0_i64) { 563 } else { 568 });
        }
        568 => {
            return Some(if (l.v25 != 0_i64) { 569 } else { 570 });
        }
        569 => {
            let _ = free(&[0_i64]);
            return Some(570);
        }
        570 => {
            return Some(571);
        }
        571 => {
            let _ = sub_a816a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v163 != 0_i64) { 572 } else { 577 });
        }
        572 => {
            l.v200 = (l.v318.wrapping_add(8_i64));
            return Some(573);
        }
        573 => {
            return Some(if ((l.v200.wrapping_sub(1_i64)) != 0_i64) { 574 } else { 575 });
        }
        574 => {
            let _ = free(&[0_i64]);
            return Some(575);
        }
        575 => {
            l.v200 = (l.v200 as i64).wrapping_add(5_i64);
            l.v163 = (l.v163 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v163 != 0_i64) { 573 } else { 576 });
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(769);
        }
        578 => {
            return Some(579);
        }
        579 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(580);
        }
        580 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(455);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(583);
        }
        583 => {
            l.v297 = l.v25;
            let _ = ((l.v162.wrapping_add(636_i64)), 0_i64);
            l.v177 = (l.v162.wrapping_add(216_i64));
            l.v178 = (l.v162.wrapping_add(224_i64));
            return Some(if (l.v178 != 0_i64) { 584 } else { 591 });
        }
        584 => {
            l.v179 = (l.v177.wrapping_add(4_i64));
            return Some(585);
        }
        585 => {
            return Some(if ((l.v179.wrapping_sub(4_i64)) != 0_i64) { 586 } else { 587 });
        }
        586 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v179.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(587);
        }
        587 => {
            return Some(if ((l.v179.wrapping_sub(1_i64)) > 0_i64) { 588 } else { 589 });
        }
        588 => {
            let _ = free(&[0_i64]);
            return Some(589);
        }
        589 => {
            l.v179 = (l.v179 as i64).wrapping_add(6_i64);
            l.v178 = (l.v178 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v178 != 0_i64) { 585 } else { 590 });
        }
        590 => {
            return Some(591);
        }
        591 => {
            return Some(if ((l.v162.wrapping_add(208_i64)) != 0_i64) { 592 } else { 593 });
        }
        592 => {
            let _ = free(&[0_i64]);
            return Some(593);
        }
        593 => {
            let _ = ((l.v162.wrapping_add(208_i64)), l.v297);
            l.v180 = (l.v313.wrapping_add(0_i64));
            let _ = ((l.v162.wrapping_add(216_i64)), (l.v313.wrapping_add(0_i64)));
            let _ = ((l.v162.wrapping_add(224_i64)), (l.v9 as i64));
            return Some(if ((l.a8.wrapping_add(35_i64)) == 2_i64) { 594 } else { 595 });
        }
        594 => {
            let _ = ((l.v162.wrapping_add(496_i64)), ((l.v326 as i64).wrapping_add(0_i64)));
            return Some(595);
        }
        595 => {
            l.v326 = ((l.v162.wrapping_add(512_i64)) as i128);
            l.v298 = ((l.v162.wrapping_add(528_i64)) as f64);
            l.v181 = ((0_i64.wrapping_add(4_i64)) as u128);
            l.v182 = ((l.v162.wrapping_add(512_i64)) as i128);
            l.v183 = ((l.v162.wrapping_add(528_i64)) as i128);
            let _ = ((l.v162.wrapping_add(592_i64)), (l.v162.wrapping_add(544_i64)));
            let _ = ((l.v162.wrapping_add(576_i64)), (l.v183 as i64));
            let _ = ((l.v162.wrapping_add(560_i64)), (l.v182 as i64));
            let _ = sub_a724b0(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(512_i64))]);
            l.v184 = ((l.dest as i64) as i128);
            l.v185 = (_mm_loadu_si128(&[(l.v331 as i64)]) as i128);
            let _ = ((l.v162.wrapping_add(544_i64)), 0_i64);
            let _ = ((l.v162.wrapping_add(528_i64)), (l.v185 as i64));
            let _ = ((l.v162.wrapping_add(512_i64)), (l.v184 as i64));
            let _ = (0_i64, _mm_loadu_si128(&[(l.v162.wrapping_add(232_i64))]));
            let _ = ((l.v162.wrapping_add(232_i64)), 0_i64);
            let _ = ((l.v162.wrapping_add(240_i64)), 8_i64);
            let _ = ((l.v162.wrapping_add(248_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(if (((l.v181 as i64).wrapping_add(1_i64)) != 0_i64) { 596 } else { 601 });
        }
        596 => {
            l.v186 = (408_i64.wrapping_mul(((l.v181 as i64).wrapping_add(1_i64))));
            l.v187 = 0_i64;
            return Some(597);
        }
        597 => {
            let _ = sub_a79e80(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v162.wrapping_add(216_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v162.wrapping_add(224_i64))]); 0_i64 })]);
            return Some(if (((l.v181 as i64).wrapping_add(1_i64)) == (0_i64.wrapping_add(0_i64))) { 598 } else { 599 });
        }
        598 => {
            let _ = sub_1a3f20(&[0_i64]);
            return Some(599);
        }
        599 => {
            l.v188 = (0_i64.wrapping_add(1_i64));
            l.v189 = (_mm_loadu_si128(&[(l.dest as i64)]) as i128);
            l.v190 = (_mm_loadu_si128(&[(l.v331 as i64)]) as i128);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add((l.v187.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v188.wrapping_add((l.v187.wrapping_add(16_i64)))), (l.v190 as i64));
            let _ = ((l.v188.wrapping_add(l.v187)), (l.v189 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (((l.v181 as i64).wrapping_add(1_i64)).wrapping_add(1_i64)));
            l.v187 = (l.v187 as i64).wrapping_add(48_i64);
            l.v186 = (l.v186 as i64).wrapping_sub(408_i64);
            l.v181 = (__PAIR128__(&[(((l.v181 as i64).wrapping_add(1_i64)).wrapping_add(1_i64)), ((l.v181 as i64).wrapping_add(408_i64))]) as u128);
            return Some(if (l.v186 != 0_i64) { 597 } else { 600 });
        }
        _ => None,
    }
}

// split-helper 16/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part15(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a41b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a85f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            let _ = ((l.v162.wrapping_add(248_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v162.wrapping_add(232_i64)), 0_i64);
            l.v191 = (((l.v162.wrapping_add(528_i64)).wrapping_sub((l.v298 as i64))) as f64);
            let _ = (l.v310, _mm_sub_pd(&[(l.v162.wrapping_add(512_i64)), (l.v326 as i64)]));
            let _ = (0_i64, (l.v191 as i64));
            return Some(if ((l.v300 as i64) == 0_i64) { 602 } else { 630 });
        }
        602 => {
            l.v192 = l.v318;
            l.v193 = (l.v318.wrapping_add((40_i64.wrapping_mul(l.v317))));
            return Some(if (l.v317 != 0_i64) { 603 } else { 620 });
        }
        603 => {
            l.v192 = (l.v318.wrapping_add(40_i64));
            return Some(604);
        }
        604 => {
            return Some(if true { 605 } else { 619 });
        }
        605 => {
            l.v197 = (l.v192.wrapping_sub(5_i64));
            return Some(if (l.v197 == -1_i64) { 606 } else { 608 });
        }
        606 => {
            return Some(619);
        }
        607 => {
            return Some(608);
        }
        608 => {
            l.v199 = ((l.v192.wrapping_sub(4_i64)) as f64);
            l.v198 = ((l.v162.wrapping_add(304_i64)) as u64);
            return Some(if ((l.v198 as i64) < 8_i64) { 609 } else { 612 });
        }
        609 => {
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), (l.v192.wrapping_sub(1_i64)));
            l.dest = ((l.v192.wrapping_sub(24_i64)) as i128);
            return Some(if ((l.v198 as i64) == (l.v162.wrapping_add(288_i64))) { 610 } else { 611 });
        }
        610 => {
            let _ = (((l.v326 as i64).wrapping_add(0_i64)), (l.v199 as i64));
            let _ = sub_1a41b0(&[(0_i64.wrapping_add(288_i64))]);
            l.v199 = (((l.v326 as i64).wrapping_add(0_i64)) as f64);
            return Some(611);
        }
        611 => {
            l.v194 = (l.v162.wrapping_add(296_i64));
            l.v195 = (5_i64.wrapping_mul((l.v198 as i64)));
            let _ = ((l.v194.wrapping_add((8_i64.wrapping_mul(l.v195)))), l.v197);
            let _ = ((l.v194.wrapping_add(((8_i64.wrapping_mul(l.v195)).wrapping_add(8_i64)))), (l.v199 as i64));
            let _ = ((l.v194.wrapping_add(((8_i64.wrapping_mul(l.v195)).wrapping_add(16_i64)))), (l.dest as i64));
            let _ = ((l.v194.wrapping_add(((8_i64.wrapping_mul(l.v195)).wrapping_add(32_i64)))), ((l.v331 as i64).wrapping_add(0_i64)));
            let _ = ((l.v162.wrapping_add(304_i64)), ((l.v198 as i64).wrapping_add(1_i64)));
            return Some(615);
        }
        612 => {
            return Some(if (l.v197 != 0_i64) { 613 } else { 614 });
        }
        613 => {
            let _ = free(&[0_i64]);
            return Some(614);
        }
        614 => {
            return Some(615);
        }
        615 => {
            l.v196 = (l.v192.wrapping_sub(40_i64));
            l.v192 = (l.v192 as i64).wrapping_add(40_i64);
            return Some(if ((l.v196.wrapping_add(40_i64)) == l.v193) { 616 } else { 618 });
        }
        616 => {
            return Some(627);
        }
        617 => {
            return Some(618);
        }
        618 => {
            return Some(604);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(if (l.v193 != l.v192) { 621 } else { 626 });
        }
        621 => {
            l.v201 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v193.wrapping_sub(l.v192)).wrapping_div(_d) } }) as u64);
            l.v202 = (l.v192.wrapping_add(8_i64));
            return Some(622);
        }
        622 => {
            return Some(if ((l.v202.wrapping_sub(1_i64)) != 0_i64) { 623 } else { 624 });
        }
        623 => {
            let _ = free(&[0_i64]);
            return Some(624);
        }
        624 => {
            l.v202 = (l.v202 as i64).wrapping_add(5_i64);
            l.v201 = (l.v201 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v201 as i64) != 0_i64) { 622 } else { 625 });
        }
        625 => {
            return Some(626);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(if (!((l.v290 as i64) != 0_i64)) { 628 } else { 629 });
        }
        628 => {
            let _ = free(&[0_i64]);
            return Some(629);
        }
        629 => {
            return Some(630);
        }
        630 => {
            l.v203 = l.v319;
            let _ = sub_a85f90(&[0_i64, (l.a2 as i64), 0_i64]);
            l.v207 = (l.v203.wrapping_add(34_i64));
            return Some(if (l.v207 == 0_i64) { 631 } else { 633 });
        }
        631 => {
            return Some(761);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v205 = (l.v203.wrapping_add(35_i64));
            return Some(634);
        }
        634 => {
            return Some(if (2_i64 != 0_i64) { 635 } else { 742 });
        }
        635 => {
            l.v206 = ((l.v207.wrapping_add(7182_i64)) as u64);
            l.v208 = (4_i64.wrapping_mul((l.v207.wrapping_add(7182_i64))));
            l.v204 = -1_i64;
            return Some(636);
        }
        636 => {
            return Some(if (2_i64 != 0_i64) { 637 } else { 737 });
        }
        637 => {
            return Some(if (l.v208 != 0_i64) { 638 } else { 734 });
        }
        638 => {
            l.v209 = (((if ((l.a2 as i64) > (l.v207.wrapping_add(((4_i64.wrapping_mul(l.v204)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.a2 as i64) < (l.v207.wrapping_add(((4_i64.wrapping_mul(l.v204)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as u8);
            l.v204 = (l.v204 as i64).wrapping_add(1_i64) as i64;
            l.v208 = (l.v208 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v209 as i64) == 1_i64) { 639 } else { 641 });
        }
        639 => {
            return Some(636);
        }
        _ => None,
    }
}

// split-helper 17/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part16(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_13a4d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a5080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            l.v206 = ((l.v209 as i64) as u64);
            return Some(if ((l.v209 as i64) == 0_i64) { 642 } else { 733 });
        }
        642 => {
            l.v205 = (648_i64.wrapping_mul(l.v204));
            l.v210 = ((l.v207.wrapping_add(((648_i64.wrapping_mul(l.v204)).wrapping_add(496_i64)))) as u64);
            l.v206 = ((l.v203.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v210 as i64) >= (l.v206 as i64)) { 643 } else { 644 });
        }
        643 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(644);
        }
        644 => {
            l.v211 = (l.v203.wrapping_add(1_i64));
            l.v204 = (200_i64.wrapping_mul((l.v210 as i64)));
            return Some(if ((l.v211.wrapping_add(((200_i64.wrapping_mul((l.v210 as i64))).wrapping_add(192_i64)))) != 1_i64) { 645 } else { 647 });
        }
        645 => {
            return Some(743);
        }
        646 => {
            return Some(647);
        }
        647 => {
            l.v212 = (l.v203.wrapping_add(8_i64));
            l.v213 = ((l.v203.wrapping_add(11_i64)) as u64);
            return Some(if ((l.v212 == 0_i64) && ((l.v213 as i64) == 0_i64)) { 648 } else { 650 });
        }
        648 => {
            return Some(743);
        }
        649 => {
            return Some(650);
        }
        650 => {
            l.v214 = (l.v207.wrapping_add((l.v205.wrapping_add(8_i64))));
            l.v215 = (l.v204.wrapping_add(l.v211));
            l.v354 = ((l.v207.wrapping_add((l.v205.wrapping_add(520_i64)))) as f64);
            let _ = (((l.v326 as i64).wrapping_add(0_i64)), (l.v207.wrapping_add((l.v205.wrapping_add(528_i64)))));
            l.v353 = ((l.v207.wrapping_add((l.v205.wrapping_add(536_i64)))) as f64);
            let _ = ((l.v216 as i64), sub_13a4d40(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v207.wrapping_add((l.v205.wrapping_add(544_i64))))]); 0_i64 })]));
            let _ = (l.v352, (l.v216 as i64));
            let _ = (((l.v221 as i64).wrapping_add(0_i64)), sub_13a5080(&[0_i64, 0_i64, 0_i64, 0_i64]));
            l.v222 = ((l.v221 as i64) as i128);
            l.v223 = (_mm_and_pd(&[0_i64, (l.v221 as i64)]) as i128);
            let _ = (((l.v221 as i64).wrapping_add(0_i64)), (l.v215.wrapping_add(136_i64)));
            l.v224 = ((l.v215.wrapping_add(144_i64)) as f64);
            l.v361 = (_mm_and_pd(&[l.v352, 0_i64]) as i128);
            let _ = (((l.v225 as i64).wrapping_add(1_i64)), ((l.v361 as i64).wrapping_add(1_i64)));
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), ((((l.v361 as i64).wrapping_add(0_i64)).wrapping_mul((l.v224 as i64))).wrapping_add((((l.v221 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v223 as i64).wrapping_add(0_i64)))))));
            l.v362 = ((l.v223 as i64) as i128);
            let _ = (((l.v226 as i64).wrapping_add(1_i64)), ((l.v223 as i64).wrapping_add(1_i64)));
            let _ = (((l.v226 as i64).wrapping_add(0_i64)), ((((l.v223 as i64).wrapping_add(0_i64)).wrapping_mul((l.v224 as i64))).wrapping_add((((l.v361 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v221 as i64).wrapping_add(0_i64)))))));
            let _ = (((l.v221 as i64).wrapping_add(0_i64)), (l.v215.wrapping_add(120_i64)));
            l.v227 = ((l.v215.wrapping_add(128_i64)) as f64);
            let _ = (((l.v223 as i64).wrapping_add(1_i64)), (l.v352.wrapping_add(1_i64)));
            let _ = (((l.v223 as i64).wrapping_add(0_i64)), ((l.v352.wrapping_mul((l.v227 as i64))).wrapping_add(((((l.v222 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v221 as i64).wrapping_add(0_i64)))).wrapping_add((l.v354 as i64))))));
            let _ = (l.v347, (l.v223 as i64));
            l.v363 = ((l.v222 as i64) as i128);
            l.v315 = ((((l.v227 as i64).wrapping_mul(((l.v222 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v353 as i64).wrapping_sub((((l.v221 as i64).wrapping_add(0_i64)).wrapping_mul(l.v352)))))) as f64);
            l.v343 = (((l.v215.wrapping_add(152_i64)).wrapping_add(((l.v326 as i64).wrapping_add(0_i64)))) as f64);
            l.v369 = (l.v203.wrapping_add(9_i64));
            l.v205 = (l.v203.wrapping_add(10_i64));
            l.v304 = l.v205;
            l.v370 = (l.v203.wrapping_add(7_i64));
            l.v228 = (l.v370.wrapping_add((56_i64.wrapping_mul(l.v212))));
            l.v229 = (_mm_cmpunord_sd(&[(l.v226 as i64), (l.v226 as i64)]) as i128);
            let _ = (((l.v230 as i64).wrapping_add(1_i64)), ((l.v361 as i64).wrapping_add(1_i64)));
            let _ = (((l.v230 as i64).wrapping_add(0_i64)), fmax(&[((l.v225 as i64).wrapping_add(0_i64)), ((l.v226 as i64).wrapping_add(0_i64))]));
            l.v422 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v229 as i64), (l.v230 as i64)]), _mm_and_pd(&[(l.v229 as i64), (l.v225 as i64)])]) as i128);
            l.v302 = ((((l.v326 as i64).wrapping_add(0_i64)).wrapping_add(((3.5_f64).to_bits() as i64))) as f64);
            l.v204 = 0_i64;
            l.v306 = (((0.0_f64).to_bits() as i64) as f64);
            l.v308 = (((0.0_f64).to_bits() as i64) as f64);
            l.v299 = (((l.v225 as i64).wrapping_add(0_i64)) as f64);
            let _ = (l.v313, (l.v226 as i64));
            l.v368 = l.v212;
            l.v367 = l.v214;
            return Some(651);
        }
        651 => {
            return Some(if true { 652 } else { 732 });
        }
        652 => {
            return Some(if (l.v212 != 0_i64) { 653 } else { 698 });
        }
        653 => {
            l.src = (((((l.src as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v231 = l.v370;
            return Some(654);
        }
        654 => {
            return Some(655);
        }
        655 => {
            return Some(if true { 656 } else { 671 });
        }
        656 => {
            l.v205 = l.v231;
            l.v231 = (l.v231 as i64).wrapping_add(56_i64);
            return Some(if (((l.v213 as i64) == 0_i64) || ((l.v205.wrapping_add(48_i64)) == 0_i64)) { 657 } else { 667 });
        }
        657 => {
            l.v232 = (l.v205 as i128);
            l.v233 = ((l.v205.wrapping_add(24_i64)) as f64);
            return Some(if ((((l.v225 as i64).wrapping_add(0_i64)).wrapping_add(((l.v233 as i64).wrapping_sub(fabs(&[(l.v347.wrapping_add(((l.v308 as i64).wrapping_sub(((l.v232 as i64).wrapping_add(0_i64))))))]))))) > ((0.0_f64).to_bits() as i64)) { 658 } else { 666 });
        }
        658 => {
            l.v234 = ((l.v205.wrapping_add(16_i64)) as i128);
            l.v235 = ((l.v205.wrapping_add(40_i64)) as f64);
            return Some(if ((((l.v226 as i64).wrapping_add(0_i64)).wrapping_add(((l.v235 as i64).wrapping_sub(fabs(&[((l.v315 as i64).wrapping_add(((l.v306 as i64).wrapping_sub(((l.v234 as i64).wrapping_add(0_i64))))))]))))) > ((0.0_f64).to_bits() as i64)) { 659 } else { 665 });
        }
        659 => {
            l.v236 = ((l.v205.wrapping_add(32_i64)) as f64);
            l.v237 = (((l.v205.wrapping_add(8_i64)).wrapping_add((l.v236 as i64))) as f64);
            return Some(if (((l.v326 as i64).wrapping_add(0_i64)) < (l.v237 as i64)) { 660 } else { 664 });
        }
        660 => {
            l.v238 = (((l.v205.wrapping_add(8_i64)).wrapping_sub((l.v236 as i64))) as f64);
            return Some(if (((l.v238 as i64) < (l.v343 as i64)) && (((l.v237 as i64).wrapping_sub(((l.v326 as i64).wrapping_add(0_i64)))) > ((3.5_f64).to_bits() as i64))) { 661 } else { 663 });
        }
        661 => {
            return Some(671);
        }
        662 => {
            return Some(663);
        }
        663 => {
            return Some(664);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(667);
        }
        667 => {
            return Some(if (l.v231 == l.v228) { 668 } else { 670 });
        }
        668 => {
            return Some(700);
        }
        669 => {
            return Some(670);
        }
        670 => {
            return Some(655);
        }
        671 => {
            l.v314 = l.v204;
            l.v205 = (l.v215.wrapping_add(40_i64));
            return Some(if (l.v205 != 0_i64) { 672 } else { 695 });
        }
        672 => {
            l.v239 = (l.v215.wrapping_add(32_i64));
            l.v205 = (l.v239.wrapping_add((408_i64.wrapping_mul(l.v205))));
            l.v206 = ((l.v214.wrapping_add(248_i64)) as u64);
            l.v240 = (0_i64 as u64);
            return Some(673);
        }
        673 => {
            l.v241 = ((l.v206 as i64) as u64);
            return Some(if ((l.v240 as i64) > (l.v206 as i64)) { 674 } else { 675 });
        }
        674 => {
            l.v241 = ((l.v240 as i64) as u64);
            return Some(675);
        }
        675 => {
            l.v242 = ((48_i64.wrapping_mul(0_i64)).wrapping_add(16_i64));
            l.v239 = (l.v239 as i64).wrapping_add(408_i64);
            return Some(676);
        }
        676 => {
            return Some(if true { 677 } else { 690 });
        }
        677 => {
            return Some(if (((l.v240 as i64).wrapping_sub((l.v241 as i64))) == 1_i64) { 678 } else { 679 });
        }
        678 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(679);
        }
        679 => {
            l.v243 = (l.v214.wrapping_add(240_i64));
            l.v244 = (((l.v243.wrapping_add((l.v242.wrapping_sub(8_i64)))).wrapping_add(((l.v326 as i64).wrapping_add(0_i64)))) as f64);
            return Some(if ((((l.v237 as i64).wrapping_sub((l.v244 as i64))) > ((3.5_f64).to_bits() as i64)) && (((l.v244 as i64) < (l.v237 as i64)) && ((l.v238 as i64) < ((l.v244 as i64).wrapping_add((l.v239.wrapping_sub(40_i64))))))) { 680 } else { 686 });
        }
        _ => None,
    }
}

// split-helper 18/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part17(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpgt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a75e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a86740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v245 = ((l.v239.wrapping_sub(48_i64)) as f64);
            l.v246 = ((l.v239.wrapping_sub(32_i64)) as f64);
            l.v247 = ((l.v243.wrapping_add((l.v242.wrapping_sub(16_i64)))) as f64);
            l.v248 = ((l.v243.wrapping_add(l.v242)) as f64);
            let _ = (((l.v249 as i64).wrapping_add(0_i64)), ((l.v352.wrapping_mul((l.v248 as i64))).wrapping_add(((((l.v363 as i64).wrapping_add(0_i64)).wrapping_mul((l.v247 as i64))).wrapping_add(((l.v354 as i64).wrapping_add((l.v308 as i64))))))));
            l.v250 = (((((((l.v361 as i64).wrapping_add(0_i64)).wrapping_mul((l.v246 as i64))).wrapping_add((((l.v362 as i64).wrapping_add(0_i64)).wrapping_mul((l.v245 as i64))))).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((l.v233 as i64).wrapping_sub(fabs(&[(((l.v249 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v232 as i64).wrapping_add(0_i64))))]))))) as f64);
            return Some(if ((l.v250 as i64) > ((0.0_f64).to_bits() as i64)) { 681 } else { 685 });
        }
        681 => {
            let _ = (((l.v251 as i64).wrapping_add(0_i64)), (((l.v248 as i64).wrapping_mul(((l.v363 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v353 as i64).wrapping_add(((l.v306 as i64).wrapping_sub(((l.v247 as i64).wrapping_mul(l.v352)))))))));
            l.v252 = ((((((l.v246 as i64).wrapping_mul(((l.v362 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v245 as i64).wrapping_mul(((l.v361 as i64).wrapping_add(0_i64)))))).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((l.v235 as i64).wrapping_sub(fabs(&[(((l.v251 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v234 as i64).wrapping_add(0_i64))))]))))) as f64);
            return Some(if ((l.v252 as i64) > ((0.0_f64).to_bits() as i64)) { 682 } else { 684 });
        }
        682 => {
            return Some(690);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(685);
        }
        685 => {
            return Some(686);
        }
        686 => {
            l.v242 = (l.v242 as i64).wrapping_add(48_i64);
            l.v240 = (l.v240 as i64).wrapping_add(1_i64) as u64;
            l.v29 = ((if (l.v239 == l.v205) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v239 = (l.v239 as i64).wrapping_add(408_i64);
            return Some(if ((l.v29 as i64) != 0_i64) { 687 } else { 689 });
        }
        687 => {
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v299 as i64));
            let _ = (((l.v226 as i64).wrapping_add(0_i64)), (l.v313.wrapping_add(0_i64)));
            return Some(696);
        }
        688 => {
            return Some(689);
        }
        689 => {
            return Some(676);
        }
        690 => {
            return Some(if ((l.v252 as i64) <= (l.v250 as i64)) { 691 } else { 692 });
        }
        691 => {
            l.v254 = ((_mm_cmpgt_sd(&[(l.v234 as i64), (l.v251 as i64)]).wrapping_add(0_i64)) as f64);
            l.v306 = (((l.v306 as i64).wrapping_add((((!(l.v254 as i64)) & (l.v252 as i64)) | (((l.v252 as i64).wrapping_neg()) & (l.v254 as i64))))) as f64);
            return Some(693);
        }
        692 => {
            l.v253 = ((_mm_cmpgt_sd(&[(l.v232 as i64), (l.v249 as i64)]).wrapping_add(0_i64)) as f64);
            l.v308 = (((l.v308 as i64).wrapping_add((((!(l.v253 as i64)) & (l.v250 as i64)) | (((l.v250 as i64).wrapping_neg()) & (l.v253 as i64))))) as f64);
            return Some(693);
        }
        693 => {
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v299 as i64));
            let _ = (((l.v226 as i64).wrapping_add(0_i64)), (l.v313.wrapping_add(0_i64)));
            l.v241 = ((((((l.v241 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.src = (((((l.src as i64) >> 32) << 32) | (((l.v241 as i64) as u32) as i64)));
            return Some(if (l.v239 != l.v205) { 673 } else { 694 });
        }
        694 => {
            return Some(695);
        }
        695 => {
            return Some(696);
        }
        696 => {
            l.v204 = l.v314;
            return Some(if (l.v231 != l.v228) { 654 } else { 697 });
        }
        697 => {
            return Some(699);
        }
        698 => {
            l.src = (((((l.src as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(699);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(if ((l.v213 as i64) != 0_i64) { 701 } else { 723 });
        }
        701 => {
            l.v314 = l.v204;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 4_i64);
            l.v255 = l.v215;
            l.v256 = ((l.v215.wrapping_add(152_i64)) as i128);
            let _ = (((l.v256 as i64).wrapping_add(0_i64)), (((l.v256 as i64).wrapping_add(0_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))));
            l.v257 = ((((l.v326 as i64).wrapping_add(0_i64)).wrapping_add(((l.v256 as i64).wrapping_add(0_i64)))) as f64);
            l.v258 = (fmax(&[((l.v422 as i64).wrapping_add(0_i64)), ((l.v256 as i64).wrapping_add(0_i64))]) as f64);
            let _ = (((l.v256 as i64).wrapping_add(0_i64)), (_mm_cmpunord_sd(&[(l.v256 as i64), (l.v256 as i64)]).wrapping_add(0_i64)));
            let _ = sub_a75e50(&[0_i64, 0_i64, (0_i64.wrapping_add((l.v308 as i64))), 0_i64, (0_i64.wrapping_add((l.v306 as i64))), (({ let _ = (0_i64, [(((!((l.v256 as i64).wrapping_add(0_i64))) & (l.v258 as i64)) | (((l.v256 as i64).wrapping_add(0_i64)) & ((l.v422 as i64).wrapping_add(0_i64))))]); 0_i64 }).wrapping_add(((1.0_f64).to_bits() as i64)))]);
            l.v259 = (0_i64.wrapping_add(1_i64));
            l.v316 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 702 } else { 719 });
        }
        702 => {
            l.v260 = (4_i64.wrapping_mul((0_i64.wrapping_add(2_i64))));
            l.v261 = 0_i64;
            return Some(703);
        }
        703 => {
            return Some(if true { 704 } else { 718 });
        }
        704 => {
            l.v262 = ((l.v259.wrapping_add(l.v261)) as u64);
            return Some(if ((l.v213 as i64) <= (l.v262 as i64)) { 705 } else { 706 });
        }
        705 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(706);
        }
        706 => {
            let _ = memcpy(&[(l.dest as i64), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v304.wrapping_add((144_i64.wrapping_mul((l.v262 as i64)))))]); 0_i64 }), 0_i64]);
            return Some(if ((l.v302 as i64) < (l.v338 as i64)) { 707 } else { 713 });
        }
        707 => {
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v299 as i64));
            let _ = (((l.v226 as i64).wrapping_add(0_i64)), (l.v313.wrapping_add(0_i64)));
            return Some(if (((l.v335 as i64) >= (((l.v326 as i64).wrapping_add(0_i64)).wrapping_add((l.v255.wrapping_add(152_i64))))) || (((l.v347.wrapping_add(((l.v308 as i64).wrapping_sub((l.v299 as i64))))) > (l.v337 as i64)) || (((l.v334 as i64) > ((l.v299 as i64).wrapping_add((l.v347.wrapping_add((l.v308 as i64)))))) || ((((l.v315 as i64).wrapping_add(((l.v306 as i64).wrapping_sub(l.v313)))) > (l.v339 as i64)) || ((l.v336 as i64) > (l.v313.wrapping_add(((l.v315 as i64).wrapping_add((l.v306 as i64)))))))))) { 708 } else { 710 });
        }
        708 => {
            return Some(714);
        }
        709 => {
            return Some(710);
        }
        710 => {
            l.v266 = sub_a86740(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]);
            return Some(if ((0_i64.wrapping_add(24_i64)) != 2_i64) { 711 } else { 712 });
        }
        711 => {
            l.v308 = (((l.v308 as i64).wrapping_add((0_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))))) as f64);
            l.v306 = (((l.v306 as i64).wrapping_add(((0_i64.wrapping_add(2_i64)).wrapping_mul((0_i64.wrapping_add(1_i64)))))) as f64);
            l.v266 = (((((l.v266 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.src = (((((l.src as i64) >> 32) << 32) | ((l.v266 as u32) as i64)));
            return Some(712);
        }
        712 => {
            return Some(713);
        }
        713 => {
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v299 as i64));
            let _ = (((l.v226 as i64).wrapping_add(0_i64)), (l.v313.wrapping_add(0_i64)));
            return Some(714);
        }
        714 => {
            l.v261 = (l.v261 as i64).wrapping_add(4_i64);
            return Some(if (l.v260 == l.v261) { 715 } else { 717 });
        }
        715 => {
            return Some(720);
        }
        716 => {
            return Some(717);
        }
        717 => {
            return Some(703);
        }
        718 => {
            return Some(719);
        }
        719 => {
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v299 as i64));
            let _ = (((l.v226 as i64).wrapping_add(0_i64)), (l.v313.wrapping_add(0_i64)));
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part18(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a86310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(if (l.v316 != 0_i64) { 721 } else { 722 });
        }
        721 => {
            let _ = free(&[0_i64]);
            let _ = (((l.v226 as i64).wrapping_add(0_i64)), (l.v313.wrapping_add(0_i64)));
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v299 as i64));
            return Some(722);
        }
        722 => {
            l.v203 = l.v319;
            l.v215 = l.v255;
            l.v212 = l.v368;
            l.v214 = l.v367;
            l.v204 = l.v314;
            return Some(723);
        }
        723 => {
            return Some(if ((l.src & 1_i64) != 0_i64) { 724 } else { 728 });
        }
        724 => {
            l.v16 = ((if (l.v204 < 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v204 = (l.v204.wrapping_add(1_i64));
            return Some(if ((l.v16 as i64) != 0_i64) { 725 } else { 727 });
        }
        725 => {
            return Some(651);
        }
        726 => {
            return Some(727);
        }
        727 => {
            return Some(728);
        }
        728 => {
            return Some(if (((l.v308 as i64) != ((0.0_f64).to_bits() as i64)) || ((l.v306 as i64) != ((0.0_f64).to_bits() as i64))) { 729 } else { 730 });
        }
        729 => {
            let _ = sub_a86310(&[0_i64, (l.a2 as i64), 0_i64, 0_i64, 0_i64]);
            return Some(730);
        }
        730 => {
            return Some(743);
        }
        731 => {
            return Some(651);
        }
        732 => {
            return Some(733);
        }
        733 => {
            return Some(735);
        }
        734 => {
            l.v204 = (l.v207.wrapping_add(7182_i64));
            return Some(735);
        }
        735 => {
            return Some(737);
        }
        736 => {
            return Some(636);
        }
        737 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v16 as i64) != 0_i64)) { 738 } else { 740 });
        }
        738 => {
            l.v207 = (l.v207.wrapping_add(((8_i64.wrapping_mul(l.v204)).wrapping_add(7184_i64))));
            return Some(634);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(742);
        }
        741 => {
            return Some(634);
        }
        742 => {
            return Some(743);
        }
        743 => {
            l.v267 = (l.v203.wrapping_add(34_i64));
            return Some(if (l.v267 != 0_i64) { 744 } else { 760 });
        }
        744 => {
            l.v205 = (l.v203.wrapping_add(35_i64));
            return Some(745);
        }
        745 => {
            l.v206 = ((l.v267.wrapping_add(7182_i64)) as u64);
            l.v268 = (4_i64.wrapping_mul((l.v267.wrapping_add(7182_i64))));
            l.v204 = -1_i64;
            return Some(746);
        }
        746 => {
            return Some(if (l.v268 == 0_i64) { 747 } else { 753 });
        }
        747 => {
            l.v204 = (l.v267.wrapping_add(7182_i64));
            return Some(748);
        }
        748 => {
            l.v16 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 749 } else { 751 });
        }
        749 => {
            return Some(761);
        }
        750 => {
            return Some(751);
        }
        751 => {
            l.v267 = (l.v267.wrapping_add(((8_i64.wrapping_mul(l.v204)).wrapping_add(7184_i64))));
            return Some(745);
        }
        752 => {
            return Some(753);
        }
        753 => {
            l.v269 = (((if ((l.a2 as i64) > (l.v267.wrapping_add(((4_i64.wrapping_mul(l.v204)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.a2 as i64) < (l.v267.wrapping_add(((4_i64.wrapping_mul(l.v204)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as u8);
            l.v204 = (l.v204 as i64).wrapping_add(1_i64) as i64;
            l.v268 = (l.v268 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v269 as i64) == 1_i64) { 746 } else { 754 });
        }
        754 => {
            l.v206 = ((l.v269 as i64) as u64);
            return Some(if ((l.v269 as i64) != 0_i64) { 755 } else { 757 });
        }
        755 => {
            return Some(748);
        }
        756 => {
            return Some(757);
        }
        757 => {
            l.v205 = (648_i64.wrapping_mul(l.v204));
            return Some(if ((l.v267.wrapping_add(((648_i64.wrapping_mul(l.v204)).wrapping_add(8_i64)))) != 0_i64) { 758 } else { 759 });
        }
        758 => {
            let _ = ((l.v205.wrapping_add((l.v267.wrapping_add(652_i64)))), 1_i64);
            return Some(759);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/20 | addr=0xa81e10 | source=crates/kr-entity/src/sys.rs:2374 | blocks=760..773
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a81e10_part19(l: &mut LocalsA81E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a816a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            let _ = sub_a816a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v300 as i64) != 0_i64) { 762 } else { 772 });
        }
        762 => {
            l.v270 = l.v317;
            return Some(if (l.v317 != 0_i64) { 763 } else { 768 });
        }
        763 => {
            l.v271 = (l.v318.wrapping_add(8_i64));
            return Some(764);
        }
        764 => {
            return Some(if ((l.v271.wrapping_sub(1_i64)) != 0_i64) { 765 } else { 766 });
        }
        765 => {
            let _ = free(&[0_i64]);
            return Some(766);
        }
        766 => {
            l.v271 = (l.v271 as i64).wrapping_add(5_i64);
            l.v270 = (l.v270 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v270 != 0_i64) { 764 } else { 767 });
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(if (!((l.v290 as i64) != 0_i64)) { 770 } else { 771 });
        }
        770 => {
            let _ = free(&[0_i64]);
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa81e10 | size=16195B | source=crates/kr-entity/src/sys.rs:2374
// attributed_module=kr_entity::sys | attr_crate=kr-entity | attr_source=crates/kr-entity/src/sys.rs:726 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a81e10(mut a1: i64, mut a2: u32, mut a3: u64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: i64) {
    let mut l = LocalsA81E10 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        dest: 0_i128,
        i: 0_i64,
        p_dest: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i8,
        v102: 0_i8,
        v103: 0_i8,
        v104: 0_i64,
        v105: 0.0_f64,
        v106: 0_i64,
        v107: 0_u64,
        v108: 0_i128,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_u8,
        v121: 0_i64,
        v122: 0_u32,
        v124: 0_i8,
        v125: 0_i8,
        v126: 0_u8,
        v127: 0_i8,
        v128: 0_i128,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i8,
        v134: 0_i64,
        v135: 0_i128,
        v137: 0_i8,
        v138: 0_i64,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_u32,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i8,
        v150: 0_i128,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_u64,
        v154: 0_u64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_u8,
        v16: false,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_u64,
        v166: 0_i64,
        v167: 0_u64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i64,
        v170: 0_u32,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_u64,
        v180: 0_i64,
        v181: 0_u128,
        v182: 0_i128,
        v183: 0_i128,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i128,
        v19: 0_u64,
        v190: 0_i128,
        v191: 0.0_f64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_u64,
        v199: 0.0_f64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_u64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_u8,
        v21: 0_i64,
        v210: 0_u64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_u64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i128,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i32,
        v220: 0_i64,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_i128,
        v224: 0.0_f64,
        v225: 0_i128,
        v226: 0_i128,
        v227: 0.0_f64,
        v228: 0_i64,
        v229: 0_i128,
        v23: 0_i128,
        v230: 0_i128,
        v231: 0_i64,
        v232: 0_i128,
        v233: 0.0_f64,
        v234: 0_i128,
        v235: 0.0_f64,
        v236: 0.0_f64,
        v237: 0.0_f64,
        v238: 0.0_f64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_u64,
        v241: 0_u64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0.0_f64,
        v245: 0.0_f64,
        v246: 0.0_f64,
        v247: 0.0_f64,
        v248: 0.0_f64,
        v249: 0_i128,
        v25: 0_i64,
        v250: 0.0_f64,
        v251: 0_i128,
        v252: 0.0_f64,
        v253: 0.0_f64,
        v254: 0.0_f64,
        v255: 0_i64,
        v256: 0_i128,
        v257: 0.0_f64,
        v258: 0.0_f64,
        v259: 0_i64,
        v26: false,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_u64,
        v263: 0_i32,
        v264: 0_i32,
        v265: 0_i32,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_u8,
        v27: 0_u32,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_u64,
        v276: 0_i64,
        v277: 0_u64,
        v278: 0_i128,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_u64,
        v281: 0_i128,
        v283: 0_i64,
        v284: 0_i32,
        v285: 0_i64,
        v286: 0_i8,
        v287: 0_i64,
        v29: false,
        v290: false,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0.0_f64,
        v297: 0_i64,
        v298: 0.0_f64,
        v299: 0.0_f64,
        v30: 0_i32,
        v300: 0_i8,
        v301: 0_i64,
        v302: 0.0_f64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i32,
        v306: 0.0_f64,
        v307: 0_i64,
        v308: 0.0_f64,
        v309: 0_i8,
        v31: 0_i64,
        v310: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0.0_f64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v326: 0_i128,
        v329: 0_i64,
        v33: 0_i64,
        v331: 0_i128,
        v333: 0_i64,
        v334: 0.0_f64,
        v335: 0.0_f64,
        v336: 0.0_f64,
        v337: 0.0_f64,
        v338: 0.0_f64,
        v339: 0.0_f64,
        v34: 0_i64,
        v342: 0_i64,
        v343: 0.0_f64,
        v344: 0_i32,
        v345: 0_i32,
        v346: 0_i16,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i32,
        v35: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0.0_f64,
        v354: 0.0_f64,
        v355: 0.0_f64,
        v356: 0_u64,
        v357: 0_u64,
        v358: 0_i64,
        v359: 0_i128,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i128,
        v362: 0_i128,
        v363: 0_i128,
        v364: 0_i128,
        v365: 0_i128,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0.0_f64,
        v372: 0_i8,
        v373: 0_i64,
        v374: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i128,
        v379: 0_u64,
        v38: 0_i64,
        v380: 0_i8,
        v381: 0_i64,
        v382: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i32,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_u64,
        v390: 0_i32,
        v391: 0_i64,
        v392: 0_i32,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i128,
        v400: 0_i64,
        v401: 0_i8,
        v402: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i128,
        v41: 0_i64,
        v410: 0_i128,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_u64,
        v416: 0_i128,
        v417: 0_i128,
        v418: 0_i128,
        v419: 0_i32,
        v42: 0_i64,
        v420: 0_u32,
        v421: 0_i8,
        v422: 0_i128,
        v423: 0_i128,
        v424: 0_i64,
        v43: 0_i128,
        v44: 0_i128,
        v46: 0_u64,
        v47: 0_i128,
        v49: 0_i8,
        v50: 0_i64,
        v51: 0_u128,
        v52: 0_u64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_u64,
        v62: 0_i128,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i32,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i32,
        v76: 0.0_f64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i32,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0.0_f64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i32,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_u64,
        v93: 0_u8,
        v94: 0_u8,
        v95: 0_u64,
        v96: 0_u8,
        v97: 0_u64,
        v98: 0_i8,
        v99: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a81e10_part0(&mut l, _pc),
            1 => sub_a81e10_part1(&mut l, _pc),
            2 => sub_a81e10_part2(&mut l, _pc),
            3 => sub_a81e10_part3(&mut l, _pc),
            4 => sub_a81e10_part4(&mut l, _pc),
            5 => sub_a81e10_part5(&mut l, _pc),
            6 => sub_a81e10_part6(&mut l, _pc),
            7 => sub_a81e10_part7(&mut l, _pc),
            8 => sub_a81e10_part8(&mut l, _pc),
            9 => sub_a81e10_part9(&mut l, _pc),
            10 => sub_a81e10_part10(&mut l, _pc),
            11 => sub_a81e10_part11(&mut l, _pc),
            12 => sub_a81e10_part12(&mut l, _pc),
            13 => sub_a81e10_part13(&mut l, _pc),
            14 => sub_a81e10_part14(&mut l, _pc),
            15 => sub_a81e10_part15(&mut l, _pc),
            16 => sub_a81e10_part16(&mut l, _pc),
            17 => sub_a81e10_part17(&mut l, _pc),
            18 => sub_a81e10_part18(&mut l, _pc),
            19 => sub_a81e10_part19(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x105d1e0 | size=455B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_105d1e0(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: i64, mut a5: u64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: u64 = 0_u64;
    let mut v23: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = a1;
                v7 = (a2.wrapping_add(1032_i64));
                _pc = if (v7 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                _pc = 22;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v9 = (a2.wrapping_add(1040_i64));
                _pc = 4;
            }
            4 => {
                v10 = (4_i64.wrapping_mul((v7.wrapping_add(7182_i64))));
                v11 = -1_i64;
                _pc = 5;
            }
            5 => {
                _pc = if (v10 == 0_i64) { 6 } else { 12 };
            }
            6 => {
                v11 = (v7.wrapping_add(7182_i64));
                _pc = 7;
            }
            7 => {
                _pc = if (0_i64 == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 22;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v7 = (v7.wrapping_add(((8_i64.wrapping_mul(v11)).wrapping_add(7184_i64))));
                _pc = 4;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v12 = (((if ((a3 as i64) > (v7.wrapping_add(((4_i64.wrapping_mul(v11)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((a3 as i64) < (v7.wrapping_add(((4_i64.wrapping_mul(v11)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
                v11 = (v11 as i64).wrapping_add(1_i64) as i64;
                v10 = (v10 as i64).wrapping_sub(4_i64);
                _pc = if ((v12 as i64) == 1_i64) { 5 } else { 13 };
            }
            13 => {
                _pc = if ((v12 as i64) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 7;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if ((v7.wrapping_add(((648_i64.wrapping_mul(v11)).wrapping_add(648_i64)))) != 1_i64) { 17 } else { 19 };
            }
            17 => {
                _pc = 22;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v14 = (v7.wrapping_add(((648_i64.wrapping_mul(v11)).wrapping_add(8_i64))));
                v15 = (v7.wrapping_add(((648_i64.wrapping_mul(v11)).wrapping_add(232_i64))));
                _pc = if (v15 == 0_i64) { 20 } else { 24 };
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v6 = a1;
                _pc = 22;
            }
            22 => {
                let _ = (v6, -1_i64);
                return v6;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v16 = (v14.wrapping_add(216_i64));
                v17 = (48_i64.wrapping_mul(v15));
                v18 = 0_i64;
                v19 = 0_i64;
                _pc = 25;
            }
            25 => {
                _pc = if (((v16.wrapping_add((v18.wrapping_add(16_i64)))) != (a5 as i64)) || (bcmp(&[(v16.wrapping_add((v18.wrapping_add(8_i64)))), a4, (a5 as i64)]) != 0_i64)) { 26 } else { 30 };
            }
            26 => {
                v19 = (v19 as i64).wrapping_add(1_i64) as i64;
                v18 = (v18 as i64).wrapping_add(48_i64);
                _pc = if (v17 == v18) { 27 } else { 29 };
            }
            27 => {
                _pc = 21;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 25;
            }
            30 => {
                v20 = (-9223372036854775808_i64 as u64);
                v21 = (v16.wrapping_add((48_i64.wrapping_mul(v19))));
                v22 = (2_i64 as u64);
                _pc = if ((v21.wrapping_add(3_i64)) < 0_i64) { 31 } else { 32 };
            }
            31 => {
                v22 = (((v21.wrapping_add(3_i64)) ^ -9223372036854775808_i64) as u64);
                _pc = 32;
            }
            32 => {
                _pc = if ((v22 as i64) == 0_i64) { 33 } else { 35 };
            }
            33 => {
                v23 = (v21.wrapping_add(4_i64));
                v6 = a1;
                _pc = 37;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v6 = a1;
                _pc = if ((v22 as i64) == 1_i64) { 36 } else { 39 };
            }
            36 => {
                v23 = (v21.wrapping_add(32_i64));
                v20 = (-9223372036854775807_i64 as u64);
                _pc = 37;
            }
            37 => {
                let _ = (v6, (v20 as i64));
                let _ = ((v6.wrapping_add(1_i64)), v23);
                let _ = ((v6.wrapping_add(2_i64)), (v20 as i64));
                return v6;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                v20 = ((v21.wrapping_add(5_i64)) as u64);
                _pc = if ((v20 as i64) == 0_i64) { 40 } else { 42 };
            }
            40 => {
                v23 = 1_i64;
                v20 = (0_i64 as u64);
                _pc = 37;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                v25 = (v21.wrapping_add(4_i64));
                v26 = malloc(&[(v21.wrapping_add(5_i64))]);
                _pc = if (v26 != 0_i64) { 43 } else { 45 };
            }
            43 => {
                v23 = v26;
                let _ = memcpy(&[v26, v25, (v20 as i64)]);
                _pc = 37;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                let _ = sub_16c973(&[1_i64, (v20 as i64)]);
                let _ = sub_f40b00(&[v27]);
                return 0_i64;
            }
            46 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x105d3b0 | size=13B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_105d3b0(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: i64, mut a5: u64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: u64 = 0_u64;
    let mut v23: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = a1;
                v7 = (a2.wrapping_add(1032_i64));
                _pc = if (v7 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                _pc = 22;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v9 = (a2.wrapping_add(1040_i64));
                _pc = 4;
            }
            4 => {
                v10 = (4_i64.wrapping_mul((v7.wrapping_add(7182_i64))));
                v11 = -1_i64;
                _pc = 5;
            }
            5 => {
                _pc = if (v10 == 0_i64) { 6 } else { 12 };
            }
            6 => {
                v11 = (v7.wrapping_add(7182_i64));
                _pc = 7;
            }
            7 => {
                _pc = if (0_i64 == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 22;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v7 = (v7.wrapping_add(((8_i64.wrapping_mul(v11)).wrapping_add(7184_i64))));
                _pc = 4;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v12 = (((if ((a3 as i64) > (v7.wrapping_add(((4_i64.wrapping_mul(v11)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((a3 as i64) < (v7.wrapping_add(((4_i64.wrapping_mul(v11)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
                v11 = (v11 as i64).wrapping_add(1_i64) as i64;
                v10 = (v10 as i64).wrapping_sub(4_i64);
                _pc = if ((v12 as i64) == 1_i64) { 5 } else { 13 };
            }
            13 => {
                _pc = if ((v12 as i64) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 7;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if ((v7.wrapping_add(((648_i64.wrapping_mul(v11)).wrapping_add(648_i64)))) != 1_i64) { 17 } else { 19 };
            }
            17 => {
                _pc = 22;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v14 = (v7.wrapping_add(((648_i64.wrapping_mul(v11)).wrapping_add(8_i64))));
                v15 = (v7.wrapping_add(((648_i64.wrapping_mul(v11)).wrapping_add(232_i64))));
                _pc = if (v15 == 0_i64) { 20 } else { 24 };
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v6 = a1;
                _pc = 22;
            }
            22 => {
                let _ = (v6, -1_i64);
                return v6;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v16 = (v14.wrapping_add(216_i64));
                v17 = (48_i64.wrapping_mul(v15));
                v18 = 0_i64;
                v19 = 0_i64;
                _pc = 25;
            }
            25 => {
                _pc = if (((v16.wrapping_add((v18.wrapping_add(16_i64)))) != (a5 as i64)) || (bcmp(&[(v16.wrapping_add((v18.wrapping_add(8_i64)))), a4, (a5 as i64)]) != 0_i64)) { 26 } else { 30 };
            }
            26 => {
                v19 = (v19 as i64).wrapping_add(1_i64) as i64;
                v18 = (v18 as i64).wrapping_add(48_i64);
                _pc = if (v17 == v18) { 27 } else { 29 };
            }
            27 => {
                _pc = 21;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 25;
            }
            30 => {
                v20 = (-9223372036854775808_i64 as u64);
                v21 = (v16.wrapping_add((48_i64.wrapping_mul(v19))));
                v22 = (2_i64 as u64);
                _pc = if ((v21.wrapping_add(3_i64)) < 0_i64) { 31 } else { 32 };
            }
            31 => {
                v22 = (((v21.wrapping_add(3_i64)) ^ -9223372036854775808_i64) as u64);
                _pc = 32;
            }
            32 => {
                _pc = if ((v22 as i64) == 0_i64) { 33 } else { 35 };
            }
            33 => {
                v23 = (v21.wrapping_add(4_i64));
                v6 = a1;
                _pc = 37;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v6 = a1;
                _pc = if ((v22 as i64) == 1_i64) { 36 } else { 39 };
            }
            36 => {
                v23 = (v21.wrapping_add(32_i64));
                v20 = (-9223372036854775807_i64 as u64);
                _pc = 37;
            }
            37 => {
                let _ = (v6, (v20 as i64));
                let _ = ((v6.wrapping_add(1_i64)), v23);
                let _ = ((v6.wrapping_add(2_i64)), (v20 as i64));
                return v6;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                v20 = ((v21.wrapping_add(5_i64)) as u64);
                _pc = if ((v20 as i64) == 0_i64) { 40 } else { 42 };
            }
            40 => {
                v23 = 1_i64;
                v20 = (0_i64 as u64);
                _pc = 37;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                v25 = (v21.wrapping_add(4_i64));
                v26 = malloc(&[(v21.wrapping_add(5_i64))]);
                _pc = if (v26 != 0_i64) { 43 } else { 45 };
            }
            43 => {
                v23 = v26;
                let _ = memcpy(&[v26, v25, (v20 as i64)]);
                _pc = 37;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                let _ = sub_16c973(&[1_i64, (v20 as i64)]);
                let _ = sub_f40b00(&[v27]);
                return 0_i64;
            }
            46 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x105d3c0 | size=191B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_105d3c0(mut a1: i64, mut a2: i64, mut a3: u32) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i8 = 0_i8;
    let mut v12: i64 = 0_i64;
    let mut v13: i32 = 0_i32;
    let mut v14: i16 = 0_i16;
    let mut v15: i8 = 0_i8;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i8 = 0_i8;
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
                result = a1;
                v4 = a2;
                v5 = (a2.wrapping_add(1056_i64));
                v6 = (2_i64 as i8);
                _pc = if (v5 != 0_i64) { 1 } else { 15 };
            }
            1 => {
                v7 = (v4.wrapping_add(1064_i64));
                _pc = 2;
            }
            2 => {
                v8 = (8_i64.wrapping_mul((v5.wrapping_add(450_i64))));
                v9 = -1_i64;
                _pc = 3;
            }
            3 => {
                _pc = if (v8 == 0_i64) { 4 } else { 10 };
            }
            4 => {
                v9 = (v5.wrapping_add(450_i64));
                _pc = 5;
            }
            5 => {
                _pc = if (0_i64 == 0_i64) { 6 } else { 8 };
            }
            6 => {
                _pc = 16;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v5 = (v5.wrapping_add(((8_i64.wrapping_mul(v9)).wrapping_add(456_i64))));
                _pc = 2;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v10 = (((if ((a3 as i64) > (v5.wrapping_add(((8_i64.wrapping_mul(v9)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((a3 as i64) < (v5.wrapping_add(((8_i64.wrapping_mul(v9)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
                v9 = (v9 as i64).wrapping_add(1_i64) as i64;
                v8 = (v8 as i64).wrapping_sub(8_i64);
                _pc = if ((v10 as i64) == 1_i64) { 3 } else { 11 };
            }
            11 => {
                _pc = if ((v10 as i64) != 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 5;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v12 = (32_i64.wrapping_mul(v9));
                v13 = ((v5.wrapping_add((v12.wrapping_add(24_i64)))) as i32);
                let _ = ((result.wrapping_add(16_i64)), (v5.wrapping_add((v12.wrapping_add(16_i64)))));
                let _ = (result, (v5.wrapping_add(v12)));
                v14 = ((v5.wrapping_add((v12.wrapping_add(28_i64)))) as i16);
                v15 = ((v5.wrapping_add((v12.wrapping_add(30_i64)))) as i8);
                v6 = ((v5.wrapping_add((v12.wrapping_add(31_i64)))) as i8);
                let _ = ((result.wrapping_add(24_i64)), (v13 as i64));
                let _ = ((result.wrapping_add(28_i64)), (v14 as i64));
                let _ = ((result.wrapping_add(30_i64)), (v15 as i64));
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                let _ = ((result.wrapping_add(31_i64)), (v6 as i64));
                return result;
            }
            17 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xa780e0 | size=727B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a780e0(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: f64 = 0.0_f64;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a783c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = (a2.wrapping_add(4_i64));
                v4 = (a2.wrapping_add(5_i64));
                v5 = (v4.wrapping_sub(v3));
                _pc = if ((v4.wrapping_sub(v3)) >= 192153584101141163_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_16c9a0(&[a1, a2, a3]);
                _pc = 2;
            }
            2 => {
                v23 = ((a2.wrapping_add(5_i64)).wrapping_sub(v3));
                _pc = if ((48_i64.wrapping_mul(v5)) == 0_i64) { 3 } else { 8 };
            }
            3 => {
                v8 = 8_i64;
                v25 = 0_i64;
                _pc = if (v4 != v3) { 4 } else { 6 };
            }
            4 => {
                _pc = 11;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 30;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v6 = a2;
                v7 = malloc(&[(48_i64.wrapping_mul(v5))]);
                a2 = v6;
                v8 = v7;
                _pc = if (v7 != 0_i64) { 9 } else { 32 };
            }
            9 => {
                v25 = (v4.wrapping_sub(v3));
                _pc = if (v4 != v3) { 10 } else { 29 };
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v27 = (a2.wrapping_add(6_i64));
                v10 = ((a2.wrapping_add(2_i64)).wrapping_add(((48_i64.wrapping_mul(v3)).wrapping_add(40_i64))));
                v11 = (a2.wrapping_add(((48_i64.wrapping_mul(v3)).wrapping_add(40_i64))));
                v12 = 0_i64;
                v13 = v23;
                _pc = 12;
            }
            12 => {
                v32 = (v27 as i128);
                v31 = ((v11.wrapping_add((v12.wrapping_sub(40_i64)))) as i128);
                v34 = ((v11.wrapping_add((v12.wrapping_sub(24_i64)))) as i128);
                v30 = ((v10.wrapping_add((v12.wrapping_sub(40_i64)))) as i128);
                v33 = ((v10.wrapping_add((v12.wrapping_sub(24_i64)))) as i128);
                let _ = (((v17 as i64).wrapping_add(0_i64)), sub_1fa2670(&[((v10.wrapping_add((v12.wrapping_sub(16_i64)))).wrapping_sub((v11.wrapping_add((v12.wrapping_sub(16_i64)))))), ((6.283185307179586_f64).to_bits() as i64)]));
                v18 = ((v17 as i64) as i128);
                _pc = if (((v17 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 13 } else { 16 };
            }
            13 => {
                _pc = if (((v17 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 14 } else { 15 };
            }
            14 => {
                let _ = (((v18 as i64).wrapping_add(0_i64)), (((v17 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
                _pc = 15;
            }
            15 => {
                _pc = 17;
            }
            16 => {
                let _ = (((v18 as i64).wrapping_add(0_i64)), (((v17 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
                _pc = 17;
            }
            17 => {
                v24 = ((v18 as i64) as i128);
                v29 = ((v11.wrapping_add((v12.wrapping_sub(8_i64)))) as i128);
                let _ = (((v19 as i64).wrapping_add(0_i64)), sub_1fa2670(&[((v10.wrapping_add((v12.wrapping_sub(8_i64)))).wrapping_sub(((v29 as i64).wrapping_add(0_i64)))), ((6.283185307179586_f64).to_bits() as i64)]));
                v20 = ((v19 as i64) as i128);
                _pc = if (((v19 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) { 18 } else { 21 };
            }
            18 => {
                _pc = if (((v19 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 19 } else { 20 };
            }
            19 => {
                let _ = (((v20 as i64).wrapping_add(0_i64)), (((v19 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
                _pc = 20;
            }
            20 => {
                _pc = 22;
            }
            21 => {
                let _ = (((v20 as i64).wrapping_add(0_i64)), (((v19 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
                _pc = 22;
            }
            22 => {
                v22 = ((v20 as i64) as i128);
                v28 = ((v11.wrapping_add(v12)) as i128);
                let _ = (((v14 as i64).wrapping_add(0_i64)), sub_1fa2670(&[((v10.wrapping_add(v12)).wrapping_sub(((v28 as i64).wrapping_add(0_i64)))), ((6.283185307179586_f64).to_bits() as i64)]));
                _pc = if (((v14 as i64).wrapping_add(0_i64)) > ((3.141592653589793_f64).to_bits() as i64)) { 23 } else { 24 };
            }
            23 => {
                let _ = (((v14 as i64).wrapping_add(0_i64)), (((v14 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
                _pc = 27;
            }
            24 => {
                _pc = if (((v14 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) { 25 } else { 26 };
            }
            25 => {
                let _ = (((v14 as i64).wrapping_add(0_i64)), (((v14 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = (((v15 as i64).wrapping_add(1_i64)), ((v33 as i64).wrapping_add(1_i64)));
                let _ = (((v15 as i64).wrapping_add(0_i64)), ((v33 as i64).wrapping_sub(((v34 as i64).wrapping_add(0_i64)))));
                v16 = (_mm_unpacklo_pd(&[(v32 as i64), (v32 as i64)]) as i128);
                let _ = ((v8.wrapping_add(v12)), _mm_add_pd(&[_mm_mul_pd(&[_mm_sub_pd(&[(v30 as i64), (v31 as i64)]), (v16 as i64)]), (v31 as i64)]));
                let _ = ((v8.wrapping_add((v12.wrapping_add(32_i64)))), _mm_add_pd(&[_mm_unpacklo_pd(&[(v29 as i64), (v28 as i64)]), _mm_mul_pd(&[(v16 as i64), _mm_unpacklo_pd(&[(v22 as i64), (v14 as i64)])])]));
                let _ = ((v8.wrapping_add((v12.wrapping_add(16_i64)))), _mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(v15 as i64), (v24 as i64)]), (v16 as i64)]), (v34 as i64)]));
                v12 = (v12 as i64).wrapping_add(48_i64);
                v13 = (v13 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v13 != 0_i64) { 12 } else { 28 };
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                let _ = (a1, v25);
                let _ = ((a1.wrapping_add(1_i64)), v8);
                let _ = ((a1.wrapping_add(2_i64)), v23);
                return a1;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v21 = (sub_16c973(&[8_i64, (48_i64.wrapping_mul(v5))]) as f64);
                return sub_a783c0(&[(v21 as i64)]);
            }
            33 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xa783c0 | size=425B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a783c0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i128) {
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
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v19 = (a2 as i128);
    v21 = ((a2.wrapping_add(16_i64)) as i128);
    v18 = (a3 as i128);
    v20 = ((a3.wrapping_add(16_i64)) as i128);
    let _ = (((v7 as i64).wrapping_add(0_i64)), sub_1fa2670(&[((a3.wrapping_add(24_i64)).wrapping_sub((a2.wrapping_add(24_i64)))), ((6.283185307179586_f64).to_bits() as i64)]));
    if (((v7 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) {
        if (((v7 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) {
            let _ = (((v7 as i64).wrapping_add(0_i64)), (((v7 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
        }
    } else {
        let _ = (((v7 as i64).wrapping_add(0_i64)), (((v7 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
    }
    v17 = ((v7 as i64) as i128);
    v16 = ((a2.wrapping_add(32_i64)) as i128);
    let _ = (((v8 as i64).wrapping_add(0_i64)), sub_1fa2670(&[((a3.wrapping_add(32_i64)).wrapping_sub(((v16 as i64).wrapping_add(0_i64)))), ((6.283185307179586_f64).to_bits() as i64)]));
    if (((v8 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) {
        if (((v8 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) {
            let _ = (((v8 as i64).wrapping_add(0_i64)), (((v8 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
        }
    } else {
        let _ = (((v8 as i64).wrapping_add(0_i64)), (((v8 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
    }
    v14 = ((v8 as i64) as i128);
    v15 = ((a2.wrapping_add(40_i64)) as i128);
    let _ = (((v9 as i64).wrapping_add(0_i64)), sub_1fa2670(&[((a3.wrapping_add(40_i64)).wrapping_sub(((v15 as i64).wrapping_add(0_i64)))), ((6.283185307179586_f64).to_bits() as i64)]));
    if (((v9 as i64).wrapping_add(0_i64)) <= ((3.141592653589793_f64).to_bits() as i64)) {
        v10 = ((v14 as i64) as i128);
        if (((v9 as i64).wrapping_add(0_i64)) < ((-3.141592653589793_f64).to_bits() as i64)) {
            let _ = (((v9 as i64).wrapping_add(0_i64)), (((v9 as i64).wrapping_add(0_i64)).wrapping_add(((6.283185307179586_f64).to_bits() as i64))));
        }
    } else {
        let _ = (((v9 as i64).wrapping_add(0_i64)), (((v9 as i64).wrapping_add(0_i64)).wrapping_add(((-6.283185307179586_f64).to_bits() as i64))));
        v10 = ((v14 as i64) as i128);
    }
    v11 = (_mm_unpacklo_pd(&[(v10 as i64), (v9 as i64)]) as i128);
    let _ = (((v12 as i64).wrapping_add(1_i64)), ((v20 as i64).wrapping_add(1_i64)));
    let _ = (((v12 as i64).wrapping_add(0_i64)), ((v20 as i64).wrapping_sub(((v21 as i64).wrapping_add(0_i64)))));
    v13 = (_mm_unpacklo_pd(&[(a4 as i64), (a4 as i64)]) as i128);
    let _ = (a1, _mm_add_pd(&[_mm_mul_pd(&[_mm_sub_pd(&[(v18 as i64), (v19 as i64)]), (v13 as i64)]), (v19 as i64)]));
    let _ = ((a1.wrapping_add(2_i64)), _mm_add_pd(&[_mm_unpacklo_pd(&[(v16 as i64), (v15 as i64)]), _mm_mul_pd(&[(v13 as i64), (v11 as i64)])]));
    let _ = ((a1.wrapping_add(1_i64)), _mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(v12 as i64), (v17 as i64)]), (v13 as i64)]), (v21 as i64)]));
}

// split-locals | addr=0xa78570 | source=crates/kr-entity/src/sys.rs:? | blocks=96 | chunks=3
#[allow(dead_code)]
struct LocalsA78570 {
    a1: i64,
    a2: i64,
    i: u64,
    result: i64,
    v10: i64,
    v11: i64,
    v12: u64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i128,
    v18: i64,
    v19: i64,
    v2: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: u64,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i128,
    v38: f64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v5: u64,
    v6: i64,
    v7: i8,
    v8: u64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xa78570 | source=crates/kr-entity/src/sys.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a78570_part0(l: &mut LocalsA78570, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = (-9223372036854775808_i64 as u64);
            l.result = l.a2;
            l.v5 = (5_i64 as u64);
            return Some(if ((l.a2 ^ -9223372036854775808_i64) < 10_i64) { 1 } else { 2 });
        }
        1 => {
            l.v5 = ((l.a2 ^ -9223372036854775808_i64) as u64);
            return Some(2);
        }
        2 => {
            return Some(match (l.v5 as i64) {
                0_i64 => 4, /* unrecovered variant at 0xa78570 */
                _ => 95, /* unrecovered default arm at 0xa78570 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(81);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.result = (l.a2.wrapping_add(8_i64));
            let _ = ((l.a1.wrapping_add(8_i64)), l.result);
            l.v3 = (-9223372036854775807_i64 as u64);
            return Some(81);
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = ((l.a1.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.a2.wrapping_add(8_i64))]));
            l.v3 = (-9223372036854775806_i64 as u64);
            return Some(81);
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = ((l.a1.wrapping_add(8_i64)), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.a2.wrapping_add(8_i64))])]));
            l.v3 = (-9223372036854775805_i64 as u64);
            return Some(81);
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.a2.wrapping_add(8_i64)));
            l.v3 = (-9223372036854775804_i64 as u64);
            return Some(81);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if (l.result == -1_i64) { 15 } else { 22 });
        }
        15 => {
            l.v2 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v2 as i64) != 0_i64) { 16 } else { 20 });
        }
        16 => {
            l.v34 = l.a1;
            l.v35 = (l.a2.wrapping_add(16_i64));
            l.v36 = malloc(&[(l.a2.wrapping_add(24_i64))]);
            return Some(if (l.v36 == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(89);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v8 = (l.v36 as u64);
            let _ = memcpy(&[l.v36, l.v35, (l.v2 as i64)]);
            l.a1 = l.v34;
            return Some(21);
        }
        20 => {
            l.v8 = (1_i64 as u64);
            return Some(21);
        }
        21 => {
            l.v37 = ((l.v2 as i64) as i128);
            l.result = -1_i64;
            return Some(29);
        }
        22 => {
            l.v8 = ((l.a2.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 23 } else { 27 });
        }
        23 => {
            l.v6 = l.a1;
            l.v18 = l.a2;
            l.v19 = (l.a2.wrapping_add(8_i64));
            l.v20 = malloc(&[(l.a2.wrapping_add(16_i64))]);
            return Some(if (l.v20 == 0_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(86);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v2 = (l.v20 as u64);
            let _ = memcpy(&[l.v20, l.v19, (l.v8 as i64)]);
            l.a2 = l.v18;
            l.a1 = l.v6;
            return Some(28);
        }
        27 => {
            l.v2 = (1_i64 as u64);
            return Some(28);
        }
        28 => {
            l.v37 = (_mm_loadu_si128(&[(l.a2.wrapping_add(24_i64))]) as i128);
            l.result = (l.v8 as i64);
            return Some(29);
        }
        29 => {
            let _ = (l.a1, l.result);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v2 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v8 as i64));
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v37 as i64));
            l._ret = l.result;
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v8 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 32 } else { 36 });
        }
        32 => {
            l.v6 = l.a1;
            l.v21 = (l.a2.wrapping_add(16_i64));
            l.v22 = malloc(&[(l.a2.wrapping_add(24_i64))]);
            return Some(if (l.v22 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(86);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v23 = l.v22;
            l.result = memcpy(&[l.v22, l.v21, (l.v8 as i64)]);
            l.a1 = l.v6;
            return Some(37);
        }
        36 => {
            l.v23 = 1_i64;
            return Some(37);
        }
        37 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v8 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), l.v23);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v8 as i64));
            l.v3 = (-9223372036854775802_i64 as u64);
            return Some(81);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v39 = l.a1;
            l.v12 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v12 as i64) >= 230584300921369396_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa78570 | source=crates/kr-entity/src/sys.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a78570_part1(l: &mut LocalsA78570, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_a78570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(63);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v6 = (40_i64.wrapping_mul((l.v12 as i64)));
            return Some(if ((40_i64.wrapping_mul((l.v12 as i64))) == 0_i64) { 43 } else { 46 });
        }
        43 => {
            l.v14 = 8_i64;
            return Some(44);
        }
        44 => {
            l.result = 0_i64;
            return Some(58);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v41 = (l.a2.wrapping_add(16_i64));
            l.v13 = malloc(&[(40_i64.wrapping_mul((l.v12 as i64)))]);
            return Some(if (l.v13 == 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(87);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v14 = l.v13;
            return Some(if ((l.v12 as i64) == 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(44);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            return Some(53);
        }
        53 => {
            return Some(if (l.v6 == l.v15) { 54 } else { 56 });
        }
        54 => {
            return Some(57);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as i64;
            let _ = sub_a78570(&[l.v44, (l.v41.wrapping_add(l.v15))]);
            let _ = ((l.v14.wrapping_add((l.v15.wrapping_add(32_i64)))), l.v45);
            l.v17 = (_mm_loadu_si128(&[l.v44]) as i128);
            let _ = ((l.v14.wrapping_add((l.v15.wrapping_add(16_i64)))), (l.v44.wrapping_add(1_i64)));
            let _ = ((l.v14.wrapping_add(l.v15)), (l.v17 as i64));
            l.v15 = (l.v15 as i64).wrapping_add(40_i64);
            return Some(if ((l.v12 as i64) != l.v16) { 53 } else { 57 });
        }
        57 => {
            l.result = (l.v12 as i64);
            return Some(58);
        }
        58 => {
            l.v6 = l.v39;
            let _ = ((l.v39.wrapping_add(1_i64)), l.result);
            let _ = ((l.v39.wrapping_add(2_i64)), l.v14);
            let _ = ((l.v39.wrapping_add(3_i64)), (l.v12 as i64));
            l.v33 = (-9223372036854775801_i64 as u64);
            return Some(59);
        }
        59 => {
            let _ = (l.v6, (l.v33 as i64));
            l._ret = l.result;
            return None;
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v24 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v24 as i64) >= 115292150460684698_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(63);
        }
        63 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, (l.v5 as i64)]);
            return Some(64);
        }
        64 => {
            l.v2 = ((80_i64.wrapping_mul((l.v24 as i64))) as u64);
            return Some(if ((80_i64.wrapping_mul((l.v24 as i64))) != 0_i64) { 65 } else { 79 });
        }
        65 => {
            l.v40 = l.a1;
            l.v25 = (l.a2.wrapping_add(16_i64));
            l.v26 = malloc(&[(80_i64.wrapping_mul((l.v24 as i64)))]);
            return Some(if (l.v26 == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(88);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v27 = l.v26;
            return Some(if ((l.v24 as i64) != 0_i64) { 69 } else { 77 });
        }
        69 => {
            l.v42 = (80_i64.wrapping_mul((l.v24 as i64)));
            l.v28 = 0_i64;
            l.v29 = 0_i64;
            l.i = ((l.v24 as i64) as u64);
            return Some(70);
        }
        70 => {
            return Some(if ((l.i as i64) != l.v29) { 71 } else { 76 });
        }
        71 => {
            return Some(if (l.v42 == l.v28) { 73 } else { 75 });
        }
        72 => {
            l.v24 = ((l.i as i64) as u64);
            return Some(70);
        }
        73 => {
            return Some(76);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as i64;
            let _ = sub_a78570(&[l.v46, l.v25]);
            let _ = sub_a78570(&[(l.v47.wrapping_add(1_i64)), (l.v25.wrapping_add(40_i64))]);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(64_i64)))), (l.v47.wrapping_add(4_i64)));
            l.v30 = (_mm_loadu_si128(&[l.v46]) as i128);
            l.v31 = ((l.v46.wrapping_add(1_i64)) as i128);
            l.v32 = (l.v47 as i128);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(48_i64)))), (l.v47.wrapping_add(2_i64)));
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(32_i64)))), (l.v32 as i64));
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(16_i64)))), (l.v31 as i64));
            let _ = ((l.v27.wrapping_add(l.v28)), (l.v30 as i64));
            l.v28 = (l.v28 as i64).wrapping_add(80_i64);
            l.v25 = (l.v25 as i64).wrapping_add(80_i64);
            return Some(70);
        }
        76 => {
            l.result = (l.v24 as i64);
            return Some(78);
        }
        77 => {
            l.result = 0_i64;
            return Some(78);
        }
        78 => {
            l.a1 = l.v40;
            return Some(80);
        }
        79 => {
            l.v27 = 8_i64;
            l.result = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xa78570 | source=crates/kr-entity/src/sys.rs:? | blocks=80..96
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a78570_part2(l: &mut LocalsA78570, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a789a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = ((l.a1.wrapping_add(8_i64)), l.result);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v27);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v24 as i64));
            l.v3 = (-9223372036854775800_i64 as u64);
            return Some(81);
        }
        81 => {
            let _ = (l.a1, (l.v3 as i64));
            l._ret = l.result;
            return None;
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v6 = l.a1;
            l.v7 = ((l.a2.wrapping_add(32_i64)) as i8);
            l.v8 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 84 } else { 92 });
        }
        84 => {
            l.v9 = (l.a2.wrapping_add(16_i64));
            l.v10 = malloc(&[(l.a2.wrapping_add(24_i64))]);
            return Some(if (l.v10 == 0_i64) { 85 } else { 91 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_16c973(&[1_i64, (l.v8 as i64)]);
            return Some(87);
        }
        87 => {
            let _ = sub_16c973(&[8_i64, l.v6]);
            return Some(88);
        }
        88 => {
            let _ = sub_16c973(&[8_i64, (l.v2 as i64)]);
            return Some(89);
        }
        89 => {
            l.v38 = (sub_16c973(&[1_i64, (l.v2 as i64)]) as f64);
            l._ret = sub_a789a0(&[(l.v38 as i64)]);
            return None;
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v11 = l.v10;
            l.result = memcpy(&[l.v10, l.v9, (l.v8 as i64)]);
            return Some(93);
        }
        92 => {
            l.v11 = 1_i64;
            return Some(93);
        }
        93 => {
            let _ = ((l.v6.wrapping_add(32_i64)), (l.v7 as i64));
            let _ = ((l.v6.wrapping_add(8_i64)), (l.v8 as i64));
            let _ = ((l.v6.wrapping_add(16_i64)), l.v11);
            let _ = ((l.v6.wrapping_add(24_i64)), (l.v8 as i64));
            l.v33 = (-9223372036854775799_i64 as u64);
            return Some(59);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa78570 | size=1060B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a78570(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsA78570 {
        a1,
        a2,
        i: 0_u64,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i128,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0.0_f64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v5: 0_u64,
        v6: 0_i64,
        v7: 0_i8,
        v8: 0_u64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a78570_part0(&mut l, _pc),
            1 => sub_a78570_part1(&mut l, _pc),
            2 => sub_a78570_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa789a0 | size=249B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a789a0(mut a1: i64, mut a2: f64) {
    let mut v10: i64 = 0_i64;
    let mut v11: f64 = 0.0_f64;
    let mut v2: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a789a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = a1;
                v3 = (5_i64 as u64);
                _pc = if ((a1 ^ -9223372036854775808_i64) < 10_i64) { 1 } else { 2 };
            }
            1 => {
                v3 = ((a1 ^ -9223372036854775808_i64) as u64);
                _pc = 2;
            }
            2 => {
                _pc = match (v3 as i64) {
                    0_i64 => 4, /* unrecovered variant at 0xa789a0 */
                    _ => 31, /* unrecovered default arm at 0xa789a0 */
                };
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                return;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if (v2 != 0_i64) { 11 } else { 14 };
            }
            11 => {
                v8 = 1_i64;
                _pc = if ((v2 != -1_i64) || ({ let _ = ({ v8 = 2_i64; (v8 as i64) }); ((a1.wrapping_add(1_i64)) != 0_i64) })) { 12 } else { 13 };
            }
            12 => {
                let _ = free(&[(a1.wrapping_add(v8))]);
                _pc = 13;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 35;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v4 = (a1.wrapping_add(2_i64));
                v5 = a1;
                v6 = (a1.wrapping_add(3_i64));
                _pc = if (v6 != 0_i64) { 17 } else { 20 };
            }
            17 => {
                v7 = (a1.wrapping_add(2_i64));
                _pc = 18;
            }
            18 => {
                let _ = sub_a789a0(&[(a2 as i64)]);
                v7 = (v7 as i64).wrapping_add(40_i64);
                v6 = (v6 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v6 != 0_i64) { 18 } else { 19 };
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 27;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v4 = (a1.wrapping_add(2_i64));
                v5 = a1;
                v9 = (a1.wrapping_add(3_i64));
                _pc = if (v9 != 0_i64) { 23 } else { 26 };
            }
            23 => {
                v10 = (a1.wrapping_add(2_i64));
                _pc = 24;
            }
            24 => {
                let _ = sub_a789a0(&[(a2 as i64)]);
                let _ = sub_a789a0(&[(v11 as i64)]);
                v10 = (v10 as i64).wrapping_add(80_i64);
                v9 = (v9 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v9 != 0_i64) { 24 } else { 25 };
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = if ((v5.wrapping_add(1_i64)) != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[v4]);
                _pc = 29;
            }
            29 => {
                _pc = 35;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = if ((a1.wrapping_add(1_i64)) != 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = free(&[(a1.wrapping_add(2_i64))]);
                _pc = 33;
            }
            33 => {
                _pc = 35;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa78aa0 | size=110B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a78aa0(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i8 = 0_i8;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                result = 0_i64;
                _pc = if (a1 != 0_i64) { 1 } else { 16 };
            }
            1 => {
                _pc = 2;
            }
            2 => {
                v4 = (8_i64.wrapping_mul((a1.wrapping_add(450_i64))));
                v5 = -1_i64;
                _pc = 3;
            }
            3 => {
                _pc = if (v4 == 0_i64) { 4 } else { 10 };
            }
            4 => {
                v5 = (a1.wrapping_add(450_i64));
                _pc = 5;
            }
            5 => {
                _pc = if (0_i64 == 0_i64) { 6 } else { 8 };
            }
            6 => {
                return result;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                a1 = (a1.wrapping_add(((8_i64.wrapping_mul(v5)).wrapping_add(456_i64))));
                _pc = 2;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v6 = (((if (a3 > (a1.wrapping_add(((8_i64.wrapping_mul(v5)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (a3 < (a1.wrapping_add(((8_i64.wrapping_mul(v5)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
                v5 = (v5 as i64).wrapping_add(1_i64) as i64;
                v4 = (v4 as i64).wrapping_sub(8_i64);
                _pc = if ((v6 as i64) == 1_i64) { 3 } else { 11 };
            }
            11 => {
                _pc = if ((v6 as i64) != 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 5;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                return ((32_i64.wrapping_mul(v5)).wrapping_add(a1));
            }
            15 => {
                _pc = 16;
            }
            16 => {
                return result;
            }
            17 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xa88460 | size=1339B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a88460(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: f64 = 0.0_f64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: f64 = 0.0_f64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: f64 = 0.0_f64;
    let mut v30: f64 = 0.0_f64;
    let mut v31: f64 = 0.0_f64;
    let mut v32: f64 = 0.0_f64;
    let mut v33: f64 = 0.0_f64;
    let mut v34: f64 = 0.0_f64;
    let mut v35: f64 = 0.0_f64;
    let mut v36: f64 = 0.0_f64;
    let mut v37: f64 = 0.0_f64;
    let mut v38: f64 = 0.0_f64;
    let mut v39: f64 = 0.0_f64;
    let mut v40: f64 = 0.0_f64;
    let mut v42: f64 = 0.0_f64;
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
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a4d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a5080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v46 = ((a2.wrapping_add(3_i64)) as f64);
                v53 = (sub_13a4d40(&[]) as f64);
                v52 = (sub_13a5080(&[(v46 as i64)]) as f64);
                v43 = ((a4.wrapping_add(3_i64)) as f64);
                v47 = (sub_13a4d40(&[]) as f64);
                v10 = (sub_13a5080(&[(v43 as i64)]) as f64);
                v11 = ((a3.wrapping_add(15_i64)) as f64);
                v12 = ((a3.wrapping_add(16_i64)) as f64);
                v13 = ((((v53 as i64).wrapping_mul((v12 as i64))).wrapping_add((((v52 as i64).wrapping_mul((v11 as i64))).wrapping_add(a2)))) as f64);
                v14 = ((((v12 as i64).wrapping_mul((v52 as i64))).wrapping_add(((a2.wrapping_add(2_i64)).wrapping_sub(((v11 as i64).wrapping_mul((v53 as i64))))))) as f64);
                v15 = ((a5.wrapping_add(15_i64)) as f64);
                v16 = ((a5.wrapping_add(16_i64)) as f64);
                v17 = ((((v47 as i64).wrapping_mul((v16 as i64))).wrapping_add((((v10 as i64).wrapping_mul((v15 as i64))).wrapping_add((a4.wrapping_sub((v13 as i64))))))) as f64);
                v18 = ((((v16 as i64).wrapping_mul((v10 as i64))).wrapping_add(((a4.wrapping_add(2_i64)).wrapping_sub((((v15 as i64).wrapping_mul((v47 as i64))).wrapping_sub((v14 as i64))))))) as f64);
                v19 = (fabs(&[(((v53 as i64).wrapping_mul((v53 as i64))).wrapping_add(((v52 as i64).wrapping_mul((v52 as i64)))))]) as f64);
                v49 = ((a3.wrapping_add(17_i64)) as f64);
                v20 = (fabs(&[(((v53 as i64).wrapping_mul((v52 as i64))).wrapping_sub(((v53 as i64).wrapping_mul((v52 as i64)))))]) as f64);
                v48 = ((a3.wrapping_add(18_i64)) as f64);
                v21 = (fabs(&[(((v53 as i64).wrapping_mul((v47 as i64))).wrapping_add(((v10 as i64).wrapping_mul((v52 as i64)))))]) as f64);
                v51 = ((a5.wrapping_add(17_i64)) as f64);
                v45 = ((v10 as i64) as f64);
                v22 = (((v53 as i64).wrapping_mul((v10 as i64))) as f64);
                v23 = (fabs(&[(((v47 as i64).wrapping_mul((v52 as i64))).wrapping_sub(((v53 as i64).wrapping_mul((v10 as i64)))))]) as f64);
                v44 = ((a5.wrapping_add(18_i64)) as f64);
                v24 = ((((v23 as i64).wrapping_mul((v44 as i64))).wrapping_add((((v51 as i64).wrapping_mul((v21 as i64))).wrapping_add((((v48 as i64).wrapping_mul((v20 as i64))).wrapping_add((((v49 as i64).wrapping_mul((v19 as i64))).wrapping_sub(fabs(&[(((v17 as i64).wrapping_mul((v52 as i64))).wrapping_sub(((v53 as i64).wrapping_mul((v18 as i64)))))]))))))))) as f64);
                v25 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = if ((v24 as i64) <= ((0.0_f64).to_bits() as i64)) { 1 } else { 3 };
            }
            1 => {
                _pc = 17;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v50 = (0_i64 as f64);
                v42 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = if ((v24 as i64) != 0_i64) { 4 } else { 5 };
            }
            4 => {
                v26 = ((0_i64.wrapping_add((if ((((v17 as i64).wrapping_mul((v52 as i64))).wrapping_sub(((v53 as i64).wrapping_mul((v18 as i64))))) < ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))) as f64);
                v42 = (((v52 as i64).wrapping_mul((v26 as i64))) as f64);
                v25 = ((((v53 as i64).wrapping_neg()).wrapping_mul((v26 as i64))) as f64);
                v50 = ((v24 as i64) as f64);
                _pc = 5;
            }
            5 => {
                v27 = (fabs(&[((v22 as i64).wrapping_sub(((v47 as i64).wrapping_mul((v52 as i64)))))]) as f64);
                v28 = ((((v21 as i64).wrapping_mul((v44 as i64))).wrapping_add((((v51 as i64).wrapping_mul((v27 as i64))).wrapping_add((((v19 as i64).wrapping_mul((v48 as i64))).wrapping_add((((v20 as i64).wrapping_mul((v49 as i64))).wrapping_sub(fabs(&[(((v18 as i64).wrapping_mul((v52 as i64))).wrapping_add(((v17 as i64).wrapping_mul((v53 as i64)))))]))))))))) as f64);
                _pc = if ((v28 as i64) <= ((0.0_f64).to_bits() as i64)) { 6 } else { 8 };
            }
            6 => {
                _pc = 17;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v29 = ((v50 as i64) as f64);
                _pc = if ((v50 as i64) > (v28 as i64)) { 9 } else { 10 };
            }
            9 => {
                v30 = ((0_i64.wrapping_add((if ((((v18 as i64).wrapping_mul((v52 as i64))).wrapping_add(((v17 as i64).wrapping_mul((v53 as i64))))) < ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))) as f64);
                v25 = (((v52 as i64).wrapping_mul((v30 as i64))) as f64);
                v42 = (((v53 as i64).wrapping_mul((v30 as i64))) as f64);
                v29 = ((v28 as i64) as f64);
                _pc = 10;
            }
            10 => {
                v31 = (fabs(&[(((v47 as i64).wrapping_mul((v47 as i64))).wrapping_add(((v45 as i64).wrapping_mul((v45 as i64)))))]) as f64);
                v32 = (fabs(&[(((v47 as i64).wrapping_mul((v45 as i64))).wrapping_sub(((v47 as i64).wrapping_mul((v45 as i64)))))]) as f64);
                v33 = ((((v17 as i64).wrapping_mul((v45 as i64))).wrapping_sub(((v47 as i64).wrapping_mul((v18 as i64))))) as f64);
                v34 = ((((v32 as i64).wrapping_mul((v44 as i64))).wrapping_add((((v51 as i64).wrapping_mul((v31 as i64))).wrapping_add((((v27 as i64).wrapping_mul((v48 as i64))).wrapping_add((((v49 as i64).wrapping_mul((v21 as i64))).wrapping_sub(fabs(&[(v33 as i64)]))))))))) as f64);
                _pc = if ((v34 as i64) <= ((0.0_f64).to_bits() as i64)) { 11 } else { 13 };
            }
            11 => {
                _pc = 17;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if ((v29 as i64) > (v34 as i64)) { 14 } else { 15 };
            }
            14 => {
                v35 = ((0_i64.wrapping_add((if ((v33 as i64) < ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))) as f64);
                v42 = (((v45 as i64).wrapping_mul((v35 as i64))) as f64);
                v25 = ((((v47 as i64).wrapping_neg()).wrapping_mul((v35 as i64))) as f64);
                v29 = ((v34 as i64) as f64);
                _pc = 15;
            }
            15 => {
                v36 = ((((v18 as i64).wrapping_mul((v45 as i64))).wrapping_add(((v17 as i64).wrapping_mul((v47 as i64))))) as f64);
                v37 = ((((v31 as i64).wrapping_mul((v44 as i64))).wrapping_add((((v51 as i64).wrapping_mul((v32 as i64))).wrapping_add((((v48 as i64).wrapping_mul((v21 as i64))).wrapping_add((((v49 as i64).wrapping_mul((v23 as i64))).wrapping_sub(fabs(&[(v36 as i64)]))))))))) as f64);
                _pc = if ((v37 as i64) <= ((0.0_f64).to_bits() as i64)) { 16 } else { 18 };
            }
            16 => {
                _pc = 17;
            }
            17 => {
                result = 0_i64;
                _pc = 23;
            }
            18 => {
                _pc = if ((v29 as i64) > (v37 as i64)) { 19 } else { 20 };
            }
            19 => {
                v38 = ((0_i64.wrapping_add((if ((v36 as i64) < ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))) as f64);
                v25 = (((v45 as i64).wrapping_mul((v38 as i64))) as f64);
                v42 = (((v47 as i64).wrapping_mul((v38 as i64))) as f64);
                v29 = ((v37 as i64) as f64);
                _pc = 20;
            }
            20 => {
                v39 = ((a2.wrapping_add(1_i64)) as f64);
                v40 = ((a4.wrapping_add(1_i64)) as f64);
                result = 0_i64;
                _pc = if (((v40 as i64) < ((a3.wrapping_add(19_i64)).wrapping_add((v39 as i64)))) && ((v39 as i64) < ((v40 as i64).wrapping_add((a5.wrapping_add(19_i64)))))) { 21 } else { 22 };
            }
            21 => {
                let _ = ((a1.wrapping_add(8_i64)), (v42 as i64));
                let _ = ((a1.wrapping_add(16_i64)), (v25 as i64));
                let _ = ((a1.wrapping_add(24_i64)), (v29 as i64));
                result = 1_i64;
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = (a1, result);
                return result;
            }
            24 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xa8a0a0 | size=582B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a8a0a0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut si128: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7b360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a816a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8a2f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_a8a2f0(&[]);
                v6 = (a1.wrapping_add(8_i64));
                v7 = (a1.wrapping_add(16_i64));
                _pc = if (v7 != 0_i64) { 1 } else { 4 };
            }
            1 => {
                v8 = (a1.wrapping_add(8_i64));
                _pc = 2;
            }
            2 => {
                let _ = sub_a816a0(&[v8]);
                v8 = (v8 as i64).wrapping_add(200_i64);
                v7 = (v7 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v7 != 0_i64) { 2 } else { 3 };
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if (a1 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = free(&[v6]);
                _pc = 6;
            }
            6 => {
                let _ = ((a1.wrapping_add(16_i64)), (a2.wrapping_add(16_i64)));
                let _ = (a1, a2);
                v9 = (a1.wrapping_add(24_i64));
                v10 = (a1.wrapping_add(32_i64));
                v11 = (a1.wrapping_add(40_i64));
                _pc = if (v11 != 0_i64) { 7 } else { 12 };
            }
            7 => {
                v12 = (v10.wrapping_add(24_i64));
                _pc = 8;
            }
            8 => {
                _pc = if ((v12.wrapping_sub(3_i64)) != 0_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = free(&[(v12.wrapping_sub(2_i64))]);
                _pc = 10;
            }
            10 => {
                let _ = sub_a7b360(&[v12]);
                v12 = (v12 as i64).wrapping_add(13_i64);
                v11 = (v11 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v11 != 0_i64) { 8 } else { 11 };
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = if ((v9.wrapping_add(0_i64)) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = free(&[v10]);
                _pc = 14;
            }
            14 => {
                let _ = ((a1.wrapping_add(40_i64)), ((a3.wrapping_add(1_i64)).wrapping_add(0_i64)));
                let _ = (v9, _mm_loadu_si128(&[a3]));
                _pc = if ((a1.wrapping_add(48_i64)) != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = free(&[(a1.wrapping_add(56_i64))]);
                _pc = 16;
            }
            16 => {
                _pc = if ((a1.wrapping_add(72_i64)) != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = free(&[(a1.wrapping_add(80_i64))]);
                _pc = 18;
            }
            18 => {
                _pc = if ((a1.wrapping_add(96_i64)) != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = free(&[(a1.wrapping_add(104_i64))]);
                _pc = 20;
            }
            20 => {
                let _ = (0_i64, (a1.wrapping_add(128_i64)));
                _pc = if (0_i64 != 0_i64) { 21 } else { 34 };
            }
            21 => {
                v25 = (a1.wrapping_add(128_i64));
                v14 = (a1.wrapping_add(144_i64));
                _pc = if (v14 != 0_i64) { 22 } else { 31 };
            }
            22 => {
                v15 = (a1.wrapping_add(120_i64));
                v16 = (v15.wrapping_add(1_i64));
                let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[v15])])));
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = if (0_i64 == 0_i64) { 25 } else { 27 };
            }
            25 => {
                si128 = (_mm_load_si128(&[v16]) as i128);
                v15 = (v15 as i64).wrapping_sub(48_i64);
                v16 = (v16 as i64).wrapping_add(1_i64) as i64;
                let _ = (0_i64, _mm_movemask_epi8(&[(si128 as i64)]));
                _pc = 24;
            }
            26 => {
                let _ = (((0_i64 as u16) as i64), (!0_i64));
                _pc = 24;
            }
            27 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v19 = (-3_i64.wrapping_mul(0_i64));
                _pc = if (((v15.wrapping_add((v19.wrapping_sub(1_i64)))).wrapping_sub(1_i64)) != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = free(&[((v15.wrapping_add((v19.wrapping_sub(1_i64)))).wrapping_add(0_i64))]);
                _pc = 29;
            }
            29 => {
                let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                v14 = (v14 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v14 != 0_i64) { 23 } else { 30 };
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = if ((49_i64.wrapping_mul(v25)) != -65_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = free(&[((a1.wrapping_add(120_i64)).wrapping_sub(((48_i64.wrapping_mul(v25)).wrapping_sub(48_i64))))]);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                let _ = ((a1.wrapping_add(160_i64)), (a4.wrapping_add(7_i64)));
                let _ = ((a1.wrapping_add(144_i64)), (a4.wrapping_add(6_i64)));
                let _ = ((a1.wrapping_add(128_i64)), (a4.wrapping_add(5_i64)));
                let _ = ((a1.wrapping_add(112_i64)), (a4.wrapping_add(4_i64)));
                v21 = (a4 as i128);
                v22 = ((a4.wrapping_add(1_i64)) as i128);
                v23 = ((a4.wrapping_add(2_i64)) as i128);
                let _ = ((a1.wrapping_add(96_i64)), (a4.wrapping_add(3_i64)));
                let _ = ((a1.wrapping_add(80_i64)), (v23 as i64));
                let _ = ((a1.wrapping_add(64_i64)), (v22 as i64));
                let _ = ((a1.wrapping_add(48_i64)), (v21 as i64));
                return a4;
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xa8a2f0 | source=crates/kr-entity/src/sys.rs:? | blocks=240 | chunks=6
#[allow(dead_code)]
struct LocalsA8A2F0 {
    a1: i64,
    v1: i64,
    v10: i64,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: u64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: u64,
    v22: i64,
    v23: u64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: i64,
    v29: u64,
    v3: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: i64,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: f64,
    v50: u64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/6 | addr=0xa8a2f0 | source=crates/kr-entity/src/sys.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8a2f0_part0(l: &mut LocalsA8A2F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7ff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8ab40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = (l.a1.wrapping_add(34_i64));
            l.v3 = (l.a1.wrapping_add(35_i64));
            l.v4 = l.v2;
            return Some(if (l.v2 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            l.v4 = (l.a1.wrapping_add(36_i64));
            return Some(2);
        }
        2 => {
            let _ = ((l.v57.wrapping_add(0_i64)), (if (l.v2 != 0_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v57.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v57.wrapping_add(2_i64)), l.v2);
            let _ = ((l.v57.wrapping_add(3_i64)), l.v3);
            let _ = ((l.v57.wrapping_add(4_i64)), (l.v57.wrapping_add(0_i64)));
            let _ = ((l.v57.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v57.wrapping_add(6_i64)), l.v2);
            let _ = ((l.v57.wrapping_add(7_i64)), l.v3);
            let _ = ((l.v57.wrapping_add(8_i64)), l.v4);
            let _ = sub_a8ab40(&[l.v55, l.v57]);
            l.v6 = (l.v55.wrapping_add(0_i64));
            l.v7 = (l.v55.wrapping_add(1_i64));
            return Some(if (l.v56 != 0_i64) { 3 } else { 6 });
        }
        3 => {
            l.v8 = (4_i64.wrapping_mul(l.v56));
            l.v9 = 0_i64;
            return Some(4);
        }
        4 => {
            let _ = sub_a7ff20(&[l.v1, (l.v7.wrapping_add(l.v9)), 0_i64, 5_i64]);
            l.v9 = (l.v9 as i64).wrapping_add(4_i64);
            return Some(if (l.v8 != l.v9) { 4 } else { 5 });
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if (l.v6 != 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = free(&[l.v7]);
            return Some(8);
        }
        8 => {
            l.v10 = (l.v1.wrapping_add(34_i64));
            l.v11 = ((l.v1.wrapping_add(35_i64)) as u64);
            let _ = ((l.v1.wrapping_add(34_i64)), 0_i64);
            l.v12 = (l.v1.wrapping_add(36_i64));
            let _ = ((l.v1.wrapping_add(36_i64)), 0_i64);
            l.v53 = l.v1;
            return Some(if (l.v10 != 0_i64) { 9 } else { 94 });
        }
        9 => {
            return Some(if (l.v12 != 0_i64) { 10 } else { 70 });
        }
        10 => {
            l.v51 = l.v12;
            l.v13 = 0_i64;
            l.v14 = (l.v10 as u64);
            l.v10 = 0_i64;
            return Some(11);
        }
        11 => {
            return Some(if true { 12 } else { 62 });
        }
        12 => {
            return Some(if (l.v10 != 0_i64) { 13 } else { 18 });
        }
        13 => {
            return Some(if ((l.v11 as i64) < (l.v10.wrapping_add(3591_i64))) { 14 } else { 16 });
        }
        14 => {
            return Some(32);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(36);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 19 } else { 21 });
        }
        19 => {
            l.v10 = (l.v14 as i64);
            return Some(30);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v10 = (l.v14 as i64);
            return Some(if (((l.v11 as i64) & 7_i64) == 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(62);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v17 = 0_i64;
            return Some(25);
        }
        25 => {
            l.v10 = (l.v10.wrapping_add(898_i64));
            l.v17 = (l.v17 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v11 as i64) & 7_i64) != l.v17) { 25 } else { 26 });
        }
        26 => {
            l.v18 = (((l.v11 as i64).wrapping_sub(l.v17)) as u64);
            return Some(if ((l.v11 as i64) >= 8_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(67);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v11 = (0_i64 as u64);
            l.v14 = (0_i64 as u64);
            return Some(if ((l.v10.wrapping_add(3591_i64)) != 0_i64) { 31 } else { 34 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v16 = l.v10;
            return Some(41);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v16 = l.v10;
            return Some(if (l.v10 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(151);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as u64;
            l.v11 = ((l.v10.wrapping_add(3590_i64)) as u64);
            let _ = free(&[l.v10]);
            l.v10 = l.v16;
            return Some(if ((l.v11 as i64) >= (l.v16.wrapping_add(3591_i64))) { 35 } else { 40 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xa8a2f0 | source=crates/kr-entity/src/sys.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8a2f0_part1(l: &mut LocalsA8A2F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a79890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 42 } else { 57 });
        }
        42 => {
            l.v19 = (l.v16.wrapping_add(((l.v11 as i64).wrapping_add(899_i64))));
            return Some(if (((l.v14 as i64) & 7_i64) != 0_i64) { 43 } else { 51 });
        }
        43 => {
            l.v20 = 0_i64;
            return Some(44);
        }
        44 => {
            l.v13 = 0_i64;
            l.v19 = (l.v19.wrapping_add(7184_i64));
            l.v20 = (l.v20 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v14 as i64) & 7_i64) != l.v20) { 44 } else { 45 });
        }
        45 => {
            l.v21 = (((l.v14 as i64).wrapping_sub(l.v20)) as u64);
            return Some(if ((l.v14 as i64) >= 8_i64) { 46 } else { 50 });
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v13 = ({ let _ = (({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 }), [(((((((l.v19.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64))]); 0_i64 });
            l.v19 = (l.v13.wrapping_add(898_i64));
            l.v21 = ((l.v21 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 47 } else { 49 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(55);
        }
        51 => {
            l.v21 = ((l.v14 as i64) as u64);
            return Some(if ((l.v14 as i64) >= 8_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(48);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v15 = (0_i64 as u64);
            return Some(58);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v15 = (((l.v11 as i64).wrapping_add(1_i64)) as u64);
            l.v13 = l.v16;
            return Some(58);
        }
        58 => {
            let _ = sub_a79890(&[(l.v16.wrapping_add(((81_i64.wrapping_mul((l.v11 as i64))).wrapping_add(1_i64))))]);
            l.v14 = (0_i64 as u64);
            l.v11 = ((l.v15 as i64) as u64);
            l.v51 = (l.v51 as i64).wrapping_sub(1_i64) as i64;
            l.v10 = l.v13;
            l.v1 = l.v53;
            l.v13 = 0_i64;
            return Some(if (l.v51 == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(78);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(11);
        }
        62 => {
            l.v18 = ((l.v11 as i64) as u64);
            return Some(if ((l.v11 as i64) < 8_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(30);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v10 = ((((((((l.v10.wrapping_add(898_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v18 = ((l.v18 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v18 as i64) != 0_i64) { 66 } else { 68 });
        }
        68 => {
            return Some(30);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(78);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if (((l.v11 as i64) & 7_i64) != 0_i64) { 74 } else { 86 });
        }
        74 => {
            l.v22 = 0_i64;
            return Some(75);
        }
        75 => {
            l.v10 = (l.v10.wrapping_add(898_i64));
            l.v22 = (l.v22 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v11 as i64) & 7_i64) != l.v22) { 75 } else { 76 });
        }
        76 => {
            l.v23 = (((l.v11 as i64).wrapping_sub(l.v22)) as u64);
            return Some(if ((l.v11 as i64) < 8_i64) { 77 } else { 85 });
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v24 = l.v10;
            return Some(if (l.v10 != 0_i64) { 79 } else { 82 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xa8a2f0 | source=crates/kr-entity/src/sys.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8a2f0_part2(l: &mut LocalsA8A2F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v25 = l.v24;
            let _ = free(&[l.v10]);
            l.v24 = l.v25;
            l.v10 = l.v25;
            return Some(if (l.v25 != 0_i64) { 80 } else { 81 });
        }
        81 => {
            return Some(83);
        }
        82 => {
            l.v25 = l.v10;
            return Some(83);
        }
        83 => {
            let _ = free(&[l.v25]);
            return Some(95);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(90);
        }
        86 => {
            l.v23 = ((l.v11 as i64) as u64);
            return Some(if ((l.v11 as i64) < 8_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(78);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v10 = ((((((((l.v10.wrapping_add(898_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v23 = ((l.v23 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v23 as i64) != 0_i64) { 91 } else { 92 });
        }
        92 => {
            return Some(78);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v26 = (l.v1.wrapping_add(37_i64));
            l.v27 = ((l.v1.wrapping_add(38_i64)) as u64);
            let _ = ((l.v1.wrapping_add(37_i64)), 0_i64);
            l.v28 = (l.v1.wrapping_add(39_i64));
            let _ = ((l.v1.wrapping_add(39_i64)), 0_i64);
            return Some(if (l.v26 == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(185);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if (l.v28 != 0_i64) { 99 } else { 163 });
        }
        99 => {
            l.v10 = 0_i64;
            l.v29 = (l.v26 as u64);
            return Some(100);
        }
        100 => {
            return Some(if (l.v10 != 0_i64) { 101 } else { 131 });
        }
        101 => {
            return Some(if ((l.v27 as i64) >= (l.v10.wrapping_add(225_i64))) { 102 } else { 104 });
        }
        102 => {
            return Some(141);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v26 = l.v10;
            return Some(106);
        }
        106 => {
            return Some(if ((l.v29 as i64) != 0_i64) { 107 } else { 126 });
        }
        107 => {
            l.v32 = (l.v26.wrapping_add(((l.v27 as i64).wrapping_add(58_i64))));
            return Some(if (((l.v29 as i64) & 7_i64) != 0_i64) { 108 } else { 118 });
        }
        108 => {
            l.v33 = 0_i64;
            return Some(109);
        }
        109 => {
            l.v26 = l.v32;
            l.v32 = (l.v32.wrapping_add(456_i64));
            l.v33 = (l.v33 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v29 as i64) & 7_i64) != l.v33) { 109 } else { 110 });
        }
        110 => {
            l.v34 = (((l.v29 as i64).wrapping_sub(l.v33)) as u64);
            return Some(if ((l.v29 as i64) < 8_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(122);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v26 = (((((((l.v32.wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64));
            l.v32 = (l.v26.wrapping_add(57_i64));
            l.v34 = ((l.v34 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v34 as i64) != 0_i64) { 114 } else { 116 });
        }
        116 => {
            return Some(122);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v34 = ((l.v29 as i64) as u64);
            return Some(if ((l.v29 as i64) >= 8_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(115);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xa8a2f0 | source=crates/kr-entity/src/sys.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8a2f0_part3(l: &mut LocalsA8A2F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v27 = (0_i64 as u64);
            l.v29 = (0_i64 as u64);
            l.v10 = l.v26;
            return Some(if (((l.v28.wrapping_neg()).wrapping_neg()) == 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(179);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(130);
        }
        126 => {
            l.v27 = (l.v27 as i64).wrapping_add(1_i64) as u64;
            l.v29 = (0_i64 as u64);
            l.v10 = l.v26;
            return Some(if (((l.v28.wrapping_neg()).wrapping_neg()) == 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(179);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(100);
        }
        131 => {
            return Some(if ((l.v27 as i64) == 0_i64) { 132 } else { 134 });
        }
        132 => {
            l.v10 = (l.v29 as i64);
            return Some(139);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v10 = (l.v29 as i64);
            return Some(if (((l.v27 as i64) & 7_i64) != 0_i64) { 135 } else { 155 });
        }
        135 => {
            l.v30 = 0_i64;
            return Some(136);
        }
        136 => {
            l.v10 = (l.v10.wrapping_add(57_i64));
            l.v30 = (l.v30 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v27 as i64) & 7_i64) != l.v30) { 136 } else { 137 });
        }
        137 => {
            l.v31 = (((l.v27 as i64).wrapping_sub(l.v30)) as u64);
            return Some(if ((l.v27 as i64) < 8_i64) { 138 } else { 154 });
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v27 = (0_i64 as u64);
            l.v29 = (0_i64 as u64);
            return Some(if ((l.v10.wrapping_add(225_i64)) == 0_i64) { 140 } else { 152 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(if true { 143 } else { 150 });
        }
        143 => {
            l.v26 = (l.v10.wrapping_add(44_i64));
            return Some(if (l.v26 == 0_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(150);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as u64;
            l.v27 = ((l.v10.wrapping_add(224_i64)) as u64);
            let _ = free(&[l.v10]);
            l.v10 = l.v26;
            return Some(if ((l.v27 as i64) < (l.v26.wrapping_add(225_i64))) { 147 } else { 149 });
        }
        147 => {
            return Some(106);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(142);
        }
        150 => {
            return Some(151);
        }
        151 => {
            let _ = free(&[l.v10]);
            let _ = sub_1726b0(&[0_i64]);
            return Some(152);
        }
        152 => {
            return Some(105);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(159);
        }
        155 => {
            l.v31 = ((l.v27 as i64) as u64);
            return Some(if ((l.v27 as i64) < 8_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(139);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xa8a2f0 | source=crates/kr-entity/src/sys.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8a2f0_part4(l: &mut LocalsA8A2F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v10 = ((((((((l.v10.wrapping_add(57_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64));
            l.v31 = ((l.v31 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v31 as i64) != 0_i64) { 160 } else { 161 });
        }
        161 => {
            return Some(139);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(if ((l.v27 as i64) != 0_i64) { 164 } else { 178 });
        }
        164 => {
            return Some(if (((l.v27 as i64) & 7_i64) == 0_i64) { 165 } else { 170 });
        }
        165 => {
            l.v36 = ((l.v27 as i64) as u64);
            return Some(if ((l.v27 as i64) < 8_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(179);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(175);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v35 = 0_i64;
            return Some(171);
        }
        171 => {
            l.v26 = (l.v26.wrapping_add(57_i64));
            l.v35 = (l.v35 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v27 as i64) & 7_i64) != l.v35) { 171 } else { 172 });
        }
        172 => {
            l.v36 = (((l.v27 as i64).wrapping_sub(l.v35)) as u64);
            return Some(if ((l.v27 as i64) >= 8_i64) { 173 } else { 177 });
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v26 = ((((((((l.v26.wrapping_add(57_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64));
            l.v36 = ((l.v36 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v36 as i64) != 0_i64) { 174 } else { 176 });
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v37 = (l.v26.wrapping_add(44_i64));
            return Some(if (l.v37 != 0_i64) { 180 } else { 183 });
        }
        180 => {
            l.v1 = l.v53;
            return Some(181);
        }
        181 => {
            l.v38 = l.v37;
            let _ = free(&[l.v26]);
            l.v37 = (l.v38.wrapping_add(44_i64));
            l.v26 = l.v38;
            return Some(if (l.v37 != 0_i64) { 181 } else { 182 });
        }
        182 => {
            return Some(184);
        }
        183 => {
            l.v38 = l.v26;
            l.v1 = l.v53;
            return Some(184);
        }
        184 => {
            let _ = free(&[l.v38]);
            return Some(185);
        }
        185 => {
            l.v39 = l.v1;
            l.v40 = (l.v1.wrapping_add(23_i64));
            l.v41 = (l.v39.wrapping_add(24_i64));
            let _ = ((l.v39.wrapping_add(24_i64)), 0_i64);
            return Some(if (l.v41 != 0_i64) { 186 } else { 213 });
        }
        186 => {
            l.v42 = 0_i64;
            l.v54 = l.v41;
            return Some(187);
        }
        187 => {
            l.v44 = (((l.v40.wrapping_add((56_i64.wrapping_mul(l.v42)))).wrapping_add(9223372036854775798_i64)) as u64);
            return Some(if ((l.v44 as i64) >= 6_i64) { 188 } else { 189 });
        }
        188 => {
            l.v44 = (4_i64 as u64);
            return Some(189);
        }
        189 => {
            l.v43 = (l.v40.wrapping_add((56_i64.wrapping_mul(l.v42))));
            return Some(match (l.v44 as i64) {
                0_i64 => 191, /* unrecovered variant at 0xa8a2f0 */
                _ => 209, /* unrecovered default arm at 0xa8a2f0 */
            });
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v43 = (l.v43 as i64).wrapping_add(8_i64);
            return Some(207);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(if ((l.v43.wrapping_add(8_i64)) != 0_i64) { 195 } else { 196 });
        }
        195 => {
            let _ = free(&[(l.v43.wrapping_add(16_i64))]);
            return Some(196);
        }
        196 => {
            return Some(211);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v52 = (l.v43.wrapping_add(16_i64));
            l.v45 = (l.v43.wrapping_add(24_i64));
            return Some(if (l.v45 != 0_i64) { 199 } else { 202 });
        }
        199 => {
            l.v46 = (l.v43.wrapping_add(16_i64));
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xa8a2f0 | source=crates/kr-entity/src/sys.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8a2f0_part5(l: &mut LocalsA8A2F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a789a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_a789a0(&[l.v46, (l.v5 as i64)]);
            l.v46 = (l.v46 as i64).wrapping_add(5_i64);
            l.v45 = (l.v45 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v45 != 0_i64) { 200 } else { 201 });
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v41 = l.v54;
            return Some(if ((l.v43.wrapping_add(8_i64)) != 0_i64) { 203 } else { 204 });
        }
        203 => {
            let _ = free(&[l.v52]);
            return Some(204);
        }
        204 => {
            return Some(211);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            let _ = sub_a789a0(&[l.v43, (l.v5 as i64)]);
            return Some(211);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(211);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v42 = (l.v42 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v42 != l.v41) { 187 } else { 212 });
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v47 = (l.v53.wrapping_add(26_i64));
            l.v48 = (l.v53.wrapping_add(27_i64));
            let _ = ((l.v53.wrapping_add(27_i64)), 0_i64);
            return Some(if (l.v48 != 0_i64) { 214 } else { 238 });
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(if true { 216 } else { 229 });
        }
        216 => {
            l.v50 = ((l.v47 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v47 >= 0_i64) { 217 } else { 218 });
        }
        217 => {
            l.v50 = (5_i64 as u64);
            return Some(218);
        }
        218 => {
            return Some(if ((l.v50 as i64) != 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(229);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v49 = 2_i64;
            return Some(if ((l.v47.wrapping_add(1_i64)) != 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(236);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v47 = (l.v47 as i64).wrapping_add(6_i64);
            return Some(if (((l.v48.wrapping_neg()).wrapping_neg()) == 0_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(239);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(215);
        }
        229 => {
            return Some(if ((l.v50 as i64) != 5_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(225);
        }
        231 => {
            return Some(232);
        }
        232 => {
            l.v49 = 1_i64;
            return Some(if (l.v47 == 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(225);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            let _ = free(&[(l.v47.wrapping_add(l.v49))]);
            return Some(225);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            let _ = ((l.v53.wrapping_add(41_i64)), 0_i64);
            let _ = ((l.v53.wrapping_add(96_i64)), 10000_i64);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa8a2f0 | size=2125B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a8a2f0(mut a1: i64) {
    let mut l = LocalsA8A2F0 {
        a1,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_u64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0.0_f64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a8a2f0_part0(&mut l, _pc),
            1 => sub_a8a2f0_part1(&mut l, _pc),
            2 => sub_a8a2f0_part2(&mut l, _pc),
            3 => sub_a8a2f0_part3(&mut l, _pc),
            4 => sub_a8a2f0_part4(&mut l, _pc),
            5 => sub_a8a2f0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xa8ab40 | source=crates/kr-entity/src/sys.rs:? | blocks=77 | chunks=2
#[allow(dead_code)]
struct LocalsA8AB40 {
    a1: i64,
    a2: i64,
    a3: i64,
    result: i64,
    v10: u64,
    v11: i8,
    v12: i64,
    v13: u64,
    v14: u64,
    v15: u64,
    v16: i64,
    v17: u64,
    v18: i64,
    v19: i64,
    v20: u64,
    v21: f64,
    v3: u64,
    v4: i64,
    v5: i64,
    v7: u64,
    v8: u64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xa8ab40 | source=crates/kr-entity/src/sys.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8ab40_part0(l: &mut LocalsA8AB40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = ((l.a2.wrapping_add(64_i64)) as u64);
            return Some(if (((4_i64.wrapping_mul((l.v3 as i64))) >= 9223372036854775805_i64) || (((l.v3 as i64).wrapping_shr((62_i64 as u32))) != 0_i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, l.a3]);
            return Some(2);
        }
        2 => {
            return Some(if ((4_i64.wrapping_mul((l.v3 as i64))) == 0_i64) { 3 } else { 9 });
        }
        3 => {
            l.result = 0_i64;
            l.v7 = (0_i64 as u64);
            return Some(if ((l.v3 as i64) == 0_i64) { 4 } else { 7 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = (l.a1, (l.v7 as i64));
            let _ = ((l.a1.wrapping_add(1_i64)), l.result);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v3 as i64));
            l._ret = l.result;
            return None;
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(14);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v4 = l.a1;
            l.v5 = l.a2;
            l.result = malloc(&[(4_i64.wrapping_mul((l.v3 as i64)))]);
            l.a2 = l.v5;
            l.a1 = l.v4;
            l.v7 = ((l.v3 as i64) as u64);
            return Some(if (l.result != 0_i64) { 10 } else { 75 });
        }
        10 => {
            return Some(if ((l.v3 as i64) == 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(5);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v8 = ((l.a2.wrapping_add(24_i64)) as u64);
            l.v9 = ((l.a2.wrapping_add(16_i64)) as u64);
            l.v10 = ((l.a2.wrapping_add(8_i64)) as u64);
            l.v11 = (l.a2 as i8);
            l.v12 = 0_i64;
            l.v13 = ((l.v3 as i64) as u64);
            return Some(15);
        }
        15 => {
            return Some(if true { 16 } else { 67 });
        }
        16 => {
            return Some(if (((l.v11 as i64) & 1_i64) == 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(18);
        }
        18 => {
            return Some(if ((l.v10 as i64) != 0_i64) { 19 } else { 24 });
        }
        19 => {
            return Some(if ((l.v8 as i64) < ((l.v10 as i64).wrapping_add(7182_i64))) { 20 } else { 22 });
        }
        20 => {
            return Some(38);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(42);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if ((l.v8 as i64) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            l.v10 = ((l.v9 as i64) as u64);
            return Some(36);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v10 = ((l.v9 as i64) as u64);
            return Some(if (((l.v8 as i64) & 7_i64) == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(67);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v16 = 0_i64;
            return Some(31);
        }
        31 => {
            l.v10 = (((l.v10 as i64).wrapping_add(7184_i64)) as u64);
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v8 as i64) & 7_i64) != l.v16) { 31 } else { 32 });
        }
        32 => {
            l.v17 = (((l.v8 as i64).wrapping_sub(l.v16)) as u64);
            return Some(if ((l.v8 as i64) >= 8_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(72);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v9 = (0_i64 as u64);
            l.v8 = (0_i64 as u64);
            return Some(if (((l.v10 as i64).wrapping_add(7182_i64)) != 0_i64) { 37 } else { 40 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v15 = ((l.v10 as i64) as u64);
            return Some(46);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xa8ab40 | source=crates/kr-entity/src/sys.rs:? | blocks=40..77
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_a8ab40_part1(l: &mut LocalsA8AB40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8adf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v15 = ((l.v10 as i64) as u64);
            return Some(if ((l.v10 as i64) == 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(44);
        }
        44 => {
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as u64;
            l.v8 = (((l.v10 as i64).wrapping_add(7180_i64)) as u64);
            l.v10 = ((l.v10 as i64) as u64);
            return Some(if ((l.v8 as i64) >= ((l.v15 as i64).wrapping_add(7182_i64))) { 41 } else { 45 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if ((l.v9 as i64) != 0_i64) { 47 } else { 62 });
        }
        47 => {
            l.v18 = ((l.v15 as i64).wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_add(7192_i64))));
            return Some(if (((l.v9 as i64) & 7_i64) != 0_i64) { 48 } else { 56 });
        }
        48 => {
            l.v19 = 0_i64;
            return Some(49);
        }
        49 => {
            l.v10 = (l.v18 as u64);
            l.v18 = (l.v18.wrapping_add(7184_i64));
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v9 as i64) & 7_i64) != l.v19) { 49 } else { 50 });
        }
        50 => {
            l.v20 = (((l.v9 as i64).wrapping_sub(l.v19)) as u64);
            return Some(if ((l.v9 as i64) >= 8_i64) { 51 } else { 55 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v10 = ((((((((l.v18.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v18 = ((l.v10 as i64).wrapping_add(7184_i64));
            l.v20 = ((l.v20 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v20 as i64) != 0_i64) { 52 } else { 54 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(60);
        }
        56 => {
            l.v20 = ((l.v9 as i64) as u64);
            return Some(if ((l.v9 as i64) >= 8_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(53);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v14 = (0_i64 as u64);
            return Some(63);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v14 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            l.v10 = ((l.v15 as i64) as u64);
            return Some(63);
        }
        63 => {
            l.v13 = (l.v13 as i64).wrapping_sub(1_i64) as u64;
            let _ = ((l.result.wrapping_add(0_i64)), ((l.v15 as i64).wrapping_add(((4_i64.wrapping_mul((l.v8 as i64))).wrapping_add(7136_i64)))));
            l.v11 = (1_i64 as i8);
            l.v8 = ((l.v14 as i64) as u64);
            l.v9 = (0_i64 as u64);
            return Some(if ((l.v13 as i64) == 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(5);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(15);
        }
        67 => {
            l.v17 = ((l.v8 as i64) as u64);
            return Some(if ((l.v8 as i64) < 8_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(36);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v10 = ((((((((((l.v10 as i64).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)) as u64);
            l.v17 = ((l.v17 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v17 as i64) != 0_i64) { 71 } else { 73 });
        }
        73 => {
            return Some(36);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v21 = (sub_16c973(&[4_i64, (4_i64.wrapping_mul((l.v3 as i64)))]) as f64);
            l._ret = sub_a8adf0(&[(l.v21 as i64)]);
            return None;
        }
        76 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa8ab40 | size=679B | source=crates/kr-entity/src/sys.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_a8ab40(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = LocalsA8AB40 {
        a1,
        a2,
        a3,
        result: 0_i64,
        v10: 0_u64,
        v11: 0_i8,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0.0_f64,
        v3: 0_u64,
        v4: 0_i64,
        v5: 0_i64,
        v7: 0_u64,
        v8: 0_u64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a8ab40_part0(&mut l, _pc),
            1 => sub_a8ab40_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
