// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-script/src/luau_vm/v8math.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=297 | chunks=8
#[allow(dead_code)]
struct LocalsEA4D60 {
    a1: i64,
    a2: f64,
    i: i64,
    v10: f64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: u64,
    v104: i32,
    v105: i64,
    v106: i32,
    v107: i64,
    v108: i32,
    v109: i64,
    v11: i128,
    v110: f64,
    v111: f64,
    v112: u64,
    v113: f64,
    v114: i64,
    v115: i128,
    v116: i32,
    v117: i32,
    v118: i32,
    v119: i32,
    v12: f64,
    v120: i64,
    v121: i32,
    v122: i64,
    v123: i128,
    v124: i128,
    v125: bool,
    v126: i128,
    v127: u64,
    v128: i128,
    v129: i128,
    v13: i64,
    v130: i128,
    v131: i64,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i128,
    v145: i32,
    v146: f64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: bool,
    v150: f64,
    v151: i32,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: f64,
    v158: i64,
    v159: i64,
    v16: u32,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i128,
    v167: i128,
    v168: i64,
    v169: i128,
    v17: i128,
    v170: i128,
    v171: i64,
    v172: i64,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: i128,
    v178: i128,
    v179: i128,
    v18: i128,
    v180: i128,
    v181: i128,
    v19: f64,
    v2: i128,
    v20: f64,
    v21: f64,
    v22: f64,
    v23: i32,
    v24: i32,
    v25: i8,
    v26: i32,
    v27: i128,
    v28: u32,
    v29: i8,
    v3: i128,
    v30: i64,
    v31: u32,
    v32: i32,
    v33: i32,
    v34: i32,
    v35: i64,
    v36: f64,
    v37: i128,
    v38: f64,
    v39: i128,
    v40: f64,
    v41: f64,
    v42: i64,
    v43: i128,
    v44: i128,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: f64,
    v49: f64,
    v5: u32,
    v50: f64,
    v51: f64,
    v52: f64,
    v53: f64,
    v54: u32,
    v55: u64,
    v56: f64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i32,
    v60: f64,
    v61: i32,
    v62: f64,
    v63: f64,
    v64: f64,
    v65: i32,
    v66: f64,
    v67: u64,
    v68: i32,
    v69: i32,
    v7: f64,
    v70: i32,
    v71: f64,
    v72: f64,
    v73: f64,
    v74: i32,
    v75: i32,
    v76: i64,
    v77: i64,
    v78: i8,
    v79: u64,
    v8: f64,
    v80: i64,
    v81: i32,
    v82: i32,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i32,
    v88: i32,
    v89: f64,
    v9: f64,
    v90: i64,
    v91: i32,
    v92: bool,
    v93: i64,
    v94: u64,
    v95: i8,
    v96: u64,
    v97: i64,
    v98: i128,
    v99: i64,
    _ret: i64,
}

