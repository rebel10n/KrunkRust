// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/backend.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=425 | chunks=11
#[allow(dead_code)]
struct Locals789440 {
    a1: i64,
    a2: u64,
    a3: u64,
    memptr: i64,
    n: u64,
    ptr: i64,
    src: i64,
    v10: i32,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i128,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i32,
    v115: u64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v121: i64,
    v122: i64,
    v123: i128,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: u64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i8,
    v133: i64,
    v134: u64,
    v135: i64,
    v136: i8,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i32,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i128,
    v147: u64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i128,
    v162: u64,
    v163: i64,
    v164: i64,
    v165: i128,
    v166: i64,
    v17: u128,
    v18: i64,
    v19: i64,
    v20: u64,
    v21: i128,
    v22: i128,
    v23: i128,
    v24: i128,
    v25: i64,
    v26: i64,
    v27: i32,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i128,
    v37: i64,
    v38: i8,
    v39: u64,
    v4: u64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i32,
    v49: u32,
    v5: i64,
    v50: u64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: i32,
    v55: bool,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: u64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i128,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part0(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_182f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1831930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18465d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v160 = l.a1;
            l.v8 = sub_18308d0(&[1_i64]);
            l.v9 = l.v8;
            l.v141 = ((l.v10 as i64) as i32);
            l.v154 = 0_i64;
            l.v155 = 0_i64;
            l.v156 = 0_i64;
            return Some(if ((l.a3 as i64) != 0_i64) { 1 } else { 367 });
        }
        1 => {
            l.v152 = l.v8;
            l.v125 = ((l.a2 as i64).wrapping_add((24_i64.wrapping_mul((l.a3 as i64)))));
            l.v139 = 8_i64;
            l.v11 = (0_i64 as u64);
            l.v3 = 0_i64;
            l.v9 = 0_i64;
            l.a3 = ((l.a2 as i64) as u64);
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 325 });
        }
        3 => {
            l.v4 = ((l.v11 as i64) as u64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((posix_memalign(&[l.memptr, 128_i64, 512_i64]) != 0_i64) || ({ let _ = ({ l.v15 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)); (l.v15 as i64) }); (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) })) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_16c986(&[128_i64, 512_i64]);
            return Some(5);
        }
        5 => {
            let _ = ((((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_add(256_i64)), 0_i64);
            let _ = ((l.v15.wrapping_add(260_i64)), 0_i64);
            let _ = ((l.v15.wrapping_add(264_i64)), 0_i64);
            let _ = (l.v15, 0_i64);
            let _ = ((l.v15.wrapping_add(128_i64)), 0_i64);
            let _ = ((l.v15.wrapping_add(272_i64)), 8_i64);
            let _ = ((l.v15.wrapping_add(280_i64)), 0_i64);
            let _ = ((l.v15.wrapping_add(296_i64)), 8_i64);
            let _ = ((l.v15.wrapping_add(304_i64)), 0_i64);
            let _ = ((l.v15.wrapping_add(312_i64)), 1_i64);
            let _ = ((l.v15.wrapping_add(384_i64)), 1_i64);
            let _ = ((l.v15.wrapping_add(392_i64)), 1_i64);
            let _ = ((l.v15.wrapping_add(400_i64)), 0_i64);
            l.v133 = (l.a3 as i64);
            l.v134 = ((l.a3 as i64) as u64);
            return Some(if (l.v133 == -1_i64) { 6 } else { 7 });
        }
        6 => {
            l.v138 = -1_i64;
            return Some(14);
        }
        7 => {
            l.v127 = ((l.v4 as i64) as u64);
            l.v4 = (0_i64 as u64);
            l.v3 = ({ let _ = (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [0_i64]); 0_i64 }), [((l.a3 as i64).wrapping_add(16_i64))]); 0_i64 });
            return Some(if (l.v3 != 0_i64) { 8 } else { 12 });
        }
        8 => {
            l.a3 = (((l.a3 as i64).wrapping_add(8_i64)) as u64);
            l.v16 = l.v3;
            return Some(if (l.v16 == 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(409);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v144 = l.v16;
            let _ = memcpy(&[l.v16, (l.a3 as i64), l.v3]);
            l.v140 = l.v3;
            l.v138 = l.v3;
            l.a3 = ((l.v134 as i64) as u64);
            return Some(13);
        }
        12 => {
            l.v144 = 1_i64;
            l.v140 = 0_i64;
            l.v138 = 0_i64;
            return Some(13);
        }
        13 => {
            l.v3 = 0_i64;
            l.v4 = ((l.v127 as i64) as u64);
            return Some(14);
        }
        14 => {
            l.v143 = l.v5;
            let _ = ((l.v17 as i64), malloc(&[8_i64]));
            return Some(if ((l.v17 as i64) == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(407);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = ((l.v17 as i64), 7305524082847347307_i64);
            let _ = ((l.v130.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(2_i64)), 8_i64);
            let _ = ((l.v130.wrapping_add(3_i64)), (l.v17 as i64));
            l.v131 = 8_i64;
            l.v132 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 18 } else { 20 });
        }
        18 => {
            l.v20 = ((0_i64.wrapping_sub(1_i64)) as u64);
            return Some(35);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = strcpy(&[(l.memptr.wrapping_add(0_i64)), ("RUST_MIN_STACK".as_ptr() as i64)]);
            l.v21 = (_mm_loadl_epi64(&[l.memptr]) as i128);
            l.v22 = (_mm_xor_si128(&[_mm_cmpeq_epi8(&[_mm_unpacklo_epi8(&[(l.v21 as i64), (l.v21 as i64)]), 0_i64]), -1_i64]) as i128);
            l.v23 = (_mm_loadl_epi64(&[((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64))]) as i128);
            l.v24 = (_mm_slli_epi16(&[_mm_unpackhi_epi64(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_shuffle_epi32(&[_mm_unpacklo_epi8(&[(l.v23 as i64), (l.v23 as i64)]), 68_i64]), 0_i64]), _mm_shuffle_epi32(&[(l.v22 as i64), 68_i64])]), (l.v22 as i64)]), 15_i64]) as i128);
            return Some(if ((_mm_movemask_epi8(&[_mm_packs_epi16(&[(l.v24 as i64), (l.v24 as i64)])]) != 255_i64) || (((l.memptr.wrapping_add(0_i64)).wrapping_add(13_i64)) == 0_i64)) { 21 } else { 26 });
        }
        21 => {
            l.v26 = 0_i64;
            return Some(22);
        }
        22 => {
            return Some(if ((((l.v26 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v26 & 3_i64) != 0_i64)) { 23 } else { 24 });
        }
        23 => {
            let _ = ((l.v26.wrapping_add(-1_i64)).wrapping_add(7_i64));
            return Some(24);
        }
        24 => {
            l.v20 = (2097152_i64 as u64);
            return Some(34);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_182f320(&[l.ptr, l.memptr]);
            l.v25 = (l.ptr.wrapping_add(0_i64));
            l.v26 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -2_i64) { 27 } else { 29 });
        }
        27 => {
            l.a3 = ((l.v134 as i64) as u64);
            return Some(22);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(325);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v20 = (2097152_i64 as u64);
            return Some(33);
        }
        33 => {
            l.a3 = ((l.v134 as i64) as u64);
            return Some(34);
        }
        34 => {
            let _ = (0_i64, ((l.v20 as i64).wrapping_add(1_i64)));
            return Some(35);
        }
        35 => {
            l.v28 = 0_i64;
            return Some(36);
        }
        36 => {
            return Some(if (l.v28 == -1_i64) { 37 } else { 38 });
        }
        37 => {
            let _ = sub_224dc0(&[l.v18, l.v19, ((l.v17 as i64).wrapping_add(1_i64)), ((l.a3 as i64).wrapping_add(24_i64))]);
            return Some(38);
        }
        38 => {
            l.v18 = (l.v28.wrapping_add(1_i64));
            l.v29 = l.v28;
            l.v28 = _InterlockedCompareExchange64(&[0_i64, (l.v28.wrapping_add(1_i64)), l.v28]);
            return Some(if (l.v29 != l.v28) { 36 } else { 39 });
        }
        39 => {
            l.v145 = ((l.a3 as i64).wrapping_add(24_i64));
            l.v127 = (l.v9 as u64);
            l.v30 = ((l.v4 as i64) as u64);
            l.v31 = sub_1831930(&[l.v18, (l.v130.wrapping_add(2_i64))]);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v31);
            let _ = sub_18465d0(&[(l.v165 as i64), l.memptr]);
            l.v32 = malloc(&[48_i64]);
            return Some(if (l.v32 == 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part1(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pthread_detach = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1832060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(41);
        }
        41 => {
            l.v33 = l.v32;
            let _ = (l.v32, 1_i64);
            let _ = ((l.v32.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v32.wrapping_add(1_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v32]) <= 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(48);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v34 = malloc(&[80_i64]);
            return Some(if (l.v34 == 0_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_16c986(&[8_i64, 80_i64]);
            return Some(46);
        }
        46 => {
            l.v35 = l.v34;
            let _ = (l.v34, 1_i64);
            let _ = ((l.v34.wrapping_add(1_i64)), l.v15);
            let _ = ((l.v34.wrapping_add(2_i64)), l.v138);
            let _ = ((l.v34.wrapping_add(3_i64)), l.v144);
            let _ = ((l.v34.wrapping_add(4_i64)), l.v140);
            l.v36 = (_mm_loadu_si128(&[l.v166]) as i128);
            let _ = ((l.v34.wrapping_add(40_i64)), _mm_loadu_si128(&[(l.v165 as i64)]));
            let _ = ((l.v34.wrapping_add(56_i64)), (l.v36 as i64));
            let _ = ((l.v34.wrapping_add(9_i64)), l.v33);
            return Some(if (_InterlockedIncrement64(&[l.v31]) <= 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = BUG(&[]);
            return Some(49);
        }
        49 => {
            l.v37 = malloc(&[24_i64]);
            return Some(if (l.v37 == 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(51);
        }
        51 => {
            let _ = (l.v37, l.v31);
            let _ = ((l.v37.wrapping_add(1_i64)), l.v35);
            let _ = ((l.v37.wrapping_add(2_i64)), 0_i64);
            l.v38 = (sub_1832060(&[(l.v20 as i64), l.v37]) as i8);
            l.v40 = ((l.v39 as i64) as u64);
            return Some(if (((l.v38 as i64) & 1_i64) != 0_i64) { 52 } else { 59 });
        }
        52 => {
            l.v3 = 0_i64;
            return Some(if (_InterlockedDecrement64(&[l.v33]) == 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_1c801d0(&[l.v33]);
            return Some(54);
        }
        54 => {
            return Some(if (_InterlockedDecrement64(&[l.v31]) == 0_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_182f2d0(&[l.v31]);
            return Some(56);
        }
        56 => {
            return Some(if (((((l.v40 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v40 as i64) & 3_i64) != 0_i64)) { 57 } else { 58 });
        }
        57 => {
            let _ = ((l.v40 as i64).wrapping_sub(1_i64));
            return Some(58);
        }
        58 => {
            return Some(64);
        }
        59 => {
            let _ = pthread_detach(&[(l.v39 as i64)]);
            l.v3 = 0_i64;
            return Some(if (_InterlockedDecrement64(&[l.v31]) == 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = sub_182f2d0(&[l.v31]);
            return Some(61);
        }
        61 => {
            return Some(if (_InterlockedDecrement64(&[l.v33]) == 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = sub_1c801d0(&[l.v33]);
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if (l.v133 == -1_i64) { 65 } else { 66 });
        }
        65 => {
            l.v12 = -1_i64;
            l.v4 = ((l.v30 as i64) as u64);
            l.v9 = (l.v127 as i64);
            l.v5 = l.v143;
            return Some(73);
        }
        66 => {
            l.v5 = ((l.v134 as i64).wrapping_add(16_i64));
            l.v4 = ((l.v30 as i64) as u64);
            return Some(if (l.v5 != 0_i64) { 67 } else { 71 });
        }
        67 => {
            l.a3 = (((l.v134 as i64).wrapping_add(8_i64)) as u64);
            l.v41 = malloc(&[((l.v134 as i64).wrapping_add(16_i64))]);
            l.v9 = (l.v127 as i64);
            return Some(if (l.v41 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(408);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.src = l.v41;
            let _ = memcpy(&[l.v41, (l.a3 as i64), l.v5]);
            l.v12 = l.v5;
            return Some(72);
        }
        71 => {
            l.src = (0_i64.wrapping_add(1_i64));
            l.v5 = 0_i64;
            l.v12 = 0_i64;
            l.v9 = (l.v127 as i64);
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if (l.v9 == l.v154) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_18d350(&[l.v154]);
            l.v139 = l.v155;
            return Some(75);
        }
        75 => {
            l.v13 = (5_i64.wrapping_mul(l.v9));
            l.v14 = l.v139;
            let _ = ((l.v139.wrapping_add((8_i64.wrapping_mul(l.v13)))), l.v12);
            let _ = ((l.v14.wrapping_add(((8_i64.wrapping_mul(l.v13)).wrapping_add(8_i64)))), l.src);
            let _ = ((l.v14.wrapping_add(((8_i64.wrapping_mul(l.v13)).wrapping_add(16_i64)))), l.v5);
            let _ = ((l.v14.wrapping_add(((8_i64.wrapping_mul(l.v13)).wrapping_add(24_i64)))), 1_i64);
            let _ = ((l.v14.wrapping_add(((8_i64.wrapping_mul(l.v13)).wrapping_add(32_i64)))), l.v15);
            l.v156 = 0_i64;
            l.v11 = (((l.v4 as i64).wrapping_add(40_i64)) as u64);
            l.a3 = (l.v145 as u64);
            return Some(if (l.v145 == l.v125) { 76 } else { 324 });
        }
        76 => {
            l.v159 = l.v154;
            l.v148 = 0_i64;
            l.v149 = 0_i64;
            l.v150 = 0_i64;
            l.v139 = (l.v155.wrapping_add((5_i64.wrapping_mul(l.v9))));
            l.v3 = (l.v155.wrapping_add(9_i64));
            l.v143 = 0_i64;
            l.v5 = 0_i64;
            l.a3 = (l.memptr as u64);
            l.v140 = 0_i64;
            l.v158 = l.v155;
            l.v46 = l.v155;
            l.v9 = l.v152;
            return Some(77);
        }
        77 => {
            return Some(if true { 78 } else { 315 });
        }
        78 => {
            l.v47 = (l.v46.wrapping_add(3_i64));
            return Some(if (l.v47 == -1_i64) { 79 } else { 90 });
        }
        79 => {
            return Some(if (l.v139 != (l.v46.wrapping_add(5_i64))) { 80 } else { 85 });
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part2(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78b3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.a3 = (({ let _d = 40_i64; if _d == 0 { 0_i64 } else { (l.v4 as i64).wrapping_div(_d) } }) as u64);
            return Some(81);
        }
        81 => {
            return Some(if ((l.v3.wrapping_sub(4_i64)) > 0_i64) { 82 } else { 83 });
        }
        82 => {
            let _ = free(&[(l.v3.wrapping_sub(3_i64))]);
            return Some(83);
        }
        83 => {
            let _ = sub_78b3f0(&[(l.v3.wrapping_sub(1_i64)), l.v3]);
            l.v3 = (l.v3 as i64).wrapping_add(5_i64);
            l.a3 = (l.a3 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.a3 as i64) != 0_i64) { 81 } else { 84 });
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(if (l.v159 != 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = free(&[l.v158]);
            return Some(88);
        }
        88 => {
            return Some(368);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v144 = (l.v46.wrapping_add(5_i64));
            l.v127 = ((l.v4 as i64) as u64);
            l.v134 = (l.v46 as u64);
            l.v145 = (l.v46.wrapping_add(1_i64));
            l.v4 = ((l.v46.wrapping_add(2_i64)) as u64);
            l.v133 = (l.v46.wrapping_add(4_i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), sub_18308d0(&[1_i64]));
            let _ = ((((l.ptr.wrapping_add(1_i64)) as u32) as i64), (l.v48 as i64));
            let _ = ((l.v130.wrapping_add(0_i64)), l.v9);
            let _ = ((((l.v130.wrapping_add(1_i64)) as u32) as i64), (l.v141 as i64));
            let _ = sub_18307c0(&[l.memptr, l.ptr, l.v130]);
            l.v49 = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)) as u32);
            return Some(if (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 91 } else { 92 });
        }
        91 => {
            l.v49 = (0_i64 as u32);
            return Some(92);
        }
        92 => {
            l.v50 = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            return Some(if (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 93 } else { 94 });
        }
        93 => {
            l.v50 = (0_i64 as u64);
            return Some(94);
        }
        94 => {
            l.a3 = (4294967295_i64 as u64);
            return Some(if ((l.v50 as i64) <= 1_i64) { 95 } else { 102 });
        }
        95 => {
            return Some(if ((l.v49 as i64) >= 800000001_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(315);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v50 = (((l.v50 as i64) ^ 1_i64) as u64);
            l.a3 = ((800000000_i64.wrapping_sub((l.v49 as i64))) as u64);
            return Some(if ((l.a3 as i64) >= 1000000000_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(322);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v138 = l.v47;
            l.v51 = (0_i64 as u64);
            return Some(if ((l.a3 as i64) != -1_i64) { 104 } else { 105 });
        }
        104 => {
            l.v51 = ((l.v50 as i64) as u64);
            return Some(105);
        }
        105 => {
            return Some(if ((l.v134 as i64) == -1_i64) { 106 } else { 107 });
        }
        106 => {
            l.v4 = (7_i64 as u64);
            return Some(107);
        }
        107 => {
            l.v52 = l.v145;
            return Some(if ((l.v134 as i64) == -1_i64) { 108 } else { 109 });
        }
        108 => {
            l.v52 = 0_i64;
            return Some(109);
        }
        109 => {
            l.src = l.v52;
            l.v53 = sub_18308d0(&[1_i64]);
            l.v55 = ((if ((l.v51 as i64)).overflowing_add(l.v53).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v56 = (((l.v51 as i64).wrapping_add(l.v53)) as u64);
            return Some(if (!((l.v55 as i64) != 0_i64)) { 110 } else { 126 });
        }
        110 => {
            return Some(if ((l.a3 as i64) == -1_i64) { 111 } else { 112 });
        }
        111 => {
            l.a3 = (0_i64 as u64);
            return Some(112);
        }
        112 => {
            l.v57 = ((l.a3 as i64).wrapping_add((l.v54 as i64)));
            return Some(if (l.v57 < 1000000000_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(117);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v55 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v55 as i64) != 0_i64)) { 116 } else { 125 });
        }
        116 => {
            l.v57 = (l.v57.wrapping_sub(1000000000_i64));
            return Some(117);
        }
        117 => {
            l.v5 = l.v130;
            return Some(if (l.v138 != 0_i64) { 118 } else { 122 });
        }
        118 => {
            return Some(if (l.v138 == 1_i64) { 119 } else { 120 });
        }
        119 => {
            let _ = sub_78bcf0(&[l.ptr, l.v133, (l.v56 as i64), l.v57]);
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part3(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78b930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78c280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_78c280(&[l.ptr, l.v133, (l.v56 as i64), l.v57]);
            return Some(121);
        }
        121 => {
            return Some(123);
        }
        122 => {
            let _ = sub_78b930(&[l.ptr, l.v133, (l.v56 as i64), l.v57]);
            return Some(123);
        }
        123 => {
            l.v58 = (l.ptr.wrapping_add(0_i64));
            return Some(136);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if (l.v138 != 0_i64) { 127 } else { 131 });
        }
        127 => {
            l.v5 = l.v130;
            return Some(if (l.v138 == 1_i64) { 128 } else { 129 });
        }
        128 => {
            let _ = sub_78bcf0(&[l.memptr, l.v133, 1_i64, 4294967295_i64]);
            return Some(130);
        }
        129 => {
            let _ = sub_78c280(&[l.memptr, l.v133, l.v138, 4294967295_i64]);
            return Some(130);
        }
        130 => {
            return Some(132);
        }
        131 => {
            let _ = sub_78b930(&[l.memptr, l.v133, 0_i64, 4294967295_i64]);
            l.v5 = l.v130;
            return Some(132);
        }
        132 => {
            l.v58 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 2_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = ((((l.ptr.wrapping_add(1_i64)) as u8) as i64), 1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            return Some(135);
        }
        134 => {
            l.n = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)) as u64);
            let _ = ((l.ptr.wrapping_add(1_i64)), _mm_loadu_si128(&[((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64))]));
            let _ = ((l.ptr.wrapping_add(0_i64)), ((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)));
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(if (l.v58 != 0_i64) { 137 } else { 197 });
        }
        137 => {
            return Some(if (l.v58 == (0_i64.wrapping_add(2_i64))) { 138 } else { 163 });
        }
        138 => {
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 0_i64);
            l.v124 = 0_i64;
            l.v59 = malloc(&[7_i64]);
            return Some(if (l.v59 == 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(371);
        }
        140 => {
            return Some(141);
        }
        141 => {
            let _ = ((l.v59.wrapping_add(3_i64)), 1684956523_i64);
            let _ = (l.v59, 1801675106_i64);
            let _ = (l.v126, 7_i64);
            let _ = ((l.v126.wrapping_add(8_i64)), l.v59);
            let _ = ((l.v126.wrapping_add(16_i64)), 7_i64);
            return Some(if ((l.v4 as i64) != 0_i64) { 142 } else { 146 });
        }
        142 => {
            l.v60 = malloc(&[(l.v4 as i64)]);
            return Some(if (l.v60 == 0_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(390);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v61 = l.v60;
            let _ = memcpy(&[l.v60, l.src, (l.v4 as i64)]);
            return Some(147);
        }
        146 => {
            l.v61 = 1_i64;
            return Some(147);
        }
        147 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v4 as i64));
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v61);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v4 as i64));
            l.a3 = (l.memptr as u64);
            let _ = sub_5944d0(&[l.v130, (l.v123 as i64), l.v126, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 148 } else { 149 });
        }
        148 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(149);
        }
        149 => {
            l.v95 = malloc(&[8_i64]);
            l.v4 = ((l.v127 as i64) as u64);
            return Some(if (l.v95 == 0_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(407);
        }
        151 => {
            return Some(152);
        }
        152 => {
            let _ = (l.v95, 8318823012482770017_i64);
            let _ = (l.v126, 8_i64);
            let _ = ((l.v126.wrapping_add(8_i64)), l.v95);
            let _ = ((l.v126.wrapping_add(16_i64)), 8_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = sub_5944d0(&[l.v130, (l.v123 as i64), l.v126, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 153 } else { 154 });
        }
        153 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(154);
        }
        154 => {
            l.a3 = (0_i64 as u64);
            l.v96 = malloc(&[5_i64]);
            return Some(if (l.v96 == 0_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(370);
        }
        156 => {
            return Some(157);
        }
        157 => {
            let _ = ((l.v96.wrapping_add(4_i64)), 114_i64);
            let _ = (l.v96, 1869771365_i64);
            let _ = (l.v126, 5_i64);
            let _ = ((l.v126.wrapping_add(8_i64)), l.v96);
            let _ = ((l.v126.wrapping_add(16_i64)), 5_i64);
            l.v97 = malloc(&[7_i64]);
            return Some(if (l.v97 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(371);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part4(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = ((l.v97.wrapping_add(3_i64)), 1953853285_i64);
            let _ = (l.v97, 1701669236_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 7_i64);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v97);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 7_i64);
            l.a3 = (l.memptr as u64);
            let _ = sub_5944d0(&[l.v130, (l.v123 as i64), l.v126, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(162);
        }
        162 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), _mm_loadu_si128(&[(l.v123 as i64)]));
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v124);
            let _ = qmemcpy(&[l.v164, l.memptr, 0_i64]);
            return Some(196);
        }
        163 => {
            l.v5 = (l.ptr.wrapping_add(1_i64));
            l.v125 = (l.ptr.wrapping_add(2_i64));
            l.v9 = (l.n as i64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 0_i64);
            l.v124 = 0_i64;
            l.v89 = malloc(&[7_i64]);
            return Some(if (l.v89 == 0_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(371);
        }
        165 => {
            return Some(166);
        }
        166 => {
            let _ = ((l.v89.wrapping_add(3_i64)), 1684956523_i64);
            let _ = (l.v89, 1801675106_i64);
            let _ = (l.v126, 7_i64);
            let _ = ((l.v126.wrapping_add(8_i64)), l.v89);
            let _ = ((l.v126.wrapping_add(16_i64)), 7_i64);
            return Some(if ((l.v4 as i64) != 0_i64) { 167 } else { 171 });
        }
        167 => {
            l.v90 = malloc(&[(l.v4 as i64)]);
            return Some(if (l.v90 == 0_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(390);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v91 = l.v90;
            let _ = memcpy(&[l.v90, l.src, (l.v4 as i64)]);
            return Some(172);
        }
        171 => {
            l.v91 = 1_i64;
            return Some(172);
        }
        172 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v4 as i64));
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v91);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v4 as i64));
            l.a3 = (l.memptr as u64);
            let _ = sub_5944d0(&[l.v130, (l.v123 as i64), l.v126, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 173 } else { 174 });
        }
        173 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(174);
        }
        174 => {
            l.v98 = malloc(&[8_i64]);
            l.v4 = ((l.v127 as i64) as u64);
            return Some(if (l.v98 == 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(407);
        }
        176 => {
            return Some(177);
        }
        177 => {
            let _ = (l.v98, 8318823012482770017_i64);
            let _ = (l.v126, 8_i64);
            let _ = ((l.v126.wrapping_add(8_i64)), l.v98);
            let _ = ((l.v126.wrapping_add(16_i64)), 8_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = sub_5944d0(&[l.v130, (l.v123 as i64), l.v126, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 178 } else { 179 });
        }
        178 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(179);
        }
        179 => {
            l.v99 = malloc(&[5_i64]);
            return Some(if (l.v99 == 0_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(370);
        }
        181 => {
            return Some(182);
        }
        182 => {
            let _ = ((l.v99.wrapping_add(4_i64)), 114_i64);
            let _ = (l.v99, 1869771365_i64);
            let _ = (l.v126, 5_i64);
            let _ = ((l.v126.wrapping_add(8_i64)), l.v99);
            let _ = ((l.v126.wrapping_add(16_i64)), 5_i64);
            return Some(if (l.v9 < 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(184);
        }
        184 => {
            let _ = sub_16c9a0(&[l.v68, l.v69, l.v67]);
            return Some(185);
        }
        185 => {
            return Some(if (l.v9 != 0_i64) { 186 } else { 190 });
        }
        186 => {
            l.v100 = malloc(&[l.v9]);
            return Some(if (l.v100 == 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(393);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v101 = l.v100;
            let _ = memcpy(&[l.v100, l.v125, l.v9]);
            return Some(191);
        }
        190 => {
            l.v101 = 1_i64;
            return Some(191);
        }
        191 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v9);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v101);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v9);
            l.a3 = (l.memptr as u64);
            let _ = sub_5944d0(&[l.v130, (l.v123 as i64), l.v126, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 192 } else { 193 });
        }
        192 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(193);
        }
        193 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), _mm_loadu_si128(&[(l.v123 as i64)]));
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v124);
            let _ = qmemcpy(&[l.v164, l.memptr, 0_i64]);
            l.v9 = l.v152;
            return Some(if (l.v5 != 0_i64) { 194 } else { 195 });
        }
        194 => {
            let _ = free(&[l.v125]);
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(307);
        }
        197 => {
            l.v62 = ((l.n as i64) as u64);
            l.v162 = ((l.n as i64) as u64);
            l.v161 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            return Some(if ((l.n as i64) != 0_i64) { 198 } else { 283 });
        }
        198 => {
            l.v9 = ((l.v161 as i64).wrapping_add(1_i64));
            l.a3 = ((32_i64.wrapping_mul((l.n as i64))) as u64);
            l.v63 = malloc(&[(32_i64.wrapping_mul((l.n as i64)))]);
            return Some(if (l.v63 == 0_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(391);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part5(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v142 = l.v63;
            l.v64 = (l.v63.wrapping_add(1_i64));
            l.v9 = (l.v9 as i64).wrapping_add(434_i64);
            l.v125 = l.v9;
            l.v151 = 0_i64;
            l.a3 = (l.memptr as u64);
            return Some(202);
        }
        202 => {
            return Some(if true { 203 } else { 282 });
        }
        203 => {
            l.v153 = l.v64;
            let _ = ((l.v146 as i64), 0_i64);
            l.v147 = (0_i64 as u64);
            l.v65 = malloc(&[5_i64]);
            return Some(if (l.v65 == 0_i64) { 204 } else { 206 });
        }
        204 => {
            return Some(370);
        }
        205 => {
            return Some(206);
        }
        206 => {
            let _ = ((l.v65.wrapping_add(4_i64)), 120_i64);
            let _ = (l.v65, 1701080681_i64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.v123 as i64).wrapping_add(1_i64)), l.v65);
            l.v124 = 5_i64;
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v151);
            let _ = sub_5944d0(&[l.v130, (l.v146 as i64), (l.v123 as i64), l.memptr]);
            l.v9 = l.v125;
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 207 } else { 208 });
        }
        207 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(208);
        }
        208 => {
            l.v66 = malloc(&[4_i64]);
            return Some(if (l.v66 == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(389);
        }
        210 => {
            return Some(211);
        }
        211 => {
            let _ = (l.v66, 1701667182_i64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.v123 as i64).wrapping_add(1_i64)), l.v66);
            l.v124 = 4_i64;
            l.v5 = (l.v9.wrapping_sub(418_i64));
            return Some(if (l.v5 < 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(184);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(if (l.v5 != 0_i64) { 215 } else { 219 });
        }
        215 => {
            l.v9 = (l.v9.wrapping_sub(426_i64));
            l.v70 = malloc(&[l.v5]);
            return Some(if (l.v70 == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(408);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v71 = l.v70;
            let _ = memcpy(&[l.v70, l.v9, l.v5]);
            l.v9 = l.v125;
            return Some(220);
        }
        219 => {
            l.v71 = 1_i64;
            return Some(220);
        }
        220 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v5);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v71);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v5);
            l.a3 = (l.memptr as u64);
            let _ = sub_5944d0(&[l.v130, (l.v146 as i64), (l.v123 as i64), l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 221 } else { 222 });
        }
        221 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(222);
        }
        222 => {
            l.v72 = malloc(&[6_i64]);
            return Some(if (l.v72 == 0_i64) { 223 } else { 225 });
        }
        223 => {
            return Some(388);
        }
        224 => {
            return Some(225);
        }
        225 => {
            let _ = ((l.v72.wrapping_add(2_i64)), 29295_i64);
            let _ = (l.v72, 1684956534_i64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.v123 as i64).wrapping_add(1_i64)), l.v72);
            l.v124 = 6_i64;
            l.v73 = (l.v9.wrapping_sub(18_i64));
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v73);
            let _ = sub_5944d0(&[l.v130, (l.v146 as i64), (l.v123 as i64), l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 226 } else { 227 });
        }
        226 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(227);
        }
        227 => {
            l.v74 = malloc(&[6_i64]);
            return Some(if (l.v74 == 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(388);
        }
        229 => {
            return Some(230);
        }
        230 => {
            let _ = ((l.v74.wrapping_add(2_i64)), 25955_i64);
            let _ = (l.v74, 1769366884_i64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.v123 as i64).wrapping_add(1_i64)), l.v74);
            l.v124 = 6_i64;
            l.v75 = (l.v9.wrapping_sub(14_i64));
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v75);
            let _ = sub_5944d0(&[l.v130, (l.v146 as i64), (l.v123 as i64), l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 231 } else { 232 });
        }
        231 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(232);
        }
        232 => {
            l.v76 = malloc(&[11_i64]);
            return Some(if (l.v76 == 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(392);
        }
        234 => {
            return Some(235);
        }
        235 => {
            let _ = qmemcpy(&[l.v76, ("device_type".as_ptr() as i64), 11_i64]);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 11_i64);
            let _ = (((l.v123 as i64).wrapping_add(1_i64)), l.v76);
            l.v124 = 11_i64;
            let _ = ((l.v130.wrapping_add(0_i64)), (l.v9.wrapping_sub(1_i64)));
            let _ = ((l.v130.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.memptr, 0_i64, l.v130]);
            l.v5 = ((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)) < 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(184);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v135 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v9 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) { 239 } else { 243 });
        }
        239 => {
            l.v77 = malloc(&[((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if (l.v77 == 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part6(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(408);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v78 = l.v77;
            let _ = memcpy(&[l.v77, l.v135, l.v5]);
            return Some(244);
        }
        243 => {
            l.v78 = 1_i64;
            return Some(244);
        }
        244 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v5);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v78);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v5);
            l.a3 = (l.memptr as u64);
            let _ = sub_5944d0(&[l.v130, (l.v146 as i64), (l.v123 as i64), l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 245 } else { 246 });
        }
        245 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(246);
        }
        246 => {
            return Some(if (l.v9 != 0_i64) { 247 } else { 248 });
        }
        247 => {
            let _ = free(&[l.v135]);
            return Some(248);
        }
        248 => {
            l.v79 = malloc(&[7_i64]);
            l.v80 = l.v125;
            return Some(if (l.v79 == 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(371);
        }
        250 => {
            return Some(251);
        }
        251 => {
            let _ = ((l.v79.wrapping_add(3_i64)), 1684956523_i64);
            let _ = (l.v79, 1801675106_i64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 7_i64);
            let _ = (((l.v123 as i64).wrapping_add(1_i64)), l.v79);
            l.v124 = 7_i64;
            let _ = ((l.v130.wrapping_add(0_i64)), l.v80);
            let _ = ((l.v130.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.memptr, 0_i64, l.v130]);
            l.v5 = ((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)) < 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(184);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v135 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v9 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) { 255 } else { 259 });
        }
        255 => {
            l.v81 = sub_308640(&[((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 1_i64]);
            return Some(if (l.v81 == 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(408);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v82 = l.v81;
            let _ = memcpy(&[l.v81, l.v135, l.v5]);
            return Some(260);
        }
        259 => {
            l.v82 = 1_i64;
            return Some(260);
        }
        260 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v5);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v82);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v5);
            l.a3 = (l.v130 as u64);
            let _ = sub_5944d0(&[l.v130, (l.v146 as i64), (l.v123 as i64), l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 261 } else { 262 });
        }
        261 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(262);
        }
        262 => {
            return Some(if (l.v9 != 0_i64) { 263 } else { 264 });
        }
        263 => {
            let _ = free(&[l.v135]);
            return Some(264);
        }
        264 => {
            l.v83 = malloc(&[6_i64]);
            l.v9 = l.v152;
            return Some(if (l.v83 == 0_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(388);
        }
        266 => {
            return Some(267);
        }
        267 => {
            let _ = ((l.v83.wrapping_add(2_i64)), 29285_i64);
            let _ = (l.v83, 1986622052_i64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.v123 as i64).wrapping_add(1_i64)), l.v83);
            l.v124 = 6_i64;
            l.v5 = (l.v125.wrapping_sub(346_i64));
            return Some(if (l.v5 < 0_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(184);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(if (l.v5 != 0_i64) { 271 } else { 275 });
        }
        271 => {
            l.v135 = (l.v125.wrapping_sub(354_i64));
            l.v84 = sub_308640(&[l.v5, 1_i64]);
            return Some(if (l.v84 == 0_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(408);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v85 = l.v84;
            let _ = memcpy(&[l.v84, l.v135, l.v5]);
            return Some(276);
        }
        275 => {
            l.v85 = 1_i64;
            return Some(276);
        }
        276 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v5);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v85);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v5);
            l.v5 = l.v130;
            l.a3 = (l.memptr as u64);
            let _ = sub_5944d0(&[l.v130, (l.v146 as i64), (l.v123 as i64), l.memptr]);
            l.v86 = l.v153;
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 277 } else { 278 });
        }
        277 => {
            let _ = sub_5946b0(&[l.v130]);
            l.v86 = l.v153;
            return Some(278);
        }
        278 => {
            let _ = ((l.v126.wrapping_add(23_i64)), (l.v147 as i64));
            let _ = ((l.v126.wrapping_add(7_i64)), (l.v146 as i64));
            let _ = ((l.v86.wrapping_sub(1_i64)), 5_i64);
            l.v87 = (_mm_loadu_si128(&[(l.v126.wrapping_add(15_i64))]) as i128);
            let _ = (l.v86, _mm_loadu_si128(&[l.v126]));
            let _ = ((l.v86.wrapping_add(15_i64)), (l.v87 as i64));
            l.v125 = (l.v125.wrapping_add(440_i64));
            l.v151 = (l.v151 as i64).wrapping_add(1_i64) as i64;
            l.v64 = (l.v86.wrapping_add(32_i64));
            return Some(if ((l.v62 as i64) == l.v151) { 279 } else { 281 });
        }
        279 => {
            l.v88 = l.v142;
            return Some(284);
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part7(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59b810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612ca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78b3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(202);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v88 = 0_i64;
            return Some(284);
        }
        284 => {
            let _ = ((l.v146 as i64), (l.v62 as i64));
            l.v142 = l.v88;
            let _ = (((l.v146 as i64).wrapping_add(1_i64)), l.v88);
            l.v147 = ((l.v62 as i64) as u64);
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), 0_i64);
            l.v124 = 0_i64;
            l.v92 = malloc(&[7_i64]);
            return Some(if (l.v92 == 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(371);
        }
        286 => {
            return Some(287);
        }
        287 => {
            let _ = ((l.v92.wrapping_add(3_i64)), 1684956523_i64);
            let _ = (l.v92, 1801675106_i64);
            let _ = (l.v126, 7_i64);
            let _ = ((l.v126.wrapping_add(8_i64)), l.v92);
            let _ = ((l.v126.wrapping_add(16_i64)), 7_i64);
            return Some(if ((l.v4 as i64) != 0_i64) { 288 } else { 292 });
        }
        288 => {
            l.v93 = malloc(&[(l.v4 as i64)]);
            return Some(if (l.v93 == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(390);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v94 = l.v93;
            let _ = memcpy(&[l.v93, l.src, (l.v4 as i64)]);
            return Some(293);
        }
        292 => {
            l.v94 = 1_i64;
            return Some(293);
        }
        293 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v4 as i64));
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v94);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v4 as i64));
            l.a3 = (l.memptr as u64);
            let _ = sub_5944d0(&[l.v130, (l.v123 as i64), l.v126, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 294 } else { 295 });
        }
        294 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(295);
        }
        295 => {
            l.v102 = malloc(&[8_i64]);
            l.v4 = ((l.v127 as i64) as u64);
            return Some(if (l.v102 == 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(407);
        }
        297 => {
            return Some(298);
        }
        298 => {
            let _ = (l.v102, 8318823012482770017_i64);
            let _ = (l.v126, 8_i64);
            let _ = ((l.v126.wrapping_add(8_i64)), l.v102);
            let _ = ((l.v126.wrapping_add(16_i64)), 8_i64);
            let _ = sub_612ca0(&[l.memptr, (l.v146 as i64)]);
            return Some(if (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = ((l.v130.wrapping_add(0_i64)), ((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, l.v130, 0_i64, 0_i64]);
            return Some(300);
        }
        300 => {
            let _ = ((l.v130.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.memptr.wrapping_add(1_i64))]));
            let _ = (l.v130, (l.memptr.wrapping_add(0_i64)));
            let _ = sub_5944d0(&[l.memptr, (l.v123 as i64), l.v126, l.v130]);
            return Some(if (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 301 } else { 302 });
        }
        301 => {
            let _ = sub_5946b0(&[l.memptr]);
            return Some(302);
        }
        302 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), _mm_loadu_si128(&[(l.v123 as i64)]));
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v124);
            let _ = qmemcpy(&[l.v164, l.memptr, 0_i64]);
            return Some(if ((l.v62 as i64) != 0_i64) { 303 } else { 306 });
        }
        303 => {
            l.v103 = l.v142;
            return Some(304);
        }
        304 => {
            let _ = sub_5946b0(&[l.v103]);
            l.v103 = (l.v103 as i64).wrapping_add(32_i64);
            l.v62 = (l.v62 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v62 as i64) != 0_i64) { 304 } else { 305 });
        }
        305 => {
            let _ = free(&[l.v142]);
            l.a3 = (l.memptr as u64);
            return Some(306);
        }
        306 => {
            let _ = sub_59b810(&[(l.v161 as i64)]);
            return Some(307);
        }
        307 => {
            l.v104 = l.v140;
            return Some(if (l.v140 == l.v148) { 308 } else { 309 });
        }
        308 => {
            let _ = sub_21d450(&[l.v148]);
            l.v143 = l.v149;
            return Some(309);
        }
        309 => {
            l.v105 = (4_i64.wrapping_mul(l.v104));
            l.v106 = l.v143;
            let _ = ((((l.v143.wrapping_add(l.v105)) as u8) as i64), 5_i64);
            l.v107 = (_mm_loadu_si128(&[(l.v164.wrapping_add(1_i64))]) as i128);
            let _ = (((l.v106.wrapping_add(l.v105)).wrapping_add(1_i64)), _mm_loadu_si128(&[l.v163]));
            let _ = ((l.v106.wrapping_add((l.v105.wrapping_add(2_i64)))), (l.v107 as i64));
            l.v140 = (l.v104.wrapping_add(1_i64));
            l.v150 = (l.v104.wrapping_add(1_i64));
            let _ = sub_78b3f0(&[l.v138, l.v133]);
            l.v5 = 0_i64;
            return Some(if (((l.v134 as i64).wrapping_sub(1_i64)) <= -3_i64) { 310 } else { 311 });
        }
        310 => {
            let _ = free(&[l.v145]);
            return Some(311);
        }
        311 => {
            l.v4 = ((l.v4 as i64).wrapping_sub(40_i64) as u64);
            l.v3 = (l.v3 as i64).wrapping_add(5_i64);
            l.v46 = l.v144;
            return Some(if (l.v144 == l.v139) { 312 } else { 314 });
        }
        312 => {
            return Some(86);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(77);
        }
        315 => {
            return Some(if ((l.v50 as i64) == 1_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(103);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v50 = (0_i64 as u64);
            l.a3 = ((1800000000_i64.wrapping_sub((l.v49 as i64))) as u64);
            return Some(if ((l.a3 as i64) < 1000000000_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(103);
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part8(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v50 = (l.v50 as i64).wrapping_add(1_i64) as u64;
            l.a3 = (((l.a3 as i64).wrapping_sub(1000000000_i64)) as u64);
            return Some(103);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(2);
        }
        325 => {
            let _ = sub_34ea90(&[l.memptr, (l.ptr.wrapping_add(1_i64)), (l.ptr.wrapping_add(2_i64))]);
            return Some(if ((((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 1_i64) || (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)) == 0_i64)) { 326 } else { 328 });
        }
        326 => {
            return Some(331);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v19 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)) == 1_i64) { 329 } else { 334 });
        }
        329 => {
            l.v27 = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as i32);
            return Some(if (((l.v27 as i64) == 43_i64) || ((l.v27 as i64) == 45_i64)) { 330 } else { 333 });
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v18 = l.v26;
            return Some(365);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(335);
        }
        334 => {
            l.v27 = ((((((l.v27 as i64) >> 8) << 8) | ((((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(335);
        }
        335 => {
            l.v42 = (if ((l.v27 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub(l.v42)));
            l.v19 = (l.v42.wrapping_add(((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64))));
            let _ = ((l.v17 as i64), (l.v42.wrapping_neg()));
            l.v18 = l.v26;
            return Some(if (((l.v17 as i64).wrapping_add(1_i64)) >= 17_i64) { 336 } else { 349 });
        }
        336 => {
            l.v44 = (((l.v17 as i64).wrapping_add(((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)))).wrapping_neg());
            l.v45 = 0_i64;
            l.v20 = (0_i64 as u64);
            return Some(337);
        }
        337 => {
            return Some(if ((l.v45.wrapping_add(l.v44)) != 0_i64) { 338 } else { 347 });
        }
        338 => {
            l.v17 = ((10_i64.wrapping_mul((l.v20 as i64))) as u128);
            return Some(if (is_mul_ok(&[10_i64, (l.v20 as i64)]) != 0_i64) { 339 } else { 345 });
        }
        339 => {
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), ((l.v19.wrapping_add(l.v45)).wrapping_sub(48_i64)));
            l.v20 = ((((l.v17 as i64).wrapping_add(1_i64)).wrapping_add((l.v17 as i64))) as u64);
            l.v17 = ((((((l.v17 as i64) >> 8) << 8) | (((if (((l.v17 as i64).wrapping_add(1_i64)) as u64).overflowing_add((l.v17 as i64) as u64).1 { 1_i64 } else { 0_i64 }) as u8) as i64))) as u128);
            return Some(if (DWORD2(&[(l.v17 as i64)]) <= 9_i64) { 340 } else { 344 });
        }
        340 => {
            l.v45 = (l.v45 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v17 as i64) == 0_i64) { 341 } else { 343 });
        }
        341 => {
            return Some(337);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(365);
        }
        346 => {
            return Some(337);
        }
        347 => {
            return Some(351);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(if (((l.v17 as i64).wrapping_add(1_i64)) == 0_i64) { 350 } else { 355 });
        }
        350 => {
            l.v20 = (0_i64 as u64);
            return Some(351);
        }
        351 => {
            return Some(if (l.v25 != 0_i64) { 352 } else { 353 });
        }
        352 => {
            let _ = free(&[l.v18]);
            return Some(353);
        }
        353 => {
            return Some(33);
        }
        354 => {
            return Some(355);
        }
        355 => {
            l.v43 = (((l.v17 as i64).wrapping_add(((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)))).wrapping_neg());
            let _ = ((l.v17 as i64), 0_i64);
            l.v20 = (0_i64 as u64);
            return Some(356);
        }
        356 => {
            return Some(if true { 357 } else { 364 });
        }
        357 => {
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), ((l.v19.wrapping_add((l.v17 as i64))).wrapping_sub(48_i64)));
            return Some(if (DWORD2(&[(l.v17 as i64)]) > 9_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(364);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part9(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78b3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v20 = ((DWORD2(&[(l.v17 as i64)]).wrapping_add((10_i64.wrapping_mul((l.v20 as i64))))) as u64);
            let _ = ((l.v17 as i64), ((l.v17 as i64).wrapping_add(1_i64)));
            let _ = (((l.v17 as i64).wrapping_add(1_i64)), ((l.v17 as i64).wrapping_add(l.v43)));
            return Some(if (((l.v17 as i64).wrapping_add(l.v43)) == 0_i64) { 361 } else { 363 });
        }
        361 => {
            return Some(351);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(356);
        }
        364 => {
            return Some(365);
        }
        365 => {
            l.v20 = (2097152_i64 as u64);
            return Some(351);
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v148 = 0_i64;
            l.v149 = 0_i64;
            l.v150 = 0_i64;
            return Some(368);
        }
        368 => {
            let _ = (l.v126, 0_i64);
            let _ = ((l.v126.wrapping_add(16_i64)), 0_i64);
            l.v108 = malloc(&[5_i64]);
            return Some(if (l.v108 == 0_i64) { 369 } else { 373 });
        }
        369 => {
            return Some(370);
        }
        370 => {
            let _ = sub_16c973(&[1_i64, 5_i64]);
            return Some(371);
        }
        371 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(399);
        }
        372 => {
            return Some(373);
        }
        373 => {
            let _ = ((l.v108.wrapping_add(4_i64)), 101_i64);
            let _ = (l.v108, 1651470960_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v108);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = sub_5944d0(&[l.v130, l.v126, l.ptr, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 374 } else { 375 });
        }
        374 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(375);
        }
        375 => {
            l.v109 = malloc(&[2_i64]);
            return Some(if (l.v109 == 0_i64) { 376 } else { 378 });
        }
        376 => {
            return Some(399);
        }
        377 => {
            return Some(378);
        }
        378 => {
            let _ = (l.v109, 29551_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v109);
            let _ = ((l.ptr.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            l.v110 = malloc(&[5_i64]);
            return Some(if (l.v110 == 0_i64) { 379 } else { 381 });
        }
        379 => {
            return Some(370);
        }
        380 => {
            return Some(381);
        }
        381 => {
            let _ = ((l.v110.wrapping_add(4_i64)), 120_i64);
            let _ = (l.v110, 1970170220_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 5_i64);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v110);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 5_i64);
            let _ = sub_5944d0(&[l.v130, l.v126, l.ptr, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 382 } else { 383 });
        }
        382 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(383);
        }
        383 => {
            l.v111 = malloc(&[4_i64]);
            return Some(if (l.v111 == 0_i64) { 384 } else { 386 });
        }
        384 => {
            return Some(389);
        }
        385 => {
            return Some(386);
        }
        386 => {
            let _ = (l.v111, 1751347809_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v111);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            l.v112 = malloc(&[6_i64]);
            return Some(if (l.v112 == 0_i64) { 387 } else { 395 });
        }
        387 => {
            return Some(388);
        }
        388 => {
            let _ = sub_16c973(&[1_i64, 6_i64]);
            return Some(389);
        }
        389 => {
            let _ = sub_16c973(&[1_i64, 4_i64]);
            return Some(390);
        }
        390 => {
            let _ = sub_16c973(&[1_i64, (l.v4 as i64)]);
            return Some(391);
        }
        391 => {
            let _ = sub_16c973(&[8_i64, (l.a3 as i64)]);
            return Some(392);
        }
        392 => {
            let _ = sub_16c973(&[1_i64, 11_i64]);
            return Some(393);
        }
        393 => {
            let _ = sub_16c973(&[1_i64, l.v9]);
            l._ret = sub_78b3f0(&[l.v121, l.v122]);
            return None;
        }
        394 => {
            return Some(395);
        }
        395 => {
            let _ = ((l.v112.wrapping_add(2_i64)), 13366_i64);
            let _ = (l.v112, 1597388920_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 6_i64);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v112);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 6_i64);
            let _ = sub_5944d0(&[l.v130, l.v126, l.ptr, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 396 } else { 397 });
        }
        396 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(397);
        }
        397 => {
            l.v113 = malloc(&[2_i64]);
            return Some(if (l.v113 == 0_i64) { 398 } else { 401 });
        }
        398 => {
            return Some(399);
        }
        399 => {
            let _ = sub_16c973(&[1_i64, 2_i64]);
            return Some(388);
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0x789440 | source=crates/kr-app/src/backend.rs:201 | blocks=400..425
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_789440_part10(l: &mut Locals789440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612ca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            let _ = (l.v113, 29549_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v113);
            let _ = ((l.ptr.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (((l.v123 as i64).wrapping_add(0_i64)), sub_18308d0(&[1_i64]));
            let _ = (((l.v123 as i64).wrapping_add(2_i64)), (l.v114 as i64));
            let _ = ((l.v130.wrapping_add(0_i64)), l.v9);
            let _ = ((((l.v130.wrapping_add(1_i64)) as u32) as i64), (l.v141 as i64));
            let _ = sub_18307c0(&[l.memptr, (l.v123 as i64), l.v130]);
            l.v115 = (0_i64 as u64);
            return Some(if (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 402 } else { 403 });
        }
        402 => {
            l.v115 = (((1000_i64.wrapping_mul(((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)))).wrapping_add(({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_div(_d) } }))) as u64);
            return Some(403);
        }
        403 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.memptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v115 as i64));
            let _ = sub_5944d0(&[l.v130, l.v126, l.ptr, l.memptr]);
            return Some(if ((((l.v130.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 404 } else { 405 });
        }
        404 => {
            let _ = sub_5946b0(&[l.v130]);
            return Some(405);
        }
        405 => {
            l.v116 = malloc(&[8_i64]);
            return Some(if (l.v116 == 0_i64) { 406 } else { 411 });
        }
        406 => {
            return Some(407);
        }
        407 => {
            let _ = sub_16c973(&[1_i64, 8_i64]);
            return Some(408);
        }
        408 => {
            let _ = sub_16c973(&[1_i64, l.v5]);
            return Some(409);
        }
        409 => {
            let _ = sub_16c973(&[1_i64, l.v3]);
            return Some(370);
        }
        410 => {
            return Some(411);
        }
        411 => {
            let _ = (l.v116, 8314892193905205602_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v116);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = sub_612ca0(&[l.memptr, l.v148]);
            return Some(if (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 412 } else { 413 });
        }
        412 => {
            let _ = ((l.v130.wrapping_add(0_i64)), ((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, l.v130, 0_i64, 0_i64]);
            return Some(413);
        }
        413 => {
            let _ = qmemcpy(&[l.v130, l.memptr, 0_i64]);
            let _ = sub_5944d0(&[l.memptr, l.v126, l.ptr, l.v130]);
            return Some(if (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 414 } else { 415 });
        }
        414 => {
            let _ = sub_5946b0(&[l.memptr]);
            return Some(415);
        }
        415 => {
            let _ = qmemcpy(&[((l.memptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v126, 24_i64]);
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((l.v130.wrapping_add(0_i64)), l.ptr);
            let _ = ((l.v130.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[l.memptr, l.v130]) != 0_i64) { 416 } else { 417 });
        }
        416 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v136 as i64), 0_i64, 0_i64]);
            return Some(417);
        }
        417 => {
            let _ = qmemcpy(&[l.v160, l.ptr, 24_i64]);
            l.v117 = l.v149;
            l.v118 = l.v150;
            return Some(if (l.v150 != 0_i64) { 418 } else { 421 });
        }
        418 => {
            l.v119 = l.v149;
            return Some(419);
        }
        419 => {
            let _ = sub_5946b0(&[l.v119]);
            l.v119 = (l.v119 as i64).wrapping_add(32_i64);
            l.v118 = (l.v118 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v118 != 0_i64) { 419 } else { 420 });
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(if (l.v148 != 0_i64) { 422 } else { 423 });
        }
        422 => {
            let _ = free(&[l.v117]);
            return Some(423);
        }
        423 => {
            l._ret = sub_5946b0(&[l.memptr]);
            return None;
        }
        424 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x789440 | size=8108B | source=crates/kr-app/src/backend.rs:201
