// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/deeplink.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=376 | chunks=10
#[allow(dead_code)]
struct Locals8DD180 {
    a1: i64,
    a2: i64,
    a3: i64,
    dest: i64,
    n: i64,
    na: i64,
    ptr: i64,
    si128: i128,
    v10: i64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i64,
    v104: bool,
    v105: i64,
    v106: i128,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: u64,
    v110: i64,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i128,
    v115: i128,
    v116: i128,
    v117: i128,
    v118: i128,
    v119: i128,
    v12: i64,
    v120: i128,
    v121: i128,
    v122: i128,
    v123: i128,
    v124: i128,
    v125: bool,
    v126: u64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: u64,
    v131: u64,
    v132: i32,
    v133: i64,
    v134: u64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: u64,
    v140: i64,
    v143: i64,
    v144: i64,
    v146: i64,
    v148: u64,
    v149: i64,
    v15: i32,
    v150: i128,
    v151: i64,
    v153: u64,
    v155: i64,
    v156: i64,
    v157: i16,
    v158: i16,
    v159: i64,
    v16: i32,
    v160: i64,
    v161: i64,
    v163: u64,
    v164: i128,
    v165: u64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i32,
    v18: u8,
    v19: u32,
    v20: u32,
    v21: u32,
    v22: i64,
    v23: i128,
    v25: i128,
    v26: i128,
    v27: i64,
    v28: u64,
    v29: i64,
    v3: u64,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: i128,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: f64,
    v39: f64,
    v4: i64,
    v40: f64,
    v41: i64,
    v42: i8,
    v43: i64,
    v44: f64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: u64,
    v57: u64,
    v58: i32,
    v59: i32,
    v60: i32,
    v61: u32,
    v62: u32,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: bool,
    v73: i64,
    v74: i64,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: u64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: u32,
    v91: i32,
    v92: i32,
    v93: i32,
    v94: u8,
    v95: bool,
    v96: bool,
    v97: u64,
    v98: i64,
    v99: i64,
}

