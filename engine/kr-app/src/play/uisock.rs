// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/uisock.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x6e42f0 | source=crates/kr-app/src/play/uisock.rs:73 | blocks=256 | chunks=7
#[allow(dead_code)]
struct Locals6E42F0 {
    a1: i64,
    a2: i64,
    dest: i64,
    i: i64,
    n: i64,
    ptr: i64,
    s1: i64,
    s1a: i64,
    si128: i128,
    v10: u64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i64,
    v104: i128,
    v106: i128,
    v107: i128,
    v108: i128,
    v109: i64,
    v11: u32,
    v110: i128,
    v111: i64,
    v112: i64,
    v114: i64,
    v116: i128,
    v117: i128,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i128,
    v122: i128,
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i64,
    v13: i64,
    v14: u64,
    v15: i64,
    v16: u32,
    v17: u64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i128,
    v24: i128,
    v25: i128,
    v26: i128,
    v27: i128,
    v28: i128,
    v29: i64,
    v3: u64,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: u32,
    v35: i32,
    v36: i64,
    v37: u64,
    v38: i64,
    v39: u64,
    v40: i32,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u32,
    v45: u64,
    v46: i64,
    v47: i64,
    v49: i64,
    v51: i64,
    v52: i64,
    v53: u64,
    v54: i128,
    v55: i128,
    v56: i64,
    v58: u64,
    v59: i128,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i128,
    v65: i8,
    v66: i64,
    v68: u8,
    v69: i64,
    v7: i128,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i128,
    v8: i128,
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i64,
    v84: i64,
    v85: bool,
    v86: i64,
    v87: i64,
    v88: i64,
    v9: i64,
    v92: i32,
    v93: u32,
    v94: u64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: u64,
    _ret: i64,
}