// attributed_module=kr_app::backend | attr_crate=kr-app | attr_source=crates/kr-app/src/backend.rs:194 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_789440(mut a1: i64, mut a2: u64, mut a3: u64) -> i64 {
    let mut l = Locals789440 {
        a1,
        a2,
        a3,
        memptr: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        src: 0_i64,
        v10: 0_i32,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i128,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i32,
        v115: 0_u64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_u64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i8,
        v133: 0_i64,
        v134: 0_u64,
        v135: 0_i64,
        v136: 0_i8,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i32,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i128,
        v147: 0_u64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i128,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i128,
        v166: 0_i64,
        v17: 0_u128,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0_i128,
        v22: 0_i128,
        v23: 0_i128,
        v24: 0_i128,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i32,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i64,
        v38: 0_i8,
        v39: 0_u64,
        v4: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i32,
        v49: 0_u32,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i32,
        v55: false,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i128,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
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
            0 => sub_789440_part0(&mut l, _pc),
            1 => sub_789440_part1(&mut l, _pc),
            2 => sub_789440_part2(&mut l, _pc),
            3 => sub_789440_part3(&mut l, _pc),
            4 => sub_789440_part4(&mut l, _pc),
            5 => sub_789440_part5(&mut l, _pc),
            6 => sub_789440_part6(&mut l, _pc),
            7 => sub_789440_part7(&mut l, _pc),
            8 => sub_789440_part8(&mut l, _pc),
            9 => sub_789440_part9(&mut l, _pc),
            10 => sub_789440_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