// split-helper 1/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part0(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8dcf10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v4 = l.a1;
            l.v5 = l.a3;
            return Some(if (l.a3 == -1_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = sub_8dcf10(&[l.a1, 0_i64, 18_i64]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v7 = (l.a3.wrapping_add(1_i64));
            l.v8 = (l.a3.wrapping_add(2_i64));
            l.v143 = (l.a2.wrapping_add(536_i64));
            l.v160 = l.a2;
            l.n = (l.a2.wrapping_add(544_i64));
            l.v10 = sub_a05910(&[l.v7, l.v8]);
            return Some(if (((l.v9 as i64).wrapping_sub(513_i64)) < -512_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(365);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v11 = ((l.v9 as i64) as u64);
            l.v12 = (l.v10.wrapping_add((l.v9 as i64)));
            l.v13 = l.v10;
            return Some(7);
        }
        7 => {
            l.v14 = (l.v13 as u64);
            return Some(if (((l.v14 as i64) & 128_i64) != 0_i64) { 8 } else { 24 });
        }
        8 => {
            l.v15 = (((l.v14 as i64) & 31_i64) as i32);
            l.v16 = (((l.v13.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v14 as i64) <= 223_i64) { 9 } else { 13 });
        }
        9 => {
            l.v13 = (l.v13 as i64).wrapping_add(2_i64);
            l.v19 = (((l.v16 as i64) | ((l.v15 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            l.v14 = ((l.v19 as i64) as u64);
            return Some(if ((l.v19 as i64) < 33_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(365);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(23);
        }
        13 => {
            l.v17 = ((((l.v16 as i64).wrapping_shl((6_i64 as u32))) | ((l.v13.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v14 as i64) < 240_i64) { 14 } else { 18 });
        }
        14 => {
            l.v13 = (l.v13 as i64).wrapping_add(3_i64);
            l.v20 = ((((l.v15 as i64).wrapping_shl((12_i64 as u32))) | (l.v17 as i64)) as u32);
            l.v14 = ((l.v20 as i64) as u64);
            return Some(if ((l.v20 as i64) < 33_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(365);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(22);
        }
        18 => {
            l.v18 = ((l.v13.wrapping_add(3_i64)) as u8);
            l.v13 = (l.v13 as i64).wrapping_add(4_i64);
            l.v14 = (((((l.v15 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v17 as i64).wrapping_shl((6_i64 as u32))) | ((l.v18 as i64) & 63_i64))) as u64);
            return Some(if ((l.v14 as i64) < 33_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(365);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(28);
        }
        24 => {
            l.v13 = (l.v13 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v14 as i64) < 33_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(365);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(if (((l.v14 as i64).wrapping_sub(127_i64)) < 33_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(365);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if ((l.v14 as i64) >= 133_i64) { 32 } else { 51 });
        }
        32 => {
            l.v21 = (((l.v14 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v14 as i64).wrapping_shr((8_i64 as u32))) > 31_i64) { 33 } else { 40 });
        }
        33 => {
            return Some(if ((l.v21 as i64) == 32_i64) { 34 } else { 35 });
        }
        34 => {
            l.v14 = ((0_i64.wrapping_add((l.v14 as i64))) as u64);
            l.v14 = ((((((l.v14 as i64) >> 8) << 8) | ((((l.v14 as i64).wrapping_shr((1_i64 as u32))) as u8) as i64))) as u64);
            return Some(39);
        }
        35 => {
            return Some(if ((l.v21 as i64) != 48_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(7);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v14 = ((((((l.v14 as i64) >> 8) << 8) | (((if ((l.v14 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(39);
        }
        39 => {
            return Some(47);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part1(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 41 } else { 45 });
        }
        41 => {
            return Some(if ((l.v21 as i64) != 22_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(7);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v14 = ((((((l.v14 as i64) >> 8) << 8) | (((if ((l.v14 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(46);
        }
        45 => {
            l.v14 = ((0_i64.wrapping_add((l.v14 as i64))) as u64);
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if (((l.v14 as i64) & 1_i64) != 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(365);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if (l.v13 != l.v12) { 7 } else { 52 });
        }
        52 => {
            l.v149 = l.v4;
            l.v159 = l.v7;
            l.v22 = 0_i64;
            let _ = (((l.v23 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v169.wrapping_add(0_i64)), _mm_unpacklo_epi64(&[0_i64, 0_i64]));
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v25 = (_mm_load_si128(&[0_i64]) as i128);
            l.v26 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if true { 55 } else { 69 });
        }
        55 => {
            l.v27 = (0_i64.wrapping_add(l.v22));
            l.v28 = ((0_i64.wrapping_add(l.v22)) as u64);
            return Some(if ((l.v28 as i64) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(73);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(if ((l.v11 as i64) > (l.v28 as i64)) { 59 } else { 61 });
        }
        59 => {
            return Some(69);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if ((l.v11 as i64) == (l.v28 as i64)) { 62 } else { 64 });
        }
        62 => {
            return Some(73);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v161 = -1_i64;
            l.v22 = (l.v22 as i64).wrapping_add(16_i64);
            return Some(if (l.v22 == 32_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(160);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(54);
        }
        69 => {
            return Some(if ((l.v10.wrapping_add((l.v28 as i64))) < -64_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(65);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v14 = (((l.v11 as i64).wrapping_sub((l.v28 as i64))) as u64);
            return Some(if (((l.v11 as i64) == (l.v28 as i64)) || ((l.v10.wrapping_add((l.v28 as i64))) != 58_i64)) { 74 } else { 76 });
        }
        74 => {
            return Some(65);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v146 = (l.v10.wrapping_add((l.v28 as i64)));
            let _ = ((l.dest.wrapping_add(0_i64)), ((l.v11 as i64).wrapping_sub((l.v28 as i64))));
            return Some(if ((l.v28 as i64) == 0_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(95);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(if ((l.v11 as i64) <= (l.v28 as i64)) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part2(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_601920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78e160 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(350);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if ((l.v28 as i64) > 15_i64) { 83 } else { 94 });
        }
        83 => {
            l.v14 = (((l.v28 as i64).wrapping_shr((4_i64 as u32))) as u64);
            l.v29 = 0_i64;
            return Some(84);
        }
        84 => {
            l.v30 = (_mm_loadu_si128(&[(l.v10.wrapping_add(l.v29))]) as i128);
            l.v31 = (_mm_add_epi8(&[(l.v30 as i64), (l.si128 as i64)]) as i128);
            l.v32 = (_mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v31 as i64), (l.v25 as i64)]), (l.v31 as i64)]), (l.v26 as i64)]), (l.v30 as i64)]) as i128);
            l.v23 = (_mm_loadu_si128(&[(l.v27.wrapping_add(l.v29))]) as i128);
            l.v33 = (_mm_add_epi8(&[(l.v23 as i64), (l.si128 as i64)]) as i128);
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v33 as i64), (l.v25 as i64)]), (l.v33 as i64)]), (l.v26 as i64)]), (l.v23 as i64)]), (l.v32 as i64)])]) != 65535_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(65);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v29 = (l.v29 as i64).wrapping_add(16_i64);
            l.v14 = (l.v14 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v14 as i64) != 0_i64) { 84 } else { 88 });
        }
        88 => {
            return Some(if (((l.v28 as i64) & 15_i64) != 0_i64) { 89 } else { 93 });
        }
        89 => {
            l.v34 = (_mm_loadu_si128(&[(l.v10.wrapping_add(((l.v28 as i64).wrapping_sub(16_i64))))]) as i128);
            l.v35 = (_mm_add_epi8(&[(l.v34 as i64), (l.si128 as i64)]) as i128);
            l.v36 = (_mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v35 as i64), (l.v25 as i64)]), (l.v35 as i64)]), (l.v26 as i64)]), (l.v34 as i64)]) as i128);
            l.v23 = (_mm_loadu_si128(&[(l.v27.wrapping_add(((l.v28 as i64).wrapping_sub(16_i64))))]) as i128);
            l.v37 = (_mm_add_epi8(&[(l.v23 as i64), (l.si128 as i64)]) as i128);
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v37 as i64), (l.v25 as i64)]), (l.v37 as i64)]), (l.v26 as i64)]), (l.v23 as i64)]), (l.v36 as i64)])]) != 65535_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(65);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(102);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v41 = 0_i64;
            return Some(96);
        }
        96 => {
            return Some(if ((l.v28 as i64) != l.v41) { 97 } else { 101 });
        }
        97 => {
            l.v42 = (((l.v10.wrapping_add(l.v41)) | (32_i64.wrapping_mul((if (((l.v10.wrapping_add(l.v41)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) as i8);
            l.v14 = ((l.v27.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v42 as i64) != ((l.v14 as i64) | (32_i64.wrapping_mul((if (((l.v14 as i64).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 98 } else { 100 });
        }
        98 => {
            return Some(65);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(96);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v150 = (_mm_load_si128(&[l.v169]) as i128);
            l.v151 = l.v146;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v161, 0_i64, (l.v150 as i64)]);
            l.v26 = (_mm_load_si128(&[0_i64]) as i128);
            l.v25 = (_mm_load_si128(&[0_i64]) as i128);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v3 = (l.v161 as u64);
            return Some(if (l.v161 != -1_i64) { 103 } else { 158 });
        }
        103 => {
            l.v80 = l.ptr;
            l.v81 = ((l.v163 as i64) as u64);
            let _ = sub_78e160(&[(l.v150 as i64), l.ptr, (l.v163 as i64), (l.v23 as i64), (l.v38 as i64), (l.v39 as i64), (l.v40 as i64), (l.si128 as i64), (l.v25 as i64), (l.v26 as i64)]);
            l.v82 = ((l.v150 as i64).wrapping_add(0_i64));
            return Some(if (((l.v150 as i64).wrapping_add(0_i64)) == -1_i64) { 104 } else { 105 });
        }
        104 => {
            l.v146 = 2_i64;
            l.v104 = ((if ((l.v3 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(154);
        }
        105 => {
            l.v144 = ((l.v150 as i64).wrapping_add(1_i64));
            let _ = sub_601920(&[(l.v150 as i64), ((l.v150 as i64).wrapping_add(1_i64)), l.v151]);
            l.na = ((l.v150 as i64).wrapping_add(1_i64));
            l.v83 = l.v151;
            return Some(if (l.v151 != 0_i64) { 106 } else { 139 });
        }
        106 => {
            l.v84 = (48_i64.wrapping_mul(l.v151));
            l.v85 = ((l.v150 as i64).wrapping_add(1_i64));
            return Some(107);
        }
        107 => {
            return Some(if (((l.v85.wrapping_add(16_i64)) != 4_i64) || ((l.v85.wrapping_add(8_i64)) != 1701667175_i64)) { 108 } else { 112 });
        }
        108 => {
            l.v85 = (l.v85 as i64).wrapping_add(48_i64);
            l.v84 = (l.v84 as i64).wrapping_sub(48_i64);
            return Some(if (l.v84 == 0_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(140);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(107);
        }
        112 => {
            l.v86 = (l.v85.wrapping_add(40_i64));
            return Some(if ((l.v86.wrapping_sub(1_i64)) <= 63_i64) { 113 } else { 138 });
        }
        113 => {
            l.v87 = (l.v85.wrapping_add(32_i64));
            l.v88 = (l.v87.wrapping_add(l.v86));
            l.v89 = 1125899906850819_i64;
            return Some(114);
        }
        114 => {
            return Some(if true { 115 } else { 137 });
        }
        115 => {
            l.v90 = (l.v87 as u32);
            return Some(if (((l.v90 as i64) & 128_i64) != 0_i64) { 116 } else { 123 });
        }
        116 => {
            l.v91 = (((l.v90 as i64) & 31_i64) as i32);
            l.v92 = (((l.v87.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v90 as i64) <= 223_i64) { 117 } else { 118 });
        }
        117 => {
            l.v87 = (l.v87 as i64).wrapping_add(2_i64);
            l.v90 = (((l.v92 as i64) | ((l.v91 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(122);
        }
        118 => {
            l.v93 = ((((l.v92 as i64).wrapping_shl((6_i64 as u32))) | ((l.v87.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v90 as i64) < 240_i64) { 119 } else { 120 });
        }
        119 => {
            l.v87 = (l.v87 as i64).wrapping_add(3_i64);
            l.v90 = ((((l.v91 as i64).wrapping_shl((12_i64 as u32))) | (l.v93 as i64)) as u32);
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part3(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v94 = ((l.v87.wrapping_add(3_i64)) as u8);
            l.v87 = (l.v87 as i64).wrapping_add(4_i64);
            l.v90 = (((((l.v91 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v93 as i64).wrapping_shl((6_i64 as u32))) | ((l.v94 as i64) & 63_i64))) as u32);
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(124);
        }
        123 => {
            l.v87 = (l.v87 as i64).wrapping_add(1_i64) as i64;
            return Some(124);
        }
        124 => {
            l.v95 = ((if (((l.v90 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v90 as i64) >= 65_i64) { 125 } else { 126 });
        }
        125 => {
            l.v95 = ((if ((l.v90 as i64) < 91_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(126);
        }
        126 => {
            l.v96 = ((if ((l.v90 as i64) < 123_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v90 as i64) < 97_i64) { 127 } else { 128 });
        }
        127 => {
            l.v96 = ((l.v95 as i64) != 0_i64);
            return Some(128);
        }
        128 => {
            return Some(if (!((l.v96 as i64) != 0_i64)) { 129 } else { 133 });
        }
        129 => {
            l.v97 = (((l.v90 as i64).wrapping_sub(45_i64)) as u64);
            return Some(if (((l.v97 as i64) > 50_i64) || (!(_bittest64(&[l.v89, (l.v97 as i64)]) != 0_i64))) { 130 } else { 132 });
        }
        130 => {
            return Some(137);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(if (l.v87 == l.v88) { 134 } else { 136 });
        }
        134 => {
            l.v146 = 0_i64;
            let _ = ((l.dest.wrapping_add(0_i64)), (l.v3 as i64));
            let _ = ((l.dest.wrapping_add(1_i64)), l.v80);
            l.v148 = ((l.v81 as i64) as u64);
            l.v80 = l.v144;
            return Some(144);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(114);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v146 = 2_i64;
            return Some(if ((l.v3 as i64) != 0_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = free(&[l.v80]);
            return Some(142);
        }
        142 => {
            l.v80 = l.v144;
            return Some(if (l.v83 != 0_i64) { 143 } else { 151 });
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v98 = (l.na.wrapping_add(4_i64));
            return Some(145);
        }
        145 => {
            return Some(if ((l.v98.wrapping_sub(4_i64)) != 0_i64) { 146 } else { 147 });
        }
        146 => {
            let _ = free(&[(l.v98.wrapping_sub(3_i64))]);
            return Some(147);
        }
        147 => {
            return Some(if ((l.v98.wrapping_sub(1_i64)) != 0_i64) { 148 } else { 149 });
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v98 = (l.v98 as i64).wrapping_add(6_i64);
            l.v83 = (l.v83 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v83 != 0_i64) { 145 } else { 150 });
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(if (((l.v150 as i64).wrapping_add(0_i64)) != 0_i64) { 152 } else { 153 });
        }
        152 => {
            let _ = free(&[l.na]);
            return Some(153);
        }
        153 => {
            l.v104 = ((if (l.v82 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(154);
        }
        154 => {
            l.v7 = l.v159;
            l.v4 = l.v149;
            return Some(if (!((l.v104 as i64) != 0_i64)) { 155 } else { 156 });
        }
        155 => {
            let _ = free(&[l.v80]);
            return Some(156);
        }
        156 => {
            return Some(353);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v22 = (l.v22 as i64).wrapping_add(16_i64);
            return Some(if (l.v22 != 32_i64) { 53 } else { 159 });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part4(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af1a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v11 as i64) >= 8_i64) { 161 } else { 330 });
        }
        161 => {
            return Some(if (bcmp(&[0_i64, l.v10, 8_i64]) != 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(332);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v50 = (l.v10.wrapping_add(8_i64));
            l.v49 = (((l.v11 as i64).wrapping_sub(8_i64)) as u64);
            return Some(165);
        }
        165 => {
            l.v54 = (0_i64 as u64);
            l.v55 = l.v50;
            l.v4 = l.v149;
            l.v56 = (l.n as u64);
            return Some(166);
        }
        166 => {
            return Some(if (l.v55 != (l.v50.wrapping_add((l.v49 as i64)))) { 167 } else { 192 });
        }
        167 => {
            l.v57 = ((l.v54 as i64) as u64);
            l.v43 = l.v55;
            return Some(if ((l.v43 & 128_i64) == 0_i64) { 168 } else { 172 });
        }
        168 => {
            l.v14 = ((l.v55.wrapping_add(1_i64)) as u64);
            return Some(if (l.v43 == 35_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(193);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(188);
        }
        172 => {
            l.v58 = ((l.v43 & 31_i64) as i32);
            l.v59 = (((l.v55.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if (l.v43 <= 223_i64) { 173 } else { 177 });
        }
        173 => {
            l.v14 = ((l.v55.wrapping_add(2_i64)) as u64);
            l.v61 = (((l.v59 as i64) | ((l.v58 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            l.v43 = (l.v61 as i64);
            return Some(if ((l.v61 as i64) == 35_i64) { 174 } else { 176 });
        }
        174 => {
            return Some(193);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(187);
        }
        177 => {
            l.v60 = ((((l.v59 as i64).wrapping_shl((6_i64 as u32))) | ((l.v55.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if (l.v43 < 240_i64) { 178 } else { 182 });
        }
        178 => {
            l.v14 = ((l.v55.wrapping_add(3_i64)) as u64);
            l.v62 = ((((l.v58 as i64).wrapping_shl((12_i64 as u32))) | (l.v60 as i64)) as u32);
            l.v43 = (l.v62 as i64);
            return Some(if ((l.v62 as i64) == 35_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(193);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(186);
        }
        182 => {
            l.v14 = ((l.v55.wrapping_add(4_i64)) as u64);
            l.v43 = (((l.v43 & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v60 as i64).wrapping_shl((6_i64 as u32))) | ((l.v55.wrapping_add(3_i64)) & 63_i64)));
            return Some(if (l.v43 == 35_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(193);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v54 = (((l.v14 as i64).wrapping_add(((l.v57 as i64).wrapping_sub(l.v55)))) as u64);
            l.v43 = (l.v43 & 4294967279_i64);
            l.v55 = (l.v14 as i64);
            return Some(if (l.v43 == 47_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(193);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(166);
        }
        192 => {
            l.v57 = ((l.v49 as i64) as u64);
            return Some(193);
        }
        193 => {
            return Some(if ((l.v57 as i64) == 0_i64) { 194 } else { 200 });
        }
        194 => {
            l.v71 = (0_i64.wrapping_add(1_i64));
            l.v72 = ((if (l.n < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.n == 0_i64) { 195 } else { 198 });
        }
        195 => {
            return Some(196);
        }
        196 => {
            let _ = sub_7af1a0(&[(l.v150 as i64), l.v50, (l.v49 as i64)]);
            return Some(317);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(243);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part5(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if ((l.v49 as i64) <= (l.v57 as i64)) { 201 } else { 205 });
        }
        201 => {
            return Some(if ((l.v49 as i64) != (l.v57 as i64)) { 202 } else { 204 });
        }
        202 => {
            return Some(203);
        }
        203 => {
            let _ = sub_1726a0(&[l.v50, (l.v49 as i64), 0_i64, (l.v57 as i64), 0_i64, (l.v44 as i64)]);
            return Some(204);
        }
        204 => {
            return Some(209);
        }
        205 => {
            return Some(if ((l.v50.wrapping_add((l.v57 as i64))) < -64_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(203);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(if (((l.v57 as i64) & -9223372036854775808_i64) != 0_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(211);
        }
        211 => {
            let _ = sub_16c9a0(&[(l.v56 as i64), (l.v14 as i64), l.v43]);
            return Some(212);
        }
        212 => {
            l.v49 = ((l.v49 as i64).wrapping_sub((l.v57 as i64)) as u64);
            l.v99 = sub_308640(&[(l.v57 as i64), 1_i64]);
            return Some(if (l.v99 == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(295);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v71 = l.v99;
            l.v100 = (_mm_load_si128(&[0_i64]) as i128);
            l.v101 = (_mm_load_si128(&[0_i64]) as i128);
            l.v102 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if ((l.v57 as i64) < 8_i64) { 216 } else { 218 });
        }
        216 => {
            l.v103 = 0_i64;
            return Some(227);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(if ((l.v57 as i64) >= 32_i64) { 219 } else { 325 });
        }
        219 => {
            l.v103 = ((l.v57 as i64) & 9223372036854775776_i64);
            l.v43 = 0_i64;
            return Some(220);
        }
        220 => {
            l.v116 = (_mm_loadu_si128(&[(l.v50.wrapping_add(l.v43))]) as i128);
            l.v117 = (_mm_loadu_si128(&[(l.v50.wrapping_add((l.v43.wrapping_add(16_i64))))]) as i128);
            l.v118 = (_mm_add_epi8(&[(l.v116 as i64), (l.v100 as i64)]) as i128);
            l.v119 = (_mm_add_epi8(&[(l.v117 as i64), (l.v100 as i64)]) as i128);
            let _ = ((l.v71.wrapping_add(l.v43)), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v118 as i64), (l.v101 as i64)]), (l.v118 as i64)]), (l.v102 as i64)]), (l.v116 as i64)]));
            let _ = ((l.v71.wrapping_add((l.v43.wrapping_add(16_i64)))), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v119 as i64), (l.v101 as i64)]), (l.v119 as i64)]), (l.v102 as i64)]), (l.v117 as i64)]));
            l.v43 = (l.v43 as i64).wrapping_add(32_i64);
            return Some(if (l.v103 != l.v43) { 220 } else { 221 });
        }
        221 => {
            return Some(if ((l.v57 as i64) == l.v103) { 222 } else { 224 });
        }
        222 => {
            return Some(230);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(if (((l.v57 as i64) & 24_i64) == 0_i64) { 225 } else { 324 });
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v132 = ((l.v50.wrapping_add(l.v103)) as i32);
            l.v43 = ((l.v132 as i64).wrapping_sub(65_i64));
            l.v43 = (((((l.v43 as i64) >> 8) << 8) | ((((l.v132 as i64) | (32_i64.wrapping_mul((if (((l.v132 as i64).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) as u8) as i64)));
            let _ = ((l.v71.wrapping_add(0_i64)), l.v43);
            return Some(228);
        }
        228 => {
            return Some(if ((l.v57 as i64) != l.v103) { 226 } else { 229 });
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v50 = (l.v50 as i64).wrapping_add((l.v57 as i64));
            return Some(match (l.v57 as i64) {
                0_i64 => 232, /* unrecovered variant at 0x8dd180 */
                _ => 238, /* unrecovered default arm at 0x8dd180 */
            });
        }
        231 => {
            return Some(232);
        }
        232 => {
            l.v133 = 0_i64;
            l.v134 = (10_i64 as u64);
            return Some(297);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v133 = 0_i64;
            l.v134 = (14_i64 as u64);
            return Some(297);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v133 = 0_i64;
            l.v134 = (15_i64 as u64);
            return Some(297);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v56 = (l.n as u64);
            l.v72 = ((if (l.n < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.n == 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part6(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(196);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(if ((l.v72 as i64) != 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(211);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.n = l.v71;
            l.v3 = ((l.v56 as i64) as u64);
            l.v73 = sub_308640(&[(l.v56 as i64), 1_i64]);
            return Some(if (l.v73 != 0_i64) { 247 } else { 294 });
        }
        247 => {
            l.v4 = l.v73;
            l.v74 = l.v143;
            l.v75 = (_mm_load_si128(&[0_i64]) as i128);
            l.v76 = (_mm_load_si128(&[0_i64]) as i128);
            l.v77 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if ((l.v3 as i64) < 8_i64) { 248 } else { 250 });
        }
        248 => {
            l.v78 = 0_i64;
            l.v79 = l.n;
            return Some(259);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v79 = l.n;
            return Some(if ((l.v3 as i64) >= 32_i64) { 251 } else { 289 });
        }
        251 => {
            l.v78 = ((l.v3 as i64) & 9223372036854775776_i64);
            l.v105 = 0_i64;
            return Some(252);
        }
        252 => {
            l.v106 = (_mm_loadu_si128(&[(l.v143.wrapping_add(l.v105))]) as i128);
            l.v107 = (_mm_loadu_si128(&[(l.v143.wrapping_add((l.v105.wrapping_add(16_i64))))]) as i128);
            l.v108 = (_mm_add_epi8(&[(l.v106 as i64), (l.v75 as i64)]) as i128);
            l.v109 = (_mm_add_epi8(&[(l.v107 as i64), (l.v75 as i64)]) as i128);
            let _ = ((l.v4.wrapping_add(l.v105)), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v108 as i64), (l.v76 as i64)]), (l.v108 as i64)]), (l.v77 as i64)]), (l.v106 as i64)]));
            let _ = ((l.v4.wrapping_add((l.v105.wrapping_add(16_i64)))), _mm_or_si128(&[_mm_and_si128(&[_mm_cmpeq_epi8(&[_mm_min_epu8(&[(l.v109 as i64), (l.v76 as i64)]), (l.v109 as i64)]), (l.v77 as i64)]), (l.v107 as i64)]));
            l.v105 = (l.v105 as i64).wrapping_add(32_i64);
            return Some(if (l.v78 != l.v105) { 252 } else { 253 });
        }
        253 => {
            return Some(if ((l.v3 as i64) == l.v78) { 254 } else { 256 });
        }
        254 => {
            return Some(262);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(if (((l.v3 as i64) & 24_i64) == 0_i64) { 257 } else { 288 });
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = ((l.v4.wrapping_add(l.v78)), ((l.v74.wrapping_add(l.v78)) | (32_i64.wrapping_mul((if (((l.v74.wrapping_add(l.v78)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))));
            l.v78 = (l.v78 as i64).wrapping_add(1_i64) as i64;
            return Some(260);
        }
        260 => {
            return Some(if ((l.v3 as i64) != l.v78) { 258 } else { 261 });
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v125 = ((if (((l.v57 as i64) == (l.v3 as i64)) && (bcmp(&[l.v79, l.v4, (l.v3 as i64)]) == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = free(&[l.v4]);
            let _ = (0_i64, 0_i64);
            l.v126 = (0_i64 as u64);
            return Some(263);
        }
        263 => {
            l.v127 = (l.v50.wrapping_add((l.v126 as i64)));
            return Some(if (((l.v49 as i64).wrapping_sub((l.v126 as i64))) > 15_i64) { 264 } else { 268 });
        }
        264 => {
            return Some(if ((sub_352c50(&[63_i64, l.v127, ((l.v49 as i64).wrapping_sub((l.v126 as i64)))]) & 1_i64) == 0_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(282);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(278);
        }
        268 => {
            l.v128 = 1_i64;
            return Some(if ((l.v49 as i64) == (l.v126 as i64)) { 269 } else { 271 });
        }
        269 => {
            return Some(283);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v129 = 0_i64;
            return Some(272);
        }
        272 => {
            return Some(if ((l.v127.wrapping_add(l.v129)) != 63_i64) { 273 } else { 277 });
        }
        273 => {
            return Some(if (((l.v49 as i64).wrapping_sub((l.v126 as i64))) == 0_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(283);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(272);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v130 = ((l.v129.wrapping_add(((l.v126 as i64).wrapping_add(1_i64)))) as u64);
            l.v131 = (((l.v126 as i64).wrapping_add(l.v129)) as u64);
            return Some(if (((l.v131 as i64) < (l.v49 as i64)) && ((l.v50.wrapping_add((l.v131 as i64))) == 63_i64)) { 279 } else { 281 });
        }
        279 => {
            let _ = (0_i64, ((l.v49 as i64).wrapping_sub((l.v130 as i64))));
            l.v128 = (l.v50.wrapping_add((l.v130 as i64)));
            l.v49 = ((l.v131 as i64) as u64);
            return Some(283);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part7(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_601610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_601920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_656200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af1a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v126 = ((l.v130 as i64) as u64);
            return Some(if ((l.v49 as i64) >= (l.v130 as i64)) { 263 } else { 282 });
        }
        282 => {
            l.v128 = 1_i64;
            return Some(283);
        }
        283 => {
            l.v104 = ((if (l.v125 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v4 = l.v149;
            l.v71 = l.n;
            return Some(if ((l.v104 as i64) != 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(317);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(302);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(290);
        }
        289 => {
            l.v78 = 0_i64;
            return Some(290);
        }
        290 => {
            l.v110 = l.v78;
            l.v78 = ((l.v3 as i64) & 9223372036854775800_i64);
            l.v111 = (_mm_load_si128(&[0_i64]) as i128);
            l.v112 = (_mm_load_si128(&[0_i64]) as i128);
            l.v113 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(291);
        }
        291 => {
            l.v114 = (_mm_loadl_epi64(&[(l.v143.wrapping_add(l.v110))]) as i128);
            l.v115 = (_mm_add_epi8(&[(l.v114 as i64), (l.v111 as i64)]) as i128);
            let _ = ((l.v4.wrapping_add(l.v110)), (_mm_or_si128(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_max_epu8(&[(l.v115 as i64), (l.v112 as i64)]), (l.v115 as i64)]), (l.v113 as i64)]), (l.v114 as i64)]).wrapping_add(0_i64)));
            l.v110 = (l.v110 as i64).wrapping_add(8_i64);
            return Some(if (l.v78 != l.v110) { 291 } else { 292 });
        }
        292 => {
            return Some(260);
        }
        293 => {
            return Some(294);
        }
        294 => {
            let _ = sub_16c973(&[1_i64, (l.v3 as i64)]);
            return Some(295);
        }
        295 => {
            let _ = sub_16c973(&[(0_i64.wrapping_add(1_i64)), (l.v57 as i64)]);
            return Some(259);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(if (bcmp(&[l.v71, l.v133, (l.v134 as i64)]) == 0_i64) { 298 } else { 322 });
        }
        298 => {
            let _ = sub_7af1a0(&[(l.v150 as i64), l.v50, (l.v49 as i64)]);
            return Some(if (((l.v150 as i64).wrapping_add(0_i64)) != 0_i64) { 299 } else { 300 });
        }
        299 => {
            l.v49 = (((l.v150 as i64).wrapping_add(1_i64)) as u64);
            l.v128 = l.v151;
            let _ = (0_i64, 0_i64);
            l.v50 = ((l.v150 as i64).wrapping_add(0_i64));
            return Some(301);
        }
        300 => {
            l.v128 = 1_i64;
            let _ = (0_i64, 0_i64);
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(if (((l.v49 as i64) == 0_i64) || (((l.v49 as i64) == 1_i64) && (l.v50 == 47_i64))) { 303 } else { 316 });
        }
        303 => {
            let _ = (((l.v150 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v150 as i64).wrapping_add(1_i64)), 0_i64);
            l.v151 = l.v128;
            let _ = (0_i64, 0_i64);
            l.v153 = (0_i64 as u64);
            let _ = (0_i64, 0_i64);
            l.v155 = 150323855395_i64;
            l.v156 = (((((l.v156 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v157 = (1_i64 as i16);
            l.v135 = sub_7af330(&[(l.v150 as i64), l.v127]);
            return Some(if (l.v135 == 0_i64) { 304 } else { 305 });
        }
        304 => {
            l.v136 = 0_i64;
            return Some(305);
        }
        305 => {
            l.v137 = 1_i64;
            return Some(if (l.v135 != 0_i64) { 306 } else { 307 });
        }
        306 => {
            l.v137 = l.v135;
            return Some(307);
        }
        307 => {
            let _ = sub_601920(&[(l.v150 as i64), l.v137, l.v136]);
            l.v138 = sub_601610(&[((l.v150 as i64).wrapping_add(1_i64)), l.v151]);
            l.v140 = sub_7af570(&[l.v138, l.v139]);
            return Some(if (l.v140 != 0_i64) { 308 } else { 309 });
        }
        308 => {
            let _ = sub_7af6a0(&[l.v146, l.v140]);
            return Some(310);
        }
        309 => {
            l.v146 = 2_i64;
            return Some(310);
        }
        310 => {
            let _ = sub_656200(&[(l.v150 as i64)]);
            l.v104 = ((if ((l.v57 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v7 = l.v159;
            return Some(if ((l.v104 as i64) != 0_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(353);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            let _ = free(&[l.v71]);
            return Some(353);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v146 = 2_i64;
            l.v104 = ((if ((l.v57 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v7 = l.v159;
            return Some(if ((l.v104 as i64) != 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(353);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part8(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_epu8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4fa770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_829500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(314);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(239);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(326);
        }
        325 => {
            l.v103 = 0_i64;
            return Some(326);
        }
        326 => {
            l.v43 = l.v103;
            l.v103 = ((l.v57 as i64) & 9223372036854775800_i64);
            l.v120 = (_mm_load_si128(&[0_i64]) as i128);
            l.v121 = (_mm_load_si128(&[0_i64]) as i128);
            l.v122 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(327);
        }
        327 => {
            l.v123 = (_mm_loadl_epi64(&[(l.v50.wrapping_add(l.v43))]) as i128);
            l.v124 = (_mm_add_epi8(&[(l.v123 as i64), (l.v120 as i64)]) as i128);
            let _ = ((l.v71.wrapping_add(l.v43)), (_mm_or_si128(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_max_epu8(&[(l.v124 as i64), (l.v121 as i64)]), (l.v124 as i64)]), (l.v122 as i64)]), (l.v123 as i64)]).wrapping_add(0_i64)));
            l.v43 = (l.v43 as i64).wrapping_add(8_i64);
            return Some(if (l.v103 != l.v43) { 327 } else { 328 });
        }
        328 => {
            return Some(228);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(if ((l.v11 as i64) == 7_i64) { 331 } else { 336 });
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(if (bcmp(&[0_i64, l.v10, 7_i64]) == 0_i64) { 333 } else { 335 });
        }
        333 => {
            l.v49 = (((l.v11 as i64).wrapping_sub(7_i64)) as u64);
            l.v50 = (l.v10.wrapping_add(7_i64));
            return Some(165);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v151 = (l.v11 as i64);
            let _ = (0_i64, l.v10);
            l.v153 = ((l.v11 as i64) as u64);
            let _ = (0_i64, 0_i64);
            l.v155 = (l.v11 as i64);
            l.v156 = 249108103226_i64;
            l.v157 = ((((((l.v157 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i16);
            l.v158 = (1_i64 as i16);
            l.v150 = (0_i64 as i128);
            l.v45 = sub_7af330(&[((l.v150 as i64).wrapping_add(1_i64)), (l.v14 as i64)]);
            return Some(if (((l.v150 as i64).wrapping_add(0_i64)) == 0_i64) { 337 } else { 339 });
        }
        337 => {
            return Some(347);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if (((l.v150 as i64).wrapping_add(0_i64)) == 1_i64) { 340 } else { 344 });
        }
        340 => {
            return Some(if (((((((l.v158 as i64) as u64) >> 8) as u8) as i64) != 0_i64) || ({ let _ = ({ l.v22 = (l.v151.wrapping_sub(((l.v150 as i64).wrapping_add(1_i64)))); (l.v22 as i64) }); (((l.v158 as i64) | (if (l.v151 != ((l.v150 as i64).wrapping_add(1_i64))) { 1_i64 } else { 0_i64 })) != 1_i64) })) { 341 } else { 342 });
        }
        341 => {
            l.v48 = 0_i64;
            return Some(343);
        }
        342 => {
            l.v48 = (0_i64.wrapping_add(((l.v150 as i64).wrapping_add(1_i64))));
            return Some(343);
        }
        343 => {
            return Some(345);
        }
        344 => {
            let _ = ((((l.v150 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v51 = l.v45;
            l.v52 = l.v46;
            l.v48 = sub_7af330(&[((l.v150 as i64).wrapping_add(1_i64)), l.v47]);
            l.v45 = l.v51;
            l.v22 = l.v53;
            l.v46 = l.v52;
            return Some(345);
        }
        345 => {
            return Some(if ((l.v45 == 0_i64) || ((l.v48 == 0_i64) || ((l.v46 == 0_i64) || (({ let _ = ({ l.v146 = l.v45; (l.v146 as i64) }); ({ let _ = ({ let _ = (l.dest.wrapping_add(0_i64)); (l.v45.wrapping_add(l.v46)) }); (sub_7af720(&[l.v146]) != 0_i64) }) }) || ((l.v22 == 0_i64) || ({ let _ = ({ l.v146 = l.v48; (l.v146 as i64) }); ({ let _ = ({ let _ = (l.dest.wrapping_add(0_i64)); (l.v48.wrapping_add(l.v22)) }); (sub_7af7e0(&[l.v146]) != 0_i64) }) })))))) { 346 } else { 348 });
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v146 = 2_i64;
            return Some(352);
        }
        348 => {
            let _ = sub_4fa770(&[l.v146, (l.v11 as i64), 1_i64, 1_i64]);
            l.v69 = (l.dest.wrapping_add(0_i64));
            return Some(if (l.v146 == 1_i64) { 349 } else { 351 });
        }
        349 => {
            let _ = ((l.v23 as i64), sub_16c973(&[(l.dest.wrapping_add(0_i64)), (l.dest.wrapping_add(1_i64))]));
            return Some(350);
        }
        350 => {
            let _ = sub_1726a0(&[l.v10, (l.v11 as i64), 0_i64, (l.v28 as i64), 0_i64, (l.v23 as i64)]);
            return Some(351);
        }
        351 => {
            l.v70 = (l.dest.wrapping_add(1_i64));
            let _ = memcpy(&[(l.dest.wrapping_add(1_i64)), l.v10, (l.v11 as i64)]);
            l.v146 = 1_i64;
            let _ = ((l.dest.wrapping_add(0_i64)), l.v69);
            let _ = ((l.dest.wrapping_add(1_i64)), l.v70);
            l.v148 = ((l.v11 as i64) as u64);
            return Some(352);
        }
        352 => {
            l.v7 = l.v159;
            l.v4 = l.v149;
            return Some(353);
        }
        353 => {
            return Some(if (l.v146 != 0_i64) { 354 } else { 368 });
        }
        354 => {
            return Some(if (l.v146 != 2_i64) { 355 } else { 364 });
        }
        355 => {
            l.v165 = ((l.v148 as i64) as u64);
            l.v164 = (_mm_loadu_si128(&[l.dest]) as i128);
            let _ = (((l.v150 as i64).wrapping_add(0_i64)), (l.v160.wrapping_add(504_i64)));
            let _ = (((l.v150 as i64).wrapping_add(1_i64)), 0_i64);
            l.v151 = (l.v160.wrapping_add(528_i64));
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v161, 0_i64, (l.v150 as i64)]);
            let _ = (((l.v150 as i64).wrapping_add(0_i64)), l.v161);
            let _ = (((l.v150 as i64).wrapping_add(1_i64)), 0_i64);
            l.v151 = (l.v164 as i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v166, 0_i64, (l.v150 as i64)]);
            return Some(if (l.v161 != 0_i64) { 356 } else { 357 });
        }
        356 => {
            let _ = free(&[l.ptr]);
            return Some(357);
        }
        357 => {
            l.v63 = l.v167;
            l.v64 = l.v166;
            let _ = sub_829500(&[l.v149, l.v160, l.v167, l.v168]);
            return Some(if (l.v64 != 0_i64) { 358 } else { 359 });
        }
        358 => {
            let _ = free(&[l.v63]);
            return Some(359);
        }
        359 => {
            return Some(if (((l.v164 as i64).wrapping_add(0_i64)) != 0_i64) { 360 } else { 362 });
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x8dd180 | source=crates/kr-app/src/deeplink.rs:20 | blocks=360..376
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8dd180_part9(l: &mut Locals8DD180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_826fb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8dcf10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v65 = ((l.v164 as i64).wrapping_add(1_i64));
            return Some(370);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(372);
        }
        363 => {
            return Some(364);
        }
        364 => {
            return Some(365);
        }
        365 => {
            let _ = sub_8dcf10(&[l.v4, 0_i64, 14_i64]);
            return Some(if (l.v5 != 0_i64) { 366 } else { 367 });
        }
        366 => {
            let _ = free(&[l.v7]);
            return Some(367);
        }
        367 => {
            return Some(375);
        }
        368 => {
            l.v66 = l.v4;
            l.v67 = (l.dest.wrapping_add(1_i64));
            l.v68 = (l.dest.wrapping_add(0_i64));
            let _ = sub_826fb0(&[l.v66, l.v160, (l.dest.wrapping_add(1_i64)), (l.v148 as i64)]);
            return Some(if (l.v68 != 0_i64) { 369 } else { 371 });
        }
        369 => {
            l.v65 = l.v67;
            return Some(370);
        }
        370 => {
            let _ = free(&[l.v65]);
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(if (l.v5 != 0_i64) { 373 } else { 374 });
        }
        373 => {
            let _ = free(&[l.v7]);
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8dd180 | size=4285B | source=crates/kr-app/src/deeplink.rs:20
// attributed_module=kr_app::deeplink | attr_crate=kr-app | attr_source=crates/kr-app/src/deeplink.rs:20 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8dd180(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut l = Locals8DD180 {
        a1,
        a2,
        a3,
        dest: 0_i64,
        n: 0_i64,
        na: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i64,
        v104: false,
        v105: 0_i64,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i128,
        v125: false,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_u64,
        v132: 0_i32,
        v133: 0_i64,
        v134: 0_u64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_u64,
        v140: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v146: 0_i64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_i32,
        v150: 0_i128,
        v151: 0_i64,
        v153: 0_u64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i16,
        v158: 0_i16,
        v159: 0_i64,
        v16: 0_i32,
        v160: 0_i64,
        v161: 0_i64,
        v163: 0_u64,
        v164: 0_i128,
        v165: 0_u64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i32,
        v18: 0_u8,
        v19: 0_u32,
        v20: 0_u32,
        v21: 0_u32,
        v22: 0_i64,
        v23: 0_i128,
        v25: 0_i128,
        v26: 0_i128,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0.0_f64,
        v39: 0.0_f64,
        v4: 0_i64,
        v40: 0.0_f64,
        v41: 0_i64,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0.0_f64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_u64,
        v58: 0_i32,
        v59: 0_i32,
        v60: 0_i32,
        v61: 0_u32,
        v62: 0_u32,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: false,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_u32,
        v91: 0_i32,
        v92: 0_i32,
        v93: 0_i32,
        v94: 0_u8,
        v95: false,
        v96: false,
        v97: 0_u64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8dd180_part0(&mut l, _pc),
            1 => sub_8dd180_part1(&mut l, _pc),
            2 => sub_8dd180_part2(&mut l, _pc),
            3 => sub_8dd180_part3(&mut l, _pc),
            4 => sub_8dd180_part4(&mut l, _pc),
            5 => sub_8dd180_part5(&mut l, _pc),
            6 => sub_8dd180_part6(&mut l, _pc),
            7 => sub_8dd180_part7(&mut l, _pc),
            8 => sub_8dd180_part8(&mut l, _pc),
            9 => sub_8dd180_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x78e6e0 | size=764B | source=crates/kr-app/src/deeplink.rs:46
// attributed_module=kr_app::deeplink | attr_crate=kr-app | attr_source=crates/kr-app/src/deeplink.rs:46 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_78e6e0(mut a1: i64, mut a2: u64) -> i64 {
    let mut v4: i64 = 0_i64;
    let mut v5: f64 = 0.0_f64;
    let mut v6: i8 = 0_i8;
    let mut v7: i8 = 0_i8;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v4 = malloc(&[12_i64]);
                _pc = if (v4 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                v5 = (sub_16c973(&[1_i64, 12_i64]) as f64);
                _pc = 9;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v4, ("krunker-beta".as_ptr() as i64), 12_i64]);
                _pc = if ((a2 as i64) < 14_i64) { 4 } else { 7 };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                a1 = (((((a1 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
                _pc = 47;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v6 = ((a1.wrapping_add(12_i64)) as i8);
                _pc = if ((v6 as i64) <= -65_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = sub_1726a0(&[a1, (a2 as i64), 0_i64, 12_i64, 0_i64, (v5 as i64)]);
                _pc = 10;
            }
            10 => {
                _pc = if ((a1 | (32_i64.wrapping_mul((if ((a1.wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != (v4 | (32_i64.wrapping_mul((if ((v4.wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 11 } else { 13 };
            }
            11 => {
                _pc = 5;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if (((a1.wrapping_add(1_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(1_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(1_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(1_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 14 } else { 16 };
            }
            14 => {
                _pc = 5;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if (((a1.wrapping_add(2_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(2_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(2_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(2_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 17 } else { 19 };
            }
            17 => {
                _pc = 5;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if (((a1.wrapping_add(3_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(3_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(3_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(3_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 20 } else { 22 };
            }
            20 => {
                _pc = 5;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = if (((a1.wrapping_add(4_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(4_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(4_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(4_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 23 } else { 25 };
            }
            23 => {
                _pc = 5;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = if (((a1.wrapping_add(5_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(5_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(5_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(5_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 26 } else { 28 };
            }
            26 => {
                _pc = 5;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = if (((a1.wrapping_add(6_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(6_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(6_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(6_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 29 } else { 31 };
            }
            29 => {
                _pc = 5;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = if (((a1.wrapping_add(7_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(7_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(7_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(7_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 32 } else { 34 };
            }
            32 => {
                _pc = 5;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = if (((a1.wrapping_add(8_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(8_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(8_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(8_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 35 } else { 37 };
            }
            35 => {
                _pc = 5;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = if (((a1.wrapping_add(9_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(9_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(9_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(9_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 38 } else { 40 };
            }
            38 => {
                _pc = 5;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = if (((a1.wrapping_add(10_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(10_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) != ((v4.wrapping_add(10_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(10_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) { 41 } else { 43 };
            }
            41 => {
                _pc = 5;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                v7 = (((a1.wrapping_add(11_i64)) | (32_i64.wrapping_mul((if (((a1.wrapping_add(11_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 })))) as i8);
                a1 = (((((a1 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
                _pc = if ((((v7 as i64) ^ ((v4.wrapping_add(11_i64)) | (32_i64.wrapping_mul((if (((v4.wrapping_add(11_i64)).wrapping_sub(65_i64)) < 26_i64) { 1_i64 } else { 0_i64 }))))) | ((v6 as i64) ^ 58_i64)) != 0_i64) { 44 } else { 46 };
            }
            44 => {
                _pc = 5;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                let _ = free(&[v4]);
                return a1;
            }
            48 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
