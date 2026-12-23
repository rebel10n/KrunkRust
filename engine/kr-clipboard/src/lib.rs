// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-clipboard/src/lib.rs
// Binary presence: linux-x64-krunker, linux-x64-launcher, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=285 | chunks=8
#[allow(dead_code)]
struct Locals9D6250 {
    a1: i64,
    memptr: i64,
    ptr: i64,
    result: i8,
    v1: i64,
    v10: i8,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i8,
    v106: i128,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i128,
    v116: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i128,
    v18: i128,
    v19: i128,
    v2: i64,
    v20: i128,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i32,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: u32,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: bool,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i128,
    v42: i64,
    v43: i8,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i128,
    v5: i64,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i32,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: u32,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: bool,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i128,
    v78: i64,
    v79: i8,
    v8: i64,
    v80: u64,
    v81: u64,
    v84: i64,
    v85: bool,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v92: u64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/8 | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d6250_part0(l: &mut Locals9D6250, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a27790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sys_eventfd2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v1 = sub_1a27790(&[l.a1, 0_i64]);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            return Some(if (posix_memalign(&[l.memptr, 0_i64, 0_i64]) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(131);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v2 = (l.memptr.wrapping_add(0_i64));
            return Some(if ((l.memptr.wrapping_add(0_i64)) == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(131);
        }
        5 => {
            return Some(6);
        }
        6 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(64_i64)), 0_i64);
            let _ = ((l.v2.wrapping_add(260_i64)), 0_i64);
            let _ = ((l.v2.wrapping_add(33_i64)), 0_i64);
            let _ = (l.v2, 0_i64);
            let _ = ((l.v2.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v2.wrapping_add(34_i64)), 8_i64);
            let _ = ((l.v2.wrapping_add(280_i64)), 0_i64);
            let _ = ((l.v2.wrapping_add(37_i64)), 8_i64);
            let _ = ((l.v2.wrapping_add(38_i64)), 0_i64);
            let _ = ((l.v2.wrapping_add(312_i64)), 1_i64);
            let _ = ((l.v2.wrapping_add(48_i64)), 1_i64);
            let _ = ((l.v2.wrapping_add(49_i64)), 1_i64);
            let _ = ((l.v2.wrapping_add(400_i64)), 0_i64);
            l.v3 = sys_eventfd2(&[0_i64, 0_i64]);
            return Some(if (l.v3 >= 0_i64) { 7 } else { 10 });
        }
        7 => {
            return Some(if (l.v3 == -1_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(9);
        }
        9 => {
            l.v7 = (l.v3.wrapping_shl((32_i64 as u32)));
            return Some(11);
        }
        10 => {
            l.v7 = ((l.v3.wrapping_shl((16_i64 as u32))).wrapping_add(1_i64));
            return Some(11);
        }
        11 => {
            return Some(if ((l.v7 & 1_i64) != 0_i64) { 12 } else { 16 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v86 = (l.v7.wrapping_shl((32_i64 as u32)));
            return Some(if (0_i64 != 0_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = (0_i64, 0_i64);
            return Some(15);
        }
        15 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), (2_i64.wrapping_sub(((l.v86.wrapping_shr((16_i64 as u32))) & -4294967296_i64))));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(16);
        }
        16 => {
            l.v8 = malloc(&[0_i64]);
            return Some(if (l.v8 == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(217);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v9 = l.v8;
            let _ = (l.v8, 1_i64);
            let _ = ((l.v8.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v8.wrapping_add(4_i64)), (((l.v7 as u64) >> 32) as i64));
            l.v11 = _InterlockedIncrement64(&[l.v8]);
            return Some(if ((((if (l.v11 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v10 as i64)) | (if (l.v11 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(27);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v12 = malloc(&[0_i64]);
            return Some(if (l.v12 == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(217);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v7 = l.v12;
            let _ = (l.v12, 1_i64);
            let _ = ((l.v12.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v12.wrapping_add(2_i64)), l.v9);
            return Some(if (_InterlockedIncrement64(&[l.v12]) <= 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = BUG(&[]);
            return Some(28);
        }
        28 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            return Some(if (posix_memalign(&[l.memptr, 0_i64, 0_i64]) != 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(131);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v13 = (l.memptr.wrapping_add(0_i64));
            return Some(if ((l.memptr.wrapping_add(0_i64)) == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(131);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v87 = l.v9;
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(64_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(260_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(33_i64)), 0_i64);
            let _ = (l.v13, 0_i64);
            let _ = ((l.v13.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(34_i64)), 8_i64);
            let _ = ((l.v13.wrapping_add(280_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(37_i64)), 8_i64);
            let _ = ((l.v13.wrapping_add(38_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(312_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(48_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(49_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(400_i64)), 0_i64);
            l.v14 = malloc(&[0_i64]);
            return Some(if (l.v14 == 0_i64) { 35 } else { 38 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(13);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = (l.v14, _mm_loadu_si128(&[0_i64]));
            let _ = (((l.v14.wrapping_add(1_i64)).wrapping_add(0_i64)), 100_i64);
            l.v100 = 0_i64;
            l.v101 = 17_i64;
            l.v102 = l.v14;
            l.v103 = 17_i64;
            l.v104 = (0_i64 as i8);
            l.v93 = l.v7;
            return Some(if (0_i64 == 0_i64) { 39 } else { 101 });
        }
        39 => {
            let _ = strcpy(&[l.memptr, ("RUST_MIN_STACK".as_ptr() as i64)]);
            l.v17 = (_mm_loadl_epi64(&[l.memptr]) as i128);
            l.v18 = (_mm_xor_si128(&[-1_i64, _mm_cmpeq_epi8(&[_mm_unpacklo_epi8(&[(l.v17 as i64), (l.v17 as i64)]), 0_i64])]) as i128);
            l.v19 = (_mm_loadl_epi64(&[(l.memptr.wrapping_add(1_i64))]) as i128);
            l.v20 = (_mm_slli_epi16(&[_mm_unpackhi_epi64(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_shuffle_epi32(&[_mm_unpacklo_epi8(&[(l.v19 as i64), (l.v19 as i64)]), 68_i64]), 0_i64]), _mm_shuffle_epi32(&[(l.v18 as i64), 68_i64])]), (l.v18 as i64)]), 15_i64]) as i128);
            return Some(if ((_mm_movemask_epi8(&[_mm_packs_epi16(&[(l.v20 as i64), (l.v20 as i64)])]) != 255_i64) || ((((((l.memptr.wrapping_add(1_i64)) as u64) >> 40) as u8) as i64) == 0_i64)) { 40 } else { 45 });
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d6250_part1(l: &mut Locals9D6250, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v23 = 0_i64;
            return Some(41);
        }
        41 => {
            return Some(if ((((l.v23 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v23 & 3_i64) != 0_i64)) { 42 } else { 43 });
        }
        42 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(43);
        }
        43 => {
            l.v16 = (2097152_i64 as u64);
            return Some(89);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v21 = l.v2;
            let _ = sub_182f320(&[0_i64, 0_i64]);
            l.v22 = l.v90;
            l.v23 = l.ptr;
            return Some(if (l.v90 == -2_i64) { 46 } else { 48 });
        }
        46 => {
            l.v2 = l.v21;
            return Some(41);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (l.v90 == -1_i64) { 49 } else { 51 });
        }
        49 => {
            l.v16 = (2097152_i64 as u64);
            return Some(88);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((((l.memptr.wrapping_add(0_i64)) as u32) as i64) != 1_i64) && (((l.v106 as i64).wrapping_add(0_i64)) != 0_i64)) { 52 } else { 95 });
        }
        52 => {
            return Some(if (((l.v106 as i64).wrapping_add(0_i64)) != 1_i64) { 53 } else { 91 });
        }
        53 => {
            l.v24 = ((((((l.v24 as i64) >> 8) << 8) | (((l.memptr.wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(54);
        }
        54 => {
            l.v15 = (if ((l.v24 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            l.v25 = ((l.memptr.wrapping_add(1_i64)).wrapping_add(l.v15));
            return Some(if ((((l.v106 as i64).wrapping_add(0_i64)).wrapping_sub(l.v15)) >= 17_i64) { 55 } else { 67 });
        }
        55 => {
            l.v29 = (l.v15.wrapping_sub(((l.v106 as i64).wrapping_add(0_i64))));
            l.v16 = (0_i64 as u64);
            l.v15 = 10_i64;
            l.v30 = 0_i64;
            return Some(56);
        }
        56 => {
            return Some(if ((l.v30.wrapping_add(l.v29)) != 0_i64) { 57 } else { 66 });
        }
        57 => {
            l.v31 = (10_i64.wrapping_mul((l.v16 as i64)));
            return Some(if (is_mul_ok(&[10_i64, (l.v16 as i64)]) != 0_i64) { 58 } else { 64 });
        }
        58 => {
            l.v32 = ((l.v25.wrapping_add(l.v30)).wrapping_sub(48_i64));
            l.v16 = ((l.v32.wrapping_add(l.v31)) as u64);
            l.v33 = ((if (l.v32 as u64).overflowing_add(l.v31 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v32 <= 9_i64) { 59 } else { 63 });
        }
        59 => {
            l.v30 = (l.v30 as i64).wrapping_add(1_i64) as i64;
            return Some(if (!((l.v33 as i64) != 0_i64)) { 60 } else { 62 });
        }
        60 => {
            return Some(56);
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
            return Some(96);
        }
        65 => {
            return Some(56);
        }
        66 => {
            return Some(83);
        }
        67 => {
            return Some(if (((l.v106 as i64).wrapping_add(0_i64)) == l.v15) { 68 } else { 73 });
        }
        68 => {
            l.v16 = (0_i64 as u64);
            return Some(if (l.v22 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(88);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(86);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v26 = (l.v15.wrapping_sub(((l.v106 as i64).wrapping_add(0_i64))));
            l.v16 = (0_i64 as u64);
            l.v27 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(if true { 75 } else { 82 });
        }
        75 => {
            l.v28 = (((l.v25.wrapping_add(l.v27)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v28 as i64) > 9_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(82);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v15 = (5_i64.wrapping_mul((l.v16 as i64)));
            l.v16 = (((l.v28 as i64).wrapping_add((10_i64.wrapping_mul((l.v16 as i64))))) as u64);
            return Some(if ((0_i64.wrapping_add(l.v26)) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(84);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d6250_part2(l: &mut Locals9D6250, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1831930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18465d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(74);
        }
        82 => {
            l.v16 = (2097152_i64 as u64);
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if (l.v22 != 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = free(&[0_i64]);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v2 = l.v21;
            return Some(89);
        }
        89 => {
            let _ = (0_i64, ((l.v16 as i64).wrapping_add(1_i64)));
            l.v7 = l.v93;
            return Some(102);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v24 = ((l.memptr.wrapping_add(1_i64)) as i32);
            return Some(if (((l.v24 as i64) != 43_i64) && ((l.v24 as i64) != 45_i64)) { 92 } else { 94 });
        }
        92 => {
            return Some(54);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v16 = (2097152_i64 as u64);
            return Some(if (l.v22 == 0_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(88);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(86);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v16 = ((0_i64.wrapping_sub(1_i64)) as u64);
            return Some(102);
        }
        102 => {
            l.v34 = 0_i64;
            return Some(103);
        }
        103 => {
            return Some(if (l.v34 == -1_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = sub_224dc0(&[0_i64, 0_i64]);
            return Some(106);
        }
        106 => {
            l.v15 = (l.v34.wrapping_add(1_i64));
            l.v35 = l.v34;
            l.v34 = _InterlockedCompareExchange64(&[0_i64, (l.v34.wrapping_add(1_i64)), l.v34]);
            return Some(if (l.v35 != l.v34) { 103 } else { 107 });
        }
        107 => {
            l.v94 = l.v13;
            l.v36 = l.v1;
            l.v37 = sub_1831930(&[0_i64, 0_i64]);
            l.v90 = l.v37;
            let _ = sub_18465d0(&[0_i64, 0_i64]);
            l.v38 = malloc(&[0_i64]);
            return Some(if (l.v38 == 0_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(110);
        }
        110 => {
            let _ = (l.v38, 1_i64);
            let _ = ((l.v38.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v38.wrapping_add(1_i64)), 0_i64);
            l.v89 = l.v38;
            return Some(if (_InterlockedIncrement64(&[l.v38]) <= 0_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(27);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v39 = malloc(&[0_i64]);
            return Some(if (l.v39 == 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(115);
        }
        115 => {
            l.v40 = l.v39;
            let _ = (l.v39, 1_i64);
            let _ = ((l.v39.wrapping_add(1_i64)), l.v2);
            let _ = ((l.v39.wrapping_add(2_i64)), l.v87);
            let _ = ((l.v39.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v39.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v39.wrapping_add(44_i64)), 1_i64);
            let _ = ((l.v39.wrapping_add(45_i64)), 0_i64);
            let _ = ((l.v39.wrapping_add(46_i64)), 1_i64);
            let _ = ((l.v39.wrapping_add(6_i64)), l.v7);
            let _ = ((l.v39.wrapping_add(7_i64)), -1_i64);
            let _ = ((l.v39.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v39.wrapping_add(9_i64)), l.v94);
            let _ = ((l.v39.wrapping_add(10_i64)), l.v36);
            l.v41 = (_mm_loadu_si128(&[(l.v106 as i64)]) as i128);
            let _ = ((l.v39.wrapping_add(88_i64)), _mm_loadu_si128(&[l.memptr]));
            let _ = ((l.v39.wrapping_add(104_i64)), (l.v41 as i64));
            let _ = ((l.v39.wrapping_add(15_i64)), l.v89);
            return Some(if (_InterlockedIncrement64(&[l.v37]) <= 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(27);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v7 = l.v37;
            l.v42 = malloc(&[0_i64]);
            return Some(if (l.v42 == 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(217);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d6250_part3(l: &mut Locals9D6250, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1832060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            let _ = (l.v42, l.v37);
            let _ = ((l.v42.wrapping_add(1_i64)), l.v40);
            let _ = ((l.v42.wrapping_add(2_i64)), 0_i64);
            l.v43 = (sub_1832060(&[0_i64, 0_i64]) as i8);
            l.v45 = l.v44;
            l.v99 = l.v2;
            return Some(if (((l.v43 as i64) & 1_i64) != 0_i64) { 122 } else { 129 });
        }
        122 => {
            return Some(if (_InterlockedDecrement64(&[l.v89]) == 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = sub_1c801d0(&[0_i64]);
            return Some(124);
        }
        124 => {
            return Some(if (_InterlockedDecrement64(&[l.v37]) == 0_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = sub_182f2d0(&[0_i64]);
            return Some(126);
        }
        126 => {
            l.v7 = 0_i64;
            return Some(if ((((l.v45 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v45 & 3_i64) != 0_i64)) { 127 } else { 128 });
        }
        127 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            l.v7 = 0_i64;
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            return Some(if ((posix_memalign(&[l.memptr, 0_i64, 0_i64]) != 0_i64) || ({ let _ = ({ l.v46 = (l.memptr.wrapping_add(0_i64)); (l.v46 as i64) }); ((l.memptr.wrapping_add(0_i64)) == 0_i64) })) { 130 } else { 132 });
        }
        130 => {
            return Some(131);
        }
        131 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(132);
        }
        132 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(64_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(260_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(33_i64)), 0_i64);
            let _ = (l.v46, 0_i64);
            let _ = ((l.v46.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(34_i64)), 8_i64);
            let _ = ((l.v46.wrapping_add(280_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(37_i64)), 8_i64);
            let _ = ((l.v46.wrapping_add(38_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(312_i64)), 1_i64);
            let _ = ((l.v46.wrapping_add(48_i64)), 1_i64);
            let _ = ((l.v46.wrapping_add(49_i64)), 1_i64);
            let _ = ((l.v46.wrapping_add(400_i64)), 0_i64);
            l.v47 = malloc(&[0_i64]);
            return Some(if (l.v47 == 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(36);
        }
        134 => {
            return Some(135);
        }
        135 => {
            let _ = (l.v47, _mm_loadu_si128(&[0_i64]));
            let _ = (((l.v47.wrapping_add(1_i64)).wrapping_add(0_i64)), 100_i64);
            l.v100 = 0_i64;
            l.v101 = 17_i64;
            l.v102 = l.v47;
            l.v103 = 17_i64;
            l.v104 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 136 } else { 198 });
        }
        136 => {
            let _ = strcpy(&[l.memptr, ("RUST_MIN_STACK".as_ptr() as i64)]);
            l.v49 = (_mm_loadl_epi64(&[l.memptr]) as i128);
            l.v50 = (_mm_xor_si128(&[-1_i64, _mm_cmpeq_epi8(&[_mm_unpacklo_epi8(&[(l.v49 as i64), (l.v49 as i64)]), 0_i64])]) as i128);
            l.v51 = (_mm_loadl_epi64(&[(l.memptr.wrapping_add(1_i64))]) as i128);
            l.v52 = (_mm_slli_epi16(&[_mm_unpackhi_epi64(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_shuffle_epi32(&[_mm_unpacklo_epi8(&[(l.v51 as i64), (l.v51 as i64)]), 68_i64]), 0_i64]), _mm_shuffle_epi32(&[(l.v50 as i64), 68_i64])]), (l.v50 as i64)]), 15_i64]) as i128);
            return Some(if ((_mm_movemask_epi8(&[_mm_packs_epi16(&[(l.v52 as i64), (l.v52 as i64)])]) != 255_i64) || ((((((l.memptr.wrapping_add(1_i64)) as u64) >> 40) as u8) as i64) == 0_i64)) { 137 } else { 142 });
        }
        137 => {
            l.v55 = 0_i64;
            return Some(138);
        }
        138 => {
            return Some(if ((((l.v55 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v55 & 3_i64) != 0_i64)) { 139 } else { 140 });
        }
        139 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(140);
        }
        140 => {
            l.v48 = (2097152_i64 as u64);
            return Some(186);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v53 = l.v7;
            let _ = sub_182f320(&[0_i64, 0_i64]);
            l.v54 = l.v90;
            l.v55 = l.ptr;
            return Some(if (l.v90 == -2_i64) { 143 } else { 145 });
        }
        143 => {
            l.v7 = l.v53;
            return Some(138);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(if (l.v90 == -1_i64) { 146 } else { 148 });
        }
        146 => {
            l.v48 = (2097152_i64 as u64);
            return Some(185);
        }
        147 => {
            return Some(148);
        }
        148 => {
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((((l.memptr.wrapping_add(0_i64)) as u32) as i64) != 1_i64) && (((l.v106 as i64).wrapping_add(0_i64)) != 0_i64)) { 149 } else { 192 });
        }
        149 => {
            return Some(if (((l.v106 as i64).wrapping_add(0_i64)) != 1_i64) { 150 } else { 188 });
        }
        150 => {
            l.v56 = ((((((l.v56 as i64) >> 8) << 8) | (((l.memptr.wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(151);
        }
        151 => {
            l.v15 = (if ((l.v56 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            l.v57 = ((l.memptr.wrapping_add(1_i64)).wrapping_add(l.v15));
            return Some(if ((((l.v106 as i64).wrapping_add(0_i64)).wrapping_sub(l.v15)) >= 17_i64) { 152 } else { 164 });
        }
        152 => {
            l.v61 = (l.v15.wrapping_sub(((l.v106 as i64).wrapping_add(0_i64))));
            l.v48 = (0_i64 as u64);
            l.v15 = 10_i64;
            l.v62 = 0_i64;
            return Some(153);
        }
        153 => {
            return Some(if ((l.v62.wrapping_add(l.v61)) != 0_i64) { 154 } else { 163 });
        }
        154 => {
            l.v63 = (10_i64.wrapping_mul((l.v48 as i64)));
            return Some(if (is_mul_ok(&[10_i64, (l.v48 as i64)]) != 0_i64) { 155 } else { 161 });
        }
        155 => {
            l.v64 = ((l.v57.wrapping_add(l.v62)).wrapping_sub(48_i64));
            l.v48 = ((l.v64.wrapping_add(l.v63)) as u64);
            l.v65 = ((if (l.v64 as u64).overflowing_add(l.v63 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v64 <= 9_i64) { 156 } else { 160 });
        }
        156 => {
            l.v62 = (l.v62 as i64).wrapping_add(1_i64) as i64;
            return Some(if (!((l.v65 as i64) != 0_i64)) { 157 } else { 159 });
        }
        157 => {
            return Some(153);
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

// split-helper 5/8 | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d6250_part4(l: &mut Locals9D6250, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(193);
        }
        162 => {
            return Some(153);
        }
        163 => {
            return Some(180);
        }
        164 => {
            return Some(if (((l.v106 as i64).wrapping_add(0_i64)) == l.v15) { 165 } else { 170 });
        }
        165 => {
            l.v48 = (0_i64 as u64);
            return Some(if (l.v54 == 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(185);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(183);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v58 = (l.v15.wrapping_sub(((l.v106 as i64).wrapping_add(0_i64))));
            l.v48 = (0_i64 as u64);
            l.v59 = 0_i64;
            return Some(171);
        }
        171 => {
            return Some(if true { 172 } else { 179 });
        }
        172 => {
            l.v60 = (((l.v57.wrapping_add(l.v59)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v60 as i64) > 9_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(179);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v15 = (5_i64.wrapping_mul((l.v48 as i64)));
            l.v48 = (((l.v60 as i64).wrapping_add((10_i64.wrapping_mul((l.v48 as i64))))) as u64);
            return Some(if ((0_i64.wrapping_add(l.v58)) == 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(181);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(171);
        }
        179 => {
            l.v48 = (2097152_i64 as u64);
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(if (l.v54 != 0_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(183);
        }
        183 => {
            let _ = free(&[0_i64]);
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v7 = l.v53;
            return Some(186);
        }
        186 => {
            let _ = (0_i64, ((l.v48 as i64).wrapping_add(1_i64)));
            return Some(199);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v56 = ((l.memptr.wrapping_add(1_i64)) as i32);
            return Some(if (((l.v56 as i64) != 43_i64) && ((l.v56 as i64) != 45_i64)) { 189 } else { 191 });
        }
        189 => {
            return Some(151);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v48 = (2097152_i64 as u64);
            return Some(if (l.v54 == 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(185);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(183);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v48 = ((0_i64.wrapping_sub(1_i64)) as u64);
            return Some(199);
        }
        199 => {
            l.v66 = 0_i64;
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d6250_part5(l: &mut Locals9D6250, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1831930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1832060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18465d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if (l.v66 == -1_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(105);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v15 = (l.v66.wrapping_add(1_i64));
            l.v67 = l.v66;
            l.v66 = _InterlockedCompareExchange64(&[0_i64, (l.v66.wrapping_add(1_i64)), l.v66]);
            return Some(if (l.v67 != l.v66) { 200 } else { 204 });
        }
        204 => {
            l.v97 = (l.v46.wrapping_add(384_i64));
            l.v96 = (l.v46.wrapping_add(128_i64));
            l.v95 = (l.v46.wrapping_add(256_i64));
            l.v98 = ((l.v48 as i64) as u64);
            l.v68 = sub_1831930(&[0_i64, 0_i64]);
            let _ = ((l.memptr.wrapping_add(0_i64)), l.v68);
            let _ = sub_18465d0(&[0_i64, 0_i64]);
            l.v69 = malloc(&[0_i64]);
            return Some(if (l.v69 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(109);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v70 = l.v69;
            l.v88 = l.v46;
            l.v71 = l.v68;
            l.v72 = l.v45;
            l.v73 = l.v94;
            let _ = (l.v69, 1_i64);
            let _ = ((l.v69.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v69]) <= 0_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(27);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v74 = l.v7;
            l.v75 = malloc(&[0_i64]);
            return Some(if (l.v75 == 0_i64) { 211 } else { 212 });
        }
        211 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(212);
        }
        212 => {
            l.v76 = l.v75;
            let _ = ((l.v75.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v75.wrapping_add(1_i64)), l.v88);
            let _ = (((l.v75.wrapping_add(1_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = (((l.v75.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v99);
            let _ = (((l.v75.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v93);
            let _ = (((l.v75.wrapping_add(2_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v75.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v73);
            let _ = (((l.v75.wrapping_add(3_i64)).wrapping_add(1_i64)), l.v74);
            let _ = (((l.v75.wrapping_add(4_i64)).wrapping_add(0_i64)), l.v89);
            let _ = (((l.v75.wrapping_add(4_i64)).wrapping_add(1_i64)), l.v72);
            l.v77 = (_mm_loadu_si128(&[l.v116]) as i128);
            let _ = ((l.v75.wrapping_add(5_i64)), _mm_loadu_si128(&[(l.v115 as i64)]));
            let _ = ((l.v75.wrapping_add(6_i64)), (l.v77 as i64));
            let _ = (((l.v75.wrapping_add(7_i64)).wrapping_add(0_i64)), l.v70);
            return Some(if (_InterlockedIncrement64(&[l.v71]) <= 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(27);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v78 = malloc(&[0_i64]);
            return Some(if (l.v78 == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(217);
        }
        217 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(218);
        }
        218 => {
            let _ = (l.v78, l.v71);
            let _ = ((l.v78.wrapping_add(1_i64)), l.v76);
            let _ = ((l.v78.wrapping_add(2_i64)), 0_i64);
            l.v79 = (sub_1832060(&[0_i64, 0_i64]) as i8);
            l.v81 = ((l.v80 as i64) as u64);
            return Some(if (((l.v79 as i64) & 1_i64) == 0_i64) { 219 } else { 270 });
        }
        219 => {
            return Some(if (0_i64 <= 2_i64) { 220 } else { 224 });
        }
        220 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(230);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(236);
        }
        224 => {
            l.v109 = 3_i64;
            l.v110 = 0_i64;
            l.v111 = 19_i64;
            l.v113 = 0_i64;
            l.v114 = 77_i64;
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            l.v106 = (0_i64 as i128);
            l.v107 = 0_i64;
            l.v108 = 30_i64;
            l.v112 = 639950127105_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 225 } else { 226 });
        }
        225 => {
            let _ = (0_i64, 0_i64);
            return Some(226);
        }
        226 => {
            l.v84 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 227 } else { 228 });
        }
        227 => {
            l.v84 = 0_i64;
            return Some(228);
        }
        228 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 229 } else { 235 });
        }
        229 => {
            return Some(230);
        }
        230 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(238);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(244);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 237 } else { 243 });
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v85 = ((if sub_220540(&[]) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 != 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(246);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d6250_part6(l: &mut Locals9D6250, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _interlockedbittestandset64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pthread_detach = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9ce7f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d71c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(248);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v85 = (0_i64 != 0_i64);
            return Some(if (0_i64 != 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(246);
        }
        246 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.memptr.wrapping_add(1_i64)) as u8) as i64), (l.v85 as i64));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(if (0_i64 != -1_i64) { 249 } else { 250 });
        }
        249 => {
            let _ = sub_9d71c0(&[0_i64, 0_i64]);
            return Some(250);
        }
        250 => {
            let _ = (0_i64, 1_i64);
            let _ = (0_i64, l.v88);
            return Some(if ((!((l.v85 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 251 } else { 252 });
        }
        251 => {
            let _ = (0_i64, 1_i64);
            return Some(252);
        }
        252 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 253 } else { 261 });
        }
        253 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            l.result = (pthread_detach(&[0_i64]) as i8);
            return Some(if (_InterlockedDecrement64(&[l.v71]) == 0_i64) { 254 } else { 260 });
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.result = (sub_182f2d0(&[0_i64]) as i8);
            return Some(if (_InterlockedDecrement64(&[l.v70]) != 0_i64) { 256 } else { 258 });
        }
        256 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        257 => {
            return Some(258);
        }
        258 => {
            l._ret = (sub_1c801d0(&[0_i64]) as i8);
            return None;
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(265);
        }
        261 => {
            l.result = (pthread_detach(&[0_i64]) as i8);
            return Some(if (_InterlockedDecrement64(&[l.v71]) == 0_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(255);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(if (_InterlockedDecrement64(&[l.v70]) != 0_i64) { 266 } else { 268 });
        }
        266 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        267 => {
            return Some(268);
        }
        268 => {
            l._ret = (sub_1c801d0(&[0_i64]) as i8);
            return None;
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(if (_InterlockedDecrement64(&[l.v70]) == 0_i64) { 271 } else { 272 });
        }
        271 => {
            let _ = sub_1c801d0(&[0_i64]);
            return Some(272);
        }
        272 => {
            return Some(if (_InterlockedDecrement64(&[l.v71]) == 0_i64) { 273 } else { 274 });
        }
        273 => {
            let _ = sub_182f2d0(&[0_i64]);
            return Some(274);
        }
        274 => {
            return Some(if (((((l.v81 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v81 as i64) & 3_i64) != 0_i64)) { 275 } else { 276 });
        }
        275 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(276);
        }
        276 => {
            l.result = (l.v97 as i8);
            return Some(if (_InterlockedDecrement64(&[l.v97]) == 0_i64) { 277 } else { 283 });
        }
        277 => {
            return Some(if (!(_interlockedbittestandset64(&[l.v96, 0_i64]) != 0_i64)) { 278 } else { 279 });
        }
        278 => {
            let _ = sub_9ce7f0(&[0_i64]);
            return Some(279);
        }
        279 => {
            l.result = ((l.v88.wrapping_add(400_i64)) as i8);
            let _ = ((l.v88.wrapping_add(400_i64)), 1_i64);
            return Some(if ((l.result as i64) != 0_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x9d6250 | source=crates/kr-clipboard/src/lib.rs:150 | blocks=280..285
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d6250_part7(l: &mut Locals9D6250, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_9d6180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), l.v88);
            l._ret = (sub_9d6180(&[0_i64]) as i8);
            return None;
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        284 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9d6250 | size=3938B | source=crates/kr-clipboard/src/lib.rs:150
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9d6250(mut a1: i64) -> i8 {
    let mut l = Locals9D6250 {
        a1,
        memptr: 0_i64,
        ptr: 0_i64,
        result: 0_i8,
        v1: 0_i64,
        v10: 0_i8,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i8,
        v106: 0_i128,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i128,
        v18: 0_i128,
        v19: 0_i128,
        v2: 0_i64,
        v20: 0_i128,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i32,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u32,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: false,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i8,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i32,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_u32,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: false,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i8,
        v8: 0_i64,
        v80: 0_u64,
        v81: 0_u64,
        v84: 0_i64,
        v85: false,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9d6250_part0(&mut l, _pc),
            1 => sub_9d6250_part1(&mut l, _pc),
            2 => sub_9d6250_part2(&mut l, _pc),
            3 => sub_9d6250_part3(&mut l, _pc),
            4 => sub_9d6250_part4(&mut l, _pc),
            5 => sub_9d6250_part5(&mut l, _pc),
            6 => sub_9d6250_part6(&mut l, _pc),
            7 => sub_9d6250_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=297 | chunks=8
#[allow(dead_code)]
struct Locals9D8C60 {
    a1: i64,
    a2: i64,
    a3: i64,
    fd: i64,
    ptr: i64,
    result: i64,
    src: i64,
    v10: i64,
    v11: i64,
    v12: i32,
    v13: i64,
    v14: bool,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: u64,
    v19: i32,
    v20: i64,
    v21: i64,
    v22: i64,
    v24: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i32,
    v31: i64,
    v32: u8,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: i32,
    v38: i64,
    v39: u64,
    v4: i64,
    v40: u8,
    v41: i64,
    v42: i64,
    v43: u64,
    v45: i64,
    v46: i32,
    v47: u64,
    v48: i64,
    v49: i64,
    v5: bool,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v55: i64,
    v56: i64,
    v57: i8,
    v58: i32,
    v59: i128,
    v6: i64,
    v60: i64,
    v62: i32,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: bool,
    v70: i64,
    v71: i64,
    v72: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v8: i64,
    v9: bool,
    _ret: i64,
}

// split-helper 1/8 | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d8c60_part0(l: &mut Locals9D8C60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v4 = l.a2;
            l.src = l.a1;
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 1 } else { 9 });
        }
        1 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 2 } else { 8 });
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v5 = (0_i64 != 0_i64);
            return Some(if (0_i64 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(17);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v64 = 0_i64;
            l.v65 = (((((l.v65 as i64) >> 8) << 8) | (((l.v5 as i64) as u8) as i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(8);
        }
        8 => {
            return Some(13);
        }
        9 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(3);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v5 = ((if sub_220540(&[]) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 != 0_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(7);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v6 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 18 } else { 39 });
        }
        18 => {
            return Some(if ((!((l.v5 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 19 } else { 20 });
        }
        19 => {
            let _ = (0_i64, 1_i64);
            return Some(20);
        }
        20 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 21 } else { 25 });
        }
        21 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(84);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(29);
        }
        25 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(84);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(88);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v12 = (0_i64 as i32);
            return Some(if (0_i64 != 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(90);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(92);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v3 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 40 } else { 45 });
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d8c60_part1(l: &mut Locals9D8C60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d4a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d71c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d9bf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (_InterlockedIncrement64(&[(0_i64.wrapping_add(512_i64))]) > 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(55);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            let _ = sub_220520(&[]);
            return Some(45);
        }
        45 => {
            l.v7 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            return Some(if (0_i64 != 1_i64) { 46 } else { 51 });
        }
        46 => {
            l.v26 = _InterlockedIncrement64(&[(0_i64.wrapping_add(112_i64))]);
            return Some(if (!((((if (l.v26 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[l.v6, 1_i64])) | (if (l.v26 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 47 } else { 49 });
        }
        47 => {
            return Some(55);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(44);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v8 = _InterlockedIncrement64(&[(0_i64.wrapping_add(384_i64))]);
            return Some(if ((((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v7 as i64)) | (if (l.v8 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(44);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(if ((!((l.v5 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 56 } else { 57 });
        }
        56 => {
            let _ = (0_i64, 1_i64);
            return Some(57);
        }
        57 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 58 } else { 62 });
        }
        58 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            l.v9 = ((if (l.v4 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v4 < 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(204);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(66);
        }
        62 => {
            l.v9 = ((if (l.v4 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v4 < 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(204);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if ((l.v9 as i64) != 0_i64) { 67 } else { 68 });
        }
        67 => {
            l.v11 = 1_i64;
            return Some(72);
        }
        68 => {
            l.v10 = malloc(&[0_i64]);
            return Some(if (l.v10 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(201);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v11 = l.v10;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(72);
        }
        72 => {
            l.v64 = l.v4;
            l.v65 = l.v11;
            l.v66 = l.v4;
            let _ = sub_9d9bf0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -2_i64) { 73 } else { 75 });
        }
        73 => {
            l._ret = sub_9d71c0(&[0_i64, 0_i64]);
            return None;
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 76 } else { 80 });
        }
        76 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = sub_9d4a70(&[(0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(79);
        }
        78 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d8c60_part2(l: &mut Locals9D8C60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20aef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d71c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d9bf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_9d71c0(&[0_i64, 0_i64]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(30);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(34);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v37 = ((((((l.v37 as i64) >> 8) << 8) | ((sub_220540(&[]) as u8) as i64))) as i32);
            l.v12 = ((l.v37 as i64) as i32);
            l.v12 = ((((((l.v12 as i64) >> 8) << 8) | ((((l.v37 as i64) ^ 1_i64) as u8) as i64))) as i32);
            return Some(if (0_i64 != 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v64 = 0_i64;
            l.v65 = (((((l.v65 as i64) >> 8) << 8) | (((l.v12 as i64) as u8) as i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v13 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 93 } else { 205 });
        }
        93 => {
            l.v14 = ((if (l.v4 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v4 >= 0_i64) { 94 } else { 203 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 96 } else { 194 });
        }
        96 => {
            l.v16 = 1_i64;
            l.v17 = malloc(&[0_i64]);
            return Some(if (l.v17 != 0_i64) { 97 } else { 191 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v3 = l.v17;
            l.v19 = ((l.v13.wrapping_add(192_i64)) as i32);
            let _ = (l.v3, l.v4);
            let _ = ((l.v3.wrapping_add(8_i64)), l.v16);
            let _ = ((l.v3.wrapping_add(16_i64)), l.v4);
            let _ = ((l.v3.wrapping_add(24_i64)), (l.v19 as i64));
            return Some(if ((l.v13.wrapping_add(814_i64)) != 0_i64) { 99 } else { 108 });
        }
        99 => {
            l.v20 = malloc(&[0_i64]);
            return Some(if (l.v20 != 0_i64) { 100 } else { 105 });
        }
        100 => {
            l.v21 = l.v20;
            let _ = qmemcpy(&[l.v20, ("The clipboard handler thread seems to have stopped. Logging messages may reveal the cause. (See the `log` crate.)".as_ptr() as i64), 113_i64]);
            return Some(if (l.v3 != 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v3.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(102);
        }
        102 => {
            let _ = free(&[0_i64]);
            l.v22 = 113_i64;
            return Some(103);
        }
        103 => {
            let _ = free(&[0_i64]);
            return Some(178);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = sub_9d9bf0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v62 = ((l.v13.wrapping_add(126_i64)) as i32);
            return Some(if (_InterlockedCompareExchange64(&[(l.v13.wrapping_add(64_i64)), 8_i64, 0_i64]) != 0_i64) { 110 } else { 114 });
        }
        110 => {
            let _ = sub_20aef0(&[(0_i64.wrapping_add(64_i64)), 0_i64]);
            l.v27 = (l.v13.wrapping_add(65_i64));
            l.v58 = ((l.v12 as i64) as i32);
            return Some(if (l.v27 == -1_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(127);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(118);
        }
        114 => {
            l.v27 = (l.v13.wrapping_add(65_i64));
            l.v58 = ((l.v12 as i64) as i32);
            return Some(if (l.v27 == -1_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(127);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v76 = l.v27;
            l.v63 = (l.v13.wrapping_add(66_i64));
            l.v28 = (l.v13.wrapping_add(67_i64));
            return Some(if (l.v28 != 0_i64) { 119 } else { 124 });
        }
        119 => {
            l.v29 = (l.v63.wrapping_add(8_i64));
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d8c60_part3(l: &mut Locals9D8C60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb7610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20a940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3132c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3133e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_313520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v29.wrapping_sub(1_i64)) != 0_i64) { 121 } else { 122 });
        }
        121 => {
            let _ = free(&[0_i64]);
            return Some(122);
        }
        122 => {
            l.v29 = (l.v29 as i64).wrapping_add(4_i64);
            l.v28 = (l.v28 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v28 != 0_i64) { 120 } else { 123 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(if (l.v76 != 0_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = free(&[0_i64]);
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            let _ = ((l.v13.wrapping_add(65_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(66_i64)), l.v3);
            let _ = ((l.v13.wrapping_add(67_i64)), 1_i64);
            l.v30 = ((l.v13.wrapping_add(184_i64)) as i32);
            l.v31 = malloc(&[0_i64]);
            return Some(if (l.v31 == 0_i64) { 128 } else { 129 });
        }
        128 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(129);
        }
        129 => {
            l.v21 = l.v31;
            let _ = (l.v31, 262166_i64);
            let _ = ((l.v31.wrapping_add(1_i64)), (l.v62 as i64));
            let _ = ((l.v31.wrapping_add(2_i64)), (l.v30 as i64));
            let _ = ((l.v31.wrapping_add(3_i64)), 0_i64);
            l.v64 = 0_i64;
            l.v65 = l.v31;
            l.v66 = 16_i64;
            l.v67 = 0_i64;
            l.v68 = 0_i64;
            l.v69 = 0_i64;
            let _ = ((l.v59 as i64), l.v31);
            let _ = (((l.v59 as i64).wrapping_add(1_i64)), 16_i64);
            let _ = sub_313520(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v32 = ((l.ptr.wrapping_add(0_i64)) as u8);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 130 } else { 155 });
        }
        130 => {
            l.v33 = (l.ptr.wrapping_add(1_i64));
            let _ = free(&[0_i64]);
            l.v22 = -9223372036854775806_i64;
            return Some(if ((l.v32 as i64) >= 6_i64) { 131 } else { 140 });
        }
        131 => {
            return Some(match (l.v33 & 3_i64) {
                0_i64 => 133, /* unrecovered variant at 0x9d8c60 */
                2_i64 => 134, /* unrecovered variant at 0x9d8c60 */
                3_i64 => 135, /* unrecovered variant at 0x9d8c60 */
                1_i64 => 137, /* unrecovered variant at 0x9d8c60 */
                _ => 139, /* unrecovered default arm at 0x9d8c60 */
            });
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(139);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(160);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v36 = _InterlockedCompareExchange64(&[(l.v13.wrapping_add(64_i64)), 0_i64, 8_i64]);
            l.v12 = ((((((l.v12 as i64) >> 8) << 8) | (((l.v58 as i64) as u8) as i64))) as i32);
            return Some(if (l.v36 == 8_i64) { 142 } else { 146 });
        }
        142 => {
            return Some(if (l.v22 < -9223372036854775804_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(178);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(150);
        }
        146 => {
            let _ = sub_20a940(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(512_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v22 < -9223372036854775804_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(178);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if ((l.v22.wrapping_add(1_i64)) < 2_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(178);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(103);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v38 = (l.ptr.wrapping_add(1_i64));
            let _ = free(&[0_i64]);
            let _ = sub_3132c0(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            let _ = sub_3133e0(&[0_i64, (0_i64.wrapping_add(16_i64))]);
            return Some(if ((l.v59 as i64) != 255_i64) { 156 } else { 163 });
        }
        156 => {
            l.v40 = ((l.v59 as i64) as u8);
            l.v33 = ((l.v59 as i64).wrapping_add(1_i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v55, 0_i64);
            l.v66 = 1610612768_i64;
            l.v64 = l.ptr;
            l.v65 = 0_i64;
            return Some(if (sub_1cb7610(&[0_i64, 0_i64]) != 0_i64) { 157 } else { 158 });
        }
        157 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(158);
        }
        158 => {
            l.v22 = (l.ptr.wrapping_add(0_i64));
            l.v21 = (l.ptr.wrapping_add(1_i64));
            return Some(if (((l.v40 as i64) >= 6_i64) && ((((l.v33 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v33 & 3_i64) != 0_i64))) { 159 } else { 161 });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d8c60_part4(l: &mut Locals9D8C60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2095e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20a940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20b680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(161);
        }
        161 => {
            return Some(141);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(if (_InterlockedCompareExchange8(&[(l.v13.wrapping_add(544_i64)), 1_i64, 0_i64]) != 0_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = sub_209890(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(544_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(165);
        }
        165 => {
            let _ = ((l.v13.wrapping_add(69_i64)), sub_18308d0(&[0_i64]));
            let _ = ((l.v13.wrapping_add(140_i64)), l.v41);
            l.v43 = ((l.v13.wrapping_add(71_i64)) as u64);
            l.v12 = ((((((l.v12 as i64) >> 8) << 8) | (((l.v58 as i64) as u8) as i64))) as i32);
            return Some(if ((l.v43 as i64) != 0_i64) { 166 } else { 170 });
        }
        166 => {
            let _ = sub_20b680(&[(0_i64.wrapping_add(568_i64))]);
            return Some(if (_InterlockedCompareExchange8(&[(l.v13.wrapping_add(544_i64)), 0_i64, 1_i64]) == 1_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(175);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(174);
        }
        170 => {
            return Some(if (_InterlockedCompareExchange8(&[(l.v13.wrapping_add(544_i64)), 0_i64, 1_i64]) == 1_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(175);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            let _ = sub_2095e0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(544_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(175);
        }
        175 => {
            l.v22 = -1_i64;
            return Some(if (_InterlockedCompareExchange64(&[(l.v13.wrapping_add(64_i64)), 0_i64, 8_i64]) != 8_i64) { 176 } else { 177 });
        }
        176 => {
            let _ = sub_20a940(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v13.wrapping_add(512_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(if (((l.v12 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 179 } else { 180 });
        }
        179 => {
            let _ = (0_i64, 1_i64);
            return Some(180);
        }
        180 => {
            l.result = _InterlockedExchange(&[0_i64, 0_i64]);
            return Some(if (l.result == 2_i64) { 181 } else { 185 });
        }
        181 => {
            l.result = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(if (l.v22 == -1_i64) { 182 } else { 184 });
        }
        182 => {
            l._ret = l.result;
            return None;
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(189);
        }
        185 => {
            return Some(if (l.v22 == -1_i64) { 186 } else { 188 });
        }
        186 => {
            l._ret = l.result;
            return None;
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(228);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(109);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v15 = malloc(&[0_i64]);
            return Some(if (l.v15 != 0_i64) { 195 } else { 200 });
        }
        195 => {
            l.v16 = l.v15;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            l.v17 = malloc(&[0_i64]);
            return Some(if (l.v17 != 0_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(98);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(192);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d8c60_part5(l: &mut Locals9D8C60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1839030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1839140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_183bf00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_314310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3169f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_319f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9da9f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(106);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, l.a3]);
            return Some(205);
        }
        205 => {
            let _ = sub_3169f0(&[0_i64]);
            return Some(if ((l.v59 as i64) == -1_i64) { 206 } else { 215 });
        }
        206 => {
            l.v13 = ((l.v59 as i64).wrapping_add(1_i64));
            l.a1 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 207 } else { 210 });
        }
        207 => {
            let _ = sub_319f20(&[]);
            return Some(if (_InterlockedDecrement64(&[0_i64]) == 0_i64) { 208 } else { 209 });
        }
        208 => {
            let _ = sub_314310(&[0_i64]);
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            let _ = (0_i64, l.v13);
            l.v14 = ((if (l.v4 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v4 >= 0_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(95);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(204);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = (l.v55, l.v60);
            let _ = (l.ptr, (l.v59 as i64));
            return Some(if (0_i64 > 1_i64) { 216 } else { 221 });
        }
        216 => {
            let _ = ((l.v77.wrapping_add(0_i64)), l.ptr);
            let _ = ((l.v77.wrapping_add(1_i64)), 0_i64);
            l.v70 = 2_i64;
            l.v71 = 0_i64;
            l.v72 = 19_i64;
            l.v74 = 0_i64;
            l.v75 = l.v77;
            l.v64 = 0_i64;
            l.v65 = 0_i64;
            l.v66 = 19_i64;
            l.v67 = 0_i64;
            l.v68 = 0_i64;
            l.v69 = 30_i64;
            let _ = (l.fd, 687194767361_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 217 } else { 218 });
        }
        217 => {
            let _ = (0_i64, 0_i64);
            return Some(218);
        }
        218 => {
            l.v24 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 219 } else { 220 });
        }
        219 => {
            l.v24 = 0_i64;
            return Some(220);
        }
        220 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(221);
        }
        221 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) > 0_i64) { 222 } else { 223 });
        }
        222 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(223);
        }
        223 => {
            return Some(if (((l.v12 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 224 } else { 225 });
        }
        224 => {
            let _ = (0_i64, 1_i64);
            return Some(225);
        }
        225 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 226 } else { 227 });
        }
        226 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            let _ = sub_1839140(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.fd.wrapping_add(0_i64)) == 3_i64) { 229 } else { 230 });
        }
        229 => {
            let _ = close(&[(0_i64.wrapping_add(1_i64))]);
            return Some(230);
        }
        230 => {
            let _ = ((l.fd.wrapping_add(0_i64)), 2_i64);
            let _ = sub_183bf00(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 231 } else { 254 });
        }
        231 => {
            return Some(if (((((l.ptr.wrapping_add(1_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.ptr.wrapping_add(1_i64)) & 3_i64) != 0_i64)) { 232 } else { 233 });
        }
        232 => {
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(233);
        }
        233 => {
            let _ = sub_9da9f0(&[0_i64]);
            let _ = sub_1839140(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_1839030(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_1839030(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.fd.wrapping_add(0_i64)) == 3_i64) { 234 } else { 235 });
        }
        234 => {
            let _ = close(&[(0_i64.wrapping_add(1_i64))]);
            return Some(235);
        }
        235 => {
            let _ = ((l.fd.wrapping_add(0_i64)), 2_i64);
            let _ = sub_183bf00(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 236 } else { 253 });
        }
        236 => {
            return Some(if (((((l.ptr.wrapping_add(1_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.ptr.wrapping_add(1_i64)) & 3_i64) != 0_i64)) { 237 } else { 238 });
        }
        237 => {
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(238);
        }
        238 => {
            let _ = sub_9da9f0(&[0_i64]);
            let _ = sub_1839140(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_1839030(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_1839030(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.fd.wrapping_add(0_i64)) == 3_i64) { 239 } else { 240 });
        }
        239 => {
            let _ = close(&[(0_i64.wrapping_add(1_i64))]);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d8c60_part6(l: &mut Locals9D8C60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __errno_location = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_183bf00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9da9f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let write = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = ((l.fd.wrapping_add(0_i64)), 2_i64);
            let _ = sub_183bf00(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 241 } else { 252 });
        }
        241 => {
            return Some(if (((((l.ptr.wrapping_add(1_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.ptr.wrapping_add(1_i64)) & 3_i64) != 0_i64)) { 242 } else { 243 });
        }
        242 => {
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(243);
        }
        243 => {
            let _ = sub_9da9f0(&[0_i64]);
            l.result = 0_i64;
            return Some(if (0_i64 >= 2_i64) { 244 } else { 250 });
        }
        244 => {
            l.v70 = 2_i64;
            l.v71 = 0_i64;
            l.v72 = 19_i64;
            l.v74 = 0_i64;
            l.v75 = (0_i64.wrapping_add(1_i64));
            l.v64 = 0_i64;
            l.v65 = 0_i64;
            l.v66 = 19_i64;
            l.v67 = 0_i64;
            l.v68 = 0_i64;
            l.v69 = 30_i64;
            let _ = (l.fd, 798863917057_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 245 } else { 246 });
        }
        245 => {
            let _ = (0_i64, 0_i64);
            return Some(246);
        }
        246 => {
            l.v45 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 247 } else { 248 });
        }
        247 => {
            l.v45 = 0_i64;
            return Some(248);
        }
        248 => {
            l._ret = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return None;
        }
        249 => {
            return Some(250);
        }
        250 => {
            l._ret = l.result;
            return None;
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v46 = ((l.v55.wrapping_add(1_i64)) as i32);
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), ((((l.ptr.wrapping_add(0_i64)) as u64) >> 32) as i64));
            let _ = ((l.ptr.wrapping_add(4_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = (((((l.ptr.wrapping_add(1_i64)) as u64) >> 32) as i64), (l.v55.wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[(l.v55.wrapping_add(1_i64)), l.v56]);
            let _ = ((l.v55.wrapping_add(0_i64)), -1_i64);
            return Some(if ((l.v46 as i64) == -1_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(285);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(if (l.v4 == 0_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(284);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(if true { 262 } else { 275 });
        }
        262 => {
            l.v47 = (write(&[0_i64, 0_i64, 0_i64]) as u64);
            return Some(if ((l.v47 as i64) != -1_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(275);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v48 = __errno_location(&[]);
            return Some(if (0_i64 != 0_i64) { 266 } else { 267 });
        }
        266 => {
            let _ = (0_i64, 0_i64);
            return Some(267);
        }
        267 => {
            return Some(if (0_i64 == 0_i64) { 268 } else { 270 });
        }
        268 => {
            l.v49 = ((l.v48.wrapping_shl((32_i64 as u32))) | 2_i64);
            return Some(281);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(if (l.v4 == 0_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(284);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(261);
        }
        275 => {
            return Some(if ((l.v47 as i64) != 0_i64) { 276 } else { 280 });
        }
        276 => {
            return Some(if (l.v4 < (l.v47 as i64)) { 277 } else { 278 });
        }
        277 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(278);
        }
        278 => {
            l.src = (l.src.wrapping_add((l.v47 as i64)));
            l.v4 = (l.v4 as i64).wrapping_sub((l.v47 as i64));
            return Some(271);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x9d8c60 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=280..297
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9d8c60_part7(l: &mut Locals9D8C60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18376d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9da9f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v49 = 0_i64;
            return Some(281);
        }
        281 => {
            return Some(if ((((l.v49 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v49 & 3_i64) != 0_i64)) { 282 } else { 283 });
        }
        282 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            let _ = close(&[0_i64]);
            return Some(285);
        }
        285 => {
            let _ = ((l.v55.wrapping_add(0_i64)), -1_i64);
            let _ = sub_18376d0(&[0_i64, 0_i64]);
            return Some(if (((l.v59 as i64) != 0_i64) && ((((BYTE8(&[(l.v59 as i64)]) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((BYTE8(&[(l.v59 as i64)]) & 3_i64) != 0_i64))) { 286 } else { 287 });
        }
        286 => {
            let _ = (({ let _ = (0_i64, [((l.v59 as i64).wrapping_add(1_i64))]); 0_i64 }).wrapping_sub(1_i64));
            return Some(287);
        }
        287 => {
            return Some(if (((((l.ptr.wrapping_add(1_i64)) as u64) >> 32) as i64) != -1_i64) { 288 } else { 289 });
        }
        288 => {
            let _ = close(&[({ let _ = (0_i64, [(l.ptr.wrapping_add(1_i64))]); 0_i64 })]);
            return Some(289);
        }
        289 => {
            return Some(if ((l.v55.wrapping_add(0_i64)) != -1_i64) { 290 } else { 291 });
        }
        290 => {
            let _ = close(&[(0_i64.wrapping_add(0_i64))]);
            return Some(291);
        }
        291 => {
            return Some(if ((l.v55.wrapping_add(1_i64)) != -1_i64) { 292 } else { 293 });
        }
        292 => {
            let _ = close(&[(0_i64.wrapping_add(1_i64))]);
            return Some(293);
        }
        293 => {
            return Some(if ((l.v56.wrapping_add(0_i64)) != -1_i64) { 294 } else { 295 });
        }
        294 => {
            let _ = close(&[(0_i64.wrapping_add(0_i64))]);
            return Some(295);
        }
        295 => {
            l._ret = sub_9da9f0(&[0_i64]);
            return None;
        }
        296 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9d8c60 | size=3982B | source=crates/kr-clipboard/src/lib.rs:155
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9d8c60(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = Locals9D8C60 {
        a1,
        a2,
        a3,
        fd: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i32,
        v13: 0_i64,
        v14: false,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i32,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v24: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i32,
        v31: 0_i64,
        v32: 0_u8,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i32,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0_i64,
        v40: 0_u8,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v45: 0_i64,
        v46: 0_i32,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_i64,
        v5: false,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i8,
        v58: 0_i32,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v62: 0_i32,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: false,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v8: 0_i64,
        v9: false,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9d8c60_part0(&mut l, _pc),
            1 => sub_9d8c60_part1(&mut l, _pc),
            2 => sub_9d8c60_part2(&mut l, _pc),
            3 => sub_9d8c60_part3(&mut l, _pc),
            4 => sub_9d8c60_part4(&mut l, _pc),
            5 => sub_9d8c60_part5(&mut l, _pc),
            6 => sub_9d8c60_part6(&mut l, _pc),
            7 => sub_9d8c60_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=779 | chunks=20
#[allow(dead_code)]
struct Locals9DB7F0 {
    a1: i64,
    dest: i64,
    i: u32,
    memptr: i64,
    n: i64,
    p_rem: i64,
    ptr: i64,
    result: i64,
    src: i128,
    tv_nsec: u32,
    v1: i64,
    v10: u64,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: u64,
    v115: i32,
    v116: i64,
    v117: i64,
    v118: i32,
    v119: i64,
    v120: u64,
    v121: i128,
    v122: bool,
    v123: i64,
    v124: i128,
    v125: u64,
    v126: i32,
    v128: i64,
    v13: i64,
    v130: i64,
    v131: i32,
    v132: u64,
    v133: i64,
    v134: i64,
    v135: i32,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i32,
    v141: u64,
    v142: i64,
    v143: i64,
    v145: i64,
    v146: u64,
    v147: i32,
    v148: i64,
    v149: i64,
    v15: u32,
    v150: u32,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: u32,
    v156: i64,
    v157: u64,
    v158: u64,
    v159: i64,
    v16: u64,
    v160: i16,
    v161: i8,
    v162: i64,
    v164: u64,
    v165: u64,
    v166: i32,
    v167: i64,
    v168: i64,
    v169: i32,
    v17: i32,
    v170: u64,
    v171: i32,
    v172: i8,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i32,
    v18: i32,
    v180: u64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: bool,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i8,
    v19: i32,
    v190: u64,
    v191: i32,
    v192: u64,
    v193: i64,
    v194: i64,
    v195: u64,
    v196: u8,
    v198: u64,
    v199: i128,
    v2: i64,
    v20: u32,
    v200: u64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i32,
    v206: i64,
    v207: u64,
    v208: i64,
    v209: i64,
    v21: i32,
    v210: i64,
    v211: i128,
    v212: u32,
    v213: u32,
    v214: i32,
    v215: u32,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: u32,
    v220: i64,
    v221: u64,
    v222: i64,
    v223: u64,
    v224: i64,
    v225: i64,
    v226: u64,
    v227: i64,
    v228: i64,
    v229: i8,
    v230: i8,
    v231: u64,
    v232: i8,
    v233: i64,
    v234: i64,
    v235: i8,
    v236: u32,
    v237: i64,
    v238: i64,
    v239: i64,
    v240: i64,
    v243: i64,
    v244: u64,
    v245: i128,
    v246: i64,
    v249: i128,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i128,
    v255: i64,
    v256: i128,
    v257: i64,
    v258: u64,
    v259: u64,
    v26: u32,
    v260: i64,
    v261: i32,
    v262: i8,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i32,
    v273: i16,
    v274: i32,
    v275: u64,
    v276: i64,
    v277: i64,
    v278: i64,
    v28: i64,
    v280: u64,
    v282: i64,
    v284: i128,
    v285: i128,
    v286: i128,
    v287: i128,
    v288: i128,
    v289: i128,
    v29: i64,
    v290: i128,
    v291: i64,
    v292: i128,
    v293: i128,
    v294: i128,
    v295: i128,
    v296: i128,
    v297: i128,
    v298: i128,
    v299: i64,
    v3: i64,
    v30: i64,
    v300: i128,
    v301: i32,
    v302: i32,
    v303: i128,
    v304: i64,
    v305: i128,
    v306: i128,
    v309: i64,
    v31: i32,
    v311: i32,
    v312: i8,
    v313: u64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i32,
    v32: i64,
    v33: i32,
    v34: u64,
    v35: u64,
    v38: i64,
    v39: i64,
    v4: bool,
    v41: u32,
    v42: i32,
    v43: u32,
    v44: u64,
    v45: i64,
    v46: u64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: u64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: u64,
    v62: i32,
    v63: i32,
    v64: i64,
    v65: i64,
    v67: i32,
    v68: i32,
    v69: i32,
    v7: bool,
    v70: i64,
    v72: u64,
    v73: bool,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v82: i32,
    v83: i64,
    v84: u64,
    v85: i64,
    v86: i64,
    v87: u32,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: u64,
    v93: u32,
    v94: i64,
    v95: u32,
    v96: bool,
    v97: i64,
    v98: u8,
    v99: i64,
    _ret: i64,
}

// split-helper 1/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part0(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __time_t tv_sec;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // _BOOL8 v40;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __syscall_slong_t v66;
            // __syscall_slong_t v71;
            // __syscall_slong_t v74;
            // __syscall_slong_t v75;
            // __syscall_slong_t v81;
            // __time_t v114;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64, 0_i64]); 0_i64 });
            // __time_t v129;
            // __time_t v140;
            // __time_t v144;
            // __time_t v155;
            // __time_t v163;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __time_t v197;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __time_t v241;
            // __time_t v242;
            // struct timespec rem;
            // __time_t v267;
            // __syscall_slong_t v279;
            l.v271 = l.a1;
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_220730(&[0_i64]);
            return Some(2);
        }
        2 => {
            l.v2 = -9223372036854775808_i64;
            l.v3 = 9223372036854775807_i64;
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 3 } else { 8 });
        }
        3 => {
            l.v4 = (0_i64 != 0_i64);
            return Some(if (0_i64 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(12);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.memptr.wrapping_add(1_i64)) as u8) as i64), (l.v4 as i64));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(8);
        }
        8 => {
            l.v4 = ((if sub_220540(&[]) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 != 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(7);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v5 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 13 } else { 34 });
        }
        13 => {
            return Some(if ((!((l.v4 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 14 } else { 15 });
        }
        14 => {
            let _ = (0_i64, 1_i64);
            return Some(15);
        }
        15 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 16 } else { 20 });
        }
        16 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(255);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(24);
        }
        20 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(255);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(259);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v31 = (0_i64 as i32);
            return Some(if (0_i64 != 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(261);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(263);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v6 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 35 } else { 40 });
        }
        35 => {
            return Some(if (_InterlockedIncrement64(&[(0_i64.wrapping_add(512_i64))]) > 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(50);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = sub_220520(&[]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part1(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_pause = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d4a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d9bf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v7 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            return Some(if (0_i64 != 1_i64) { 41 } else { 46 });
        }
        41 => {
            l.v51 = _InterlockedIncrement64(&[(0_i64.wrapping_add(112_i64))]);
            return Some(if (!((((if (l.v51 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[l.v5, 1_i64])) | (if (l.v51 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 42 } else { 44 });
        }
        42 => {
            return Some(50);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(39);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v8 = _InterlockedIncrement64(&[(0_i64.wrapping_add(384_i64))]);
            return Some(if ((((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v7 as i64)) | (if (l.v8 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(39);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if ((!((l.v4 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 51 } else { 52 });
        }
        51 => {
            let _ = (0_i64, 1_i64);
            return Some(52);
        }
        52 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(54);
        }
        54 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            return Some(if ((posix_memalign(&[l.memptr, 0_i64, 0_i64]) != 0_i64) || ({ let _ = ({ l.v9 = (l.memptr.wrapping_add(0_i64)); (l.v9 as i64) }); ((l.memptr.wrapping_add(0_i64)) == 0_i64) })) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(56);
        }
        56 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(64_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(260_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(33_i64)), 0_i64);
            let _ = (l.v9, 0_i64);
            let _ = ((l.v9.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(34_i64)), 8_i64);
            let _ = ((l.v9.wrapping_add(35_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(37_i64)), 8_i64);
            let _ = ((l.v9.wrapping_add(38_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(312_i64)), 1_i64);
            let _ = ((l.v9.wrapping_add(48_i64)), 1_i64);
            let _ = ((l.v9.wrapping_add(49_i64)), 1_i64);
            let _ = ((l.v9.wrapping_add(400_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v282.wrapping_add(0_i64)), l.v9);
            let _ = ((l.memptr.wrapping_add(0_i64)), -1_i64);
            let _ = sub_9d9bf0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -2_i64) { 57 } else { 65 });
        }
        57 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 58 } else { 63 });
        }
        58 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = sub_9d4a70(&[(0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(62);
        }
        60 => {
            l.v204 = (l.ptr.wrapping_add(1_i64));
            return Some(61);
        }
        61 => {
            let _ = free(&[0_i64]);
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(251);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v238 = l.v6;
            let _ = (((l.v256 as i64).wrapping_add(0_i64)), l.v5);
            let _ = (((0_i64 as u32) as i64), -1_i64);
            l.v258 = ((__readfsqword(&[0_i64]).wrapping_sub(40_i64)) as u64);
            let _ = (l.v282, 0_i64);
            let _ = (l.memptr, 0_i64);
            let _ = ((l.src as i64), 0_i64);
            return Some(66);
        }
        66 => {
            l.v10 = (l.v9 as u64);
            l.v11 = (l.v9.wrapping_add(1_i64));
            l.i = (0_i64 as u32);
            return Some(67);
        }
        67 => {
            return Some(if true { 68 } else { 144 });
        }
        68 => {
            l.v13 = (((l.v10 as i64).wrapping_shr((1_i64 as u32))) & 31_i64);
            return Some(if (l.v13 == 31_i64) { 70 } else { 87 });
        }
        69 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as u32;
            return Some(67);
        }
        70 => {
            return Some(if ((l.i as i64) > 6_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(128);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if ((l.i as i64) != 0_i64) { 74 } else { 85 });
        }
        74 => {
            l.v14 = ((((l.i as i64).wrapping_mul((l.i as i64))) & 7_i64) as i32);
            return Some(if ((((l.i as i64).wrapping_mul((l.i as i64))).wrapping_sub(1_i64)) < 7_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(81);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v15 = ((((l.i as i64).wrapping_mul((l.i as i64))) & 4294967288_i64) as u32);
            return Some(78);
        }
        78 => {
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            l.v15 = ((l.v15 as i64).wrapping_sub(8_i64) as u32);
            return Some(if ((l.v15 as i64) != 0_i64) { 78 } else { 79 });
        }
        79 => {
            return Some(if ((((l.i as i64).wrapping_mul((l.i as i64))) & 7_i64) != 0_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part2(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedOr = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_pause = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a6e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b95b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b4730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d85e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            let _ = _mm_pause(&[]);
            l.v14 = (l.v14 as i64).wrapping_sub(1_i64) as i32;
            return Some(if ((l.v14 as i64) != 0_i64) { 82 } else { 83 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(143);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v1 = ((l.v10 as i64).wrapping_add(2_i64));
            return Some(if (((l.v10 as i64) & 1_i64) == 0_i64) { 88 } else { 123 });
        }
        88 => {
            let _ = _InterlockedOr(&[l.v234, 0_i64]);
            l.v16 = ((l.v9.wrapping_add(16_i64)) as u64);
            return Some(if (((l.v10 as i64).wrapping_shr((1_i64 as u32))) == ((l.v16 as i64).wrapping_shr((1_i64 as u32)))) { 89 } else { 122 });
        }
        89 => {
            return Some(if (((l.v16 as i64) & 1_i64) != 0_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(100);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.tv_nsec = (0_i64 as u32);
            return Some(if (((0_i64 as u32) as i64) != -1_i64) { 93 } else { 110 });
        }
        93 => {
            let _ = (0_i64, 0_i64);
            l.v25 = sub_18308d0(&[0_i64]);
            return Some(if (l.v25 == 0_i64) { 94 } else { 98 });
        }
        94 => {
            return Some(if ((l.v26 as i64) >= (l.tv_nsec as i64)) { 95 } else { 97 });
        }
        95 => {
            return Some(100);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(109);
        }
        98 => {
            return Some(if (l.v25 >= 0_i64) { 99 } else { 108 });
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v3 = 9223372036854775807_i64;
            l.v5 = ((l.v256 as i64).wrapping_add(0_i64));
            l.v6 = l.v238;
            return Some(if (0_i64 > 2_i64) { 101 } else { 106 });
        }
        101 => {
            let _ = (((l.v284 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v284 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v285 as i64), 19_i64);
            let _ = (((l.v286 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v286 as i64).wrapping_add(1_i64)), 61_i64);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v282.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src as i64), 0_i64);
            let _ = (((l.src as i64).wrapping_add(1_i64)), 30_i64);
            let _ = (((l.v285 as i64).wrapping_add(1_i64)), 858993459201_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 102 } else { 103 });
        }
        102 => {
            let _ = (0_i64, 0_i64);
            return Some(103);
        }
        103 => {
            l.v54 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 104 } else { 105 });
        }
        104 => {
            l.v54 = 0_i64;
            return Some(105);
        }
        105 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(106);
        }
        106 => {
            return Some(251);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            let _ = ((l.v291.wrapping_add(0_i64)), l.memptr);
            let _ = ((l.v291.wrapping_add(1_i64)), l.v9);
            let _ = (((l.v292 as i64).wrapping_add(0_i64)), 0_i64);
            l.v27 = (l.v258 as i64);
            return Some(if ((__readfsbyte(&[4294967264_i64]) == 1_i64) || (({ l.v27 = sub_1b95b0(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(40_i64))]); (l.v27 as i64) }) != 0_i64)) { 111 } else { 119 });
        }
        111 => {
            l.v28 = l.v27;
            let _ = (l.v27, 0_i64);
            return Some(if (l.v28 != 0_i64) { 112 } else { 115 });
        }
        112 => {
            let _ = ((l.v28.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v28.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.memptr);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v9);
            l.p_rem = 0_i64;
            let _ = sub_9d85e0(&[0_i64, 0_i64]);
            l.v29 = l.v27;
            let _ = (l.v27, l.v28);
            return Some(if ((l.v29 != 0_i64) && (_InterlockedDecrement64(&[l.v29]) == 0_i64)) { 113 } else { 114 });
        }
        113 => {
            let _ = sub_3b4730(&[0_i64]);
            return Some(114);
        }
        114 => {
            return Some(118);
        }
        115 => {
            l.v30 = sub_224e10(&[]);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.memptr);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v9);
            l.p_rem = 0_i64;
            let _ = sub_9d85e0(&[0_i64, 0_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v30]) == 0_i64) { 116 } else { 117 });
        }
        116 => {
            let _ = sub_3b4730(&[0_i64]);
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(120);
        }
        119 => {
            let _ = sub_19a6e0(&[0_i64]);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part3(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_pause = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sched_yield = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(66);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v1 = ((if (((l.v10 as i64) ^ (l.v16 as i64)) >= 64_i64) { 1_i64 } else { 0_i64 }) | l.v1);
            return Some(123);
        }
        123 => {
            return Some(if (l.v11 != 0_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(144);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if ((l.i as i64) > 6_i64) { 127 } else { 130 });
        }
        127 => {
            return Some(128);
        }
        128 => {
            let _ = sched_yield(&[]);
            return Some(143);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if ((l.i as i64) != 0_i64) { 131 } else { 142 });
        }
        131 => {
            l.v21 = ((((l.i as i64).wrapping_mul((l.i as i64))) & 7_i64) as i32);
            return Some(if ((((l.i as i64).wrapping_mul((l.i as i64))).wrapping_sub(1_i64)) < 7_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(138);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v22 = ((((l.i as i64).wrapping_mul((l.i as i64))) & 4294967288_i64) as u32);
            return Some(135);
        }
        135 => {
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            l.v22 = ((l.v22 as i64).wrapping_sub(8_i64) as u32);
            return Some(if ((l.v22 as i64) != 0_i64) { 135 } else { 136 });
        }
        136 => {
            return Some(if ((((l.i as i64).wrapping_mul((l.i as i64))) & 7_i64) != 0_i64) { 137 } else { 141 });
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            let _ = _mm_pause(&[]);
            l.v21 = (l.v21 as i64).wrapping_sub(1_i64) as i32;
            return Some(if ((l.v21 as i64) != 0_i64) { 139 } else { 140 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v10 = (l.v9 as u64);
            l.v11 = (l.v9.wrapping_add(1_i64));
            return Some(67);
        }
        144 => {
            return Some(if ((l.v10 as i64) != _InterlockedCompareExchange64(&[l.v9, l.v1, (l.v10 as i64)])) { 145 } else { 161 });
        }
        145 => {
            l.v17 = (6_i64 as i32);
            return Some(if ((l.i as i64) < 6_i64) { 146 } else { 147 });
        }
        146 => {
            l.v17 = ((l.i as i64) as i32);
            return Some(147);
        }
        147 => {
            return Some(if ((l.i as i64) != 0_i64) { 148 } else { 159 });
        }
        148 => {
            l.v18 = (((l.v17 as i64).wrapping_mul((l.v17 as i64))) as i32);
            l.v19 = (((l.v18 as i64) & 7_i64) as i32);
            return Some(if (((l.v18 as i64).wrapping_sub(1_i64)) < 7_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(155);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v20 = (((l.v18 as i64) & 4294967288_i64) as u32);
            return Some(152);
        }
        152 => {
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            l.v20 = ((l.v20 as i64).wrapping_sub(8_i64) as u32);
            return Some(if ((l.v20 as i64) != 0_i64) { 152 } else { 153 });
        }
        153 => {
            return Some(if ((l.v19 as i64) != 0_i64) { 154 } else { 158 });
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            let _ = _mm_pause(&[]);
            l.v19 = (l.v19 as i64).wrapping_sub(1_i64) as i32;
            return Some(if ((l.v19 as i64) != 0_i64) { 156 } else { 157 });
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(143);
        }
        _ => None,
    }
}

// split-helper 5/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part4(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_pause = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sched_yield = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(if (l.v13 == 30_i64) { 162 } else { 182 });
        }
        162 => {
            l.v39 = (l.v11.wrapping_add(124_i64));
            return Some(if (l.v39 == 0_i64) { 163 } else { 181 });
        }
        163 => {
            l.v213 = (0_i64 as u32);
            return Some(164);
        }
        164 => {
            return Some(if ((l.v213 as i64) >= 7_i64) { 165 } else { 166 });
        }
        165 => {
            let _ = sched_yield(&[]);
            return Some(179);
        }
        166 => {
            return Some(if ((l.v213 as i64) != 0_i64) { 167 } else { 178 });
        }
        167 => {
            l.v214 = ((((l.v213 as i64).wrapping_mul((l.v213 as i64))) & 7_i64) as i32);
            return Some(if ((((l.v213 as i64).wrapping_mul((l.v213 as i64))).wrapping_sub(1_i64)) < 7_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(174);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v215 = ((((l.v213 as i64).wrapping_mul((l.v213 as i64))) & 4294967288_i64) as u32);
            return Some(171);
        }
        171 => {
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            l.v215 = ((l.v215 as i64).wrapping_sub(8_i64) as u32);
            return Some(if ((l.v215 as i64) != 0_i64) { 171 } else { 172 });
        }
        172 => {
            return Some(if ((((l.v213 as i64).wrapping_mul((l.v213 as i64))) & 7_i64) != 0_i64) { 173 } else { 177 });
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            let _ = _mm_pause(&[]);
            l.v214 = (l.v214 as i64).wrapping_sub(1_i64) as i32;
            return Some(if ((l.v214 as i64) != 0_i64) { 175 } else { 176 });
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
            l.v213 = (l.v213 as i64).wrapping_add(1_i64) as u32;
            l.v39 = (l.v11.wrapping_add(124_i64));
            return Some(if (l.v39 == 0_i64) { 164 } else { 180 });
        }
        180 => {
            return Some(181);
        }
        181 => {
            let _ = (0_i64, (if ((l.v39.wrapping_add(992_i64)) != 0_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v9.wrapping_add(1_i64)), l.v39);
            let _ = (l.v9, ((l.v1 & -2_i64).wrapping_add((0_i64.wrapping_add(2_i64)))));
            return Some(182);
        }
        182 => {
            let _ = ((l.v282.wrapping_add(0_i64)), l.v11);
            let _ = ((l.v282.wrapping_add(1_i64)), l.v13);
            l.v1 = (l.v11.wrapping_add((32_i64.wrapping_mul(l.v13))));
            return Some(if (((l.v1.wrapping_add(24_i64)) & 1_i64) == 0_i64) { 183 } else { 201 });
        }
        183 => {
            l.v41 = (0_i64 as u32);
            return Some(184);
        }
        184 => {
            return Some(if ((l.v41 as i64) >= 7_i64) { 185 } else { 186 });
        }
        185 => {
            let _ = sched_yield(&[]);
            return Some(199);
        }
        186 => {
            return Some(if ((l.v41 as i64) != 0_i64) { 187 } else { 198 });
        }
        187 => {
            l.v42 = ((((l.v41 as i64).wrapping_mul((l.v41 as i64))) & 7_i64) as i32);
            return Some(if ((((l.v41 as i64).wrapping_mul((l.v41 as i64))).wrapping_sub(1_i64)) < 7_i64) { 188 } else { 190 });
        }
        188 => {
            return Some(194);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v43 = ((((l.v41 as i64).wrapping_mul((l.v41 as i64))) & 4294967288_i64) as u32);
            return Some(191);
        }
        191 => {
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            let _ = _mm_pause(&[]);
            l.v43 = ((l.v43 as i64).wrapping_sub(8_i64) as u32);
            return Some(if ((l.v43 as i64) != 0_i64) { 191 } else { 192 });
        }
        192 => {
            return Some(if ((((l.v41 as i64).wrapping_mul((l.v41 as i64))) & 7_i64) != 0_i64) { 193 } else { 197 });
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            let _ = _mm_pause(&[]);
            l.v42 = (l.v42 as i64).wrapping_sub(1_i64) as i32;
            return Some(if ((l.v42 as i64) != 0_i64) { 195 } else { 196 });
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v41 = (l.v41 as i64).wrapping_add(1_i64) as u32;
            return Some(if (((l.v1.wrapping_add(24_i64)) & 1_i64) == 0_i64) { 184 } else { 200 });
        }
        _ => None,
    }
}

// split-helper 6/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part5(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedOr64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v44 = (l.v1 as u64);
            l.v45 = (l.v1.wrapping_add(8_i64));
            l.v46 = ((l.v1.wrapping_add(16_i64)) as u64);
            l.v47 = (l.v13.wrapping_add(1_i64));
            return Some(if (l.v13 == 30_i64) { 202 } else { 215 });
        }
        202 => {
            l.v48 = 0_i64;
            return Some(203);
        }
        203 => {
            return Some(if true { 204 } else { 214 });
        }
        204 => {
            l.v49 = (l.v11.wrapping_add((4_i64.wrapping_mul(l.v48))));
            return Some(if ((((l.v49.wrapping_add(3_i64)) & 2_i64) == 0_i64) && ((_InterlockedOr64(&[(l.v49.wrapping_add(3_i64)), 4_i64]) & 2_i64) == 0_i64)) { 205 } else { 207 });
        }
        205 => {
            return Some(214);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(if ((((l.v11.wrapping_add(((4_i64.wrapping_mul(l.v48)).wrapping_add(7_i64)))) & 2_i64) == 0_i64) && ((_InterlockedOr64(&[(l.v49.wrapping_add(7_i64)), 4_i64]) & 2_i64) == 0_i64)) { 208 } else { 210 });
        }
        208 => {
            return Some(214);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v48 = (l.v48 as i64).wrapping_add(2_i64);
            return Some(if (l.v48 == 30_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(225);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(203);
        }
        214 => {
            return Some(228);
        }
        215 => {
            return Some(if ((_InterlockedOr64(&[(l.v1.wrapping_add(24_i64)), 2_i64]) & 4_i64) != 0_i64) { 216 } else { 227 });
        }
        216 => {
            return Some(if (l.v13 <= 28_i64) { 217 } else { 224 });
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(if ((((l.v11.wrapping_add(((4_i64.wrapping_mul(l.v47)).wrapping_add(3_i64)))) & 2_i64) != 0_i64) || ((_InterlockedOr64(&[(l.v11.wrapping_add(((4_i64.wrapping_mul(l.v47)).wrapping_add(3_i64)))), 4_i64]) & 2_i64) != 0_i64)) { 219 } else { 223 });
        }
        219 => {
            return Some(if (0_i64 == 30_i64) { 220 } else { 222 });
        }
        220 => {
            return Some(225);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(218);
        }
        223 => {
            return Some(226);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v52 = l.v45;
            let _ = free(&[0_i64]);
            l.v45 = l.v52;
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(if ((l.v44 as i64) == -2_i64) { 229 } else { 231 });
        }
        229 => {
            return Some(100);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(if ((l.v44 as i64) == -1_i64) { 232 } else { 241 });
        }
        232 => {
            let _ = ((l.v291.wrapping_add(0_i64)), l.v45);
            l.v6 = l.v238;
            return Some(if (0_i64 > 2_i64) { 233 } else { 238 });
        }
        233 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v291);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v284 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v284 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v285 as i64), 19_i64);
            let _ = (((l.v286 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v286 as i64).wrapping_add(1_i64)), l.ptr);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v282.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src as i64), 0_i64);
            let _ = (((l.src as i64).wrapping_add(1_i64)), 30_i64);
            let _ = (((l.v285 as i64).wrapping_add(1_i64)), 854698491905_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 234 } else { 235 });
        }
        234 => {
            let _ = (0_i64, 0_i64);
            return Some(235);
        }
        235 => {
            l.v217 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 236 } else { 237 });
        }
        236 => {
            l.v217 = 0_i64;
            return Some(237);
        }
        237 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            l.v45 = (l.v291.wrapping_add(0_i64));
            return Some(238);
        }
        238 => {
            l.v3 = 9223372036854775807_i64;
            l.v5 = ((l.v256 as i64).wrapping_add(0_i64));
            return Some(if ((((l.v45 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v45 & 3_i64) != 0_i64)) { 239 } else { 240 });
        }
        239 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part6(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_314310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3169f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_319f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d57f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d71c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9deab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(250);
        }
        241 => {
            l.v6 = l.v238;
            return Some(if ((l.v46 as i64) != 0_i64) { 242 } else { 244 });
        }
        242 => {
            l.v55 = l.v271;
            let _ = (l.v271, (l.v44 as i64));
            let _ = ((l.v55.wrapping_add(1_i64)), l.v45);
            let _ = ((l.v55.wrapping_add(2_i64)), (l.v46 as i64));
            let _ = sub_9d57f0(&[0_i64, 0_i64]);
            l._ret = sub_9d71c0(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            return None;
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if (0_i64 > 2_i64) { 245 } else { 246 });
        }
        245 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v282.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.src as i64), 0_i64);
            l.v219 = l.v45;
            let _ = sub_9deab0(&[0_i64]);
            l.v45 = l.v219;
            return Some(246);
        }
        246 => {
            l.v3 = 9223372036854775807_i64;
            l.v5 = ((l.v256 as i64).wrapping_add(0_i64));
            return Some(if ((l.v44 as i64) != 0_i64) { 247 } else { 249 });
        }
        247 => {
            l.v204 = l.v45;
            return Some(61);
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
            let _ = sub_9d57f0(&[0_i64, 0_i64]);
            let _ = sub_9d71c0(&[0_i64, 0_i64]);
            l.v2 = -9223372036854775808_i64;
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(25);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(29);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v205 = ((((((l.v205 as i64) >> 8) << 8) | ((sub_220540(&[]) as u8) as i64))) as i32);
            l.v31 = ((l.v205 as i64) as i32);
            l.v31 = ((((((l.v31 as i64) >> 8) << 8) | ((((l.v205 as i64) ^ 1_i64) as u8) as i64))) as i32);
            return Some(if (0_i64 != 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(261);
        }
        261 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.memptr.wrapping_add(1_i64)) as u8) as i64), (l.v31 as i64));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v32 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 264 } else { 286 });
        }
        264 => {
            let _ = sub_3169f0(&[0_i64]);
            return Some(if ((l.v291.wrapping_add(0_i64)) == -1_i64) { 265 } else { 271 });
        }
        265 => {
            l.v32 = (l.v291.wrapping_add(1_i64));
            return Some(if (0_i64 != 0_i64) { 266 } else { 269 });
        }
        266 => {
            let _ = sub_319f20(&[]);
            return Some(if (_InterlockedDecrement64(&[0_i64]) == 0_i64) { 267 } else { 268 });
        }
        267 => {
            let _ = sub_314310(&[0_i64]);
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = (0_i64, l.v32);
            return Some(287);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.p_rem = ((l.v292 as i64).wrapping_add(0_i64));
            let _ = (l.ptr, l.v291);
            return Some(if (0_i64 > 1_i64) { 272 } else { 277 });
        }
        272 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = (((l.v284 as i64).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.v284 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v285 as i64), 19_i64);
            let _ = (((l.v286 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v286 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v282.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src as i64), 0_i64);
            let _ = (((l.src as i64).wrapping_add(1_i64)), 30_i64);
            let _ = (((l.v285 as i64).wrapping_add(1_i64)), 687194767361_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 273 } else { 274 });
        }
        273 => {
            let _ = (0_i64, 0_i64);
            return Some(274);
        }
        274 => {
            l.v38 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 275 } else { 276 });
        }
        275 => {
            l.v38 = 0_i64;
            return Some(276);
        }
        276 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(277);
        }
        277 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) > 0_i64) { 278 } else { 279 });
        }
        278 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(279);
        }
        279 => {
            return Some(if (((l.v31 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part7(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20a1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20a460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3181c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_319740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = (0_i64, 1_i64);
            return Some(281);
        }
        281 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) != 2_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(759);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v35 = (-2_i64 as u64);
            return Some(744);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v274 = ((l.v31 as i64) as i32);
            l.v33 = (((l.v32.wrapping_add(49_i64)).wrapping_add(0_i64)) as i32);
            l.v34 = (((l.v32.wrapping_add(49_i64)).wrapping_add(1_i64)) as u64);
            l.v256 = ((l.v32.wrapping_add(48_i64)) as i128);
            l.v300 = ((l.v256 as i64) as i128);
            l.v301 = ((l.v33 as i64) as i32);
            l.v302 = ((l.v34 as i64) as i32);
            let _ = sub_319740(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.memptr.wrapping_add(0_i64)) != -1_i64) { 288 } else { 290 });
        }
        288 => {
            l.v32 = ((((l.memptr.wrapping_add(1_i64)) as u8) as i64) | (((((((((l.memptr.wrapping_add(1_i64)) as u64) >> 8) as u8) as i64).wrapping_shl((16_i64 as u32))) | ((l.memptr.wrapping_add(1_i64)).wrapping_add(5_i64))).wrapping_shl((40_i64 as u32))) | (((l.memptr.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_shl((8_i64 as u32)))));
            l.v2 = (l.memptr.wrapping_add(0_i64));
            return Some(737);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v238 = l.v32;
            l.v270 = 9223372036854775807_i64;
            return Some(if (((l.memptr.wrapping_add(1_i64)) & 1_i64) != 0_i64) { 291 } else { 317 });
        }
        291 => {
            l.v50 = (((l.v32.wrapping_add(32_i64)).wrapping_add(0_i64)) as u64);
            return Some(if ((((l.v50 as i64) & 8_i64) != 0_i64) || (((l.v50 as i64) >= -16_i64) || (({ l.v206 = ((l.v32.wrapping_add(32_i64)).wrapping_add(0_i64)); (l.v206 as i64) }) != _InterlockedCompareExchange64(&[(l.v32.wrapping_add(32_i64)), ((l.v50 as i64).wrapping_add(16_i64)), (l.v50 as i64)])))) { 292 } else { 293 });
        }
        292 => {
            let _ = sub_20a460(&[(0_i64.wrapping_add(32_i64))]);
            return Some(293);
        }
        293 => {
            l.v207 = (-1_i64 as u64);
            return Some(if (((l.v32.wrapping_add(32_i64)).wrapping_add(1_i64)) != -1_i64) { 294 } else { 313 });
        }
        294 => {
            l.v208 = ((l.v32.wrapping_add(33_i64)).wrapping_add(1_i64));
            return Some(if (l.v208 != 0_i64) { 295 } else { 312 });
        }
        295 => {
            l.v209 = ((l.v32.wrapping_add(33_i64)).wrapping_add(0_i64));
            l.v210 = (32_i64.wrapping_mul(l.v208));
            l.v211 = (_mm_load_si128(&[(l.v256 as i64)]) as i128);
            return Some(296);
        }
        296 => {
            return Some(if true { 297 } else { 304 });
        }
        297 => {
            l.v212 = ((l.v209.wrapping_add(24_i64)) as u32);
            return Some(if ((_mm_movemask_ps(&[_mm_cmpeq_epi32(&[_mm_shuffle_epi32(&[_mm_cvtsi32_si128(&[(l.v212 as i64)]), 0_i64]), (l.v211 as i64)])]) != 0_i64) || (((l.v33 as i64) == (l.v212 as i64)) || ((l.v34 as i64) == (l.v212 as i64)))) { 298 } else { 300 });
        }
        298 => {
            return Some(304);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v209 = (l.v209 as i64).wrapping_add(32_i64);
            l.v210 = (l.v210 as i64).wrapping_sub(32_i64);
            return Some(if (l.v210 == 0_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(311);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(296);
        }
        304 => {
            l.v207 = ((l.v209.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v207 as i64) != 0_i64) { 305 } else { 309 });
        }
        305 => {
            l.v220 = (l.v209.wrapping_add(8_i64));
            l.v221 = ((l.v209.wrapping_add(16_i64)) as u64);
            l.v222 = malloc(&[0_i64]);
            return Some(if (l.v222 == 0_i64) { 306 } else { 308 });
        }
        306 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(307);
        }
        307 => {
            let _ = sub_172730(&[(0_i64.wrapping_add(48304751_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(308);
        }
        308 => {
            l.v2 = l.v222;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v212 = ((l.v209.wrapping_add(24_i64)) as u32);
            l.v207 = ((l.v221 as i64) as u64);
            return Some(310);
        }
        309 => {
            l.v2 = (0_i64.wrapping_add(1_i64));
            return Some(310);
        }
        310 => {
            l.v34 = (((l.v207 as i64).wrapping_shr((8_i64 as u32))) as u64);
            l.v1 = (((((l.v1 as i64) >> 32) << 32) | (((l.v212 as i64) as u32) as i64)));
            l.v33 = ((((((l.v33 as i64) >> 8) << 8) | (((l.v207 as i64) as u8) as i64))) as i32);
            return Some(311);
        }
        311 => {
            l.v32 = l.v238;
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(if ((_InterlockedExchangeAdd64(&[(l.v32.wrapping_add(32_i64)), -16_i64]) & -14_i64) == 18_i64) { 314 } else { 315 });
        }
        314 => {
            l.v226 = ((l.v207 as i64) as u64);
            let _ = sub_20a1c0(&[(0_i64.wrapping_add(32_i64))]);
            l.v207 = ((l.v226 as i64) as u64);
            return Some(315);
        }
        315 => {
            l.v58 = ((((((l.v58 as i64) >> 8) << 8) | (((l.v33 as i64) as u8) as i64))) as u64);
            return Some(616);
        }
        316 => {
            return Some(317);
        }
        317 => {
            let _ = sub_3181c0(&[0_i64]);
            l.v56 = (l.memptr.wrapping_add(0_i64));
            l.v57 = (l.memptr.wrapping_add(1_i64));
            l.v58 = ((l.v282.wrapping_add(0_i64)) as u64);
            l.v1 = (l.v282.wrapping_add(1_i64));
            return Some(if ((l.memptr.wrapping_add(0_i64)) == -1_i64) { 318 } else { 320 });
        }
        318 => {
            l.v207 = (-1_i64 as u64);
            return Some(615);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part8(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3132c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_313520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_315480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v59 = (l.v282.wrapping_add(0_i64));
            let _ = memcpy(&[l.dest, (l.src as i64), 0_i64]);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v57);
            l.p_rem = l.v59;
            l.v309 = l.v1;
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v56);
            l.v305 = (_mm_shuffle_pd(&[0_i64, 0_i64, 2_i64]) as i128);
            l.v306 = (_mm_shuffle_pd(&[0_i64, 0_i64, 2_i64]) as i128);
            l.v60 = 0_i64;
            return Some(321);
        }
        321 => {
            return Some(if (2_i64 != 0_i64) { 322 } else { 736 });
        }
        322 => {
            return Some(if (l.v60 != 24_i64) { 323 } else { 734 });
        }
        323 => {
            let _ = (((l.v256 as i64).wrapping_add(0_i64)), l.v60);
            l.v61 = (((l.v300 as i64).wrapping_add(l.v60)) as u64);
            l.v62 = ((l.v317 as i64) as i32);
            l.v63 = (((l.v238.wrapping_add(50_i64)).wrapping_add(2_i64)) as i32);
            l.v64 = malloc(&[0_i64]);
            return Some(if (l.v64 == 0_i64) { 324 } else { 325 });
        }
        324 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(325);
        }
        325 => {
            l.v65 = l.v64;
            l.v299 = l.v1;
            l.v258 = ((l.v61 as i64) as u64);
            let _ = (l.v64, 196627_i64);
            let _ = ((l.v64.wrapping_add(1_i64)), (l.v62 as i64));
            let _ = ((l.v64.wrapping_add(2_i64)), (l.v63 as i64));
            let _ = ((l.memptr.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.memptr.wrapping_add(1_i64)), l.v64);
            let _ = ((l.v282.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v282.wrapping_add(1_i64)), 0_i64);
            l.src = (4_i64 as i128);
            let _ = (l.v243, l.v64);
            let _ = ((l.v243.wrapping_add(8_i64)), 12_i64);
            let _ = sub_313520(&[0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if (((0_i64 as u8) as i64) == 255_i64) { 326 } else { 721 });
        }
        326 => {
            let _ = (0_i64, 0_i64);
            let _ = free(&[0_i64]);
            let _ = sub_3132c0(&[0_i64, 0_i64]);
            l.v67 = ((l.v317 as i64) as i32);
            l.v68 = (((l.v238.wrapping_add(46_i64)).wrapping_add(0_i64)) as i32);
            l.v69 = (((l.v238.wrapping_add(50_i64)).wrapping_add(2_i64)) as i32);
            l.v70 = malloc(&[0_i64]);
            return Some(if (l.v70 == 0_i64) { 327 } else { 328 });
        }
        327 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(328);
        }
        328 => {
            l.v65 = l.v70;
            let _ = (l.v70, 393240_i64);
            let _ = ((l.v70.wrapping_add(1_i64)), (l.v67 as i64));
            let _ = ((l.v70.wrapping_add(2_i64)), (l.v68 as i64));
            let _ = ((l.v70.wrapping_add(3_i64)), (l.v258 as i64));
            let _ = ((l.v70.wrapping_add(4_i64)), (l.v69 as i64));
            let _ = ((l.v70.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), l.v70);
            let _ = ((l.v282.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(1_i64)), 0_i64);
            l.src = (4_i64 as i128);
            let _ = (l.v243, l.v70);
            let _ = ((l.v243.wrapping_add(8_i64)), 24_i64);
            let _ = sub_313520(&[0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if (((0_i64 as u8) as i64) == 255_i64) { 329 } else { 720 });
        }
        329 => {
            let _ = (0_i64, 0_i64);
            let _ = free(&[0_i64]);
            let _ = sub_3132c0(&[0_i64, 0_i64]);
            l.v76 = malloc(&[0_i64]);
            return Some(if (l.v76 == 0_i64) { 330 } else { 331 });
        }
        330 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(331);
        }
        331 => {
            l.v77 = l.v76;
            let _ = (l.v76, 65579_i64);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), l.v76);
            let _ = ((l.v282.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(1_i64)), 0_i64);
            l.src = (4_i64 as i128);
            let _ = (l.v243, l.v76);
            let _ = ((l.v243.wrapping_add(8_i64)), 4_i64);
            let _ = sub_313520(&[0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if (((0_i64 as u8) as i64) != 255_i64) { 332 } else { 334 });
        }
        332 => {
            let _ = (0_i64, 0_i64);
            l.v78 = (((0_i64 as u8) as i64) | ((((((((0_i64 as u64) >> 8) as u8) as i64).wrapping_shl((16_i64 as u32))) | (0_i64.wrapping_add(5_i64))).wrapping_shl((40_i64 as u32))) | ((0_i64.wrapping_add(1_i64)).wrapping_shl((8_i64 as u32)))));
            let _ = free(&[0_i64]);
            l.v80 = -2_i64;
            return Some(701);
        }
        333 => {
            return Some(334);
        }
        334 => {
            let _ = (0_i64, 0_i64);
            let _ = free(&[0_i64]);
            let _ = sub_315480(&[0_i64, 0_i64, 0_i64]);
            l.v80 = (l.memptr.wrapping_add(0_i64));
            let _ = (0_i64, (0_i64.wrapping_add(0_i64)));
            l.v79 = (l.v282.wrapping_add(1_i64));
            return Some(if ((l.memptr.wrapping_add(0_i64)) == -3_i64) { 335 } else { 699 });
        }
        335 => {
            return Some(if ((l.v282.wrapping_add(1_i64)) < (0_i64.wrapping_add(3_i64))) { 336 } else { 338 });
        }
        336 => {
            return Some(341);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v82 = ((((((l.v82 as i64) >> 8) << 8) | ((3_i64 as u8) as i64))) as i32);
            return Some(if ((l.v282.wrapping_add(0_i64)) == 1_i64) { 339 } else { 695 });
        }
        339 => {
            return Some(if ((l.v282.wrapping_add(1_i64)) < ((4_i64.wrapping_mul(((l.v282.wrapping_add(0_i64)).wrapping_add(1_i64)))).wrapping_add(32_i64))) { 340 } else { 343 });
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v82 = ((((((l.v82 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            return Some(696);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(if ((l.memptr.wrapping_add(1_i64)) != 0_i64) { 344 } else { 345 });
        }
        344 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(345);
        }
        345 => {
            l.v263 = 0_i64;
            l.v264 = (0_i64.wrapping_add(1_i64));
            l.v265 = 0_i64;
            l.v86 = sub_18308d0(&[0_i64]);
            l.v91 = (l.v86.wrapping_add(4_i64));
            l.v92 = (l.v237 as u64);
            return Some(if ((if (4_i64).overflowing_add(l.v86).1 { 1_i64 } else { 0_i64 }) != 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(347);
        }
        347 => {
            let _ = sub_172730(&[(0_i64.wrapping_add(48304751_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(348);
        }
        348 => {
            l.v93 = ((l.v87 as i64) as u32);
            return Some(if ((l.v87 as i64) > 999999999_i64) { 349 } else { 353 });
        }
        349 => {
            l.v7 = ((if (1_i64).overflowing_add(l.v91).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v91 = (l.v86.wrapping_add(5_i64));
            return Some(if ((l.v7 as i64) != 0_i64) { 350 } else { 352 });
        }
        350 => {
            return Some(347);
        }
        351 => {
            return Some(352);
        }
        352 => {
            l.v93 = (((l.v87 as i64).wrapping_sub(1000000000_i64)) as u32);
            return Some(353);
        }
        353 => {
            let _ = (((0_i64 as u32) as i64), 0_i64);
            l.v94 = sub_18308d0(&[0_i64]);
            l.v96 = ((if (l.v94 < l.v91) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v94 == l.v91) { 354 } else { 356 });
        }
        354 => {
            return Some(568);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(if (2_i64 != 0_i64) { 359 } else { 434 });
        }
        359 => {
            return Some(if (!((l.v96 as i64) != 0_i64)) { 360 } else { 371 });
        }
        _ => None,
    }
}

// split-helper 10/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part9(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_310d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(if (0_i64 > 2_i64) { 362 } else { 367 });
        }
        362 => {
            let _ = (((l.v284 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v284 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v285 as i64), 29_i64);
            l.v286 = ((l.v306 as i64) as i128);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(0_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = ((l.v282.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src as i64), 33618021_i64);
            let _ = (((l.src as i64).wrapping_add(1_i64)), 92_i64);
            let _ = (((l.v285 as i64).wrapping_add(1_i64)), 1816771166209_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 363 } else { 364 });
        }
        363 => {
            let _ = (0_i64, 0_i64);
            return Some(364);
        }
        364 => {
            l.v186 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 365 } else { 366 });
        }
        365 => {
            l.v186 = 0_i64;
            return Some(366);
        }
        366 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(367);
        }
        367 => {
            l.v237 = (l.v92 as i64);
            l.v2 = -9223372036854775808_i64;
            l.v1 = l.v299;
            return Some(if (l.v263 != 0_i64) { 368 } else { 369 });
        }
        368 => {
            let _ = free(&[0_i64]);
            return Some(369);
        }
        369 => {
            l.v57 = -9223372036854775808_i64;
            return Some(732);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(if (_InterlockedCompareExchange(&[(l.v311 as i64), 1_i64, 0_i64]) != 0_i64) { 373 } else { 377 });
        }
        373 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(379);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(385);
        }
        377 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 378 } else { 384 });
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v98 = (0_i64 as u8);
            return Some(if ((l.v312 as i64) != 0_i64) { 380 } else { 382 });
        }
        380 => {
            return Some(387);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(389);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v98 = ((if sub_220540(&[]) == 0_i64 { 1_i64 } else { 0_i64 }) as u8);
            return Some(if ((l.v312 as i64) != 0_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(387);
        }
        387 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), (l.v311 as i64));
            let _ = ((((l.memptr.wrapping_add(1_i64)) as u8) as i64), (l.v98 as i64));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(if (l.v316 != 0_i64) { 390 } else { 396 });
        }
        390 => {
            l.v99 = l.v315;
            l.v100 = (0_i64 as u64);
            return Some(if ((l.v315.wrapping_add(1_i64)) >= (l.v313 as i64)) { 391 } else { 392 });
        }
        391 => {
            l.v100 = ((l.v313 as i64) as u64);
            return Some(392);
        }
        392 => {
            l.v315 = ((l.v315.wrapping_sub((l.v100 as i64))).wrapping_add(1_i64));
            l.v316 = (l.v316 as i64).wrapping_sub(1_i64) as i64;
            l.v101 = (32_i64.wrapping_mul(l.v99));
            l.v102 = (l.v314.wrapping_add((l.v101.wrapping_add(8_i64))));
            return Some(if (l.v102 != -1_i64) { 393 } else { 395 });
        }
        393 => {
            l.v103 = (l.v101.wrapping_add(l.v314));
            l.v104 = (l.v311 as i64);
            return Some(408);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(396);
        }
        396 => {
            let _ = sub_310d00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v98 = ((l.memptr.wrapping_add(1_i64)) as u8);
            l.v104 = (l.memptr.wrapping_add(0_i64));
            return Some(if ((((l.memptr.wrapping_add(1_i64)) as u8) as i64) == 2_i64) { 397 } else { 399 });
        }
        397 => {
            l.v187 = (((l.v92 as i64) & -256_i64) | 6_i64);
            return Some(440);
        }
        398 => {
            return Some(399);
        }
        399 => {
            l.v237 = (l.v92 as i64);
            l.v105 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(8_i64));
            l.v106 = -1_i64;
            return Some(if (l.v105 == 0_i64) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part10(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let clock_nanosleep = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(406);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.v107 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(7_i64));
            l.v108 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(6_i64));
            l.v109 = 0_i64;
            return Some(if ((l.v107.wrapping_add(1_i64)) >= ((l.memptr.wrapping_add(0_i64)).wrapping_add(5_i64))) { 403 } else { 404 });
        }
        403 => {
            l.v109 = ((l.memptr.wrapping_add(0_i64)).wrapping_add(5_i64));
            return Some(404);
        }
        404 => {
            let _ = (((l.memptr.wrapping_add(0_i64)).wrapping_add(7_i64)), ((l.v107.wrapping_sub(l.v109)).wrapping_add(1_i64)));
            let _ = ((l.v104.wrapping_add(8_i64)), (l.v105.wrapping_sub(1_i64)));
            l.v110 = (32_i64.wrapping_mul(l.v107));
            l.v102 = (l.v108.wrapping_add((l.v110.wrapping_add(8_i64))));
            return Some(if (l.v102 == -1_i64) { 405 } else { 407 });
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v111 = l.v278;
            return Some(409);
        }
        407 => {
            l.v103 = (l.v110.wrapping_add(l.v108));
            return Some(408);
        }
        408 => {
            l.v237 = (l.v103.wrapping_add(16_i64));
            l.v111 = (l.v103.wrapping_add(24_i64));
            l.v106 = l.v102;
            return Some(409);
        }
        409 => {
            return Some(if ((((l.v98 as i64) & 1_i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 410 } else { 413 });
        }
        410 => {
            l.v236 = ((l.v93 as i64) as u32);
            l.v182 = l.v91;
            l.v183 = l.v111;
            l.v184 = (sub_220540(&[]) != 0_i64);
            l.v111 = l.v183;
            l.v91 = l.v182;
            l.v93 = ((l.v236 as i64) as u32);
            return Some(if (!((l.v184 as i64) != 0_i64)) { 411 } else { 412 });
        }
        411 => {
            let _ = ((l.v104.wrapping_add(4_i64)), 1_i64);
            return Some(412);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(if (_InterlockedExchange(&[l.v104, 0_i64]) == 2_i64) { 414 } else { 432 });
        }
        414 => {
            l.v116 = l.v104;
            l.v117 = l.v111;
            let _ = syscall(&[0_i64, l.v116, 129_i64, 1_i64]);
            l.v111 = l.v117;
            l.v278 = l.v117;
            return Some(if (l.v106 != -1_i64) { 415 } else { 417 });
        }
        415 => {
            return Some(438);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v112 = 0_i64;
            l.v113 = (0_i64 as u64);
            return Some(419);
        }
        419 => {
            let _ = (0_i64, 9223372036854775807_i64);
            return Some(if ((l.v113 as i64) < 9223372036854775807_i64) { 420 } else { 421 });
        }
        420 => {
            let _ = (0_i64, (l.v113 as i64));
            return Some(421);
        }
        421 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v113 = ((l.v113 as i64).wrapping_sub(0_i64) as u64);
            l.v115 = (clock_nanosleep(&[0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            let _ = (l.v243, (l.v115 as i64));
            return Some(if ((l.v115 as i64) != 0_i64) { 422 } else { 425 });
        }
        422 => {
            return Some(if ((l.v115 as i64) != 4_i64) { 423 } else { 424 });
        }
        423 => {
            let _ = sub_224cf0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(424);
        }
        424 => {
            l.v113 = ((l.v113 as i64).wrapping_add(0_i64) as u64);
            l.v112 = 0_i64;
            return Some(426);
        }
        425 => {
            l.v112 = 0_i64;
            return Some(426);
        }
        426 => {
            return Some(if (((l.v113 as i64) != 0_i64) || (l.v112 > 0_i64)) { 419 } else { 427 });
        }
        427 => {
            l.v92 = (l.v237 as u64);
            l.v97 = sub_18308d0(&[0_i64]);
            l.v96 = ((if (l.v97 < l.v91) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v97 != l.v91) { 428 } else { 430 });
        }
        428 => {
            return Some(358);
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(568);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(434);
        }
        433 => {
            return Some(358);
        }
        434 => {
            l.v278 = l.v111;
            return Some(if (l.v106 == -1_i64) { 435 } else { 437 });
        }
        435 => {
            return Some(418);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(if (l.v106 == -2_i64) { 439 } else { 442 });
        }
        439 => {
            l.v104 = l.v111;
            l.v187 = l.v237;
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part11(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb7610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cca920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3118d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_313520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v188 = l.v187;
            return Some(445);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v236 = ((l.v93 as i64) as u32);
            let _ = sub_3118d0(&[0_i64, 0_i64, 0_i64]);
            l.v118 = ((((l.memptr.wrapping_add(0_i64)) as u8) as i64) as i32);
            l.v104 = (((((l.memptr.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64);
            l.v2 = -9223372036854775808_i64;
            return Some(if ((((l.memptr.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 443 } else { 457 });
        }
        443 => {
            l.v188 = (((((((l.memptr.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64).wrapping_shl((8_i64 as u32))) | 4_i64);
            return Some(if (l.v106 != 0_i64) { 444 } else { 446 });
        }
        444 => {
            l.v187 = l.v237;
            let _ = free(&[0_i64]);
            return Some(445);
        }
        445 => {
            l.v2 = -9223372036854775808_i64;
            return Some(447);
        }
        446 => {
            l.v187 = l.v237;
            return Some(447);
        }
        447 => {
            l.v237 = l.v187;
            let _ = (l.v243, l.v188);
            let _ = ((l.v243.wrapping_add(8_i64)), l.v104);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 1_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(0_i64)), 1610612768_i64);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_1cb7610(&[0_i64, 0_i64]) != 0_i64) { 448 } else { 450 });
        }
        448 => {
            return Some(491);
        }
        449 => {
            return Some(450);
        }
        450 => {
            l.v57 = 0_i64;
            l.v255 = 0_i64;
            l.v1 = (l.n.wrapping_add(0_i64));
            return Some(if ((l.v188 >= 6_i64) && ((((l.v104 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v104 & 3_i64) != 0_i64))) { 451 } else { 452 });
        }
        451 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(452);
        }
        452 => {
            l.v189 = (1_i64 as i8);
            return Some(if (l.v263 == 0_i64) { 453 } else { 455 });
        }
        453 => {
            return Some(526);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(536);
        }
        456 => {
            return Some(457);
        }
        457 => {
            l.v273 = ((((((l.memptr.wrapping_add(0_i64)) as u64) >> 16) as u16) as i64) as i16);
            l.v272 = ((l.memptr.wrapping_add(2_i64)) as i32);
            l.v119 = (l.memptr.wrapping_add(1_i64));
            l.v120 = ((l.v282.wrapping_add(0_i64)) as u64);
            l.v121 = (l.v282 as i128);
            let _ = (l.v291, (l.src as i64));
            l.v292 = ((l.v284 as i64) as i128);
            l.v293 = ((l.v285 as i64) as i128);
            l.v294 = ((l.v286 as i64) as i128);
            l.v295 = ((l.v287 as i64) as i128);
            l.v296 = ((l.v288 as i64) as i128);
            l.v297 = ((l.v289 as i64) as i128);
            l.v298 = ((l.v290 as i64) as i128);
            l.v122 = ((if (l.v106 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v92 = (l.v237 as u64);
            return Some(if (!((l.v122 as i64) != 0_i64)) { 458 } else { 459 });
        }
        458 => {
            l.v123 = (l.v282.wrapping_add(0_i64));
            let _ = (l.v266, l.v282);
            let _ = free(&[0_i64]);
            l.v121 = (l.v266 as i128);
            l.v120 = (l.v123 as u64);
            return Some(459);
        }
        459 => {
            let _ = ((((((l.memptr.wrapping_add(0_i64)) as u64) >> 16) as u16) as i64), (l.v273 as i64));
            let _ = ((l.memptr.wrapping_add(2_i64)), (l.v272 as i64));
            l.v290 = ((l.v298 as i64) as i128);
            l.v289 = ((l.v297 as i64) as i128);
            l.v288 = ((l.v296 as i64) as i128);
            l.v287 = ((l.v295 as i64) as i128);
            l.v124 = (_mm_load_si128(&[(l.v292 as i64)]) as i128);
            l.v286 = ((l.v294 as i64) as i128);
            l.v285 = ((l.v293 as i64) as i128);
            l.v284 = ((l.v124 as i64) as i128);
            l.src = (l.v291 as i128);
            let _ = ((((l.memptr.wrapping_add(0_i64)) as u8) as i64), (l.v118 as i64));
            let _ = ((((((l.memptr.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), l.v104);
            let _ = ((l.memptr.wrapping_add(1_i64)), l.v119);
            let _ = (l.v282, (l.v121 as i64));
            return Some(if ((l.v118 as i64) != 28_i64) { 460 } else { 585 });
        }
        460 => {
            return Some(if ((l.v118 as i64) == 32_i64) { 461 } else { 582 });
        }
        461 => {
            l.v125 = (((((l.v120 as i64) as u64) >> 32) as i64) as u64);
            return Some(if ((((((l.v120 as i64) as u64) >> 32) as i64) == 0_i64) || ((l.v258 as i64) != (l.v120 as i64))) { 462 } else { 464 });
        }
        462 => {
            l.v57 = -9223372036854775808_i64;
            return Some(522);
        }
        463 => {
            return Some(464);
        }
        464 => {
            l.v126 = (l.v238 as i32);
            return Some(if ((((l.v238.wrapping_add(46_i64)).wrapping_add(0_i64)) == (((l.v119 as u64) >> 32) as i64)) || (({ let _ = ({ l.v126 = (l.v238 as i32); (l.v126 as i64) }); (((l.v238.wrapping_add(46_i64)).wrapping_add(1_i64)) == (((l.v119 as u64) >> 32) as i64)) }) || ({ let _ = ({ l.v126 = (l.v238 as i32); (l.v126 as i64) }); (((l.v238.wrapping_add(46_i64)).wrapping_add(2_i64)) == (((l.v119 as u64) >> 32) as i64)) }))) { 465 } else { 577 });
        }
        465 => {
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 466 } else { 474 });
        }
        466 => {
            l.v126 = ((((((l.v126 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            let _ = (((0_i64 as u32) as i64), (l.v126 as i64));
            return Some(if (0_i64 > 1_i64) { 467 } else { 472 });
        }
        467 => {
            l.v250 = 2_i64;
            l.v251 = 0_i64;
            l.v252 = 29_i64;
            l.v254 = ((l.v305 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 29_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v249 as i64), 33618021_i64);
            let _ = (((l.v249 as i64).wrapping_add(1_i64)), 92_i64);
            l.v253 = 2211908157441_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 468 } else { 469 });
        }
        468 => {
            let _ = (0_i64, 0_i64);
            return Some(469);
        }
        469 => {
            l.v128 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 470 } else { 471 });
        }
        470 => {
            l.v128 = 0_i64;
            return Some(471);
        }
        471 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64, 0_i64]); 0_i64 });
            return Some(472);
        }
        472 => {
            return Some(581);
        }
        473 => {
            return Some(474);
        }
        474 => {
            let _ = ((l.v243.wrapping_add(20_i64)), 1_i64);
            l.v268 = l.v119;
            let _ = (l.v243, l.v119);
            let _ = ((l.v243.wrapping_add(4_i64)), ((((l.v120 as i64) as u64) >> 32) as i64));
            let _ = ((l.v243.wrapping_add(8_i64)), (l.v258 as i64));
            let _ = ((l.v243.wrapping_add(12_i64)), 4611686014132420608_i64);
            let _ = sub_1cca920(&[0_i64, 0_i64]);
            let _ = (0_i64, 0_i64);
            l.v134 = 0_i64;
            let _ = (0_i64, 0_i64);
            l.v280 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = sub_313520(&[0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            l.v135 = (l.v239 as i32);
            l.v136 = l.v240;
            return Some(if (l.v239 == 255_i64) { 475 } else { 476 });
        }
        475 => {
            l.v137 = l.ptr;
            return Some(477);
        }
        476 => {
            l.v137 = (l.v239 | ((((((((l.v239 as u64) >> 8) as u8) as i64).wrapping_shl((16_i64 as u32))) | (l.v239.wrapping_add(5_i64))).wrapping_shl((40_i64 as u32))) | ((l.v239.wrapping_add(1_i64)).wrapping_shl((8_i64 as u32)))));
            return Some(477);
        }
        477 => {
            return Some(if (0_i64 > 0_i64) { 478 } else { 479 });
        }
        478 => {
            let _ = free(&[0_i64]);
            return Some(479);
        }
        479 => {
            return Some(if ((l.v135 as i64) != 255_i64) { 480 } else { 487 });
        }
        _ => None,
    }
}

// split-helper 13/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part12(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb7610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cbd810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cc2f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_315480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_319b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_319c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_319d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_319e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_319ee0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v239 = l.v137;
            l.v240 = l.v136;
            let _ = (l.v243, 0_i64);
            let _ = ((l.v243.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v243.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 1610612768_i64);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (sub_1cb7610(&[0_i64, 0_i64]) != 0_i64) { 481 } else { 483 });
        }
        481 => {
            return Some(491);
        }
        482 => {
            return Some(483);
        }
        483 => {
            l.v257 = (l.v243.wrapping_add(8_i64));
            l.v57 = l.v243;
            l.v190 = ((l.v243.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v137 >= 6_i64) && ((((l.v136 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v136 & 3_i64) != 0_i64))) { 484 } else { 485 });
        }
        484 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(485);
        }
        485 => {
            l.v259 = ((l.v190 as i64) as u64);
            return Some(522);
        }
        486 => {
            return Some(487);
        }
        487 => {
            let _ = sub_315480(&[0_i64, 0_i64, 0_i64]);
            l.v156 = (l.v243.wrapping_add(8_i64));
            let _ = (0_i64, l.v243);
            l.v157 = ((l.v243.wrapping_add(16_i64)) as u64);
            l.v158 = ((l.v244 as i64) as u64);
            return Some(if (l.v243 != -3_i64) { 488 } else { 501 });
        }
        488 => {
            l.v159 = (l.v245 as i64);
            l.v162 = ((l.v245 as i64).wrapping_add(1_i64));
            l.v160 = (l.v246 as i16);
            l.v161 = (((((l.v246 as u64) >> 16) as u8) as i64) as i8);
            l.v261 = ((l.v246.wrapping_add(3_i64)) as i32);
            l.v262 = (((((l.v246 as u64) >> 8) as u8) as i64) as i8);
            l.v191 = (((l.v243.wrapping_add(8_i64)).wrapping_shr((8_i64 as u32))) as i32);
            l.v192 = (((l.v243.wrapping_add(8_i64)) & -65536_i64) as u64);
            l.v193 = (l.v243.wrapping_add(8_i64));
            return Some(489);
        }
        489 => {
            l.v194 = (((l.v191 as i64).wrapping_shl((8_i64 as u32))) | (l.v193 | (l.v192 as i64)));
            let _ = (((((l.v250 as u64) >> 8) as u8) as i64), (l.v262 as i64));
            let _ = ((l.v250.wrapping_add(3_i64)), (l.v261 as i64));
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), (l.v157 as i64));
            let _ = ((l.n.wrapping_add(1_i64)), (l.v158 as i64));
            let _ = ((l.v249 as i64), l.v159);
            let _ = (((l.v249 as i64).wrapping_add(1_i64)), l.v162);
            l.v250 = (((((l.v250 as i64) >> 16) << 16) | (((l.v160 as i64) as u16) as i64)));
            let _ = (((((l.v250 as u64) >> 16) as u8) as i64), (l.v161 as i64));
            l.v239 = 0_i64;
            l.v240 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            let _ = ((l.v243.wrapping_add(16_i64)), 1610612768_i64);
            let _ = (l.v243, l.v239);
            let _ = ((l.v243.wrapping_add(8_i64)), 0_i64);
            return Some(if (sub_1cbd810(&[0_i64, 0_i64]) != 0_i64) { 490 } else { 492 });
        }
        490 => {
            return Some(491);
        }
        491 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(492);
        }
        492 => {
            l.v57 = l.v239;
            l.v257 = l.v240;
            l.v195 = (0_i64 as u64);
            return Some(if (0_i64 == -2_i64) { 493 } else { 496 });
        }
        493 => {
            return Some(if ((l.v193 >= 6_i64) && (((((l.v157 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v157 as i64) & 3_i64) != 0_i64))) { 494 } else { 495 });
        }
        494 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(495);
        }
        495 => {
            return Some(499);
        }
        496 => {
            return Some(if (0_i64 > 0_i64) { 497 } else { 498 });
        }
        497 => {
            let _ = free(&[0_i64]);
            return Some(498);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v259 = ((l.v195 as i64) as u64);
            return Some(522);
        }
        500 => {
            return Some(501);
        }
        501 => {
            l.v159 = sub_1cc2f00(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64]);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == -1_i64) { 502 } else { 506 });
        }
        502 => {
            l.v191 = ((((((l.v191 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (0_i64, -2_i64);
            l.v193 = 4_i64;
            return Some(if (l.v156 != 0_i64) { 503 } else { 504 });
        }
        503 => {
            let _ = free(&[0_i64]);
            return Some(504);
        }
        504 => {
            l.v192 = (0_i64 as u64);
            return Some(489);
        }
        505 => {
            return Some(506);
        }
        506 => {
            let _ = ((l.v266.wrapping_add(0_i64)), 0_i64);
            let _ = (0_i64, (l.n.wrapping_add(0_i64)));
            l.v164 = ((l.n.wrapping_add(1_i64)) as u64);
            return Some(if (l.v156 != 0_i64) { 507 } else { 508 });
        }
        507 => {
            let _ = free(&[0_i64]);
            return Some(508);
        }
        508 => {
            l.v165 = (((((l.v164 as i64) as u64) >> 32) as i64) as u64);
            return Some(if ((l.v258 as i64) == (l.v165 as i64)) { 509 } else { 511 });
        }
        509 => {
            l.v189 = (0_i64 as i8);
            l.v57 = 0_i64;
            return Some(524);
        }
        510 => {
            return Some(511);
        }
        511 => {
            l.v166 = ((l.v165 as i64) as i32);
            l.v269 = (((((l.v269 as i64) >> 32) << 32) | ((((l.v238.wrapping_add(47_i64)).wrapping_add(3_i64)) as u32) as i64)));
            return Some(if (l.v269 == (l.v165 as i64)) { 512 } else { 545 });
        }
        512 => {
            let _ = sub_319b70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v239 != 0_i64) { 513 } else { 517 });
        }
        513 => {
            l.v196 = (l.v240 as u8);
            let _ = (0_i64, 0_i64);
            let _ = sub_319c90(&[0_i64, 0_i64]);
            l.v57 = 0_i64;
            l.v257 = 0_i64;
            l.v198 = ((l.n.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v196 as i64) >= 6_i64) && ((((0_i64 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((0_i64 & 3_i64) != 0_i64))) { 514 } else { 515 });
        }
        514 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(515);
        }
        515 => {
            l.v259 = ((l.v198 as i64) as u64);
            return Some(519);
        }
        516 => {
            return Some(517);
        }
        517 => {
            let _ = sub_319d30(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v243 != -3_i64) { 518 } else { 538 });
        }
        518 => {
            l.v250 = l.v246;
            l.v199 = (_mm_loadu_si128(&[(l.v243.wrapping_add(16_i64))]) as i128);
            l.v249 = ((l.v245 as i64) as i128);
            let _ = (l.n, (l.v199 as i64));
            let _ = (0_i64, l.v243);
            let _ = sub_319e10(&[0_i64, 0_i64]);
            l.v57 = l.v239;
            l.v257 = l.v240;
            l.v200 = (0_i64 as u64);
            let _ = sub_319ee0(&[0_i64]);
            l.v259 = ((l.v200 as i64) as u64);
            return Some(519);
        }
        519 => {
            return Some(if (0_i64 != 0_i64) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part13(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cc30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_313010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9deab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(521);
        }
        521 => {
            return Some(522);
        }
        522 => {
            l.v189 = (1_i64 as i8);
            let _ = (0_i64, (l.v259 as i64));
            return Some(523);
        }
        523 => {
            let _ = ((l.v266.wrapping_add(0_i64)), l.v257);
            return Some(524);
        }
        524 => {
            let _ = sub_313010(&[0_i64]);
            l.v1 = 0_i64;
            l.v255 = (l.v266.wrapping_add(0_i64));
            l.v2 = -9223372036854775808_i64;
            return Some(if (l.v263 == 0_i64) { 525 } else { 535 });
        }
        525 => {
            return Some(526);
        }
        526 => {
            l.v85 = ((l.v256 as i64).wrapping_add(0_i64));
            return Some(if ((l.v189 as i64) == 0_i64) { 527 } else { 529 });
        }
        527 => {
            return Some(613);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(530);
        }
        530 => {
            l.v60 = (l.v85.wrapping_add(4_i64));
            return Some(if (l.v57 != -9223372036854775808_i64) { 531 } else { 533 });
        }
        531 => {
            l.v218 = -1_i64;
            return Some(614);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(321);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(536);
        }
        536 => {
            let _ = free(&[0_i64]);
            return Some(526);
        }
        537 => {
            return Some(538);
        }
        538 => {
            let _ = (0_i64, (l.v243.wrapping_add(8_i64)));
            l.v169 = ((l.v243.wrapping_add(16_i64)) as i32);
            l.v268 = (l.v243.wrapping_add(16_i64));
            l.v170 = ((l.v244 as i64) as u64);
            l.v171 = (((((l.v245 as i64) as u64) >> 32) as i64) as i32);
            l.v172 = (((((l.v246 as u64) >> 16) as u8) as i64) as i8);
            return Some(if (0_i64 != 0_i64) { 539 } else { 540 });
        }
        539 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(540);
        }
        540 => {
            l.v169 = ((((((l.v169 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            let _ = (((0_i64 as u32) as i64), (l.v169 as i64));
            return Some(if (((l.v171 as i64) == 4_i64) && (((l.v172 as i64) == 32_i64) && ((l.v170 as i64) >= 4_i64))) { 541 } else { 544 });
        }
        541 => {
            l.v173 = l.v268;
            return Some(if ((l.v263.wrapping_add((l.v265.wrapping_neg()))) < l.v173) { 542 } else { 543 });
        }
        542 => {
            let _ = sub_16cc30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(543);
        }
        543 => {
            return Some(544);
        }
        544 => {
            l.v174 = l.v260;
            l.v175 = -9223372036854775808_i64;
            let _ = (0_i64, 0_i64);
            return Some(549);
        }
        545 => {
            l.v257 = malloc(&[0_i64]);
            return Some(if (l.v257 == 0_i64) { 546 } else { 548 });
        }
        546 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = sub_9deab0(&[0_i64]);
            return None;
        }
        547 => {
            return Some(548);
        }
        548 => {
            l.v176 = l.v257;
            let _ = ((l.v257.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v176, 0_i64);
            let _ = ((l.v176.wrapping_add(30_i64)), 7237954682158606700_i64);
            l.v260 = 38_i64;
            l.v175 = 38_i64;
            let _ = (((0_i64 as u32) as i64), 0_i64);
            l.v174 = (l.v259 as i64);
            l.v268 = (l.v266.wrapping_add(0_i64));
            return Some(549);
        }
        549 => {
            let _ = (l.v174, l.v175);
            return Some(if (0_i64 != 0_i64) { 550 } else { 551 });
        }
        550 => {
            let _ = free(&[0_i64]);
            return Some(551);
        }
        551 => {
            l.v57 = l.v260;
            return Some(if (l.v269 != (l.v166 as i64)) { 552 } else { 554 });
        }
        552 => {
            return Some(522);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(if (l.v260 >= 0_i64) { 555 } else { 557 });
        }
        555 => {
            let _ = (0_i64, (l.v259 as i64));
            l.v189 = (0_i64 as i8);
            return Some(523);
        }
        556 => {
            return Some(557);
        }
        557 => {
            return Some(if (l.v260 != -9223372036854775807_i64) { 558 } else { 576 });
        }
        558 => {
            return Some(if ((l.v236 as i64) >= 990000000_i64) { 559 } else { 573 });
        }
        559 => {
            l.v7 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v7 as i64) != 0_i64) { 560 } else { 562 });
        }
        _ => None,
    }
}

// split-helper 15/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part14(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb7610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cca920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_313010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_313520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(307);
        }
        561 => {
            return Some(562);
        }
        562 => {
            l.v93 = (((l.v236 as i64).wrapping_sub(990000000_i64)) as u32);
            return Some(563);
        }
        563 => {
            l.v92 = (l.v237 as u64);
            return Some(564);
        }
        564 => {
            let _ = sub_313010(&[0_i64]);
            l.v177 = sub_18308d0(&[0_i64]);
            l.v96 = ((if (l.v177 < l.v91) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v177 != l.v91) { 565 } else { 567 });
        }
        565 => {
            return Some(357);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(568);
        }
        568 => {
            return Some(if ((l.v95 as i64) >= (l.v93 as i64)) { 569 } else { 571 });
        }
        569 => {
            return Some(361);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(372);
        }
        572 => {
            return Some(573);
        }
        573 => {
            l.v154 = ((l.v236 as i64) as u32);
            return Some(574);
        }
        574 => {
            l.v93 = (((l.v154 as i64).wrapping_add(10000000_i64)) as u32);
            return Some(563);
        }
        575 => {
            return Some(576);
        }
        576 => {
            return Some(580);
        }
        577 => {
            return Some(if (0_i64 >= 3_i64) { 578 } else { 579 });
        }
        578 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 29_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 29_i64);
            let _ = ((l.v249 as i64), 0_i64);
            let _ = sub_600450(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(579);
        }
        579 => {
            return Some(580);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v92 = (l.v237 as u64);
            return Some(582);
        }
        582 => {
            return Some(583);
        }
        583 => {
            l.v93 = ((l.v236 as i64) as u32);
            return Some(564);
        }
        584 => {
            return Some(585);
        }
        585 => {
            return Some(if (((if ((((((l.v120 as i64) as u64) >> 24) as u8) as i64) == 0_i64) { 1_i64 } else { 0_i64 }) & (0_i64 & (if (((l.v238.wrapping_add(50_i64)).wrapping_add(2_i64)) == l.v119) { 1_i64 } else { 0_i64 }))) != 1_i64) { 586 } else { 588 });
        }
        586 => {
            return Some(583);
        }
        587 => {
            return Some(588);
        }
        588 => {
            let _ = ((l.v243.wrapping_add(20_i64)), 1_i64);
            let _ = (l.v243, ((((l.memptr.wrapping_add(0_i64)) as u64) >> 32) as i64));
            let _ = ((l.v243.wrapping_add(4_i64)), l.v119);
            let _ = ((l.v243.wrapping_add(8_i64)), (l.v258 as i64));
            let _ = ((l.v243.wrapping_add(12_i64)), 4611686014132420608_i64);
            let _ = sub_1cca920(&[0_i64, 0_i64]);
            let _ = (0_i64, 0_i64);
            l.v130 = 0_i64;
            let _ = (0_i64, 0_i64);
            l.v280 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = sub_313520(&[0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            l.v131 = (l.v239 as i32);
            l.v132 = (l.v240 as u64);
            return Some(if (l.v239 == 255_i64) { 589 } else { 590 });
        }
        589 => {
            l.v133 = l.ptr;
            return Some(591);
        }
        590 => {
            l.v133 = (l.v239 | ((((((((l.v239 as u64) >> 8) as u8) as i64).wrapping_shl((16_i64 as u32))) | (l.v239.wrapping_add(5_i64))).wrapping_shl((40_i64 as u32))) | ((l.v239.wrapping_add(1_i64)).wrapping_shl((8_i64 as u32)))));
            return Some(591);
        }
        591 => {
            return Some(if (0_i64 > 0_i64) { 592 } else { 593 });
        }
        592 => {
            let _ = free(&[0_i64]);
            return Some(593);
        }
        593 => {
            return Some(if ((l.v131 as i64) != 255_i64) { 594 } else { 604 });
        }
        594 => {
            l.v239 = l.v133;
            l.v240 = (l.v132 as i64);
            let _ = (l.v243, 0_i64);
            let _ = ((l.v243.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v243.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 1610612768_i64);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (sub_1cb7610(&[0_i64, 0_i64]) != 0_i64) { 595 } else { 597 });
        }
        595 => {
            return Some(491);
        }
        596 => {
            return Some(597);
        }
        597 => {
            let _ = ((l.v266.wrapping_add(0_i64)), (l.v243.wrapping_add(8_i64)));
            l.v57 = l.v243;
            l.v138 = (((((l.v138 as i64) >> 32) << 32) | (((l.v243.wrapping_add(16_i64)) as u32) as i64)));
            let _ = (0_i64, (l.v243.wrapping_add(16_i64)));
            return Some(if (l.v133 >= 6_i64) { 598 } else { 602 });
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.v138 = (((((l.v138 as i64) >> 32) << 32) | ((((l.v132 as i64) & 3_i64) as u32) as i64)));
            return Some(if (((l.v138.wrapping_sub(2_i64)) >= 2_i64) && (((l.v132 as i64) & 3_i64) != 0_i64)) { 600 } else { 601 });
        }
        _ => None,
    }
}

// split-helper 16/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part15(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cc30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cc2f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_313010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3146c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_315480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v138 = (0_i64.wrapping_sub(1_i64));
            return Some(601);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(687);
        }
        603 => {
            return Some(604);
        }
        604 => {
            let _ = sub_315480(&[0_i64, 0_i64, 0_i64]);
            l.v139 = (l.v243.wrapping_add(8_i64));
            let _ = (0_i64, l.v243);
            l.v132 = ((l.v243.wrapping_add(16_i64)) as u64);
            l.v141 = ((l.v244 as i64) as u64);
            return Some(if (l.v243 == -3_i64) { 605 } else { 674 });
        }
        605 => {
            let _ = sub_1cc2f00(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64]);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != -1_i64) { 606 } else { 671 });
        }
        606 => {
            l.v145 = 0_i64;
            l.v146 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v147 = (DWORD1(&[(l.v249 as i64)]) as i32);
            return Some(if (l.v139 != 0_i64) { 607 } else { 608 });
        }
        607 => {
            let _ = free(&[0_i64]);
            return Some(608);
        }
        608 => {
            return Some(if ((l.v147 as i64) == 0_i64) { 609 } else { 655 });
        }
        609 => {
            return Some(if (0_i64 != 0_i64) { 610 } else { 611 });
        }
        610 => {
            let _ = free(&[0_i64]);
            return Some(611);
        }
        611 => {
            return Some(612);
        }
        612 => {
            l.v57 = l.v263;
            l.v255 = l.v264;
            l.v1 = l.v265;
            let _ = sub_313010(&[0_i64]);
            return Some(613);
        }
        613 => {
            l.v218 = l.v57;
            l.v57 = l.v255;
            l.v255 = l.v1;
            l.v1 = (((((l.v1 as i64) >> 32) << 32) | (((l.v258 as i64) as u32) as i64)));
            return Some(614);
        }
        614 => {
            let _ = sub_3146c0(&[0_i64]);
            l.v58 = (l.v255 as u64);
            l.v207 = (l.v218 as u64);
            return Some(615);
        }
        615 => {
            l.v34 = (((l.v58 as i64).wrapping_shr((8_i64 as u32))) as u64);
            l.v2 = l.v57;
            return Some(616);
        }
        616 => {
            l.v223 = (((l.v34 as i64).wrapping_shl((8_i64 as u32))) as u64);
            l.v224 = (l.v58 as i64);
            l.v32 = ((l.v223 as i64).wrapping_add((l.v58 as i64)));
            return Some(if ((l.v207 as i64) == -1_i64) { 617 } else { 619 });
        }
        617 => {
            l.v3 = l.v270;
            return Some(737);
        }
        618 => {
            return Some(619);
        }
        619 => {
            return Some(if (((l.v238.wrapping_add(48_i64)).wrapping_add(3_i64)) == l.v1) { 620 } else { 648 });
        }
        620 => {
            l.v275 = (0_i64 as u64);
            l.v276 = 1_i64;
            l.v277 = 0_i64;
            return Some(if (l.v32 == 0_i64) { 621 } else { 626 });
        }
        621 => {
            l.v225 = 1_i64;
            l.v32 = 0_i64;
            l.v35 = (0_i64 as u64);
            l.v3 = l.v270;
            return Some(if ((l.v207 as i64) == 0_i64) { 622 } else { 624 });
        }
        622 => {
            return Some(640);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return Some(643);
        }
        625 => {
            return Some(626);
        }
        626 => {
            l.v238 = (l.v207 as i64);
            let _ = (((l.v256 as i64).wrapping_add(0_i64)), l.v2);
            let _ = sub_16cc30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v35 = ((l.v275 as i64) as u64);
            l.v32 = l.v277;
            l.v227 = (l.v224.wrapping_add((l.v223 as i64)));
            l.v228 = 0_i64;
            return Some(627);
        }
        627 => {
            return Some(if (2_i64 != 0_i64) { 628 } else { 647 });
        }
        628 => {
            l.v230 = ((((l.v256 as i64).wrapping_add(0_i64)).wrapping_add(l.v228)) as i8);
            l.v231 = (((if ((l.v230 as i64) < 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v231 as i64) > ((l.v35 as i64).wrapping_sub(l.v32))) { 629 } else { 633 });
        }
        629 => {
            l.v229 = ((((l.v256 as i64).wrapping_add(0_i64)).wrapping_add(l.v228)) as i8);
            let _ = sub_16cc30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v230 = ((l.v229 as i64) as i8);
            l.v35 = ((l.v275 as i64) as u64);
            l.v225 = l.v276;
            return Some(if ((l.v230 as i64) < 0_i64) { 630 } else { 632 });
        }
        630 => {
            return Some(635);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(637);
        }
        633 => {
            l.v225 = l.v276;
            return Some(if ((l.v230 as i64) < 0_i64) { 634 } else { 636 });
        }
        634 => {
            return Some(635);
        }
        635 => {
            l.v232 = (((l.v230 as i64) & 191_i64) as i8);
            l.v230 = ((((l.v230 as i64).wrapping_shr((6_i64 as u32))) | 192_i64) as i8);
            let _ = ((l.v32.wrapping_add((l.v225.wrapping_add(1_i64)))), (l.v232 as i64));
            return Some(636);
        }
        636 => {
            return Some(637);
        }
        637 => {
            let _ = ((l.v32.wrapping_add(l.v225)), (l.v230 as i64));
            l.v32 = (l.v32.wrapping_add((l.v231 as i64)));
            l.v277 = l.v32;
            return Some(if (l.v227 == 0_i64) { 638 } else { 645 });
        }
        638 => {
            l.v3 = l.v270;
            l.v2 = ((l.v256 as i64).wrapping_add(0_i64));
            return Some(if (l.v238 == 0_i64) { 639 } else { 642 });
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part16(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cc30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cbd810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v2 = l.v225;
            return Some(740);
        }
        641 => {
            return Some(642);
        }
        642 => {
            return Some(643);
        }
        643 => {
            let _ = free(&[0_i64]);
            return Some(640);
        }
        644 => {
            return Some(645);
        }
        645 => {
            return Some(627);
        }
        646 => {
            return Some(627);
        }
        647 => {
            return Some(648);
        }
        648 => {
            l.v35 = ((l.v207 as i64) as u64);
            let _ = sub_34ea90(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.memptr.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 649 } else { 652 });
        }
        649 => {
            l.v3 = l.v270;
            return Some(if ((l.v35 as i64) != 0_i64) { 650 } else { 651 });
        }
        650 => {
            let _ = free(&[0_i64]);
            return Some(651);
        }
        651 => {
            l.v35 = (-1_i64 as u64);
            return Some(653);
        }
        652 => {
            l.v3 = l.v270;
            return Some(653);
        }
        653 => {
            return Some(740);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v148 = l.v265;
            return Some(if ((l.v146 as i64) > (l.v263.wrapping_add((l.v265.wrapping_neg())))) { 656 } else { 658 });
        }
        656 => {
            let _ = sub_16cc30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v148 = l.v265;
            return Some(657);
        }
        657 => {
            let _ = memcpy(&[(0_i64.wrapping_add(l.v148)), 0_i64, 0_i64]);
            return Some(662);
        }
        658 => {
            return Some(if ((l.v146 as i64) != 0_i64) { 659 } else { 661 });
        }
        659 => {
            return Some(657);
        }
        660 => {
            return Some(661);
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v265 = ((l.v146 as i64).wrapping_add(l.v148));
            return Some(if (0_i64 != 0_i64) { 663 } else { 664 });
        }
        663 => {
            let _ = free(&[0_i64]);
            return Some(664);
        }
        664 => {
            l.v149 = sub_18308d0(&[0_i64]);
            l.v91 = l.v149;
            l.v149 = (((((l.v149 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (((0_i64 as u32) as i64), l.v149);
            l.v154 = ((l.v150 as i64) as u32);
            return Some(if ((l.v150 as i64) >= 990000000_i64) { 665 } else { 669 });
        }
        665 => {
            l.v7 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v7 as i64) != 0_i64) { 666 } else { 667 });
        }
        666 => {
            let _ = sub_172730(&[(0_i64.wrapping_add(48304751_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(667);
        }
        667 => {
            l.v93 = (((l.v150 as i64).wrapping_sub(990000000_i64)) as u32);
            return Some(563);
        }
        668 => {
            return Some(669);
        }
        669 => {
            return Some(574);
        }
        670 => {
            return Some(671);
        }
        671 => {
            l.v179 = ((((((l.v179 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (0_i64, -2_i64);
            l.v178 = 4_i64;
            l.v269 = 4_i64;
            return Some(if (l.v139 != 0_i64) { 672 } else { 673 });
        }
        672 => {
            let _ = free(&[0_i64]);
            return Some(673);
        }
        673 => {
            l.v180 = (0_i64 as u64);
            return Some(675);
        }
        674 => {
            l.v178 = (l.v245 as i64);
            l.v142 = l.v246;
            l.v143 = ((l.v245 as i64).wrapping_add(1_i64));
            l.v179 = (((l.v243.wrapping_add(8_i64)).wrapping_shr((8_i64 as u32))) as i32);
            l.v180 = (((l.v243.wrapping_add(8_i64)) & -65536_i64) as u64);
            l.v269 = (l.v243.wrapping_add(8_i64));
            return Some(675);
        }
        675 => {
            l.v181 = (((l.v179 as i64).wrapping_shl((8_i64 as u32))) | (l.v269 | (l.v180 as i64)));
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), (l.v132 as i64));
            let _ = ((l.n.wrapping_add(1_i64)), (l.v141 as i64));
            let _ = ((l.v249 as i64), l.v178);
            let _ = (((l.v249 as i64).wrapping_add(1_i64)), l.v143);
            l.v250 = l.v142;
            l.v239 = 0_i64;
            l.v240 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            let _ = ((l.v243.wrapping_add(16_i64)), 1610612768_i64);
            let _ = (l.v243, l.v239);
            let _ = ((l.v243.wrapping_add(8_i64)), 0_i64);
            return Some(if (sub_1cbd810(&[0_i64, 0_i64]) != 0_i64) { 676 } else { 678 });
        }
        676 => {
            return Some(491);
        }
        677 => {
            return Some(678);
        }
        678 => {
            l.v57 = l.v239;
            let _ = ((l.v266.wrapping_add(0_i64)), l.v240);
            l.v138 = (((((l.v138 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == -2_i64) { 679 } else { 683 });
        }
        679 => {
            return Some(if (l.v269 >= 6_i64) { 680 } else { 682 });
        }
        _ => None,
    }
}

// split-helper 18/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part17(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(599);
        }
        681 => {
            return Some(682);
        }
        682 => {
            return Some(686);
        }
        683 => {
            return Some(if (0_i64 > 0_i64) { 684 } else { 685 });
        }
        684 => {
            let _ = free(&[0_i64]);
            return Some(685);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(687);
        }
        687 => {
            return Some(if (l.v57 != -1_i64) { 688 } else { 690 });
        }
        688 => {
            l.v189 = (1_i64 as i8);
            return Some(524);
        }
        689 => {
            return Some(690);
        }
        690 => {
            l.v138 = (((((l.v138 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (((0_i64 as u32) as i64), l.v138);
            l.v92 = (l.v237 as u64);
            l.v93 = ((l.v236 as i64) as u32);
            return Some(if (((l.v266.wrapping_add(0_i64)) & 1_i64) != 0_i64) { 691 } else { 693 });
        }
        691 => {
            return Some(612);
        }
        692 => {
            return Some(693);
        }
        693 => {
            return Some(564);
        }
        694 => {
            return Some(695);
        }
        695 => {
            return Some(696);
        }
        696 => {
            l.v80 = -2_i64;
            l.v83 = 4_i64;
            return Some(if ((l.memptr.wrapping_add(1_i64)) != 0_i64) { 697 } else { 698 });
        }
        697 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(698);
        }
        698 => {
            l.v84 = (0_i64 as u64);
            return Some(700);
        }
        699 => {
            l.v304 = ((l.v284 as i64).wrapping_add(0_i64));
            l.v303 = ((l.src as i64) as i128);
            l.v82 = (((((l.memptr.wrapping_add(1_i64)) as u32) as i64).wrapping_shr((8_i64 as u32))) as i32);
            l.v84 = (((l.memptr.wrapping_add(1_i64)) & -65536_i64) as u64);
            l.v83 = (((l.memptr.wrapping_add(1_i64)) as u8) as i64);
            return Some(700);
        }
        700 => {
            l.v78 = (l.v83 | ((l.v84 as i64) | ((l.v82 as i64).wrapping_shl((8_i64 as u32)))));
            return Some(701);
        }
        701 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), l.v80);
            let _ = ((l.memptr.wrapping_add(1_i64)), l.v78);
            let _ = ((l.v282.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(1_i64)), l.v79);
            let _ = (((l.v284 as i64).wrapping_add(0_i64)), l.v304);
            l.src = ((l.v303 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 1_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            return Some(if (l.v80 == -2_i64) { 702 } else { 712 });
        }
        702 => {
            l.v239 = (l.memptr.wrapping_add(1_i64));
            let _ = (l.v243, l.v239);
            let _ = ((l.v243.wrapping_add(8_i64)), 0_i64);
            return Some(if (sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 703 } else { 705 });
        }
        703 => {
            return Some(491);
        }
        704 => {
            return Some(705);
        }
        705 => {
            l.v57 = 0_i64;
            l.v255 = 0_i64;
            l.v1 = (l.n.wrapping_add(0_i64));
            return Some(if (l.v78 >= 6_i64) { 706 } else { 711 });
        }
        706 => {
            let _ = (0_i64, (0_i64 & 3_i64));
            l.v2 = -9223372036854775808_i64;
            return Some(if ((0_i64.wrapping_sub(2_i64)) >= 2_i64) { 707 } else { 709 });
        }
        707 => {
            return Some(727);
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(732);
        }
        710 => {
            return Some(711);
        }
        711 => {
            return Some(718);
        }
        712 => {
            l.v239 = l.memptr;
            let _ = (l.v243, l.v239);
            let _ = ((l.v243.wrapping_add(8_i64)), 0_i64);
            return Some(if (sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 713 } else { 715 });
        }
        713 => {
            return Some(491);
        }
        714 => {
            return Some(715);
        }
        715 => {
            l.v57 = 0_i64;
            l.v255 = 0_i64;
            l.v1 = (l.n.wrapping_add(0_i64));
            return Some(if (l.v80 > 0_i64) { 716 } else { 717 });
        }
        716 => {
            let _ = free(&[0_i64]);
            return Some(717);
        }
        717 => {
            return Some(718);
        }
        718 => {
            l.v2 = -9223372036854775808_i64;
            return Some(732);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part18(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb7610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3146c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9deb50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            let _ = (0_i64, 0_i64);
            l.v72 = ((((0_i64 as u8) as i64) | ((((((((0_i64 as u64) >> 8) as u8) as i64).wrapping_shl((16_i64 as u32))) | (0_i64.wrapping_add(5_i64))).wrapping_shl((40_i64 as u32))) | ((0_i64.wrapping_add(1_i64)).wrapping_shl((8_i64 as u32))))) as u64);
            let _ = free(&[0_i64]);
            let _ = (l.v243, (l.v72 as i64));
            let _ = ((l.v243.wrapping_add(8_i64)), 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 1_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v282.wrapping_add(0_i64)), 1610612768_i64);
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.memptr.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_1cb7610(&[0_i64, 0_i64]) != 0_i64) { 722 } else { 724 });
        }
        722 => {
            return Some(491);
        }
        723 => {
            return Some(724);
        }
        724 => {
            l.v57 = 0_i64;
            l.v255 = 0_i64;
            l.v1 = (l.n.wrapping_add(0_i64));
            l.v73 = ((if ((l.v72 as i64) < 6_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v2 = -9223372036854775808_i64;
            return Some(if (!((l.v73 as i64) != 0_i64)) { 725 } else { 731 });
        }
        725 => {
            let _ = (0_i64, (0_i64 & 3_i64));
            return Some(if ((0_i64.wrapping_sub(2_i64)) >= 2_i64) { 726 } else { 730 });
        }
        726 => {
            return Some(727);
        }
        727 => {
            return Some(if (0_i64 != 0_i64) { 728 } else { 729 });
        }
        728 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(729);
        }
        729 => {
            return Some(730);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(732);
        }
        732 => {
            l.v85 = ((l.v256 as i64).wrapping_add(0_i64));
            return Some(530);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(736);
        }
        735 => {
            return Some(321);
        }
        736 => {
            let _ = sub_3146c0(&[0_i64]);
            l.v32 = 0_i64;
            l.v3 = 9223372036854775807_i64;
            return Some(737);
        }
        737 => {
            l.v35 = (-1_i64 as u64);
            return Some(if (l.v2 > 0_i64) { 738 } else { 739 });
        }
        738 => {
            let _ = free(&[0_i64]);
            return Some(739);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(if (((l.v274 as i64) == 0_i64) && (((l.v3 & 0_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 741 } else { 742 });
        }
        741 => {
            let _ = (0_i64, 1_i64);
            return Some(742);
        }
        742 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 743 } else { 755 });
        }
        743 => {
            return Some(744);
        }
        744 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(if ((l.v35 as i64) > -3_i64) { 745 } else { 747 });
        }
        745 => {
            return Some(759);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(748);
        }
        748 => {
            return Some(if (l.v32 == 0_i64) { 749 } else { 753 });
        }
        749 => {
            return Some(if ((l.v35 as i64) != 0_i64) { 750 } else { 751 });
        }
        750 => {
            let _ = free(&[0_i64]);
            return Some(751);
        }
        751 => {
            return Some(759);
        }
        752 => {
            return Some(753);
        }
        753 => {
            l.result = l.v271;
            let _ = (l.v271, (l.v35 as i64));
            let _ = ((l.result.wrapping_add(1_i64)), l.v2);
            let _ = ((l.result.wrapping_add(2_i64)), l.v32);
            l._ret = l.result;
            return None;
        }
        754 => {
            return Some(755);
        }
        755 => {
            return Some(if ((l.v35 as i64) <= -3_i64) { 756 } else { 758 });
        }
        756 => {
            return Some(748);
        }
        757 => {
            return Some(758);
        }
        758 => {
            return Some(759);
        }
        759 => {
            let _ = sub_9deb50(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.memptr.wrapping_add(0_i64)) != -1_i64) { 760 } else { 762 });
        }
        _ => None,
    }
}

// split-helper 20/20 | addr=0x9db7f0 | source=crates/kr-clipboard/src/lib.rs:155 | blocks=760..779
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9db7f0_part19(l: &mut Locals9DB7F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9deb50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.p_rem = (l.v282.wrapping_add(0_i64));
            let _ = (l.ptr, l.memptr);
            return Some(773);
        }
        761 => {
            return Some(762);
        }
        762 => {
            let _ = sub_9deb50(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 763 } else { 772 });
        }
        763 => {
            let _ = sub_9deb50(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.result = (l.v291.wrapping_add(0_i64));
            return Some(if ((l.v291.wrapping_add(0_i64)) != -1_i64) { 764 } else { 771 });
        }
        764 => {
            return Some(765);
        }
        765 => {
            l.v201 = (l.v291.wrapping_add(1_i64));
            l.v202 = ((l.v292 as i64).wrapping_add(0_i64));
            return Some(if (((l.v292 as i64).wrapping_add(0_i64)) != 0_i64) { 766 } else { 768 });
        }
        766 => {
            l.v203 = l.v271;
            let _ = (l.v271, l.result);
            let _ = ((l.v203.wrapping_add(1_i64)), l.v201);
            let _ = ((l.v203.wrapping_add(2_i64)), l.v202);
            l._ret = l.result;
            return None;
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(if (l.result != 0_i64) { 769 } else { 770 });
        }
        769 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(770);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(777);
        }
        772 => {
            return Some(773);
        }
        773 => {
            let _ = (((l.v292 as i64).wrapping_add(0_i64)), l.p_rem);
            let _ = (l.v291, l.ptr);
            l.result = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 774 } else { 776 });
        }
        774 => {
            return Some(765);
        }
        775 => {
            return Some(776);
        }
        776 => {
            return Some(777);
        }
        777 => {
            l.result = l.v271;
            let _ = (l.v271, -1_i64);
            l._ret = l.result;
            return None;
        }
        778 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9db7f0 | size=12992B | source=crates/kr-clipboard/src/lib.rs:155
// attributed_module=kr_clipboard | attr_crate=kr-clipboard | attr_source=crates/kr-clipboard/src/lib.rs:155 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9db7f0(mut a1: i64) -> i64 {
    let mut l = Locals9DB7F0 {
        a1,
        dest: 0_i64,
        i: 0_u32,
        memptr: 0_i64,
        n: 0_i64,
        p_rem: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        src: 0_i128,
        tv_nsec: 0_u32,
        v1: 0_i64,
        v10: 0_u64,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v115: 0_i32,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i32,
        v119: 0_i64,
        v120: 0_u64,
        v121: 0_i128,
        v122: false,
        v123: 0_i64,
        v124: 0_i128,
        v125: 0_u64,
        v126: 0_i32,
        v128: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i32,
        v132: 0_u64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i32,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i32,
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_i32,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_u32,
        v150: 0_u32,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_u32,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_u64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_i16,
        v161: 0_i8,
        v162: 0_i64,
        v164: 0_u64,
        v165: 0_u64,
        v166: 0_i32,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i32,
        v17: 0_i32,
        v170: 0_u64,
        v171: 0_i32,
        v172: 0_i8,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i32,
        v18: 0_i32,
        v180: 0_u64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: false,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i8,
        v19: 0_i32,
        v190: 0_u64,
        v191: 0_i32,
        v192: 0_u64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_u64,
        v196: 0_u8,
        v198: 0_u64,
        v199: 0_i128,
        v2: 0_i64,
        v20: 0_u32,
        v200: 0_u64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i32,
        v206: 0_i64,
        v207: 0_u64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i32,
        v210: 0_i64,
        v211: 0_i128,
        v212: 0_u32,
        v213: 0_u32,
        v214: 0_i32,
        v215: 0_u32,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_u32,
        v220: 0_i64,
        v221: 0_u64,
        v222: 0_i64,
        v223: 0_u64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i8,
        v230: 0_i8,
        v231: 0_u64,
        v232: 0_i8,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i8,
        v236: 0_u32,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v240: 0_i64,
        v243: 0_i64,
        v244: 0_u64,
        v245: 0_i128,
        v246: 0_i64,
        v249: 0_i128,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i128,
        v255: 0_i64,
        v256: 0_i128,
        v257: 0_i64,
        v258: 0_u64,
        v259: 0_u64,
        v26: 0_u32,
        v260: 0_i64,
        v261: 0_i32,
        v262: 0_i8,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i32,
        v273: 0_i16,
        v274: 0_i32,
        v275: 0_u64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v28: 0_i64,
        v280: 0_u64,
        v282: 0_i64,
        v284: 0_i128,
        v285: 0_i128,
        v286: 0_i128,
        v287: 0_i128,
        v288: 0_i128,
        v289: 0_i128,
        v29: 0_i64,
        v290: 0_i128,
        v291: 0_i64,
        v292: 0_i128,
        v293: 0_i128,
        v294: 0_i128,
        v295: 0_i128,
        v296: 0_i128,
        v297: 0_i128,
        v298: 0_i128,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i128,
        v301: 0_i32,
        v302: 0_i32,
        v303: 0_i128,
        v304: 0_i64,
        v305: 0_i128,
        v306: 0_i128,
        v309: 0_i64,
        v31: 0_i32,
        v311: 0_i32,
        v312: 0_i8,
        v313: 0_u64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i32,
        v32: 0_i64,
        v33: 0_i32,
        v34: 0_u64,
        v35: 0_u64,
        v38: 0_i64,
        v39: 0_i64,
        v4: false,
        v41: 0_u32,
        v42: 0_i32,
        v43: 0_u32,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_u64,
        v62: 0_i32,
        v63: 0_i32,
        v64: 0_i64,
        v65: 0_i64,
        v67: 0_i32,
        v68: 0_i32,
        v69: 0_i32,
        v7: false,
        v70: 0_i64,
        v72: 0_u64,
        v73: false,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v82: 0_i32,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u32,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_u64,
        v93: 0_u32,
        v94: 0_i64,
        v95: 0_u32,
        v96: false,
        v97: 0_i64,
        v98: 0_u8,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9db7f0_part0(&mut l, _pc),
            1 => sub_9db7f0_part1(&mut l, _pc),
            2 => sub_9db7f0_part2(&mut l, _pc),
            3 => sub_9db7f0_part3(&mut l, _pc),
            4 => sub_9db7f0_part4(&mut l, _pc),
            5 => sub_9db7f0_part5(&mut l, _pc),
            6 => sub_9db7f0_part6(&mut l, _pc),
            7 => sub_9db7f0_part7(&mut l, _pc),
            8 => sub_9db7f0_part8(&mut l, _pc),
            9 => sub_9db7f0_part9(&mut l, _pc),
            10 => sub_9db7f0_part10(&mut l, _pc),
            11 => sub_9db7f0_part11(&mut l, _pc),
            12 => sub_9db7f0_part12(&mut l, _pc),
            13 => sub_9db7f0_part13(&mut l, _pc),
            14 => sub_9db7f0_part14(&mut l, _pc),
            15 => sub_9db7f0_part15(&mut l, _pc),
            16 => sub_9db7f0_part16(&mut l, _pc),
            17 => sub_9db7f0_part17(&mut l, _pc),
            18 => sub_9db7f0_part18(&mut l, _pc),
            19 => sub_9db7f0_part19(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