// split-helper 1/7 | addr=0x6e42f0 | source=crates/kr-app/src/play/uisock.rs:73 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6e42f0_part0(l: &mut Locals6E42F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19f6dfc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i src;
            let _ = ((l.v120.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v120.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v120.wrapping_add(2_i64)), 0_i64);
            let _ = sub_19f6dfc(&[0_i64, l.v120]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 1 } else { 7 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v62 = malloc(&[23_i64]);
            return Some(if (l.v62 != 0_i64) { 3 } else { 5 });
        }
        3 => {
            let _ = (l.v62, _mm_loadu_si128(&[0_i64]));
            let _ = ((l.v62.wrapping_add(15_i64)), 7234319696884687136_i64);
            let _ = (l.a1, 23_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v62);
            let _ = ((l.a1.wrapping_add(2_i64)), 23_i64);
            l._ret = l.a1;
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(193);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v118 = l.v103;
            l.v117 = ((l.v102 as i64) as i128);
            l.si128 = (_mm_loadu_si128(&[0_i64]) as i128);
            l.v7 = (_mm_loadu_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v8 = (_mm_loadu_si128(&[(l.v100 as i64)]) as i128);
            l.v116 = (_mm_loadu_si128(&[(l.v101 as i64)]) as i128);
            let _ = (l.n, (l.v8 as i64));
            let _ = (l.v114, (l.v7 as i64));
            let _ = (l.ptr, (l.si128 as i64));
            l.v3 = (((l.v8 as i64).wrapping_add(3_i64)) as u64);
            l.v9 = ((l.si128 as i64).wrapping_add(1_i64));
            l.v2 = ((l.v7 as i64).wrapping_add(0_i64));
            return Some(if (((l.v8 as i64).wrapping_add(3_i64)) != 0_i64) { 8 } else { 18 });
        }
        8 => {
            return Some(if (((l.v7 as i64).wrapping_add(0_i64)) <= ((l.v8 as i64).wrapping_add(3_i64))) { 9 } else { 13 });
        }
        9 => {
            return Some(if (((l.v7 as i64).wrapping_add(0_i64)) != ((l.v8 as i64).wrapping_add(3_i64))) { 10 } else { 12 });
        }
        10 => {
            return Some(15);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(17);
        }
        13 => {
            return Some(if ((((l.si128 as i64).wrapping_add(1_i64)).wrapping_add(((l.v8 as i64).wrapping_add(3_i64)))) <= -65_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_1726a0(&[l.v9, l.v2, (l.v3 as i64), l.v2, 0_i64, (l.si128 as i64)]);
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v10 = ((((l.v7 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v8 as i64).wrapping_add(3_i64)))) as u64);
            l.v95 = l.a2;
            return Some(if (((l.v10 as i64) >= 3_i64) && (bcmp(&[0_i64, (((l.v8 as i64).wrapping_add(3_i64)).wrapping_add(((l.si128 as i64).wrapping_add(1_i64)))), 3_i64]) == 0_i64)) { 19 } else { 25 });
        }
        19 => {
            l.v11 = (((l.v3 as i64).wrapping_add(3_i64)) as u32);
            return Some(if (((l.v116 as i64).wrapping_add(0_i64)) > ((l.v3 as i64).wrapping_add(3_i64))) { 20 } else { 24 });
        }
        20 => {
            return Some(if ((l.v2 < ((l.v116 as i64).wrapping_add(0_i64))) || ((((l.v3 as i64) != -3_i64) && ((l.v9.wrapping_add((l.v11 as i64))) <= -65_i64)) || ((l.v2 != ((l.v116 as i64).wrapping_add(0_i64))) && ((l.v9.wrapping_add(((l.v116 as i64).wrapping_add(0_i64)))) <= -65_i64)))) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_1726a0(&[l.v9, l.v2, (l.v11 as i64), ((l.v116 as i64).wrapping_add(0_i64)), 0_i64, (l.si128 as i64)]);
            return Some(22);
        }
        22 => {
            return Some(51);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if ((l.v3 as i64) != 0_i64) { 26 } else { 36 });
        }
        26 => {
            return Some(if (l.v2 <= (l.v3 as i64)) { 27 } else { 32 });
        }
        27 => {
            return Some(if (l.v2 != (l.v3 as i64)) { 28 } else { 30 });
        }
        28 => {
            return Some(15);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(49);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if ((l.v9.wrapping_add((l.v3 as i64))) <= -65_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(15);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if (((l.v10 as i64) >= 3_i64) && (bcmp(&[0_i64, (l.v9.wrapping_add((l.v3 as i64))), 3_i64]) == 0_i64)) { 37 } else { 48 });
        }
        37 => {
            l.v12 = ((l.v116 as i64).wrapping_add(0_i64));
            return Some(if (((l.v116 as i64).wrapping_add(0_i64)) != l.v2) { 38 } else { 47 });
        }
        38 => {
            return Some(if (l.v2 <= ((l.v116 as i64).wrapping_add(0_i64))) { 39 } else { 41 });
        }
        39 => {
            return Some(81);
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x6e42f0 | source=crates/kr-app/src/play/uisock.rs:73 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6e42f0_part1(l: &mut Locals6E42F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(if ((l.v9.wrapping_add(((l.v116 as i64).wrapping_add(0_i64)))) == 58_i64) { 42 } else { 46 });
        }
        42 => {
            l.v13 = (((l.v116 as i64).wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v14 = ((((l.v116 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v13 > (l.v14 as i64)) || ((l.v2 < (l.v14 as i64)) || ((l.v2 != l.v13) && (((((l.v116 as i64).wrapping_add(0_i64)) != -1_i64) && ((l.v13.wrapping_add(l.v9)) <= -65_i64)) || ((l.v2 != (l.v14 as i64)) && ((l.v9.wrapping_add((l.v14 as i64))) <= -65_i64)))))) { 43 } else { 44 });
        }
        43 => {
            let _ = sub_1726a0(&[l.v9, l.v2, l.v13, (l.v14 as i64), 0_i64, (l.si128 as i64)]);
            return Some(44);
        }
        44 => {
            return Some(51);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(if (((l.v117 as i64).wrapping_add(0_i64)) == 0_i64) { 50 } else { 53 });
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v96 = -1_i64;
            return Some(106);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.s1 = l.v9;
            l.v15 = ((l.v116 as i64).wrapping_add(1_i64));
            return Some(if ((((l.v116 as i64).wrapping_add(1_i64)) > ((l.v116 as i64).wrapping_add(2_i64))) || ((l.v2 < ((l.v116 as i64).wrapping_add(2_i64))) || ((l.v2 != ((l.v116 as i64).wrapping_add(1_i64))) && (((((l.v116 as i64).wrapping_add(1_i64)) != 0_i64) && ((l.s1.wrapping_add(((l.v116 as i64).wrapping_add(1_i64)))) <= -65_i64)) || ((l.v2 != ((l.v116 as i64).wrapping_add(2_i64))) && ((l.s1.wrapping_add(((l.v116 as i64).wrapping_add(2_i64)))) <= -65_i64)))))) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_1726a0(&[l.s1, l.v2, ((l.v116 as i64).wrapping_add(1_i64)), ((l.v116 as i64).wrapping_add(2_i64)), 0_i64, (l.si128 as i64)]);
            return Some(55);
        }
        55 => {
            l.v16 = (((l.v116 as i64).wrapping_add(2_i64)) as u32);
            l.v17 = ((((l.v116 as i64).wrapping_add(2_i64)).wrapping_sub(((l.v116 as i64).wrapping_add(1_i64)))) as u64);
            l.v18 = (0_i64.wrapping_add(1_i64));
            return Some(if (((l.v116 as i64).wrapping_add(2_i64)) != ((l.v116 as i64).wrapping_add(1_i64))) { 56 } else { 82 });
        }
        56 => {
            l.v92 = (((l.v116 as i64).wrapping_add(2_i64)) as i32);
            l.v19 = sub_308640(&[(l.v17 as i64), 1_i64]);
            return Some(if (l.v19 != 0_i64) { 57 } else { 80 });
        }
        57 => {
            l.v18 = l.v19;
            l.v20 = (l.s1.wrapping_add(l.v15));
            return Some(if ((l.v17 as i64) < 8_i64) { 58 } else { 60 });
        }
        58 => {
            l.v21 = 0_i64;
            return Some(70);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(if ((l.v17 as i64) >= 32_i64) { 61 } else { 75 });
        }
        61 => {
            l.v21 = ((l.v17 as i64) & 4294967264_i64);
            l.v22 = 0_i64;
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v23 = (_mm_load_si128(&[0_i64]) as i128);
            l.v24 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(62);
        }
        62 => {
            l.v25 = (_mm_loadu_si128(&[(l.s1.wrapping_add((l.v15.wrapping_add(l.v22))))]) as i128);
            l.v26 = (_mm_loadu_si128(&[(l.s1.wrapping_add((l.v15.wrapping_add((16_i64.wrapping_add(l.v22))))))]) as i128);
            l.v27 = (_mm_add_epi8(&[(l.v25 as i64), (l.si128 as i64)]) as i128);
            l.v28 = (_mm_add_epi8(&[(l.v26 as i64), (l.si128 as i64)]) as i128);
            let _ = ((l.v18.wrapping_add(l.v22)), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v27 as i64), (l.v23 as i64)]), (l.v27 as i64)]), (l.v24 as i64)]), (l.v25 as i64)]));
            let _ = ((l.v18.wrapping_add((l.v22.wrapping_add(16_i64)))), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v28 as i64), (l.v23 as i64)]), (l.v28 as i64)]), (l.v24 as i64)]), (l.v26 as i64)]));
            l.v22 = (l.v22 as i64).wrapping_add(32_i64);
            return Some(if (l.v21 != l.v22) { 62 } else { 63 });
        }
        63 => {
            return Some(if ((l.v17 as i64) == l.v21) { 64 } else { 67 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v16 = ((l.v92 as i64) as u32);
            return Some(83);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(if (((l.v17 as i64) & 24_i64) == 0_i64) { 68 } else { 74 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = ((l.v18.wrapping_add(l.v21)), ((l.v20.wrapping_add(l.v21)) | (32_i64.wrapping_mul((if (((l.v20.wrapping_add(l.v21)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))));
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as i64;
            return Some(71);
        }
        71 => {
            return Some(if ((l.v17 as i64) != l.v21) { 69 } else { 72 });
        }
        72 => {
            return Some(65);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(76);
        }
        75 => {
            l.v21 = 0_i64;
            return Some(76);
        }
        76 => {
            l.v29 = l.v21;
            l.v21 = ((l.v17 as i64) & 4294967288_i64);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v30 = (_mm_load_si128(&[0_i64]) as i128);
            l.v31 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(77);
        }
        77 => {
            l.v32 = (_mm_loadl_epi64(&[(l.v20.wrapping_add(l.v29))]) as i128);
            l.v33 = (_mm_add_epi8(&[(l.v32 as i64), (l.si128 as i64)]) as i128);
            let _ = ((l.v18.wrapping_add(l.v29)), (_mm_or_si128(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_max_epu8(&[(l.v33 as i64), (l.v30 as i64)]), (l.v33 as i64)]), (l.v31 as i64)]), (l.v32 as i64)]).wrapping_add(0_i64)));
            l.v29 = (l.v29 as i64).wrapping_add(8_i64);
            return Some(if (l.v21 != l.v29) { 77 } else { 78 });
        }
        78 => {
            return Some(71);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x6e42f0 | source=crates/kr-app/src/play/uisock.rs:73 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6e42f0_part2(l: &mut Locals6E42F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_6e5a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_16c973(&[1_i64, (l.v17 as i64)]);
            return Some(81);
        }
        81 => {
            let _ = sub_172658(&[l.v12, l.v2, 0_i64]);
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(if (((l.v95.wrapping_add(9_i64)).wrapping_add(4_i64)) != 0_i64) { 84 } else { 120 });
        }
        84 => {
            return Some(if ((l.v3 as i64) != 0_i64) { 85 } else { 114 });
        }
        85 => {
            return Some(if (l.v2 <= (l.v3 as i64)) { 86 } else { 90 });
        }
        86 => {
            return Some(if (l.v2 != (l.v3 as i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(130);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(94);
        }
        90 => {
            return Some(if ((l.s1.wrapping_add((l.v3 as i64))) <= -65_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(130);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(if ((l.v3 as i64) == 3_i64) { 95 } else { 113 });
        }
        95 => {
            l.v34 = ((l.v16 as i64) as u32);
            l.v35 = (bcmp(&[l.s1, 0_i64, 3_i64]) as i32);
            l.v16 = ((l.v34 as i64) as u32);
            return Some(if ((l.v35 as i64) == 0_i64) { 96 } else { 112 });
        }
        96 => {
            return Some(if ((l.v17 as i64) == 10_i64) { 97 } else { 99 });
        }
        97 => {
            l.v36 = 0_i64;
            l.v37 = (10_i64 as u64);
            l.v38 = l.v18;
            return Some(101);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if ((l.v17 as i64) > 10_i64) { 100 } else { 111 });
        }
        100 => {
            l.v36 = (l.v18.wrapping_add(((l.v17 as i64).wrapping_sub(11_i64))));
            l.v38 = 0_i64;
            l.v37 = (11_i64 as u64);
            return Some(101);
        }
        101 => {
            return Some(if (bcmp(&[l.v38, l.v36, (l.v37 as i64)]) != 0_i64) { 102 } else { 103 });
        }
        102 => {
            l.v96 = -1_i64;
            l.v9 = l.s1;
            return Some(104);
        }
        103 => {
            l.v9 = l.s1;
            let _ = sub_6e5a20(&[l.v96, l.s1, l.v2]);
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = free(&[l.v18]);
            return Some(106);
        }
        106 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(207);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(205);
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
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v96 = -1_i64;
            l.v85 = ((if ((l.v16 as i64) == l.v15) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v9 = l.s1;
            return Some(if ((l.v85 as i64) != 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(106);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(105);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x6e42f0 | source=crates/kr-app/src/play/uisock.rs:73 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6e42f0_part3(l: &mut Locals6E42F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19f6dfc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e5750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e5840 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v3 as i64) == 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(115);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(if (l.v2 <= (l.v3 as i64)) { 124 } else { 128 });
        }
        124 => {
            return Some(if (l.v2 != (l.v3 as i64)) { 125 } else { 127 });
        }
        125 => {
            return Some(130);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(132);
        }
        128 => {
            return Some(if ((l.s1.wrapping_add((l.v3 as i64))) <= -65_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = sub_1726a0(&[l.s1, l.v2, 0_i64, (l.v3 as i64), 0_i64, (l.si128 as i64)]);
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(if ((l.v3 as i64) == 2_i64) { 133 } else { 137 });
        }
        133 => {
            return Some(if (l.s1 != 29559_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(115);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(144);
        }
        137 => {
            return Some(if ((l.v3 as i64) != 3_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(115);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v39 = ((l.v3 as i64) as u64);
            l.v3 = ((l.v16 as i64) as u64);
            l.v40 = (bcmp(&[l.s1, 0_i64, (l.v39 as i64)]) as i32);
            l.v16 = ((l.v3 as i64) as u32);
            return Some(if ((l.v40 as i64) != 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(115);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v93 = ((l.v16 as i64) as u32);
            return Some(if ((l.v17 as i64) >= 13_i64) { 145 } else { 182 });
        }
        145 => {
            return Some(if (bcmp(&[0_i64, l.v18, 13_i64]) != 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(197);
        }
        147 => {
            return Some(148);
        }
        148 => {
            let _ = sub_6e5750(&[l.v119]);
            l.v75 = (l.v119.wrapping_add(1_i64));
            let _ = sub_19f6dfc(&[0_i64, l.v120]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 149 } else { 150 });
        }
        149 => {
            let _ = (((l.v104 as i64).wrapping_add(0_i64)), -1_i64);
            return Some(151);
        }
        150 => {
            l.v109 = l.v103;
            l.v108 = ((l.v102 as i64) as i128);
            l.v76 = (_mm_loadu_si128(&[0_i64]) as i128);
            l.v77 = (_mm_loadu_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v78 = (_mm_loadu_si128(&[(l.v100 as i64)]) as i128);
            l.v107 = (_mm_loadu_si128(&[(l.v101 as i64)]) as i128);
            l.v106 = ((l.v78 as i64) as i128);
            let _ = (l.dest, (l.v77 as i64));
            l.v104 = ((l.v76 as i64) as i128);
            return Some(151);
        }
        151 => {
            let _ = sub_6e5840(&[(l.v121 as i64), (l.v104 as i64)]);
            return Some(if ((l.v121 as i64) == -1_i64) { 152 } else { 156 });
        }
        152 => {
            return Some(if ((l.v119.wrapping_add(0_i64)) != 0_i64) { 153 } else { 154 });
        }
        153 => {
            let _ = free(&[l.v75]);
            return Some(154);
        }
        154 => {
            return Some(197);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v79 = (_mm_loadu_si128(&[(l.v122 as i64)]) as i128);
            l.v80 = (_mm_loadu_si128(&[(l.v123 as i64)]) as i128);
            l.v81 = (_mm_loadu_si128(&[(l.v124 as i64)]) as i128);
            l.v100 = ((l.v80 as i64) as i128);
            let _ = (0_i64, (l.v121 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v79 as i64));
            l.v103 = l.v126;
            l.v82 = (_mm_loadu_si128(&[(l.v125 as i64)]) as i128);
            l.v102 = ((l.v82 as i64) as i128);
            l.v101 = ((l.v81 as i64) as i128);
            l.v83 = 0_i64;
            l.v84 = 2_i64;
            l.v112 = l.v75;
            return Some(if (((l.v80 as i64).wrapping_add(3_i64)) != 0_i64) { 157 } else { 171 });
        }
        157 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) <= ((l.v80 as i64).wrapping_add(3_i64))) { 158 } else { 162 });
        }
        158 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) != ((l.v80 as i64).wrapping_add(3_i64))) { 159 } else { 161 });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x6e42f0 | source=crates/kr-app/src/play/uisock.rs:73 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6e42f0_part4(l: &mut Locals6E42F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19fba15 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19fba53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19fc173 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19fc21b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19fc489 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4fa770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e5960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_1726a0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, ((l.v80 as i64).wrapping_add(3_i64)), 0_i64, (l.v82 as i64)]);
            return Some(161);
        }
        161 => {
            return Some(166);
        }
        162 => {
            return Some(if (((0_i64.wrapping_add(1_i64)).wrapping_add(((l.v80 as i64).wrapping_add(3_i64)))) <= -65_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(160);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(if (((l.v80 as i64).wrapping_add(3_i64)) == 5_i64) { 167 } else { 170 });
        }
        167 => {
            l.v85 = ((if (bcmp(&[(0_i64.wrapping_add(1_i64)), 0_i64, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v83 = 0_i64;
            return Some(if ((l.v85 as i64) != 0_i64) { 168 } else { 169 });
        }
        168 => {
            l.v83 = 0_i64;
            return Some(169);
        }
        169 => {
            l.v84 = ((l.v85 as i64) | 2_i64);
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            let _ = sub_19fba53(&[0_i64, l.v83, l.v84]);
            l.v86 = sub_19fba15(&[l.ptr]);
            let _ = sub_19fc21b(&[0_i64, l.v86]);
            l.v87 = sub_19fc173(&[l.ptr]);
            let _ = sub_19fc489(&[0_i64, l.v87]);
            l.v3 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v2 = (0_i64.wrapping_add(1_i64));
            let _ = sub_4fa770(&[(l.v104 as i64), (0_i64.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v15 = ((l.v104 as i64).wrapping_add(1_i64));
            return Some(if (((l.v104 as i64).wrapping_add(0_i64)) != 1_i64) { 172 } else { 180 });
        }
        172 => {
            l.v88 = (l.dest.wrapping_add(0_i64));
            return Some(if ((l.v3 as i64) != 0_i64) { 173 } else { 174 });
        }
        173 => {
            let _ = memcpy(&[(l.dest.wrapping_add(0_i64)), l.v2, (l.v3 as i64)]);
            return Some(174);
        }
        174 => {
            l.v96 = l.v15;
            l.v97 = l.v88;
            l.v98 = ((l.v3 as i64) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(176);
        }
        176 => {
            l.v9 = l.s1;
            return Some(if ((l.v119.wrapping_add(0_i64)) != 0_i64) { 177 } else { 178 });
        }
        177 => {
            let _ = free(&[l.v112]);
            return Some(178);
        }
        178 => {
            return Some(105);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(199);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(if (((l.v17 as i64) == 9_i64) && ((l.v95.wrapping_add(0_i64)) != -1_i64)) { 183 } else { 196 });
        }
        183 => {
            l.v68 = ((l.n.wrapping_add(1_i64)) as u8);
            l.v3 = ((((((l.n.wrapping_add(1_i64)) as u64) >> 16) as u16) as i64) as u64);
            return Some(if ((bcmp(&[l.v18, 0_i64, 9_i64]) == 0_i64) && (((if ((l.v3 as i64) == 5082_i64) { 1_i64 } else { 0_i64 }) & (l.v68 as i64)) != 0_i64)) { 184 } else { 195 });
        }
        184 => {
            let _ = sub_6e5960(&[0_i64, l.v95]);
            l.v69 = sub_19fba15(&[l.ptr]);
            let _ = sub_19fc21b(&[0_i64, l.v69]);
            l.v70 = sub_19fc173(&[l.ptr]);
            let _ = sub_19fc489(&[0_i64, l.v70]);
            l.v3 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v71 = (0_i64.wrapping_add(1_i64));
            let _ = sub_4fa770(&[(l.v104 as i64), (0_i64.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v2 = ((l.v104 as i64).wrapping_add(1_i64));
            return Some(if (((l.v104 as i64).wrapping_add(0_i64)) == 0_i64) { 185 } else { 191 });
        }
        185 => {
            l.v72 = (l.dest.wrapping_add(0_i64));
            return Some(if ((l.v3 as i64) != 0_i64) { 186 } else { 187 });
        }
        186 => {
            let _ = memcpy(&[(l.dest.wrapping_add(0_i64)), l.v71, (l.v3 as i64)]);
            return Some(187);
        }
        187 => {
            l.v96 = l.v2;
            l.v97 = l.v72;
            l.v98 = ((l.v3 as i64) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 188 } else { 189 });
        }
        188 => {
            let _ = free(&[l.v71]);
            return Some(189);
        }
        189 => {
            l.v9 = l.s1;
            return Some(105);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            let _ = sub_16c973(&[l.v2, (l.dest.wrapping_add(0_i64))]);
            return Some(193);
        }
        193 => {
            let _ = ((l.si128 as i64), sub_16c973(&[1_i64, 23_i64]));
            return Some(130);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            let _ = sub_4fa770(&[0_i64, l.v2, 1_i64, 1_i64]);
            l.v73 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 198 } else { 201 });
        }
        198 => {
            let _ = sub_16c973(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(199);
        }
        199 => {
            let _ = sub_16c973(&[l.v15, (l.dest.wrapping_add(0_i64))]);
            return Some(192);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x6e42f0 | source=crates/kr-app/src/play/uisock.rs:73 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6e42f0_part5(l: &mut Locals6E42F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_185860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b41f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v74 = (0_i64.wrapping_add(2_i64));
            let _ = memcpy(&[(0_i64.wrapping_add(2_i64)), l.s1, l.v2]);
            l.v96 = l.v73;
            l.v97 = l.v74;
            l.v98 = (l.v2 as u64);
            return Some(if ((l.v93 as i64) != l.v15) { 202 } else { 203 });
        }
        202 => {
            let _ = free(&[l.v18]);
            return Some(203);
        }
        203 => {
            l.v9 = l.s1;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 204 } else { 206 });
        }
        204 => {
            return Some(205);
        }
        205 => {
            let _ = free(&[l.v9]);
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v3 = (l.v96 as u64);
            return Some(if (l.v96 == -1_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(2);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v41 = l.v97;
            let _ = sub_b41f70(&[0_i64, l.v97, (l.v98 as i64)]);
            l.v43 = (0_i64.wrapping_add(0_i64));
            l.v104 = ((0_i64.wrapping_add(1_i64)) as i128);
            let _ = ((l.dest.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 211 } else { 216 });
        }
        211 => {
            let _ = ((l.a1.wrapping_add(2_i64)), (l.dest.wrapping_add(0_i64)));
            let _ = (l.a1, _mm_load_si128(&[(l.v104 as i64)]));
            return Some(if ((l.v3 as i64) != 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(253);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l._ret = l.a1;
            return None;
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.s1a = ((l.v100 as i64).wrapping_add(0_i64));
            l.v110 = ((l.v104 as i64) as i128);
            l.v111 = (l.dest.wrapping_add(0_i64));
            l.v44 = ((((l.v95.wrapping_add(9_i64)).wrapping_add(0_i64)).wrapping_add(1_i64)) as u32);
            let _ = (((l.v95.wrapping_add(9_i64)).wrapping_add(0_i64)), (l.v44 as i64));
            return Some(if (((l.v95.wrapping_add(5_i64)).wrapping_add(1_i64)) != 0_i64) { 217 } else { 218 });
        }
        217 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(218);
        }
        218 => {
            let _ = (((l.v95.wrapping_add(5_i64)).wrapping_add(1_i64)), -1_i64);
            l.v45 = (sub_109d660(&[((l.v95.wrapping_add(8_i64)).wrapping_add(0_i64)), ((l.v95.wrapping_add(8_i64)).wrapping_add(1_i64)), (l.v44 as i64), l.v42]) as u64);
            return Some(if (((l.v95.wrapping_add(7_i64)).wrapping_add(0_i64)) == 0_i64) { 219 } else { 220 });
        }
        219 => {
            l.v94 = ((l.v45 as i64) as u64);
            let _ = sub_185860(&[(l.v95.wrapping_add(6_i64)), (l.v95.wrapping_add(8_i64)), l.v46, l.v47, l.v49]);
            l.v45 = ((l.v94 as i64) as u64);
            return Some(220);
        }
        220 => {
            l.v51 = ((l.v95.wrapping_add(6_i64)).wrapping_add(0_i64));
            l.v52 = ((l.v95.wrapping_add(6_i64)).wrapping_add(1_i64));
            l.v53 = (((l.v45 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v54 = (_mm_cvtsi32_si128(&[((l.v45 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v55 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v54 as i64), (l.v54 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v56 = 0_i64;
            l.i = 0_i64;
            return Some(221);
        }
        221 => {
            return Some(if true { 222 } else { 239 });
        }
        222 => {
            l.v58 = ((l.v52 & (l.v45 as i64)) as u64);
            l.v59 = (_mm_loadu_si128(&[(l.v51.wrapping_add((l.v58 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v59 as i64), (l.v55 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 224 } else { 226 });
        }
        223 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(221);
        }
        224 => {
            return Some(239);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if (l.v56 != 1_i64) { 228 } else { 232 });
        }
        228 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v59 as i64)]));
            return Some(if (0_i64 == 0_i64) { 229 } else { 231 });
        }
        229 => {
            l.v56 = 0_i64;
            return Some(238);
        }
        230 => {
            return Some(231);
        }
        231 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v52 & ((l.v58 as i64).wrapping_add(0_i64))));
            return Some(232);
        }
        232 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v59 as i64), -1_i64])]) != 0_i64) { 233 } else { 237 });
        }
        233 => {
            l.v65 = ((l.v51.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v65 as i64) >= 0_i64) { 234 } else { 235 });
        }
        234 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v51])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v65 = ((l.v51.wrapping_add(0_i64)) as i8);
            return Some(235);
        }
        235 => {
            let _ = ((l.v51.wrapping_add(0_i64)), (l.v53 as i64));
            let _ = (((l.v51.wrapping_add(1_i64)).wrapping_add((l.v52 & (0_i64.wrapping_sub(16_i64))))), (l.v53 as i64));
            let _ = ((l.v95.wrapping_add(7_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v95.wrapping_add(7_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v65 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v66 = (1152921504606846973_i64.wrapping_mul(0_i64));
            let _ = (((l.v51.wrapping_add((l.v66.wrapping_sub(3_i64)))).wrapping_add(0_i64)), (l.v44 as i64));
            let _ = (((l.v51.wrapping_add((l.v66.wrapping_sub(2_i64)))).wrapping_sub(1_i64)), l.v43);
            let _ = ((l.v51.wrapping_add((l.v66.wrapping_sub(2_i64)))), (l.v110 as i64));
            let _ = (((l.v51.wrapping_add((l.v66.wrapping_sub(1_i64)))).wrapping_add(0_i64)), l.v111);
            let _ = (((l.v51.wrapping_add((l.v66.wrapping_sub(1_i64)))).wrapping_add(1_i64)), l.s1a);
            return Some(251);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v56 = 1_i64;
            return Some(238);
        }
        238 => {
            l.v45 = ((l.i.wrapping_add(((l.v58 as i64).wrapping_add(16_i64)))) as u64);
            return Some(221);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x6e42f0 | source=crates/kr-app/src/play/uisock.rs:73 | blocks=240..256
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6e42f0_part6(l: &mut Locals6E42F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5d8df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if true { 241 } else { 248 });
        }
        241 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v61 = (1152921504606846973_i64.wrapping_mul((l.v52 & ((l.v58 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v44 as i64) == ((l.v51.wrapping_add((l.v61.wrapping_sub(3_i64)))).wrapping_add(0_i64))) { 242 } else { 244 });
        }
        242 => {
            return Some(248);
        }
        243 => {
            return Some(244);
        }
        244 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(227);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(240);
        }
        248 => {
            l.v63 = (l.v51.wrapping_add(l.v61));
            let _ = (((l.v100 as i64).wrapping_add(0_i64)), ((l.v63.wrapping_add(-1_i64)).wrapping_add(1_i64)));
            l.v64 = (((l.v63.wrapping_add(-3_i64)).wrapping_add(8_i64)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v63.wrapping_sub(24_i64)));
            let _ = (0_i64, (l.v64 as i64));
            let _ = (((l.v63.wrapping_add(-3_i64)).wrapping_add(1_i64)), l.v43);
            let _ = ((l.v63.wrapping_add(-2_i64)), (l.v110 as i64));
            let _ = (((l.v63.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v111);
            let _ = (((l.v63.wrapping_add(-1_i64)).wrapping_add(1_i64)), l.s1a);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 249 } else { 250 });
        }
        249 => {
            let _ = sub_5d8df0(&[0_i64]);
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            let _ = ((0_i64.wrapping_add(5_i64)).wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v44 as i64));
            let _ = (l.a1, -1_i64);
            return Some(if ((l.v3 as i64) != 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(253);
        }
        253 => {
            let _ = free(&[l.v41]);
            return Some(254);
        }
        254 => {
            l._ret = l.a1;
            return None;
        }
        255 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6e42f0 | size=3420B | source=crates/kr-app/src/play/uisock.rs:73
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6e42f0(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = Locals6E42F0 {
        a1,
        a2,
        dest: 0_i64,
        i: 0_i64,
        n: 0_i64,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        si128: 0_i128,
        v10: 0_u64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i64,
        v11: 0_u32,
        v110: 0_i128,
        v111: 0_i64,
        v112: 0_i64,
        v114: 0_i64,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_u32,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i128,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_u32,
        v35: 0_i32,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_i32,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u32,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_i64,
        v49: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i64,
        v58: 0_u64,
        v59: 0_i128,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i128,
        v65: 0_i8,
        v66: 0_i64,
        v68: 0_u8,
        v69: 0_i64,
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i128,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i64,
        v84: 0_i64,
        v85: false,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v9: 0_i64,
        v92: 0_i32,
        v93: 0_u32,
        v94: 0_u64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6e42f0_part0(&mut l, _pc),
            1 => sub_6e42f0_part1(&mut l, _pc),
            2 => sub_6e42f0_part2(&mut l, _pc),
            3 => sub_6e42f0_part3(&mut l, _pc),
            4 => sub_6e42f0_part4(&mut l, _pc),
            5 => sub_6e42f0_part5(&mut l, _pc),
            6 => sub_6e42f0_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x6e5050 | size=455B | source=crates/kr-app/src/play/uisock.rs:78
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6e5050(mut a1: i64, mut a2: u32, mut a3: i64, mut a4: i64) {
    let mut i: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v16: u64 = 0_u64;
    let mut v17: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i8 = 0_i8;
    let mut v30: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e5220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b3fd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v4 = ((a1.wrapping_add(11_i64)) as u64);
                _pc = if ((v4 as i64) >= 9223372036854775807_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172700(&[0_i64]);
                _pc = 2;
            }
            2 => {
                let _ = ((a1.wrapping_add(11_i64)), ((v4 as i64).wrapping_add(1_i64)));
                _pc = if ((a1.wrapping_add(15_i64)) == 0_i64) { 3 } else { 5 };
            }
            3 => {
                _pc = 41;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v9 = (sub_109d660(&[(a1.wrapping_add(16_i64)), (a1.wrapping_add(17_i64)), (a2 as i64), a4]) as u64);
                v11 = (a1.wrapping_add(12_i64));
                v12 = (a1.wrapping_add(13_i64));
                v13 = (_mm_cvtsi32_si128(&[((v9 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v14 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v13 as i64), (v13 as i64)]), 0_i64]), 68_i64]) as i128);
                i = 0_i64;
                _pc = 6;
            }
            6 => {
                _pc = if true { 7 } else { 16 };
            }
            7 => {
                v16 = ((v12 & (v9 as i64)) as u64);
                v17 = (_mm_loadu_si128(&[(v11.wrapping_add((v16 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v17 as i64), (v14 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 9 } else { 11 };
            }
            8 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 6;
            }
            9 => {
                _pc = 16;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v17 as i64), -1_i64])]) != 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 41;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v9 = ((i.wrapping_add(((v16 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 6;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = if true { 18 } else { 25 };
            }
            18 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v19 = (-48_i64.wrapping_mul((v12 & ((v16 as i64).wrapping_add(0_i64)))));
                _pc = if ((a2 as i64) == (v11.wrapping_add((v19.wrapping_sub(48_i64))))) { 19 } else { 21 };
            }
            19 => {
                _pc = 25;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 12;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 17;
            }
            25 => {
                _pc = if (a4 < 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = sub_16c9a0(&[0_i64, i, v12]);
                _pc = 27;
            }
            27 => {
                v20 = (v19.wrapping_add(v11));
                v21 = (v20.wrapping_sub(40_i64));
                v22 = (v20.wrapping_sub(32_i64));
                _pc = if (a4 == 0_i64) { 28 } else { 43 };
            }
            28 => {
                v24 = 1_i64;
                _pc = 29;
            }
            29 => {
                let _ = ((v30.wrapping_add(1_i64)), a4);
                let _ = ((v30.wrapping_add(2_i64)), v24);
                let _ = ((v30.wrapping_add(3_i64)), a4);
                let _ = ((v30.wrapping_add(0_i64)), 0_i64);
                let _ = sub_b3fd60(&[v27, v21, v22, v30]);
                _pc = if ((v27.wrapping_add(0_i64)) != 2_i64) { 30 } else { 40 };
            }
            30 => {
                _pc = if ((v27.wrapping_add(0_i64)) != 0_i64) { 31 } else { 35 };
            }
            31 => {
                _pc = if (v28 > 0_i64) { 32 } else { 34 };
            }
            32 => {
                v25 = (v29 as i64);
                _pc = 37;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 39;
            }
            35 => {
                _pc = if ((v27.wrapping_add(1_i64)) != 0_i64) { 36 } else { 38 };
            }
            36 => {
                v25 = v28;
                _pc = 37;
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
                v4 = (((a1.wrapping_add(11_i64)).wrapping_sub(1_i64)) as u64);
                _pc = 41;
            }
            41 => {
                let _ = ((a1.wrapping_add(11_i64)), (v4 as i64));
                return;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                v23 = malloc(&[a4]);
                _pc = if (v23 != 0_i64) { 44 } else { 46 };
            }
            44 => {
                v24 = v23;
                let _ = memcpy(&[v23, a3, a4]);
                _pc = 29;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                v26 = (sub_16c973(&[1_i64, a4]) as f64);
                let _ = sub_6e5220(&[(v26 as i64)]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x66e830 | size=488B | source=crates/kr-app/src/play/uisock.rs:84
// attributed_module=kr_app::play::uisock | attr_crate=kr-app | attr_source=crates/kr-app/src/play/uisock.rs:84 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_66e830(mut a1: i64, mut a2: u32, mut a3: i16, mut a4: i64, mut a5: i64) {
    let mut i: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v18: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i8 = 0_i8;
    let mut v34: i64 = 0_i64;
    let mut v35: i16 = 0_i16;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66ea20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b3fd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a1.wrapping_add(11_i64)) != 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 2;
            }
            2 => {
                let _ = ((a1.wrapping_add(11_i64)), -1_i64);
                _pc = if ((a1.wrapping_add(15_i64)) == 0_i64) { 3 } else { 6 };
            }
            3 => {
                v15 = 0_i64;
                _pc = 4;
            }
            4 => {
                let _ = ((a1.wrapping_add(11_i64)), v15);
                return;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v8 = (a2 as i64);
                src = a4;
                v9 = (sub_109d660(&[(a1.wrapping_add(16_i64)), (a1.wrapping_add(17_i64)), (a2 as i64), a4]) as u64);
                v11 = (a1.wrapping_add(12_i64));
                v12 = (a1.wrapping_add(13_i64));
                v13 = (_mm_cvtsi32_si128(&[((v9 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v14 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v13 as i64), (v13 as i64)]), 0_i64]), 68_i64]) as i128);
                v15 = 0_i64;
                i = 0_i64;
                _pc = 7;
            }
            7 => {
                _pc = if true { 8 } else { 17 };
            }
            8 => {
                v17 = ((v12 & (v9 as i64)) as u64);
                v18 = (_mm_loadu_si128(&[(v11.wrapping_add((v17 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v18 as i64), (v14 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 10 } else { 12 };
            }
            9 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 7;
            }
            10 => {
                _pc = 17;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v18 as i64), -1_i64])]) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 4;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v9 = ((i.wrapping_add(((v17 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 7;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = if true { 19 } else { 26 };
            }
            19 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v20 = (-48_i64.wrapping_mul((v12 & ((v17 as i64).wrapping_add(0_i64)))));
                _pc = if (v8 == (v11.wrapping_sub(((48_i64.wrapping_mul((v12 & ((v17 as i64).wrapping_add(0_i64))))).wrapping_sub(48_i64))))) { 20 } else { 22 };
            }
            20 => {
                _pc = 26;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 13;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 18;
            }
            26 => {
                _pc = if ((a3 as i64) == 0_i64) { 27 } else { 29 };
            }
            27 => {
                a5 = -1_i64;
                v21 = v28;
                _pc = 37;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = if (a5 < 0_i64) { 30 } else { 31 };
            }
            30 => {
                let _ = sub_16c9a0(&[0_i64, i, v12]);
                _pc = 31;
            }
            31 => {
                _pc = if (a5 == 0_i64) { 32 } else { 34 };
            }
            32 => {
                v8 = 1_i64;
                _pc = 36;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                v22 = malloc(&[a5]);
                _pc = if (v22 != 0_i64) { 35 } else { 50 };
            }
            35 => {
                v8 = v22;
                let _ = memcpy(&[v22, src, a5]);
                _pc = 36;
            }
            36 => {
                v28 = a5;
                v21 = v30;
                _pc = 37;
            }
            37 => {
                v23 = (v20.wrapping_add(v11));
                let _ = (v21, a5);
                v35 = ((a3 as i64) as i16);
                v36 = v28;
                v37 = v8;
                v38 = v30;
                v34 = 1_i64;
                let _ = sub_b3fd60(&[v31, (v23.wrapping_sub(40_i64)), (v23.wrapping_sub(32_i64)), v34]);
                _pc = if ((v31.wrapping_add(0_i64)) != 2_i64) { 38 } else { 48 };
            }
            38 => {
                _pc = if ((v31.wrapping_add(0_i64)) != 0_i64) { 39 } else { 43 };
            }
            39 => {
                _pc = if (v32 > 0_i64) { 40 } else { 42 };
            }
            40 => {
                v24 = (v33 as i64);
                _pc = 45;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                _pc = 47;
            }
            43 => {
                _pc = if ((v31.wrapping_add(1_i64)) != 0_i64) { 44 } else { 46 };
            }
            44 => {
                v24 = v32;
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
                let _ = ((v23.wrapping_sub(8_i64)), 0_i64);
                v15 = ((a1.wrapping_add(11_i64)).wrapping_add(1_i64));
                _pc = 4;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                let _ = sub_16c973(&[1_i64, a5]);
                let _ = sub_66ea20(&[v26, v27, v25]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x6e5220 | size=813B | source=crates/kr-app/src/play/uisock.rs:92
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6e5220(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut si128: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: u64 = 0_u64;
    let mut v16: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i16 = 0_i16;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v38: i32 = 0_i32;
    let mut v39: u16 = 0_u16;
    let mut v40: i16 = 0_i16;
    let mut v41: i128 = 0_i128;
    let mut v42: i64 = 0_i64;
    let mut v43: u32 = 0_u32;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: u64 = 0_u64;
    let mut v48: u64 = 0_u64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i128 = 0_i128;
    let mut v52: i16 = 0_i16;
    let mut v53: i32 = 0_i32;
    let mut v54: u16 = 0_u16;
    let mut v6: u32 = 0_u32;
    let mut v7: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5d8df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66ea20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b415a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ((v41 as i64), 0_i64);
                let _ = (((v41 as i64).wrapping_add(1_i64)), 8_i64);
                v42 = 0_i64;
                _pc = if ((a2.wrapping_add(11_i64)) != 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 2;
            }
            2 => {
                let _ = ((a2.wrapping_add(11_i64)), -1_i64);
                _pc = if ((a2.wrapping_add(15_i64)) != 0_i64) { 3 } else { 49 };
            }
            3 => {
                v6 = (a3 as u32);
                v7 = (sub_109d660(&[(a2.wrapping_add(16_i64)), (a2.wrapping_add(17_i64)), a3, a4]) as u64);
                v9 = (a2.wrapping_add(12_i64));
                v10 = (a2.wrapping_add(13_i64));
                v11 = (_mm_cvtsi32_si128(&[((v7 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                si128 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v11 as i64), (v11 as i64)]), 0_i64]), 68_i64]) as i128);
                v13 = 0_i64;
                v14 = (0_i64 as f64);
                _pc = 4;
            }
            4 => {
                _pc = if true { 5 } else { 13 };
            }
            5 => {
                v15 = ((v10 & (v7 as i64)) as u64);
                v16 = (_mm_loadu_si128(&[(v9.wrapping_add((v15 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v16 as i64), (si128 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 6 } else { 8 };
            }
            6 => {
                _pc = 13;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v16 as i64), -1_i64])]));
                _pc = if (0_i64 != 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 50;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v7 = ((v13.wrapping_add(((v15 as i64).wrapping_add(16_i64)))) as u64);
                v13 = (v13 as i64).wrapping_add(16_i64);
                _pc = 4;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = if true { 15 } else { 22 };
            }
            15 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v18 = (-48_i64.wrapping_mul((v10 & ((v15 as i64).wrapping_add(0_i64)))));
                _pc = if ((v6 as i64) == (v9.wrapping_add((v18.wrapping_sub(48_i64))))) { 16 } else { 18 };
            }
            16 => {
                _pc = 22;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 0_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 9;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 14;
            }
            22 => {
                v46 = (a2.wrapping_add(12_i64));
                v43 = ((v6 as i64) as u32);
                v45 = a2;
                v44 = a1;
                v19 = (v18.wrapping_add((v9.wrapping_sub(40_i64))));
                v20 = 8_i64;
                v21 = 0_i64;
                v48 = (-9223372036854775807_i64 as u64);
                v47 = (-9223372036854775806_i64 as u64);
                v22 = 0_i64;
                _pc = 23;
            }
            23 => {
                _pc = if (2_i64 != 0_i64) { 24 } else { 48 };
            }
            24 => {
                v28 = v19;
                let _ = sub_b415a0(&[v50, v19, v13, (si128 as i64), (v14 as i64)]);
                v31 = v50;
                _pc = if (v50 != -1_i64) { 25 } else { 46 };
            }
            25 => {
                v13 = v21;
                v32 = ((v52 as i64) as i16);
                v26 = (-9223372036854775808_i64 as u64);
                v25 = 3_i64;
                v23 = ((v48 as i64) as u64);
                _pc = match (v48 as i64) {
                    0_i64 => 27, /* unrecovered variant at 0x6e5220 */
                    _ => 45, /* unrecovered default arm at 0x6e5220 */
                };
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 33;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 32;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                v23 = ((v47 as i64) as u64);
                _pc = 32;
            }
            32 => {
                v24 = (v51 as i64);
                let _ = ((v49.wrapping_add(0_i64)), _mm_loadu_si128(&[(v51 as i64)]));
                v38 = ((v53 as i64) as i32);
                v25 = (v54 as i64);
                v39 = ((v54 as i64) as u16);
                v26 = ((v23 as i64) as u64);
                v40 = ((v52 as i64) as i16);
                _pc = 33;
            }
            33 => {
                v27 = v13;
                _pc = if (v13 == (v41 as i64)) { 34 } else { 35 };
            }
            34 => {
                let _ = sub_18d1d0(&[(v41 as i64), v24, v13, v25, v29, v30]);
                v20 = ((v41 as i64).wrapping_add(1_i64));
                _pc = 35;
            }
            35 => {
                let _ = ((v20.wrapping_add(v22)), (v26 as i64));
                si128 = (_mm_load_si128(&[v49]) as i128);
                let _ = ((v20.wrapping_add((v22.wrapping_add(8_i64)))), (si128 as i64));
                let _ = ((v20.wrapping_add((v22.wrapping_add(24_i64)))), (v40 as i64));
                let _ = ((v20.wrapping_add((v22.wrapping_add(26_i64)))), (v38 as i64));
                let _ = ((v20.wrapping_add((v22.wrapping_add(30_i64)))), (v39 as i64));
                v21 = (v27.wrapping_add(1_i64));
                v42 = v21;
                v22 = (v22 as i64).wrapping_add(32_i64);
                v19 = v28;
                _pc = 23;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                let _ = ((v49.wrapping_add(0_i64)), (v51 as i64));
                v33 = v13;
                _pc = if (v13 == (v41 as i64)) { 38 } else { 39 };
            }
            38 => {
                let _ = sub_18d1d0(&[(v41 as i64), v24, v13, 3_i64, v29, v30]);
                v20 = ((v41 as i64).wrapping_add(1_i64));
                _pc = 39;
            }
            39 => {
                v34 = (32_i64.wrapping_mul(v33));
                let _ = ((v20.wrapping_add(v34)), v31);
                let _ = ((v20.wrapping_add((v34.wrapping_add(8_i64)))), (v49.wrapping_add(0_i64)));
                let _ = ((v20.wrapping_add((v34.wrapping_add(24_i64)))), (v32 as i64));
                let _ = ((v20.wrapping_add((v34.wrapping_add(26_i64)))), (v38 as i64));
                let _ = ((v20.wrapping_add((v34.wrapping_add(30_i64)))), (v39 as i64));
                v42 = (v33.wrapping_add(1_i64));
                v35 = v45;
                _pc = if (0_i64 != -1_i64) { 40 } else { 41 };
            }
            40 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 41;
            }
            41 => {
                let _ = ((v35.wrapping_add(11_i64)), -1_i64);
                let _ = sub_66ea20(&[v49, v46, (v43 as i64)]);
                a1 = v44;
                _pc = if (((v49.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 42 } else { 43 };
            }
            42 => {
                let _ = sub_5d8df0(&[v49]);
                _pc = 43;
            }
            43 => {
                let _ = (0_i64.wrapping_add(11_i64));
                _pc = 52;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = 48;
            }
            47 => {
                _pc = 23;
            }
            48 => {
                let _ = (0_i64.wrapping_add(11_i64));
                a1 = v44;
                _pc = 51;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                let _ = ((a2.wrapping_add(11_i64)), 0_i64);
                _pc = 51;
            }
            51 => {
                _pc = 52;
            }
            52 => {
                let _ = ((a1.wrapping_add(16_i64)), v42);
                let _ = (a1, (v41 as i64));
                return a1;
            }
            53 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x66e4b0 | source=crates/kr-app/src/play/uisock.rs:115 | blocks=69 | chunks=2
#[allow(dead_code)]
struct Locals66E4B0 {
    a1: i128,
    ptr: i64,
    v1: i64,
    v10: i8,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: bool,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i128,
    v22: i128,
    v23: i128,
    v24: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v4: i64,
    v5: i64,
    v6: u64,
    v7: u64,
    v8: i64,
    v9: i32,
}

// split-helper 1/2 | addr=0x66e4b0 | source=crates/kr-app/src/play/uisock.rs:115 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_66e4b0_part0(l: &mut Locals66E4B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v21 = ((l.a1 as i64) as i128);
            l.v22 = (0_i64 as i128);
            l.v23 = ((l.a1 as i64) as i128);
            let _ = sub_5f3650(&[l.ptr, (l.v21 as i64)]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 1 } else { 13 });
        }
        1 => {
            l.v11 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(1_i64)) == 1_i64) { 2 } else { 6 });
        }
        2 => {
            l.v14 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v14.wrapping_sub(2_i64)) < 2_i64) || (l.v14 == 0_i64)) { 3 } else { 5 });
        }
        3 => {
            return Some(11);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v12 = (l.ptr.wrapping_add(1_i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(10);
        }
        6 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)) != 0_i64) || (((l.ptr.wrapping_add(1_i64)).wrapping_add(2_i64)) == 0_i64)) { 7 } else { 9 });
        }
        7 => {
            return Some(11);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v12 = (l.ptr.wrapping_add(1_i64));
            let _ = free(&[((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64))]);
            return Some(10);
        }
        10 => {
            l.v11 = l.v12;
            return Some(11);
        }
        11 => {
            let _ = free(&[l.v11]);
            return None;
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v22 = (l.v26 as i128);
            l.v21 = (l.ptr as i128);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 5_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(38);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v1 = ((l.v21 as i64).wrapping_add(1_i64));
            return Some(if (((l.v21 as i64).wrapping_add(1_i64)) == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(38);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v24 = (l.v22 as i64);
            return Some(20);
        }
        20 => {
            l.v2 = (l.v1.wrapping_add(360_i64));
            l.v20 = l.v1;
            l.v27 = (l.v1.wrapping_add(626_i64));
            l.v3 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v27))));
            l.v4 = -1_i64;
            return Some(21);
        }
        21 => {
            return Some(if (l.v3 == 0_i64) { 22 } else { 28 });
        }
        22 => {
            l.v4 = l.v27;
            return Some(23);
        }
        23 => {
            return Some(if (l.v24 == 0_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(38);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v24 = (l.v24 as i64).wrapping_sub(1_i64) as i64;
            l.v1 = (l.v20.wrapping_add(((8_i64.wrapping_mul(l.v4)).wrapping_add(632_i64))));
            return Some(20);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v5 = (l.v2.wrapping_add(24_i64));
            l.v6 = ((l.v2.wrapping_add(16_i64)) as u64);
            l.v7 = (((l.v6 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v6 as i64) >= 6_i64) { 29 } else { 30 });
        }
        29 => {
            l.v6 = (6_i64 as u64);
            return Some(30);
        }
        30 => {
            l.v8 = ((l.v7 as i64).wrapping_neg());
            l.v9 = (memcmp(&[0_i64, (l.v2.wrapping_add(8_i64)), (l.v6 as i64)]) as i32);
            return Some(if ((l.v9 as i64) != 0_i64) { 31 } else { 32 });
        }
        31 => {
            l.v8 = (l.v9 as i64);
            return Some(32);
        }
        32 => {
            l.v10 = (((if (l.v8 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v4 = (l.v4 as i64).wrapping_add(1_i64) as i64;
            l.v3 = (l.v3 as i64).wrapping_sub(24_i64);
            l.v2 = l.v5;
            return Some(if ((l.v10 as i64) == 1_i64) { 21 } else { 33 });
        }
        33 => {
            return Some(if ((l.v10 as i64) != 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(23);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v13 = (32_i64.wrapping_mul(l.v4));
            return Some(if (((l.v20.wrapping_add(l.v13)) != 2_i64) || ((l.v13.wrapping_add((l.v20.wrapping_add(8_i64)))) != 0_i64)) { 37 } else { 40 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_5946b0(&[(l.v21 as i64)]);
            return None;
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x66e4b0 | source=crates/kr-app/src/play/uisock.rs:115 | blocks=40..69
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_66e4b0_part1(l: &mut Locals66E4B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5d8df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61f790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66e830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66ea20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b3fd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v15 = (l.v13.wrapping_add((l.v20.wrapping_add(16_i64))));
            let _ = sub_5946b0(&[(l.v21 as i64)]);
            return Some(if (__readfsbyte(&[4294965152_i64]) == 1_i64) { 41 } else { 42 });
        }
        41 => {
            l.v16 = (__readfsqword(&[0_i64]).wrapping_sub(2152_i64));
            return Some(45);
        }
        42 => {
            l.v16 = sub_18c440(&[(__readfsqword(&[0_i64]).wrapping_sub(2152_i64))]);
            return Some(if (l.v16 == 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = sub_225610(&[0_i64]);
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v17 = l.v16;
            l.v18 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v18 as i64) != 0_i64) { 46 } else { 47 });
        }
        46 => {
            let _ = BUG(&[]);
            return Some(47);
        }
        47 => {
            let _ = sub_66e830(&[(l.v17.wrapping_add(2_i64)), l.v15, 0_i64, 1_i64, 0_i64]);
            return Some(if ((l.v17.wrapping_add(13_i64)) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(49);
        }
        49 => {
            let _ = ((l.v17.wrapping_add(13_i64)), -1_i64);
            let _ = sub_66ea20(&[l.v29, (l.v17.wrapping_add(14_i64)), l.v15]);
            return Some(if ((((l.v29.wrapping_add(0_i64)) as u32) as i64) == -1_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(66);
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = qmemcpy(&[l.v28, l.v29, 40_i64]);
            return Some(if (((l.v29.wrapping_add(4_i64)) & 1_i64) != 0_i64) { 53 } else { 65 });
        }
        53 => {
            let _ = (WORD4(&[(l.v21 as i64)]), 1001_i64);
            let _ = ((l.v22 as i64), 0_i64);
            let _ = (((l.v22 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v23 as i64), 0_i64);
            let _ = ((l.v21 as i64), 1_i64);
            let _ = sub_b3fd60(&[l.ptr, (l.v28.wrapping_add(0_i64)), (l.v28.wrapping_add(1_i64)), (l.v21 as i64)]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != (0_i64.wrapping_add(2_i64))) { 54 } else { 64 });
        }
        54 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 55 } else { 59 });
        }
        55 => {
            return Some(if ((l.v26.wrapping_add(0_i64)) > 0_i64) { 56 } else { 58 });
        }
        56 => {
            l.v19 = (l.v26.wrapping_add(1_i64));
            return Some(61);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(63);
        }
        59 => {
            return Some(if ((l.ptr.wrapping_add(1_i64)) != 0_i64) { 60 } else { 62 });
        }
        60 => {
            l.v19 = l.v26;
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
            let _ = ((((l.v28.wrapping_add(4_i64)) as u8) as i64), 0_i64);
            return Some(65);
        }
        65 => {
            let _ = sub_5d8df0(&[l.v28]);
            return Some(66);
        }
        66 => {
            let _ = (0_i64.wrapping_add(13_i64));
            l.v18 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v18 as i64) != 0_i64) { 67 } else { 68 });
        }
        67 => {
            let _ = sub_61f790(&[l.v17]);
            return Some(68);
        }
        68 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x66e4b0 | size=889B | source=crates/kr-app/src/play/uisock.rs:115
// attributed_module=kr_app::play::uisock | attr_crate=kr-app | attr_source=crates/kr-app/src/play/uisock.rs:115 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_66e4b0(mut a1: i128) {
    let mut l = Locals66E4B0 {
        a1,
        ptr: 0_i64,
        v1: 0_i64,
        v10: 0_i8,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: false,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0_i128,
        v23: 0_i128,
        v24: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_u64,
        v7: 0_u64,
        v8: 0_i64,
        v9: 0_i32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_66e4b0_part0(&mut l, _pc),
            1 => sub_66e4b0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x6e5550 | size=254B | source=crates/kr-app/src/play/uisock.rs:115
// attributed_module=kr_app::play::uisock | attr_crate=kr-app | attr_source=crates/kr-app/src/play/uisock.rs:115 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6e5550(mut a1: i64, mut a2: u32) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i16 = 0_i16;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5d8df0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66ea20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b3fd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a1.wrapping_add(88_i64)) != 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1726d0(&[0_i64]);
                _pc = 2;
            }
            2 => {
                let _ = ((a1.wrapping_add(88_i64)), -1_i64);
                result = sub_66ea20(&[v14, (a1.wrapping_add(96_i64)), (a2 as i64)]);
                _pc = if ((((v14.wrapping_add(0_i64)) as u32) as i64) != -1_i64) { 3 } else { 20 };
            }
            3 => {
                let _ = qmemcpy(&[v5, v14, 0_i64]);
                _pc = if (((v14.wrapping_add(4_i64)) & 1_i64) == 0_i64) { 4 } else { 7 };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                result = sub_5d8df0(&[v5]);
                _pc = 21;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v10 = (1001_i64 as i16);
                v11 = 0_i64;
                v12 = 1_i64;
                v13 = 0_i64;
                v9 = 1_i64;
                let _ = sub_b3fd60(&[v6, v5, (v5.wrapping_add(8_i64)), v9]);
                _pc = if ((v6.wrapping_add(0_i64)) != 2_i64) { 8 } else { 18 };
            }
            8 => {
                _pc = if ((v6.wrapping_add(0_i64)) != 0_i64) { 9 } else { 13 };
            }
            9 => {
                _pc = if (v7 > 0_i64) { 10 } else { 12 };
            }
            10 => {
                v4 = (v8 as i64);
                _pc = 15;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 17;
            }
            13 => {
                _pc = if ((v6.wrapping_add(1_i64)) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                v4 = v7;
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = ((v5.wrapping_add(32_i64)), 0_i64);
                _pc = 5;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(88_i64))]); 0_i64 });
                return result;
            }
            22 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6e5650 | size=242B | source=crates/kr-app/src/play/uisock.rs:123
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6e5650(mut a1: i64, mut a2: u32, mut a3: i64, mut a4: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v14: u64 = 0_u64;
    let mut v15: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v4 = ((a1.wrapping_add(11_i64)) as u64);
                _pc = if ((v4 as i64) >= 9223372036854775807_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172700(&[0_i64]);
                _pc = 2;
            }
            2 => {
                let _ = ((a1.wrapping_add(11_i64)), ((v4 as i64).wrapping_add(1_i64)));
                _pc = if ((a1.wrapping_add(15_i64)) != 0_i64) { 3 } else { 24 };
            }
            3 => {
                v7 = (sub_109d660(&[(a1.wrapping_add(16_i64)), (a1.wrapping_add(17_i64)), (a2 as i64), a4]) as u64);
                let _ = (0_i64, ((v7 as i64).wrapping_shr((57_i64 as u32))));
                v9 = (a1.wrapping_add(12_i64));
                v10 = (a1.wrapping_add(13_i64));
                v11 = (_mm_cvtsi32_si128(&[((v7 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v12 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v11 as i64), (v11 as i64)]), 0_i64]), 68_i64]) as i128);
                i = 0_i64;
                _pc = 4;
            }
            4 => {
                _pc = if true { 5 } else { 14 };
            }
            5 => {
                v14 = ((v10 & (v7 as i64)) as u64);
                v15 = (_mm_loadu_si128(&[(v9.wrapping_add((v14 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v15 as i64), (v12 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 7 } else { 9 };
            }
            6 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 4;
            }
            7 => {
                _pc = 14;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v15 as i64), -1_i64])]));
                _pc = if (0_i64 != 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 25;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v7 = ((i.wrapping_add(((v14 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 4;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if true { 16 } else { 23 };
            }
            16 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v18 = ((v10 & ((v14 as i64).wrapping_add(0_i64))).wrapping_neg());
                v17 = (48_i64.wrapping_mul(v18));
                v18 = (((((v18 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
                _pc = if ((a2 as i64) == (v9.wrapping_add((v17.wrapping_sub(48_i64))))) { 17 } else { 19 };
            }
            17 => {
                _pc = 23;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 0_i64) { 20 } else { 22 };
            }
            20 => {
                _pc = 10;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 15;
            }
            23 => {
                _pc = 26;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v18 = (((((v18 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
                _pc = 26;
            }
            26 => {
                let _ = ((a1.wrapping_add(11_i64)), (v4 as i64));
                return v18;
            }
            27 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