// split-helper 1/8 | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_ea4d60_part0(l: &mut LocalsEA4D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            l.v5 = ((((((l.a2 as i64) as u64) >> 32) as i64) & 2147483647_i64) as u32);
            return Some(if ((((((l.a2 as i64) as u64) >> 32) as i64) & 2147483647_i64) < 1072243196_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = (l.a1, (l.a2 as i64));
            let _ = ((l.a1.wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            l._ret = 0_i64;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if ((l.v5 as i64) < 1073928572_i64) { 4 } else { 16 });
        }
        4 => {
            return Some(if (((((l.a2 as i64) >> 32) as i32) as i64) <= 0_i64) { 5 } else { 10 });
        }
        5 => {
            l.v21 = (((l.a2 as i64).wrapping_add(((1.570796326734126_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v5 as i64) == 1073291771_i64) { 6 } else { 7 });
        }
        6 => {
            l.v21 = (((l.v21 as i64).wrapping_add(((6.077100506303966e-11_f64).to_bits() as i64))) as f64);
            l.v22 = (((2.022266248795951e-21_f64).to_bits() as i64) as f64);
            return Some(8);
        }
        7 => {
            l.v22 = (((6.077100506506192e-11_f64).to_bits() as i64) as f64);
            return Some(8);
        }
        8 => {
            let _ = (l.a1, ((l.v21 as i64).wrapping_add((l.v22 as i64))));
            let _ = ((l.a1.wrapping_add(1_i64)), (((l.v21 as i64).wrapping_sub(((l.v21 as i64).wrapping_add((l.v22 as i64))))).wrapping_add((l.v22 as i64))));
            l._ret = -1_i64;
            return None;
        }
        9 => {
            return Some(15);
        }
        10 => {
            l.v7 = (((l.a2 as i64).wrapping_add(((-1.570796326734126_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v5 as i64) == 1073291771_i64) { 11 } else { 12 });
        }
        11 => {
            l.v7 = (((l.v7 as i64).wrapping_add(((-6.077100506303966e-11_f64).to_bits() as i64))) as f64);
            l.v8 = (((-2.022266248795951e-21_f64).to_bits() as i64) as f64);
            return Some(13);
        }
        12 => {
            l.v8 = (((-6.077100506506192e-11_f64).to_bits() as i64) as f64);
            return Some(13);
        }
        13 => {
            let _ = (l.a1, ((l.v7 as i64).wrapping_add((l.v8 as i64))));
            let _ = ((l.a1.wrapping_add(1_i64)), (((l.v7 as i64).wrapping_sub(((l.v7 as i64).wrapping_add((l.v8 as i64))))).wrapping_add((l.v8 as i64))));
            l._ret = 1_i64;
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if ((l.v5 as i64) < 1094263292_i64) { 17 } else { 38 });
        }
        17 => {
            l.v9 = (fabs(&[(l.a2 as i64)]) as f64);
            l.v6 = (fmin(&[fmax(&[((((0.6366197723675814_f64).to_bits() as i64).wrapping_mul((l.v9 as i64))).wrapping_add(((0.5_f64).to_bits() as i64))), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v10 = ((l.v6 as i64) as f64);
            l.v11 = (-4613618979930374144_i64 as i128);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), ((((-1.570796326734126_f64).to_bits() as i64).wrapping_mul((l.v6 as i64))).wrapping_add((l.v9 as i64))));
            l.v12 = ((((6.077100506506192e-11_f64).to_bits() as i64).wrapping_mul((l.v6 as i64))) as f64);
            return Some(if ((l.v6 as i64) >= 32_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(24);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v13 = l.a1;
            l.v14 = ((l.v6 as i64).wrapping_sub(1_i64));
            return Some(if (((l.v6 as i64).wrapping_sub(1_i64)) > 31_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(22);
        }
        22 => {
            l.v15 = ((if ((l.v5 as i64) == (0_i64.wrapping_add(l.v14))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a1 = l.v13;
            return Some(if ((l.v15 as i64) != 0_i64) { 23 } else { 35 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v16 = (((l.v5 as i64).wrapping_shr((20_i64 as u32))) as u32);
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), (((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((l.v12 as i64))));
            let _ = (l.a1, (((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((l.v12 as i64))));
            return Some(if (((l.v16 as i64).wrapping_sub((((((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((l.v12 as i64))).wrapping_shr((52_i64 as u32))) & 2047_i64))) <= 16_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(29);
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = (((l.v18 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v18 as i64).wrapping_add(0_i64)), (((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((((6.077100506303966e-11_f64).to_bits() as i64).wrapping_mul((l.v10 as i64))))));
            l.v12 = (((((2.022266248795951e-21_f64).to_bits() as i64).wrapping_mul((l.v10 as i64))).wrapping_sub((((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v18 as i64).wrapping_add(0_i64)).wrapping_sub((((6.077100506303966e-11_f64).to_bits() as i64).wrapping_mul((l.v10 as i64))))))))) as f64);
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), (((l.v18 as i64).wrapping_add(0_i64)).wrapping_sub((l.v12 as i64))));
            let _ = (l.a1, (((l.v18 as i64).wrapping_add(0_i64)).wrapping_sub((l.v12 as i64))));
            return Some(if (((l.v16 as i64).wrapping_sub((((((l.v18 as i64).wrapping_add(0_i64)).wrapping_sub((l.v12 as i64))).wrapping_shr((52_i64 as u32))) & 2047_i64))) < 50_i64) { 28 } else { 34 });
        }
        28 => {
            l.v11 = ((l.v18 as i64) as i128);
            return Some(29);
        }
        29 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v17 as i64).wrapping_add(0_i64)).wrapping_sub((l.v12 as i64))))));
            let _ = ((l.a1.wrapping_add(1_i64)), ((l.v11 as i64).wrapping_add(0_i64)));
            return Some(if ((l.a2 as i64) < ((0.0_f64).to_bits() as i64)) { 30 } else { 32 });
        }
        30 => {
            l.v47 = (_mm_unpacklo_pd(&[(l.v17 as i64), (l.v11 as i64)]) as i128);
            let _ = (((l.v47 as i64).wrapping_add(0_i64)), (((l.v47 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v47 as i64).wrapping_add(1_i64)), (((l.v47 as i64).wrapping_add(1_i64)).wrapping_neg()));
            let _ = (l.a1, (l.v47 as i64));
            l._ret = ((l.v6 as i64).wrapping_neg());
            return None;
        }
        31 => {
            return Some(32);
        }
        32 => {
            l._ret = (l.v6 as i64);
            return None;
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.v18 as i64).wrapping_add(0_i64)).wrapping_sub((((2.022266248711166e-21_f64).to_bits() as i64).wrapping_mul((l.v10 as i64))))));
            l.v19 = ((((l.v10 as i64).wrapping_mul(((8.4784276603689e-32_f64).to_bits() as i64))).wrapping_sub((((l.v18 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((((2.022266248711166e-21_f64).to_bits() as i64).wrapping_mul((l.v10 as i64))))))))) as f64);
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), (((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((l.v19 as i64))));
            l.v12 = ((l.v19 as i64) as f64);
            return Some(36);
        }
        35 => {
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v17 as i64).wrapping_add(0_i64)), (((l.v11 as i64).wrapping_add(0_i64)).wrapping_sub((l.v12 as i64))));
            return Some(36);
        }
        36 => {
            let _ = (l.a1, ((l.v17 as i64).wrapping_add(0_i64)));
            return Some(29);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if ((l.v5 as i64) > 2146435071_i64) { 39 } else { 41 });
        }
        39 => {
            l.v20 = (((l.a2 as i64).wrapping_sub((l.a2 as i64))) as f64);
            let _ = (l.a1, (l.v20 as i64));
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v20 as i64));
            l._ret = 0_i64;
            return None;
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_ea4d60_part1(l: &mut LocalsEA4D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtepi32_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v23 = ((((l.v5 as i64).wrapping_shr((20_i64 as u32))).wrapping_sub(1046_i64)) as i32);
            l.v27 = (((((l.v5 as i64).wrapping_sub(((l.v23 as i64).wrapping_shl((20_i64 as u32))))).wrapping_shl((32_i64 as u32))) | (((l.a2 as i64) as u32) as i64)) as i128);
            l.v24 = (fmin(&[({ let _ = fmax(&[({ let _ = ((((l.v5 as i64).wrapping_sub(((l.v23 as i64).wrapping_shl((20_i64 as u32))))).wrapping_shl((32_i64 as u32))) | (((l.a2 as i64) as u32) as i64)); ((-2147483648.0_f64).to_bits() as i64) })]); ((2147483647.0_f64).to_bits() as i64) })]) as i32);
            l.v25 = (0_i64 as i8);
            let _ = (((l.v2 as i64).wrapping_add(0_i64)), (l.v24 as i64));
            let _ = (((l.v27 as i64).wrapping_add(0_i64)), ((((l.v27 as i64).wrapping_add(0_i64)).wrapping_sub((l.v24 as i64))).wrapping_mul(((16777216.0_f64).to_bits() as i64))));
            l.v26 = (fmin(&[fmax(&[((l.v27 as i64).wrapping_add(0_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            let _ = (((l.v3 as i64).wrapping_add(0_i64)), (l.v26 as i64));
            let _ = (((l.v27 as i64).wrapping_add(0_i64)), ((((l.v27 as i64).wrapping_add(0_i64)).wrapping_sub((l.v26 as i64))).wrapping_mul(((16777216.0_f64).to_bits() as i64))));
            return Some(if (((l.v27 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 42 } else { 45 });
        }
        42 => {
            l.v28 = (2_i64 as u32);
            return Some(43);
        }
        43 => {
            l.v29 = (0_i64 as i8);
            return Some(51);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v28 = (0_i64 as u32);
            return Some(if ((l.v26 as i64) == 0_i64) { 46 } else { 50 });
        }
        46 => {
            return Some(if ((l.v24 as i64) == 0_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(48);
        }
        48 => {
            l.v25 = (1_i64 as i8);
            return Some(43);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v28 = (1_i64 as u32);
            l.v29 = (1_i64 as i8);
            l.v25 = (0_i64 as i8);
            return Some(51);
        }
        51 => {
            l.v30 = l.a1;
            l.v181 = (0_i64 as i128);
            l.v180 = (0_i64 as i128);
            l.v179 = (0_i64 as i128);
            l.v178 = (0_i64 as i128);
            l.v177 = (0_i64 as i128);
            l.v176 = (0_i64 as i128);
            l.v175 = (0_i64 as i128);
            l.v174 = (0_i64 as i128);
            l.v173 = (0_i64 as i128);
            let _ = (l.v172, 0_i64);
            let _ = memset(&[l.v168, 0_i64, 0_i64]);
            l.v167 = (0_i64 as i128);
            l.v166 = (0_i64 as i128);
            let _ = (l.v165, 0_i64);
            let _ = (l.v164, 0_i64);
            let _ = memset(&[l.v163, 0_i64, 0_i64]);
            let _ = (l.v162, 0_i64);
            let _ = (l.v161, 0_i64);
            let _ = (l.v160, 0_i64);
            let _ = (l.v159, 0_i64);
            l.v31 = (((((10923_i64.wrapping_mul((l.v23 as i64))).wrapping_sub(32769_i64)).wrapping_shr((31_i64 as u32))).wrapping_add((((10923_i64.wrapping_mul((l.v23 as i64))).wrapping_sub(32769_i64)).wrapping_shr((18_i64 as u32))))) as u32);
            l.v32 = ((24_i64.wrapping_mul((l.v31 as i64))) as i32);
            l.v33 = ((-24_i64.wrapping_mul((l.v31 as i64))) as i32);
            let _ = (l.v156, 0_i64);
            let _ = (l.v155, 0_i64);
            let _ = (l.v154, 0_i64);
            let _ = memset(&[l.v153, 0_i64, 0_i64]);
            l.v149 = (l.v31 as i64);
            l.v34 = (((l.v31 as i64).wrapping_sub((l.v28 as i64))) as i32);
            return Some(if ((l.v34 as i64) >= 0_i64) { 52 } else { 55 });
        }
        52 => {
            let _ = ((l.v172.wrapping_add(0_i64)), (0_i64.wrapping_add((l.v34 as i64))));
            return Some(53);
        }
        53 => {
            l.v35 = (l.v34 as i64);
            l.v36 = ((0_i64.wrapping_add(((l.v34 as i64).wrapping_add(1_i64)))) as f64);
            return Some(59);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = ((l.v172.wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v34 as i64) == -1_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(53);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v36 = (((0.0_f64).to_bits() as i64) as f64);
            l.v35 = -2_i64;
            return Some(59);
        }
        59 => {
            l.v145 = (((l.v23 as i64).wrapping_sub((l.v32 as i64))) as i32);
            let _ = ((l.v172.wrapping_add(1_i64)), (l.v36 as i64));
            l.v37 = (_mm_cvtepi32_pd(&[(0_i64.wrapping_add((l.v35.wrapping_add(2_i64))))]) as i128);
            l.v173 = ((l.v37 as i64) as i128);
            l.v38 = ((0_i64.wrapping_add((l.v35.wrapping_add(4_i64)))) as f64);
            let _ = ((l.v174 as i64), (l.v38 as i64));
            l.v147 = l.v30;
            l.v146 = ((l.a2 as i64) as f64);
            return Some(if ((l.v25 as i64) != 0_i64) { 60 } else { 61 });
        }
        60 => {
            l.v39 = (_mm_unpacklo_pd(&[(l.v2 as i64), (l.v2 as i64)]) as i128);
            l.v166 = (_mm_add_pd(&[_mm_mul_pd(&[(l.v172.wrapping_add((l.v28 as i64))), (l.v39 as i64)]), 0_i64]) as i128);
            l.v167 = (_mm_add_pd(&[_mm_mul_pd(&[(l.v39 as i64), (l.v37 as i64)]), 0_i64]) as i128);
            l.v40 = (((l.v38 as i64).wrapping_mul(((l.v2 as i64).wrapping_add(0_i64)))) as f64);
            l.v41 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(70);
        }
        61 => {
            let _ = (((l.v174 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add((l.v35.wrapping_add(5_i64)))));
            return Some(if ((l.v29 as i64) != 0_i64) { 62 } else { 63 });
        }
        62 => {
            l.v42 = (l.v172.wrapping_add((l.v28 as i64)));
            l.v43 = ((l.v171.wrapping_add(((l.v28 as i64).wrapping_add(1_i64)))) as i128);
            l.v44 = (l.v42 as i128);
            l.v45 = (_mm_add_pd(&[0_i64, _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v2 as i64), (l.v2 as i64)]), l.v42])]) as i128);
            l.v46 = (_mm_unpacklo_pd(&[(l.v3 as i64), (l.v3 as i64)]) as i128);
            return Some(64);
        }
        63 => {
            let _ = ((l.v175 as i64), (0_i64.wrapping_add((l.v35.wrapping_add(6_i64)))));
            l.v42 = (l.v172.wrapping_add((l.v28 as i64)));
            l.v43 = ((l.v171.wrapping_add((l.v28 as i64))) as i128);
            l.v44 = (l.v42 as i128);
            l.v45 = (_mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v3 as i64), (l.v3 as i64)]), (l.v171.wrapping_add(((l.v28 as i64).wrapping_add(1_i64))))]), _mm_add_pd(&[0_i64, _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v2 as i64), (l.v2 as i64)]), l.v42])])]) as i128);
            l.v46 = (_mm_unpacklo_pd(&[(l.v27 as i64), (l.v27 as i64)]) as i128);
            return Some(64);
        }
        64 => {
            l.v166 = (_mm_add_pd(&[_mm_mul_pd(&[(l.v46 as i64), (l.v43 as i64)]), (l.v45 as i64)]) as i128);
            l.v48 = (((l.v42.wrapping_add(1_i64)).wrapping_add(0_i64)) as f64);
            l.v49 = ((_mm_unpackhi_pd(&[(l.v44 as i64), (l.v44 as i64)]).wrapping_add(0_i64)) as f64);
            l.v50 = ((((l.v49 as i64).wrapping_mul(((l.v3 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v48 as i64).wrapping_mul(((l.v2 as i64).wrapping_add(0_i64)))).wrapping_add(((0.0_f64).to_bits() as i64))))) as f64);
            return Some(if ((l.v29 as i64) == 0_i64) { 65 } else { 66 });
        }
        65 => {
            l.v50 = (((l.v50 as i64).wrapping_add((((l.v44 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v27 as i64).wrapping_add(0_i64)))))) as f64);
            return Some(66);
        }
        66 => {
            let _ = (((l.v167 as i64).wrapping_add(0_i64)), (l.v50 as i64));
            l.v51 = (((l.v42.wrapping_add(1_i64)).wrapping_add(1_i64)) as f64);
            l.v52 = ((((l.v51 as i64).wrapping_mul(((l.v2 as i64).wrapping_add(0_i64)))).wrapping_add(((0.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v29 as i64) != 0_i64) { 67 } else { 69 });
        }
        67 => {
            let _ = (((l.v167 as i64).wrapping_add(1_i64)), (((l.v48 as i64).wrapping_mul(((l.v3 as i64).wrapping_add(0_i64)))).wrapping_add((l.v52 as i64))));
            l.v53 = ((((l.v51 as i64).wrapping_mul(((l.v3 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v42.wrapping_add(2_i64)).wrapping_add(0_i64)).wrapping_mul(((l.v2 as i64).wrapping_add(0_i64)))).wrapping_add(((0.0_f64).to_bits() as i64))))) as f64);
            return Some(71);
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = (((l.v167 as i64).wrapping_add(1_i64)), (((l.v49 as i64).wrapping_mul(((l.v27 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v48 as i64).wrapping_mul(((l.v3 as i64).wrapping_add(0_i64)))).wrapping_add((l.v52 as i64))))));
            l.v41 = ((((l.v51 as i64).wrapping_mul(((l.v3 as i64).wrapping_add(0_i64)))).wrapping_add(((((l.v42.wrapping_add(2_i64)).wrapping_add(0_i64)).wrapping_mul(((l.v2 as i64).wrapping_add(0_i64)))).wrapping_add(((0.0_f64).to_bits() as i64))))) as f64);
            l.v40 = (((l.v48 as i64).wrapping_mul(((l.v27 as i64).wrapping_add(0_i64)))) as f64);
            return Some(70);
        }
        70 => {
            l.v53 = (((l.v41 as i64).wrapping_add((l.v40 as i64))) as f64);
            return Some(71);
        }
        71 => {
            l.v148 = ((l.v23 as i64).wrapping_add(((l.v33 as i64).wrapping_sub(24_i64))));
            let _ = (l.v168, (l.v53 as i64));
            let _ = ((l.v152.wrapping_add(0_i64)), ((16_i64.wrapping_sub((l.v145 as i64))) & 31_i64));
            l.v151 = (((15_i64.wrapping_sub((l.v145 as i64))) & 31_i64) as i32);
            let _ = ((l.v157 as i64), (((l.v145 as i64).wrapping_add(999_i64)).wrapping_shl((52_i64 as u32))));
            l.v158 = ((l.v28 as i64).wrapping_add(1_i64));
            l.v149 = (l.v149.wrapping_add(1_i64));
            l.v54 = (4_i64 as u32);
            l.v55 = (4_i64 as u64);
            let _ = (l.v171, (l.v27 as i64));
            l.v170 = ((l.v2 as i64) as i128);
            l.v169 = ((l.v3 as i64) as i128);
            return Some(72);
        }
        72 => {
            return Some(if (2_i64 != 0_i64) { 73 } else { 296 });
        }
        73 => {
            l.v56 = (((l.v166 as i64).wrapping_add((l.v55 as i64))) as f64);
            l.v57 = (l.v54 as i64);
            l.v58 = (l.v165.wrapping_add(((l.v54 as i64).wrapping_add(1_i64))));
            l.v59 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(if (l.v59 == 20_i64) { 75 } else { 76 });
        }
        75 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(76);
        }
        76 => {
            l.v60 = (fmin(&[fmax(&[((l.v56 as i64).wrapping_mul(((0.00000005960464477539062_f64).to_bits() as i64))), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as f64);
            l.v61 = (fmin(&[fmax(&[(((l.v60 as i64).wrapping_mul(((-16777216.0_f64).to_bits() as i64))).wrapping_add((l.v56 as i64))), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v56 = (((l.v60 as i64).wrapping_add(l.v58)) as f64);
            let _ = ((l.v153.wrapping_add(0_i64)), (l.v61 as i64));
            l.v58 = (l.v58 as i64).wrapping_sub(1_i64) as i64;
            return Some(if ((l.v54 as i64) != l.v59) { 74 } else { 77 });
        }
        77 => {
            l.v150 = (((l.v56 as i64).wrapping_mul((l.v157 as i64))) as f64);
            l.v62 = (sub_1fa22b0(&[(0_i64.wrapping_mul(((l.v157 as i64).wrapping_mul(((0.125_f64).to_bits() as i64)))))]) as f64);
            l.v63 = ((((l.v62 as i64).wrapping_mul(((-8.0_f64).to_bits() as i64))).wrapping_add((l.v150 as i64))) as f64);
            let _ = ((l.v64 as i64), fmin(&[fmax(&[(l.v63 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]));
            l.v65 = (((l.v54 as i64).wrapping_sub(1_i64)) as i32);
            l.v66 = (((l.v63 as i64).wrapping_sub((((l.v64 as i64) as i32) as i64))) as f64);
            l.v67 = (((l.v54 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v145 as i64) <= 24_i64) { 78 } else { 89 });
        }
        78 => {
            l.v71 = (l.v171 as f64);
            l.v72 = (((l.v170 as i64).wrapping_add(0_i64)) as f64);
            l.v73 = (((l.v169 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (l.v148 != 0_i64) { 79 } else { 83 });
        }
        79 => {
            l.v70 = (2_i64 as i32);
            l.v74 = (0_i64 as i32);
            return Some(if ((l.v66 as i64) < ((0.5_f64).to_bits() as i64)) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_ea4d60_part2(l: &mut LocalsEA4D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let SLOBYTE = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(137);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(88);
        }
        83 => {
            l.v70 = (((l.v153.wrapping_add((l.v65 as i64))).wrapping_shr((23_i64 as u32))) as i32);
            return Some(if ((l.v70 as i64) <= 0_i64) { 84 } else { 87 });
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v74 = ((l.v70 as i64) as i32);
            return Some(137);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(93);
        }
        89 => {
            l.v68 = (((l.v153.wrapping_add((l.v65 as i64))).wrapping_shr((SLOBYTE(&[(l.v152.wrapping_add(0_i64))]) as u32))) as i32);
            let _ = ((l.v64 as i64), ((l.v68 as i64).wrapping_add((((l.v64 as i64) as u32) as i64))));
            l.v69 = (((l.v153.wrapping_add((l.v65 as i64))).wrapping_sub(((l.v68 as i64).wrapping_shl((SLOBYTE(&[(l.v152.wrapping_add(0_i64))]) as u32))))) as i32);
            let _ = ((l.v153.wrapping_add((l.v65 as i64))), (l.v69 as i64));
            l.v70 = (((l.v69 as i64).wrapping_shr(((l.v151 as i64) as u32))) as i32);
            l.v71 = (l.v171 as f64);
            l.v72 = (((l.v170 as i64).wrapping_add(0_i64)) as f64);
            l.v73 = (((l.v169 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v70 as i64) <= 0_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(85);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(if ((l.v55 as i64) == 1_i64) { 94 } else { 96 });
        }
        94 => {
            l.v75 = ((l.v153.wrapping_add(0_i64)) as i32);
            l.v76 = l.v153;
            return Some(118);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v150 = ((l.v64 as i64) as f64);
            l.v79 = (((l.v55 as i64) & 2147483646_i64) as u64);
            l.v80 = 0_i64;
            l.v81 = (0_i64 as i32);
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if true { 99 } else { 109 });
        }
        99 => {
            l.v82 = ((l.v153.wrapping_add(l.v80)) as i32);
            l.v83 = 0_i64;
            l.v84 = 0_i64;
            return Some(if (((l.v81 as i64) != 0_i64) || ({ let _ = ({ let _ = ((l.v84 as u32) as i64); 16777216_i64 }); ((l.v82 as i64) != 0_i64) })) { 100 } else { 102 });
        }
        100 => {
            let _ = ((l.v153.wrapping_add(l.v80)), (l.v84.wrapping_sub((l.v82 as i64))));
            l.v85 = (l.v80.wrapping_add(2_i64));
            l.v86 = (l.v153.wrapping_add((l.v80.wrapping_add(1_i64))));
            l.v87 = (l.v86 as i32);
            return Some(110);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v85 = (l.v80.wrapping_add(2_i64));
            l.v87 = ((l.v153.wrapping_add((l.v80.wrapping_add(1_i64)))) as i32);
            return Some(if ((l.v87 as i64) != 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(109);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v81 = (0_i64 as i32);
            l.v78 = (1_i64 as i8);
            l.v80 = (l.v80 as i64).wrapping_add(2_i64);
            l.v79 = ((l.v79 as i64).wrapping_sub(2_i64) as u64);
            return Some(if ((l.v79 as i64) == 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(112);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(98);
        }
        109 => {
            l.v86 = (l.v153.wrapping_add((l.v80.wrapping_add(1_i64))));
            l.v83 = (((((l.v83 as i64) >> 32) << 32) | ((16777216_i64 as u32) as i64)));
            return Some(110);
        }
        110 => {
            let _ = (l.v86, (l.v83.wrapping_sub((l.v87 as i64))));
            l.v81 = (1_i64 as i32);
            l.v78 = (0_i64 as i8);
            l.v80 = l.v85;
            l.v79 = ((l.v79 as i64).wrapping_sub(2_i64) as u64);
            return Some(if ((l.v79 as i64) != 0_i64) { 97 } else { 111 });
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v64 = ((((((l.v64 as i64) >> 8) << 8) | (((((l.v150 as i64) as u8) as i64) as u8) as i64))) as f64);
            return Some(if (((l.v55 as i64) & 1_i64) != 0_i64) { 113 } else { 122 });
        }
        113 => {
            l.v76 = (l.v153.wrapping_add(l.v80));
            l.v75 = (l.v76 as i32);
            l.v77 = 0_i64;
            return Some(if ((l.v81 as i64) != 0_i64) { 114 } else { 117 });
        }
        114 => {
            return Some(115);
        }
        115 => {
            let _ = (l.v76, (l.v77.wrapping_sub((l.v75 as i64))));
            l.v78 = (0_i64 as i8);
            return Some(123);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v77 = (((((l.v77 as i64) >> 32) << 32) | ((16777216_i64 as u32) as i64)));
            return Some(if ((l.v75 as i64) != 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(115);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_ea4d60_part3(l: &mut LocalsEA4D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v78 = (1_i64 as i8);
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(if ((l.v145 as i64) > 24_i64) { 124 } else { 131 });
        }
        124 => {
            return Some(if (l.v148 == 2_i64) { 125 } else { 126 });
        }
        125 => {
            l.v88 = (4194303_i64 as i32);
            return Some(130);
        }
        126 => {
            l.v88 = (8388607_i64 as i32);
            return Some(if (l.v148 != 1_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(132);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = ((l.v153.wrapping_add((l.v65 as i64))), (l.v88 as i64));
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = ({ let _ = (0_i64, [(l.v64 as i64)]); 0_i64 });
            l.v74 = (2_i64 as i32);
            return Some(if ((l.v70 as i64) == 2_i64) { 133 } else { 136 });
        }
        133 => {
            l.v89 = ((((1.0_f64).to_bits() as i64).wrapping_sub((l.v66 as i64))) as f64);
            return Some(if ((l.v78 as i64) == 0_i64) { 134 } else { 135 });
        }
        134 => {
            l.v89 = (((l.v89 as i64).wrapping_sub((l.v157 as i64))) as f64);
            return Some(135);
        }
        135 => {
            l.v66 = ((l.v89 as i64) as f64);
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(if ((l.v66 as i64) != ((0.0_f64).to_bits() as i64)) { 138 } else { 158 });
        }
        138 => {
            l.v113 = (((l.v66 as i64).wrapping_mul(((1047_i64.wrapping_sub((l.v145 as i64))).wrapping_shl((52_i64 as u32))))) as f64);
            return Some(if ((l.v113 as i64) >= ((16777216.0_f64).to_bits() as i64)) { 139 } else { 145 });
        }
        139 => {
            l.v119 = (fmin(&[fmax(&[(((0.00000005960464477539062_f64).to_bits() as i64).wrapping_mul((l.v113 as i64))), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            let _ = ((l.v153.wrapping_add((l.v55 as i64))), fmin(&[fmax(&[(((l.v119 as i64).wrapping_mul(((-16777216.0_f64).to_bits() as i64))).wrapping_add((l.v113 as i64))), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]));
            l.v120 = ((l.v54 as i64).wrapping_add(1_i64));
            return Some(if ((l.v54 as i64) == 19_i64) { 140 } else { 141 });
        }
        140 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(141);
        }
        141 => {
            let _ = ((l.v153.wrapping_add(l.v120)), (l.v119 as i64));
            l.v54 = (l.v54 as i64).wrapping_add(1_i64) as u32;
            l.v116 = ((l.v145 as i64) as i32);
            l.v114 = l.v147;
            l.v115 = (0_i64 as i128);
            return Some(if ((l.v145 as i64) <= 1023_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(181);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(149);
        }
        145 => {
            let _ = ((l.v153.wrapping_add((l.v55 as i64))), fmin(&[fmax(&[(l.v113 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]));
            l.v114 = l.v147;
            l.v115 = (0_i64 as i128);
            l.v116 = (l.v148 as i32);
            return Some(if (l.v148 <= 1023_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(181);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if ((l.v116 as i64) <= 2046_i64) { 151 } else { 152 });
        }
        151 => {
            l.v116 = ((l.v116 as i64).wrapping_sub(1023_i64) as i32);
            l.v115 = (0_i64 as i128);
            return Some(156);
        }
        152 => {
            l.v117 = (3069_i64 as i32);
            return Some(if ((l.v116 as i64) < 3069_i64) { 153 } else { 154 });
        }
        153 => {
            l.v117 = ((l.v116 as i64) as i32);
            return Some(154);
        }
        154 => {
            l.v118 = (((l.v117 as i64).wrapping_sub(2046_i64)) as i32);
            l.v115 = (0_i64 as i128);
            return Some(155);
        }
        155 => {
            l.v116 = ((l.v118 as i64) as i32);
            return Some(156);
        }
        156 => {
            return Some(189);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(if ((l.v54 as i64) >= 5_i64) { 159 } else { 270 });
        }
        159 => {
            l.v90 = (l.v65 as i64);
            l.v91 = (0_i64 as i32);
            l.v92 = ((if ((l.v65 as i64) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v93 = ((l.v65 as i64).wrapping_sub(4_i64));
            l.v94 = (0_i64 as u64);
            return Some(if (!((l.v92 as i64) != 0_i64)) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_ea4d60_part4(l: &mut LocalsEA4D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        160 => {
            l.v94 = (l.v93 as u64);
            return Some(161);
        }
        161 => {
            return Some(if ((l.v94 as i64) < 7_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(168);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v95 = ((((l.v64 as i64) as u8) as i64) as i8);
            l.v96 = (((l.v94 as i64).wrapping_add(1_i64)) as u64);
            l.v97 = ((l.v150 as i64).wrapping_add(((4_i64.wrapping_mul(l.v90)).wrapping_add(4_i64))));
            l.v90 = (l.v90 as i64).wrapping_sub(((l.v96 as i64) & 8589934584_i64));
            l.v98 = (0_i64 as i128);
            l.v99 = 0_i64;
            l.v100 = (0_i64 as i128);
            return Some(165);
        }
        165 => {
            l.v100 = (_mm_or_pd(&[(l.v100 as i64), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v97.wrapping_add((4_i64.wrapping_mul(l.v99))))]), 27_i64])]) as i128);
            l.v98 = (_mm_or_pd(&[(l.v98 as i64), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v97.wrapping_add(((4_i64.wrapping_mul(l.v99)).wrapping_sub(16_i64))))]), 27_i64])]) as i128);
            l.v99 = (l.v99 as i64).wrapping_sub(8_i64);
            return Some(if ((((l.v96 as i64) & 8589934584_i64).wrapping_neg()) != l.v99) { 165 } else { 166 });
        }
        166 => {
            l.v101 = (_mm_or_pd(&[(l.v98 as i64), (l.v100 as i64)]) as i128);
            l.v102 = (_mm_or_si128(&[_mm_shuffle_epi32(&[(l.v101 as i64), 238_i64]), (l.v101 as i64)]) as i128);
            l.v91 = (_mm_cvtsi128_si32(&[_mm_or_si128(&[_mm_shuffle_epi32(&[(l.v102 as i64), 85_i64]), (l.v102 as i64)])]) as i32);
            l.v64 = ((((((l.v64 as i64) >> 8) << 8) | (((l.v95 as i64) as u8) as i64))) as f64);
            return Some(if ((l.v96 as i64) != ((l.v96 as i64) & 8589934584_i64)) { 167 } else { 171 });
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v103 = ((l.v90.wrapping_add(1_i64)) as u64);
            return Some(169);
        }
        169 => {
            l.v91 = (((l.v91 as i64) | (l.v152.wrapping_add(0_i64))) as i32);
            return Some(if ((l.v103 as i64) > 4_i64) { 169 } else { 170 });
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(if ((l.v91 as i64) != 0_i64) { 172 } else { 269 });
        }
        172 => {
            l.v116 = (((l.v145 as i64).wrapping_sub(48_i64)) as i32);
            l.v114 = l.v147;
            l.v115 = (0_i64 as i128);
            return Some(173);
        }
        173 => {
            return Some(if ((l.v153.wrapping_add((l.v67 as i64))) == 0_i64) { 174 } else { 177 });
        }
        174 => {
            l.v67 = (l.v67 as i64).wrapping_sub(1_i64) as u64;
            l.v116 = ((l.v116 as i64).wrapping_sub(24_i64) as i32);
            return Some(if ((l.v67 as i64) >= 20_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(176);
        }
        176 => {
            return Some(173);
        }
        177 => {
            l.v54 = ((l.v67 as i64) as u32);
            return Some(if ((l.v116 as i64) > 1023_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(150);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(if ((l.v116 as i64) < -1022_i64) { 182 } else { 188 });
        }
        182 => {
            return Some(if ((l.v116 as i64) <= 4294965304_i64) { 183 } else { 187 });
        }
        183 => {
            l.v121 = (-2960_i64 as i32);
            return Some(if ((l.v116 as i64) >= 4294964337_i64) { 184 } else { 185 });
        }
        184 => {
            l.v121 = ((l.v116 as i64) as i32);
            return Some(185);
        }
        185 => {
            l.v118 = (((l.v121 as i64).wrapping_add(1938_i64)) as i32);
            l.v115 = (0_i64 as i128);
            return Some(155);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v116 = ((l.v116 as i64).wrapping_add(969_i64) as i32);
            l.v115 = (0_i64 as i128);
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(if (((l.v54 as i64) & 2147483648_i64) != 0_i64) { 190 } else { 195 });
        }
        190 => {
            l.v123 = (0_i64 as i128);
            l.v124 = (0_i64 as i128);
            l.v125 = ((if ((l.v74 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v74 as i64) != 0_i64) { 191 } else { 192 });
        }
        191 => {
            l.v124 = (-9223372036854775808_i64 as i128);
            return Some(192);
        }
        192 => {
            let _ = ((l.v114.wrapping_add(0_i64)), ((l.v124 as i64).wrapping_add(0_i64)));
            return Some(193);
        }
        193 => {
            l.v138 = (l.v146 as i64);
            return Some(262);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(if ((l.v54 as i64) > 19_i64) { 196 } else { 197 });
        }
        196 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(197);
        }
        197 => {
            let _ = (((l.v115 as i64).wrapping_add(0_i64)), (((l.v115 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v116 as i64).wrapping_add(1023_i64)).wrapping_shl((52_i64 as u32))))));
            return Some(if (((l.v54 as i64) & 1_i64) != 0_i64) { 198 } else { 199 });
        }
        198 => {
            l.v122 = (l.v54 as i64);
            return Some(200);
        }
        199 => {
            let _ = (((l.v166 as i64).wrapping_add((l.v54 as i64))), ((l.v153.wrapping_add((l.v54 as i64))).wrapping_mul(((l.v115 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v115 as i64).wrapping_add(0_i64)), (((l.v115 as i64).wrapping_add(0_i64)).wrapping_mul(((0.00000005960464477539062_f64).to_bits() as i64))));
            l.v122 = ((l.v54 as i64).wrapping_sub(1_i64));
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_ea4d60_part5(l: &mut LocalsEA4D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtepi32_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            return Some(if ((l.v54 as i64) != 0_i64) { 201 } else { 235 });
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v115 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v115 as i64), (l.v115 as i64)]), 0_i64]) as i128);
            let _ = ((l.v165.wrapping_add((l.v122.wrapping_add(1_i64)))), _mm_mul_pd(&[_mm_cvtepi32_pd(&[(l.v152.wrapping_add(l.v122))]), (l.v115 as i64)]));
            let _ = (((l.v115 as i64).wrapping_add(0_i64)), (((l.v115 as i64).wrapping_add(0_i64)).wrapping_mul(((0.00000005960464477539062_f64).to_bits() as i64))));
            l.v122 = (l.v122 as i64).wrapping_sub(2_i64);
            return Some(if (l.v122 != -1_i64) { 202 } else { 203 });
        }
        203 => {
            let _ = ((l.v159.wrapping_add(0_i64)), ((((l.v166 as i64).wrapping_add((l.v54 as i64))).wrapping_mul(((1.570796251296997_f64).to_bits() as i64))).wrapping_add(((0.0_f64).to_bits() as i64))));
            l.v126 = (_mm_mul_pd(&[(l.v165.wrapping_add(((l.v54 as i64).wrapping_add(1_i64)))), 0_i64]) as i128);
            let _ = ((l.v159.wrapping_add(1_i64)), ((_mm_unpackhi_pd(&[(l.v126 as i64), (l.v126 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v126 as i64).wrapping_add(0_i64)).wrapping_add(((0.0_f64).to_bits() as i64))))));
            return Some(if ((l.v54 as i64) != 1_i64) { 204 } else { 234 });
        }
        204 => {
            l.v127 = (((l.v54 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v127 as i64) > 19_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(231);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v128 = (_mm_mul_pd(&[(l.v165.wrapping_add(((l.v54 as i64).wrapping_add(1_i64)))), 0_i64]) as i128);
            let _ = ((l.v160.wrapping_add(0_i64)), ((_mm_unpackhi_pd(&[(l.v128 as i64), (l.v128 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v165.wrapping_add((l.v54 as i64))).wrapping_mul(((1.570796251296997_f64).to_bits() as i64))).wrapping_add((((0.0_f64).to_bits() as i64).wrapping_add(((l.v128 as i64).wrapping_add(0_i64)))))))));
            return Some(if ((l.v54 as i64) != 2_i64) { 208 } else { 233 });
        }
        208 => {
            l.v127 = (((l.v54 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v127 as i64) > 19_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(231);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v129 = (_mm_mul_pd(&[(l.v165.wrapping_add(((l.v54 as i64).wrapping_add(1_i64)))), 0_i64]) as i128);
            l.v130 = (_mm_mul_pd(&[(l.v164.wrapping_add(((l.v54 as i64).wrapping_add(1_i64)))), 0_i64]) as i128);
            let _ = ((l.v160.wrapping_add(1_i64)), ((_mm_unpackhi_pd(&[(l.v129 as i64), (l.v129 as i64)]).wrapping_add(0_i64)).wrapping_add(((_mm_unpackhi_pd(&[(l.v130 as i64), (l.v130 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v130 as i64).wrapping_add(0_i64)).wrapping_add((((0.0_f64).to_bits() as i64).wrapping_add(((l.v129 as i64).wrapping_add(0_i64)))))))))));
            return Some(if ((l.v54 as i64) != 3_i64) { 212 } else { 232 });
        }
        212 => {
            l.v127 = (((l.v54 as i64).wrapping_sub(4_i64)) as u64);
            l.v131 = 0_i64;
            return Some(213);
        }
        213 => {
            return Some(if true { 214 } else { 230 });
        }
        214 => {
            return Some(if ((l.v127 as i64) >= 20_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(231);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(if ((l.v127 as i64) == 19_i64) { 218 } else { 219 });
        }
        218 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(219);
        }
        219 => {
            return Some(if ((l.v127 as i64) > 17_i64) { 220 } else { 221 });
        }
        220 => {
            let _ = sub_172658(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            return Some(221);
        }
        221 => {
            return Some(if ((l.v127 as i64) == 17_i64) { 222 } else { 223 });
        }
        222 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(223);
        }
        223 => {
            return Some(if ((l.v127 as i64) > 15_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(230);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v132 = (_mm_mul_pd(&[((l.v167 as i64).wrapping_add((8_i64.wrapping_mul((l.v127 as i64))))), 0_i64]) as i128);
            l.v133 = (_mm_mul_pd(&[((l.v166 as i64).wrapping_add((8_i64.wrapping_mul((l.v127 as i64))))), 0_i64]) as i128);
            let _ = ((l.v161.wrapping_add(l.v131)), (((l.v168.wrapping_add(0_i64)).wrapping_mul(((1.270655753080676e-29_f64).to_bits() as i64))).wrapping_add(((_mm_unpackhi_pd(&[(l.v132 as i64), (l.v132 as i64)]).wrapping_add(0_i64)).wrapping_add(((_mm_unpackhi_pd(&[(l.v133 as i64), (l.v133 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v133 as i64).wrapping_add(0_i64)).wrapping_add((((0.0_f64).to_bits() as i64).wrapping_add(((l.v132 as i64).wrapping_add(0_i64)))))))))))));
            return Some(if (((l.v54 as i64).wrapping_sub(3_i64)) == 0_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(237);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(213);
        }
        230 => {
            l.v127 = ((l.v127 as i64).wrapping_add(4_i64) as u64);
            return Some(231);
        }
        231 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(236);
        }
        235 => {
            let _ = ((l.v159.wrapping_add(0_i64)), ((((l.v166 as i64).wrapping_add(0_i64)).wrapping_mul(((1.570796251296997_f64).to_bits() as i64))).wrapping_add(((0.0_f64).to_bits() as i64))));
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v134 = (0_i64 as i128);
            l.v135 = (l.v54 as i64);
            l.i = (((l.v54 as i64).wrapping_add(1_i64)) & 7_i64);
            return Some(238);
        }
        238 => {
            return Some(if (l.i != 0_i64) { 239 } else { 241 });
        }
        239 => {
            let _ = (((l.v134 as i64).wrapping_add(0_i64)), (((l.v134 as i64).wrapping_add(0_i64)).wrapping_add((l.v159.wrapping_add(0_i64)))));
            return Some(238);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_ea4d60_part6(l: &mut LocalsEA4D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        240 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(238);
        }
        241 => {
            return Some(if ((l.v54 as i64) >= 7_i64) { 242 } else { 245 });
        }
        242 => {
            return Some(243);
        }
        243 => {
            let _ = (((l.v134 as i64).wrapping_add(0_i64)), (((l.v134 as i64).wrapping_add(0_i64)).wrapping_add(((l.v159.wrapping_add(l.v135)).wrapping_add(((l.v159.wrapping_add((l.v135.wrapping_sub(1_i64)))).wrapping_add((((l.v157 as i64).wrapping_add(l.v135)).wrapping_add(((l.v156.wrapping_add((l.v135.wrapping_add(1_i64)))).wrapping_add(((l.v156.wrapping_add(l.v135)).wrapping_add(((l.v155.wrapping_add((l.v135.wrapping_add(1_i64)))).wrapping_add(((l.v155.wrapping_add(l.v135)).wrapping_add((l.v154.wrapping_add((l.v135.wrapping_add(1_i64)))))))))))))))))))));
            l.v135 = (l.v135 as i64).wrapping_sub(8_i64);
            return Some(if (l.v135 != -1_i64) { 243 } else { 244 });
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v123 = ((l.v159.wrapping_add(0_i64)) as i128);
            l.v124 = ((l.v134 as i64) as i128);
            l.v125 = ((if ((l.v74 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v74 as i64) != 0_i64) { 246 } else { 247 });
        }
        246 => {
            l.v124 = (_mm_xor_pd(&[0_i64, (l.v134 as i64)]) as i128);
            return Some(247);
        }
        247 => {
            let _ = ((l.v114.wrapping_add(0_i64)), ((l.v124 as i64).wrapping_add(0_i64)));
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), (((l.v123 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v134 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v54 as i64) == 0_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(193);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v137 = 1_i64;
            return Some(if ((l.v54 as i64) >= 8_i64) { 251 } else { 257 });
        }
        251 => {
            l.v139 = 0_i64;
            return Some(252);
        }
        252 => {
            l.v140 = l.v139;
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), (((l.v123 as i64).wrapping_add(0_i64)).wrapping_add(((l.v159.wrapping_add((l.v139.wrapping_add(1_i64)))).wrapping_add(((l.v160.wrapping_add(l.v139)).wrapping_add(((l.v160.wrapping_add((l.v139.wrapping_add(1_i64)))).wrapping_add(((l.v161.wrapping_add(l.v139)).wrapping_add(((l.v161.wrapping_add((l.v139.wrapping_add(1_i64)))).wrapping_add(((l.v162.wrapping_add(l.v139)).wrapping_add(((l.v162.wrapping_add((l.v139.wrapping_add(1_i64)))).wrapping_add((l.v163.wrapping_add(l.v139)))))))))))))))))));
            l.v139 = (l.v139 as i64).wrapping_add(8_i64);
            return Some(if (((l.v54 as i64) & 24_i64) != l.v139) { 252 } else { 253 });
        }
        253 => {
            l.v138 = (l.v146 as i64);
            return Some(if (((l.v54 as i64) & 7_i64) != 0_i64) { 254 } else { 256 });
        }
        254 => {
            l.v137 = (l.v140.wrapping_add(9_i64));
            return Some(258);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(261);
        }
        257 => {
            l.v138 = (l.v146 as i64);
            return Some(258);
        }
        258 => {
            l.v141 = (l.v159.wrapping_add(l.v137));
            l.v142 = 0_i64;
            return Some(259);
        }
        259 => {
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), (((l.v123 as i64).wrapping_add(0_i64)).wrapping_add((l.v141.wrapping_add(0_i64)))));
            return Some(if (((l.v54 as i64) & 7_i64) != l.v142) { 259 } else { 260 });
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if (!((l.v125 as i64) != 0_i64)) { 263 } else { 264 });
        }
        263 => {
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), (((l.v123 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v123 as i64).wrapping_add(1_i64)), (((l.v123 as i64).wrapping_add(1_i64)).wrapping_neg()));
            return Some(264);
        }
        264 => {
            let _ = ((l.v114.wrapping_add(1_i64)), ((l.v123 as i64).wrapping_add(0_i64)));
            l.v6 = (((((l.v64 as i64) as u8) as i64) & 7_i64) as i32);
            return Some(if (l.v138 < 0_i64) { 265 } else { 267 });
        }
        265 => {
            l.v143 = (_mm_unpacklo_pd(&[(l.v124 as i64), (l.v123 as i64)]) as i128);
            let _ = (((l.v143 as i64).wrapping_add(0_i64)), (((l.v143 as i64).wrapping_add(0_i64)).wrapping_neg()));
            let _ = (((l.v143 as i64).wrapping_add(1_i64)), (((l.v143 as i64).wrapping_add(1_i64)).wrapping_neg()));
            let _ = (l.v114, (l.v143 as i64));
            l._ret = ((l.v6 as i64).wrapping_neg());
            return None;
        }
        266 => {
            return Some(267);
        }
        267 => {
            l._ret = (l.v6 as i64);
            return None;
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v104 = (1_i64 as i32);
            return Some(if (((((l.v153.wrapping_add(1_i64)) as u64) >> 32) as i64) == 0_i64) { 271 } else { 276 });
        }
        271 => {
            l.v104 = (2_i64 as i32);
            return Some(if ((((l.v153.wrapping_add(1_i64)) as u32) as i64) == 0_i64) { 272 } else { 275 });
        }
        272 => {
            l.v104 = (3_i64 as i32);
            return Some(if (((((l.v153.wrapping_add(0_i64)) as u64) >> 32) as i64) == 0_i64) { 273 } else { 274 });
        }
        273 => {
            l.v104 = (((if ((((l.v153.wrapping_add(0_i64)) as u32) as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(4_i64)) as i32);
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v55 = (((l.v54 as i64).wrapping_add((l.v104 as i64))) as u64);
            l.v105 = ((l.v166 as i64).wrapping_add(((l.v54 as i64).wrapping_add(1_i64))));
            l.v106 = ((l.v158.wrapping_add((l.v54 as i64))) as i32);
            l.v107 = (l.v172.wrapping_add((l.v158.wrapping_add((l.v54 as i64)))));
            l.v108 = ((l.v149.wrapping_add((l.v54 as i64))) as i32);
            l.v109 = 0_i64;
            return Some(277);
        }
        277 => {
            return Some(if (((l.v108 as i64).wrapping_add(l.v109)) > 65_i64) { 278 } else { 279 });
        }
        278 => {
            let _ = sub_172658(&[(0_i64.wrapping_add((l.v108 as i64))), 0_i64, 0_i64]);
            return Some(279);
        }
        279 => {
            return Some(if (((l.v106 as i64).wrapping_add(l.v109)) >= 20_i64) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xea4d60 | source=crates/kr-script/src/luau_vm/v8math.rs:313 | blocks=280..297
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_ea4d60_part7(l: &mut LocalsEA4D60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        280 => {
            let _ = sub_172658(&[(0_i64.wrapping_add((l.v106 as i64))), 0_i64, 0_i64]);
            return Some(281);
        }
        281 => {
            l.v110 = ((0_i64.wrapping_add(((l.v108 as i64).wrapping_add(l.v109)))) as f64);
            let _ = ((l.v107.wrapping_add(l.v109)), (l.v110 as i64));
            l.v111 = ((((l.v110 as i64).wrapping_mul((l.v72 as i64))).wrapping_add(((0.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v25 as i64) == 0_i64) { 282 } else { 291 });
        }
        282 => {
            return Some(if (((l.v106 as i64).wrapping_add((l.v109.wrapping_sub(1_i64)))) > 19_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(288);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v111 = (((l.v111 as i64).wrapping_add(((l.v107.wrapping_add((l.v109.wrapping_sub(1_i64)))).wrapping_mul((l.v73 as i64))))) as f64);
            return Some(if ((l.v71 as i64) != ((0.0_f64).to_bits() as i64)) { 286 } else { 290 });
        }
        286 => {
            return Some(if (((l.v106 as i64).wrapping_add((l.v109.wrapping_sub(2_i64)))) > 19_i64) { 287 } else { 289 });
        }
        287 => {
            return Some(288);
        }
        288 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(289);
        }
        289 => {
            l.v111 = (((l.v111 as i64).wrapping_add(((l.v107.wrapping_add((l.v109.wrapping_sub(2_i64)))).wrapping_mul((l.v71 as i64))))) as f64);
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v112 = ((l.v57.wrapping_add((l.v109.wrapping_add(1_i64)))) as u64);
            return Some(if ((l.v112 as i64) > 19_i64) { 292 } else { 293 });
        }
        292 => {
            let _ = sub_172658(&[(0_i64.wrapping_add((l.v109.wrapping_add(1_i64)))), 0_i64, 0_i64]);
            return Some(293);
        }
        293 => {
            let _ = ((l.v105.wrapping_add(0_i64)), (l.v111 as i64));
            return Some(if ((l.v112 as i64) < (l.v55 as i64)) { 277 } else { 294 });
        }
        294 => {
            l.v54 = ((l.v55 as i64) as u32);
            return Some(72);
        }
        295 => {
            return Some(72);
        }
        296 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xea4d60 | size=5160B | source=crates/kr-script/src/luau_vm/v8math.rs:313
// attributed_module=kr_script::luau_vm::v8math | attr_crate=kr-script | attr_source=crates/kr-script/src/luau_vm/v8math.rs:133 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_ea4d60(mut a1: i64, mut a2: f64) -> i64 {
    let mut l = LocalsEA4D60 {
        a1,
        a2,
        i: 0_i64,
        v10: 0.0_f64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_u64,
        v104: 0_i32,
        v105: 0_i64,
        v106: 0_i32,
        v107: 0_i64,
        v108: 0_i32,
        v109: 0_i64,
        v11: 0_i128,
        v110: 0.0_f64,
        v111: 0.0_f64,
        v112: 0_u64,
        v113: 0.0_f64,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_i32,
        v117: 0_i32,
        v118: 0_i32,
        v119: 0_i32,
        v12: 0.0_f64,
        v120: 0_i64,
        v121: 0_i32,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i128,
        v125: false,
        v126: 0_i128,
        v127: 0_u64,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i64,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i128,
        v145: 0_i32,
        v146: 0.0_f64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: false,
        v150: 0.0_f64,
        v151: 0_i32,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0.0_f64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_u32,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i64,
        v169: 0_i128,
        v17: 0_i128,
        v170: 0_i128,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_i128,
        v180: 0_i128,
        v181: 0_i128,
        v19: 0.0_f64,
        v2: 0_i128,
        v20: 0.0_f64,
        v21: 0.0_f64,
        v22: 0.0_f64,
        v23: 0_i32,
        v24: 0_i32,
        v25: 0_i8,
        v26: 0_i32,
        v27: 0_i128,
        v28: 0_u32,
        v29: 0_i8,
        v3: 0_i128,
        v30: 0_i64,
        v31: 0_u32,
        v32: 0_i32,
        v33: 0_i32,
        v34: 0_i32,
        v35: 0_i64,
        v36: 0.0_f64,
        v37: 0_i128,
        v38: 0.0_f64,
        v39: 0_i128,
        v40: 0.0_f64,
        v41: 0.0_f64,
        v42: 0_i64,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0.0_f64,
        v49: 0.0_f64,
        v5: 0_u32,
        v50: 0.0_f64,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0_u32,
        v55: 0_u64,
        v56: 0.0_f64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i32,
        v60: 0.0_f64,
        v61: 0_i32,
        v62: 0.0_f64,
        v63: 0.0_f64,
        v64: 0.0_f64,
        v65: 0_i32,
        v66: 0.0_f64,
        v67: 0_u64,
        v68: 0_i32,
        v69: 0_i32,
        v7: 0.0_f64,
        v70: 0_i32,
        v71: 0.0_f64,
        v72: 0.0_f64,
        v73: 0.0_f64,
        v74: 0_i32,
        v75: 0_i32,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i8,
        v79: 0_u64,
        v8: 0.0_f64,
        v80: 0_i64,
        v81: 0_i32,
        v82: 0_i32,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i32,
        v88: 0_i32,
        v89: 0.0_f64,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: 0_i32,
        v92: false,
        v93: 0_i64,
        v94: 0_u64,
        v95: 0_i8,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_i128,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_ea4d60_part0(&mut l, _pc),
            1 => sub_ea4d60_part1(&mut l, _pc),
            2 => sub_ea4d60_part2(&mut l, _pc),
            3 => sub_ea4d60_part3(&mut l, _pc),
            4 => sub_ea4d60_part4(&mut l, _pc),
            5 => sub_ea4d60_part5(&mut l, _pc),
            6 => sub_ea4d60_part6(&mut l, _pc),
            7 => sub_ea4d60_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
