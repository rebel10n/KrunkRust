// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/socket/native.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=440 | chunks=11
#[allow(dead_code)]
struct LocalsB228E0 {
    a1: i64,
    dest: i64,
    i: i64,
    j: i8,
    p_fd: i64,
    ptr: i64,
    result: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: u64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v107: i64,
    v108: u64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i16,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i8,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: u64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i32,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i128,
    v135: i128,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i64,
    v14: i32,
    v140: i64,
    v142: i128,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i32,
    v150: i64,
    v151: u16,
    v152: u16,
    v154: i16,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i8,
    v16: i32,
    v161: i64,
    v162: i64,
    v163: i8,
    v164: i64,
    v17: u64,
    v18: u64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i8,
    v29: i8,
    v3: i64,
    v30: i8,
    v31: i64,
    v32: i32,
    v33: i32,
    v34: i64,
    v35: i16,
    v36: i16,
    v37: f64,
    v38: f64,
    v39: i128,
    v4: i64,
    v40: i64,
    v41: u64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: bool,
    v46: i64,
    v47: i64,
    v48: i16,
    v5: i64,
    v50: i32,
    v51: f64,
    v52: f64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i128,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: u64,
    v66: i64,
    v67: u64,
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
    v77: i64,
    v78: i64,
    v8: i64,
    v80: i64,
    v81: u64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i128,
    v89: i8,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i128,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part0(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4d7530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i src;
            // __m256i fd;
            l.v145 = 0_i64;
            l.v3 = l.a1;
            l.v127 = (l.a1.wrapping_add(30_i64));
            l.v128 = (l.a1.wrapping_add(31_i64));
            l.v119 = (l.a1.wrapping_add(28_i64));
            l.v121 = (l.a1.wrapping_add(29_i64));
            l.v126 = (l.a1.wrapping_add(32_i64));
            l.v4 = (l.a1.wrapping_add(16_i64));
            return Some(if (l.v4 == 0_i64) { 1 } else { 6 });
        }
        1 => {
            l.v17 = (malloc(&[12_i64]) as u64);
            return Some(if ((l.v17 as i64) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(78);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v18 = ((((((l.v18 as i64) >> 32) << 32) | (((l.v17 as i64) as u32) as i64))) as u64);
            l.v19 = 12_i64;
            let _ = qmemcpy(&[(l.v17 as i64), ("missing host".as_ptr() as i64), 12_i64]);
            l.v20 = ((((l.v17 as i64) as u64) >> 32) as i64);
            l.v21 = 12_i64;
            l.v22 = l.v121;
            return Some(128);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v2 = (l.a1.wrapping_add(15_i64));
            l.v5 = sub_4d7530(&[l.v2, l.v4]);
            l.v7 = (l.v6.wrapping_add(l.v5));
            l.v8 = (l.v5.wrapping_neg());
            l.v9 = 0_i64;
            return Some(7);
        }
        7 => {
            return Some(if (l.v9 == l.v6) { 8 } else { 10 });
        }
        8 => {
            l.v11 = l.v6;
            return Some(21);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v11 = l.v9;
            l.v12 = (l.v9.wrapping_add(l.v5));
            l.v13 = ((l.v9.wrapping_add(l.v5)) as i32);
            return Some(if (((l.v13 as i64) & 128_i64) == 0_i64) { 11 } else { 12 });
        }
        11 => {
            l.v10 = (l.v12.wrapping_add(1_i64));
            return Some(19);
        }
        12 => {
            l.v14 = (((l.v13 as i64) & 31_i64) as i32);
            l.v15 = (((l.v12.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v13 as i64) <= 223_i64) { 13 } else { 14 });
        }
        13 => {
            l.v10 = (l.v12.wrapping_add(2_i64));
            l.v13 = (((l.v15 as i64) | ((l.v14 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(18);
        }
        14 => {
            l.v16 = ((((l.v15 as i64).wrapping_shl((6_i64 as u32))) | ((l.v12.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v13 as i64) < 240_i64) { 15 } else { 16 });
        }
        15 => {
            l.v10 = (l.v12.wrapping_add(3_i64));
            l.v13 = ((((l.v14 as i64).wrapping_shl((12_i64 as u32))) | (l.v16 as i64)) as i32);
            return Some(17);
        }
        16 => {
            l.v10 = (l.v12.wrapping_add(4_i64));
            l.v13 = (((((l.v13 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v16 as i64).wrapping_shl((6_i64 as u32))) | ((l.v12.wrapping_add(3_i64)) & 63_i64))) as i32);
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v9 = (l.v10.wrapping_add((l.v5.wrapping_neg())));
            return Some(if ((l.v13 as i64) == 91_i64) { 7 } else { 20 });
        }
        20 => {
            l.v7 = l.v12;
            return Some(21);
        }
        21 => {
            l.v23 = (l.v6.wrapping_sub(l.v11));
            l.v24 = (l.v11.wrapping_add(l.v5));
            l.v25 = 0_i64;
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if true { 24 } else { 34 });
        }
        24 => {
            l.v1 = l.v23;
            return Some(if (l.v23 == 0_i64) { 25 } else { 27 });
        }
        25 => {
            l.v120 = (0_i64.wrapping_add(1_i64));
            return Some(50);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v26 = (l.v24.wrapping_add(l.v23));
            l.v27 = (l.v24.wrapping_add((l.v1.wrapping_sub(1_i64))));
            return Some(if (l.v27 < 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(34);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v23 = (l.v26.wrapping_sub((1_i64.wrapping_sub(l.v7))));
            return Some(if (l.v27 != 93_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(42);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(23);
        }
        34 => {
            l.v28 = ((l.v26.wrapping_sub(2_i64)) as i8);
            return Some(if ((l.v28 as i64) >= -64_i64) { 35 } else { 36 });
        }
        35 => {
            l.v31 = (l.v26.wrapping_sub(2_i64));
            l.v33 = (((l.v28 as i64) & 31_i64) as i32);
            return Some(40);
        }
        36 => {
            l.v29 = ((l.v26.wrapping_sub(3_i64)) as i8);
            return Some(if ((l.v29 as i64) >= -64_i64) { 37 } else { 38 });
        }
        37 => {
            l.v31 = (l.v26.wrapping_sub(3_i64));
            l.v32 = (((l.v29 as i64) & 15_i64) as i32);
            return Some(39);
        }
        38 => {
            l.v30 = ((l.v26.wrapping_sub(4_i64)) as i8);
            l.v31 = (l.v26.wrapping_sub(4_i64));
            l.v32 = (((((l.v30 as i64) & 7_i64).wrapping_shl((6_i64 as u32))) | ((l.v29 as i64) & 63_i64)) as i32);
            return Some(39);
        }
        39 => {
            l.v33 = ((((l.v32 as i64).wrapping_shl((6_i64 as u32))) | ((l.v28 as i64) & 63_i64)) as i32);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part1(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1849430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a71d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4d32e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b249d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v8 = ((l.v33 as i64).wrapping_shl((6_i64 as u32)));
            l.v27 = (l.v8 | ((l.v24.wrapping_add((l.v1.wrapping_sub(1_i64)))) & 63_i64));
            l.v23 = (l.v31.wrapping_sub(l.v7));
            return Some(if (l.v27 == 93_i64) { 22 } else { 41 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if (l.v1 < 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = sub_16c9a0(&[l.v8, l.v27, l.v23]);
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if true { 46 } else { 423 });
        }
        46 => {
            l.v115 = l.v24;
            l.v120 = sub_308640(&[l.v1, 1_i64]);
            return Some(if (l.v120 == 0_i64) { 47 } else { 49 });
        }
        47 => {
            let _ = sub_16c973(&[1_i64, l.v1]);
            l._ret = sub_b249d0(&[l.v116]);
            return None;
        }
        48 => {
            return Some(49);
        }
        49 => {
            let _ = memcpy(&[l.v120, l.v115, l.v1]);
            l.v25 = l.v1;
            return Some(50);
        }
        50 => {
            let _ = sub_4d32e0(&[l.ptr, l.v2, l.v4]);
            l.v34 = l.ptr;
            l.v35 = ((l.ptr.wrapping_add(16_i64)) as i16);
            l.v36 = (80_i64 as i16);
            return Some(if ((l.v3.wrapping_add(96_i64)) == 2_i64) { 51 } else { 56 });
        }
        51 => {
            l.v44 = (l.v3.wrapping_add(13_i64));
            return Some(if ((l.v44.wrapping_add(16_i64)) == 3_i64) { 52 } else { 55 });
        }
        52 => {
            l.v45 = ((if (bcmp(&[(l.v44.wrapping_add(8_i64)), 0_i64, 3_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v36 = (80_i64 as i16);
            return Some(if ((l.v45 as i64) != 0_i64) { 53 } else { 54 });
        }
        53 => {
            l.v36 = (443_i64 as i16);
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if (l.v34 == 0_i64) { 57 } else { 58 });
        }
        57 => {
            l.v35 = ((l.v36 as i64) as i16);
            return Some(58);
        }
        58 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v120);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v25);
            let _ = ((0_i64.wrapping_add(8_i64)), (l.v35 as i64));
            let _ = sub_1849430(&[l.ptr, 0_i64]);
            l.v2 = l.ptr;
            l.v4 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.ptr != 0_i64) { 59 } else { 117 });
        }
        59 => {
            l.v39 = ((l.ptr.wrapping_add(16_i64)) as i128);
            return Some(if (l.ptr == (l.ptr.wrapping_add(8_i64))) { 60 } else { 61 });
        }
        60 => {
            l.v124 = (l.ptr.wrapping_add(16_i64));
            l.v125 = ((((l.ptr.wrapping_add(24_i64)).wrapping_sub(l.ptr)).wrapping_shr((5_i64 as u32))) as u64);
            l.v122 = l.ptr;
            return Some(75);
        }
        61 => {
            l.v40 = l.v3;
            l.v41 = (((l.ptr.wrapping_add(24_i64)).wrapping_sub((l.ptr.wrapping_add(8_i64)))) as u64);
            l.v125 = ((((l.ptr.wrapping_add(24_i64)).wrapping_sub((l.ptr.wrapping_add(8_i64)))).wrapping_shr((5_i64 as u32))) as u64);
            return Some(if ((l.v125 as i64) < ((l.ptr.wrapping_add(16_i64)).wrapping_shr((1_i64 as u32)))) { 62 } else { 74 });
        }
        62 => {
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 4_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), 0_i64);
            return Some(if (l.v4 == ((l.v39 as i64).wrapping_add(1_i64))) { 63 } else { 68 });
        }
        63 => {
            l.v122 = 0_i64;
            l.v42 = 0_i64;
            l.v3 = l.v40;
            return Some(if ((l.v39 as i64) == 0_i64) { 64 } else { 67 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v125 = ((l.v125 as i64).wrapping_add(l.v42) as u64);
            l.v124 = l.ptr;
            return Some(76);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(72);
        }
        68 => {
            let _ = sub_1a71d0(&[l.ptr, 0_i64, (l.v125 as i64), 4_i64, 32_i64, (l.v37 as i64), (l.v38 as i64)]);
            l.v42 = (l.ptr.wrapping_add(16_i64));
            l.v122 = (l.ptr.wrapping_add(8_i64));
            let _ = memcpy(&[((l.ptr.wrapping_add(8_i64)).wrapping_add((32_i64.wrapping_mul((l.ptr.wrapping_add(16_i64)))))), l.v4, (l.v41 as i64)]);
            l.v3 = l.v40;
            return Some(if ((l.v39 as i64) == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(65);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = free(&[l.v2]);
            return Some(65);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v124 = (l.ptr.wrapping_add(16_i64));
            let _ = memmove(&[l.ptr, (l.ptr.wrapping_add(8_i64)), ((l.ptr.wrapping_add(24_i64)).wrapping_sub((l.ptr.wrapping_add(8_i64))))]);
            l.v122 = l.v2;
            l.v3 = l.v40;
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v123 = 12_i64;
            l.v46 = malloc(&[12_i64]);
            return Some(if (l.v46 == 0_i64) { 77 } else { 80 });
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = sub_16c973(&[1_i64, 12_i64]);
            return Some(239);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part2(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1830bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35c100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v47 = l.v46;
            let _ = qmemcpy(&[l.v46, ("no addresses".as_ptr() as i64), 12_i64]);
            l.v118 = l.v3;
            return Some(if (((l.v125 as i64) != 0_i64) && ({ let _ = ({ l.v48 = (l.v122 as i16); (l.v48 as i64) }); ({ let _ = qmemcpy(&[l.dest, (l.v122.wrapping_add(2_i64)), 30_i64]); ((l.v48 as i64) != 2_i64) }) })) { 81 } else { 108 });
        }
        81 => {
            l.v125 = ((l.v125 as i64).wrapping_mul(32_i64) as u64);
            l.v53 = 12_i64;
            l.v20 = 32_i64;
            return Some(82);
        }
        82 => {
            return Some(if true { 83 } else { 100 });
        }
        83 => {
            let _ = (l.ptr, (l.v48 as i64));
            let _ = qmemcpy(&[(l.ptr.wrapping_add(2_i64)), l.dest, 30_i64]);
            let _ = sub_1830bd0(&[l.v150, l.ptr]);
            return Some(if ((l.v150.wrapping_add(0_i64)) == 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(100);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v54 = (l.v150.wrapping_add(8_i64));
            let _ = ((l.v134 as i64), (l.v150.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_35c100(&[(l.v134 as i64), 0_i64]) != 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(156);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v18 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v129 = (0_i64.wrapping_add(0_i64));
            l.v123 = (0_i64.wrapping_add(2_i64));
            return Some(if (l.v53 != 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = free(&[l.v47]);
            return Some(91);
        }
        91 => {
            return Some(if ((((l.v54 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v54 & 3_i64) != 0_i64)) { 92 } else { 93 });
        }
        92 => {
            let _ = (l.v54.wrapping_sub(1_i64));
            return Some(93);
        }
        93 => {
            return Some(if ((l.v125 as i64) == l.v20) { 94 } else { 96 });
        }
        94 => {
            l.v43 = l.v129;
            return Some(109);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v48 = ((l.v122.wrapping_add(l.v20)) as i16);
            let _ = qmemcpy(&[l.dest, (l.v122.wrapping_add((l.v20.wrapping_add(2_i64)))), 30_i64]);
            l.v20 = (l.v20 as i64).wrapping_add(32_i64);
            l.v47 = (l.v18 as i64);
            l.v43 = l.v129;
            l.v53 = l.v129;
            return Some(if ((l.v48 as i64) == 2_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(109);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(82);
        }
        100 => {
            l.v18 = ((((((l.v18 as i64) >> 32) << 32) | (((l.v150.wrapping_add(4_i64)) as u32) as i64))) as u64);
            return Some(if (l.v124 != 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = free(&[l.v122]);
            return Some(102);
        }
        102 => {
            l.v43 = -1_i64;
            return Some(if (l.v53 != 0_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = free(&[l.v47]);
            return Some(104);
        }
        104 => {
            l.v3 = l.v118;
            l.v22 = l.v121;
            return Some(if (l.v1 != 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(124);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(115);
        }
        108 => {
            l.v18 = (l.v47 as u64);
            l.v43 = 12_i64;
            return Some(109);
        }
        109 => {
            return Some(if (l.v124 != 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = free(&[l.v122]);
            return Some(111);
        }
        111 => {
            l.v20 = ((((l.v18 as i64) as u64) >> 32) as i64);
            l.v3 = l.v118;
            l.v22 = l.v121;
            return Some(if (l.v1 != 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(124);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(126);
        }
        116 => {
            return Some(117);
        }
        117 => {
            let _ = (l.v150, (l.ptr.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.dest.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((l.dest.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_35c100(&[l.v150, l.dest]) != 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(156);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part3(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __errno_location = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fcntl = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let setsockopt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a71d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e9890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b249d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b256f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b25790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b258c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b25c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b28c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b28d70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2d510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v18 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v43 = (0_i64.wrapping_add(0_i64));
            l.v123 = (0_i64.wrapping_add(2_i64));
            return Some(if ((((l.v4 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v4 & 3_i64) != 0_i64)) { 121 } else { 122 });
        }
        121 => {
            let _ = (l.v4.wrapping_sub(1_i64));
            return Some(122);
        }
        122 => {
            l.v20 = ((((l.v18 as i64) as u64) >> 32) as i64);
            l.v22 = l.v121;
            return Some(if (l.v1 != 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            let _ = free(&[l.v120]);
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v21 = l.v123;
            return Some(if (l.v43 != -1_i64) { 127 } else { 136 });
        }
        127 => {
            l.v19 = l.v43;
            return Some(128);
        }
        128 => {
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v19);
            let _ = ((l.ptr.wrapping_add(20_i64)), l.v20);
            let _ = ((l.ptr.wrapping_add(21_i64)), ((((l.v20 as u64) >> 8) as u8) as i64));
            let _ = ((l.ptr.wrapping_add(22_i64)), ((((l.v20 as u64) >> 16) as u8) as i64));
            let _ = ((l.ptr.wrapping_add(23_i64)), ((((l.v20 as u64) >> 24) as u8) as i64));
            let _ = ((l.ptr.wrapping_add(16_i64)), (l.v18 as i64));
            let _ = ((l.ptr.wrapping_add(17_i64)), (((((l.v18 as i64) as u64) >> 8) as u8) as i64));
            let _ = ((l.ptr.wrapping_add(18_i64)), (((((l.v18 as i64) as u64) >> 16) as u8) as i64));
            let _ = ((l.ptr.wrapping_add(19_i64)), (((((l.v18 as i64) as u64) >> 24) as u8) as i64));
            let _ = ((l.ptr.wrapping_add(24_i64)), l.v21);
            let _ = (l.ptr, -9223372036854775806_i64);
            let _ = sub_b249d0(&[l.dest]);
            return Some(if ((l.dest.wrapping_add(0_i64)) != -2_i64) { 129 } else { 130 });
        }
        129 => {
            let _ = sub_b256f0(&[l.dest]);
            return Some(130);
        }
        130 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), 1006_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), 1_i64);
            let _ = (l.ptr, -9223372036854775805_i64);
            let _ = sub_b249d0(&[l.dest]);
            return Some(if ((l.dest.wrapping_add(0_i64)) != -2_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = sub_b256f0(&[l.dest]);
            return Some(132);
        }
        132 => {
            return Some(if (_InterlockedDecrement64(&[l.v126]) == 0_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = sub_1cf6440(&[l.v126]);
            return Some(134);
        }
        134 => {
            let _ = sub_b25790(&[l.v119, l.v22]);
            let _ = sub_b258c0(&[l.v127, l.v128]);
            l._ret = sub_b2d510(&[l.v3]);
            return None;
        }
        135 => {
            return Some(136);
        }
        136 => {
            let _ = (l.ptr, 1_i64);
            return Some(if (setsockopt(&[(l.v18 as i64), 6_i64, 1_i64, l.ptr, 4_i64]) == -1_i64) { 137 } else { 140 });
        }
        137 => {
            let _ = __errno_location(&[]);
            return Some(if (0_i64 != 0_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = (0_i64, 0_i64);
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v50 = (fcntl(&[(l.v18 as i64), 1030_i64, 3_i64]) as i32);
            return Some(if ((l.v50 as i64) == -1_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(423);
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v156 = 131072_i64;
            l.v157 = 131072_i64;
            l.v158 = -1_i64;
            l.v159 = (0_i64 as i8);
            let _ = sub_b25c10(&[l.ptr, l.v3, (l.v18 as i64), 0_i64]);
            return Some(if (l.ptr == 2_i64) { 144 } else { 157 });
        }
        144 => {
            let _ = memcpy(&[0_i64, (l.ptr.wrapping_add(8_i64)), 1232_i64]);
            let _ = (l.v150, 0_i64);
            let _ = ((l.v150.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v150.wrapping_add(16_i64)), 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 145 } else { 147 });
        }
        145 => {
            let _ = sub_1a71d0(&[l.v150, 0_i64, 34_i64, 1_i64, 1_i64, (l.v51 as i64), (l.v52 as i64)]);
            l.v71 = (l.v150.wrapping_add(8_i64));
            l.v72 = (l.v150.wrapping_add(16_i64));
            let _ = (((l.v150.wrapping_add(8_i64)).wrapping_add(((l.v150.wrapping_add(16_i64)).wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v71.wrapping_add(l.v72)), 0_i64);
            let _ = ((l.v71.wrapping_add((l.v72.wrapping_add(32_i64)))), 10603_i64);
            let _ = ((l.v150.wrapping_add(16_i64)), (l.v72.wrapping_add(34_i64)));
            return Some(149);
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = ((l.v134 as i64), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v134 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_34ccb0(&[l.v150, 0_i64, 0_i64, 0_i64]) == 0_i64) { 148 } else { 155 });
        }
        148 => {
            return Some(149);
        }
        149 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v150, 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_b249d0(&[l.v150]);
            return Some(if (l.v150 != -2_i64) { 150 } else { 151 });
        }
        150 => {
            let _ = sub_b256f0(&[l.v150]);
            return Some(151);
        }
        151 => {
            l.v154 = (1006_i64 as i16);
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            let _ = (0_i64, -9223372036854775805_i64);
            let _ = sub_b249d0(&[l.v150]);
            return Some(if (l.v150 != -2_i64) { 152 } else { 153 });
        }
        152 => {
            let _ = sub_b256f0(&[l.v150]);
            return Some(153);
        }
        153 => {
            let _ = sub_b28c40(&[0_i64]);
            l.v18 = ((((((l.v18 as i64) >> 32) << 32) | (((l.v50 as i64) as u32) as i64))) as u64);
            return Some(433);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v117 as i64), 0_i64, 0_i64]);
            return Some(157);
        }
        157 => {
            let _ = memcpy(&[l.dest, l.ptr, 1320_i64]);
            let _ = sub_b28d70(&[l.v146]);
            let _ = sub_5e9890(&[l.v147]);
            l.v56 = l.v128;
            l.v57 = l.v127;
            return Some(if (l.v148 > 0_i64) { 158 } else { 159 });
        }
        158 => {
            let _ = free(&[l.v149]);
            return Some(159);
        }
        159 => {
            l.v129 = (((((l.v129 as i64) >> 32) << 32) | (((l.v50 as i64) as u32) as i64)));
            l.v130 = 0_i64;
            l.v131 = 0_i64;
            l.i = 0_i64;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part4(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182dc20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a8230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b249d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b256f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b28e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b29340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b297e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b29900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b29be0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b29d80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if true { 161 } else { 168 });
        }
        161 => {
            l.v132 = l.i;
            let _ = sub_b28e50(&[(l.v137 as i64), l.v57, l.v56]);
            l.v1 = (l.v137 as i64);
            return Some(if ((l.v137 as i64) != 0_i64) { 163 } else { 165 });
        }
        162 => {
            l.i = (l.v62.wrapping_add(1_i64));
            return Some(160);
        }
        163 => {
            return Some(168);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v62 = l.v132;
            return Some(if (l.v132 == l.v130) { 166 } else { 167 });
        }
        166 => {
            let _ = sub_1a8230(&[l.v130]);
            return Some(167);
        }
        167 => {
            l.v59 = l.v131;
            l.v60 = (5_i64.wrapping_mul(l.v62));
            let _ = ((l.v131.wrapping_add((l.v60.wrapping_add(4_i64)))), l.v139);
            l.v61 = ((l.v137 as i64) as i128);
            let _ = ((l.v59.wrapping_add(((8_i64.wrapping_mul(l.v60)).wrapping_add(16_i64)))), (l.v138 as i64));
            let _ = ((l.v59.wrapping_add((8_i64.wrapping_mul(l.v60)))), (l.v61 as i64));
            return Some(160);
        }
        168 => {
            return Some(if ((l.v137 as i64) != 2_i64) { 169 } else { 241 });
        }
        169 => {
            l.v4 = l.v121;
            l.v2 = l.v119;
            return Some(170);
        }
        170 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), -1_i64);
            let _ = sub_b29340(&[0_i64, l.dest, l.v164, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 171 } else { 172 });
        }
        171 => {
            let _ = sub_b297e0(&[0_i64]);
            return Some(172);
        }
        172 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), 2_i64);
            let _ = sub_b29900(&[0_i64, l.dest, l.v164, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 173 } else { 175 });
        }
        173 => {
            let _ = (l.ptr, 0_i64);
            return Some(193);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v118 = l.v3;
            l.v65 = (l.v162 as u64);
            return Some(if (l.v162 != 0_i64) { 176 } else { 189 });
        }
        176 => {
            l.v66 = l.v161;
            return Some(177);
        }
        177 => {
            return Some(if ((sub_b29be0(&[l.v164, l.v66, (l.v65 as i64)]) & 1_i64) == 0_i64) { 178 } else { 187 });
        }
        178 => {
            return Some(if ((l.v67 as i64) == 0_i64) { 179 } else { 181 });
        }
        179 => {
            l.v67 = (sub_182dc20(&[3_i64, 0_i64, 30_i64]) as u64);
            return Some(187);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v68 = ((l.v65 as i64).wrapping_sub((l.v67 as i64)));
            return Some(if ((l.v65 as i64) < (l.v67 as i64)) { 182 } else { 183 });
        }
        182 => {
            let _ = sub_172550(&[0_i64, (l.v67 as i64), (l.v65 as i64), 0_i64]);
            return Some(183);
        }
        183 => {
            l.v162 = 0_i64;
            return Some(if ((l.v65 as i64) == (l.v67 as i64)) { 184 } else { 186 });
        }
        184 => {
            return Some(190);
        }
        185 => {
            return Some(186);
        }
        186 => {
            let _ = memmove(&[l.v66, (l.v66.wrapping_add((l.v67 as i64))), ((l.v65 as i64).wrapping_sub((l.v67 as i64)))]);
            l.v162 = l.v68;
            l.v65 = (l.v68 as u64);
            return Some(177);
        }
        187 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), (l.v67 as i64));
            return Some(192);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v69 = sub_b29d80(&[l.v164]);
            return Some(if (l.v69 != 0_i64) { 191 } else { 194 });
        }
        191 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v69);
            return Some(192);
        }
        192 => {
            l.v3 = l.v118;
            l.v4 = l.v121;
            l.v2 = l.v119;
            return Some(193);
        }
        193 => {
            l.v70 = (l.v138 as i64);
            let _ = sub_b297e0(&[l.ptr]);
            return Some(195);
        }
        194 => {
            l.v163 = (0_i64 as i8);
            l.v3 = l.v118;
            l.v4 = l.v121;
            l.v2 = l.v119;
            l.v70 = (l.v138 as i64);
            return Some(195);
        }
        195 => {
            l.v73 = malloc(&[57_i64]);
            return Some(if (l.v73 != 0_i64) { 196 } else { 238 });
        }
        196 => {
            let _ = qmemcpy(&[l.v73, ("WebSocket is closed before the connection is established.".as_ptr() as i64), 57_i64]);
            let _ = ((l.ptr.wrapping_add(8_i64)), 57_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), l.v73);
            let _ = ((l.ptr.wrapping_add(24_i64)), 57_i64);
            let _ = (l.ptr, -9223372036854775806_i64);
            let _ = sub_b249d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 197 } else { 198 });
        }
        197 => {
            let _ = sub_b256f0(&[0_i64]);
            return Some(198);
        }
        198 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), 1006_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), 1_i64);
            let _ = (l.ptr, -9223372036854775805_i64);
            let _ = sub_b249d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 199 } else { 200 });
        }
        199 => {
            let _ = sub_b256f0(&[0_i64]);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part5(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_b2d330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if (l.v1 != 2_i64) { 201 } else { 212 });
        }
        201 => {
            return Some(if (l.v1 != 0_i64) { 202 } else { 206 });
        }
        202 => {
            l.v70 = ((l.v138 as i64).wrapping_add(1_i64));
            return Some(if ((l.v138 as i64) <= 0_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(213);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(210);
        }
        206 => {
            return Some(if (((l.v137 as i64).wrapping_add(1_i64)) == 0_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(213);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v74 = l.v70;
            return Some(211);
        }
        211 => {
            let _ = free(&[l.v74]);
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v75 = l.v131;
            l.v76 = l.v132;
            l.v50 = (l.v129 as i32);
            return Some(if (l.v132 == 0_i64) { 214 } else { 219 });
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(if (l.v130 != 0_i64) { 216 } else { 217 });
        }
        216 => {
            let _ = free(&[l.v75]);
            return Some(217);
        }
        217 => {
            let _ = sub_b2d330(&[l.dest]);
            l.v18 = ((((((l.v18 as i64) >> 32) << 32) | ((l.v129 as u32) as i64))) as u64);
            l.v22 = l.v121;
            return Some(433);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v77 = l.v131;
            return Some(220);
        }
        220 => {
            return Some(if (2_i64 != 0_i64) { 221 } else { 236 });
        }
        221 => {
            return Some(if (l.v77 != 0_i64) { 222 } else { 230 });
        }
        222 => {
            l.v78 = 3_i64;
            return Some(if ((l.v77.wrapping_add(2_i64)) <= 0_i64) { 223 } else { 229 });
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v77 = (l.v77 as i64).wrapping_add(5_i64);
            return Some(if (((l.v76.wrapping_neg()).wrapping_neg()) == 0_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(215);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(220);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(234);
        }
        230 => {
            l.v78 = 2_i64;
            return Some(if ((l.v77.wrapping_add(1_i64)) == 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(224);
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
            return Some(220);
        }
        236 => {
            let _ = free(&[(l.v77.wrapping_add(l.v78))]);
            return Some(224);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            let _ = sub_16c973(&[1_i64, 57_i64]);
            return Some(422);
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part6(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_18310c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b249d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b256f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b297e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b29f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2c700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v1 = (((((l.v1 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            l.v4 = l.v121;
            l.v2 = l.v119;
            return Some(if ((((((l.v137 as i64) as u64) >> 8) as u8) as i64) != 0_i64) { 242 } else { 244 });
        }
        242 => {
            return Some(170);
        }
        243 => {
            return Some(244);
        }
        244 => {
            let _ = (l.ptr, -9223372036854775808_i64);
            let _ = sub_b249d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 245 } else { 247 });
        }
        245 => {
            let _ = sub_b256f0(&[0_i64]);
            return Some(213);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v63 = sub_18310c0(&[l.v129]);
            return Some(if (l.v63 == 0_i64) { 248 } else { 416 });
        }
        248 => {
            l.v123 = -1_i64;
            l.j = (0_i64 as i8);
            return Some(249);
        }
        249 => {
            return Some(if true { 250 } else { 415 });
        }
        250 => {
            return Some(252);
        }
        251 => {
            l.j = (1_i64 as i8);
            return Some(249);
        }
        252 => {
            return Some(if true { 253 } else { 379 });
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(if true { 255 } else { 363 });
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(if true { 257 } else { 352 });
        }
        257 => {
            let _ = sub_b29f20(&[l.v150, l.dest, l.v164]);
            l.v80 = l.v150;
            return Some(if (l.v150 != -1_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(352);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(if ((l.v150.wrapping_add(8_i64)) != 2_i64) { 261 } else { 277 });
        }
        261 => {
            return Some(if ((l.v150.wrapping_add(8_i64)) >= 2_i64) { 262 } else { 270 });
        }
        262 => {
            return Some(263);
        }
        263 => {
            let _ = (0_i64, (l.v150.wrapping_add(8_i64)));
            let _ = sub_b2c700(&[(l.ptr.wrapping_add(8_i64)), 0_i64]);
            let _ = (l.ptr, -9223372036854775806_i64);
            let _ = sub_b249d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 264 } else { 265 });
        }
        264 => {
            let _ = sub_b256f0(&[0_i64]);
            return Some(265);
        }
        265 => {
            l.v113 = l.v1;
            l.v114 = l.v123;
            return Some(if (l.v123 == -1_i64) { 266 } else { 267 });
        }
        266 => {
            l.v125 = ((((((l.v125 as i64) >> 16) << 16) | ((1006_i64 as u16) as i64))) as u64);
            l.v113 = 1_i64;
            l.v122 = 0_i64;
            l.v114 = 0_i64;
            return Some(267);
        }
        267 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), (l.v125 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v114);
            let _ = ((l.ptr.wrapping_add(16_i64)), l.v113);
            let _ = ((l.ptr.wrapping_add(24_i64)), l.v122);
            let _ = (l.ptr, -9223372036854775805_i64);
            let _ = sub_b249d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 268 } else { 269 });
        }
        268 => {
            let _ = sub_b256f0(&[0_i64]);
            return Some(269);
        }
        269 => {
            return Some(275);
        }
        270 => {
            l.v109 = l.v1;
            l.v110 = l.v123;
            l.v111 = ((l.v125 as i64) as i16);
            l.v112 = l.v122;
            return Some(if (l.v123 == -1_i64) { 271 } else { 272 });
        }
        271 => {
            l.v111 = (1006_i64 as i16);
            l.v109 = 1_i64;
            l.v112 = 0_i64;
            l.v110 = 0_i64;
            return Some(272);
        }
        272 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), (l.v111 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v110);
            let _ = ((l.ptr.wrapping_add(16_i64)), l.v109);
            let _ = ((l.ptr.wrapping_add(24_i64)), l.v112);
            let _ = (l.ptr, -9223372036854775805_i64);
            let _ = sub_b249d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 273 } else { 274 });
        }
        273 => {
            let _ = sub_b256f0(&[0_i64]);
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            let _ = sub_b297e0(&[(l.v150.wrapping_add(8_i64))]);
            return Some(213);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v81 = ((l.v150.wrapping_add(16_i64)) as u64);
            l.v82 = ((l.v150.wrapping_add(16_i64)) & 3_i64);
            return Some(match ((l.v150.wrapping_add(16_i64)) & 3_i64) {
                0_i64 => 279, /* unrecovered variant at 0xb228e0 */
                1_i64 => 281, /* unrecovered variant at 0xb228e0 */
                _ => 349, /* unrecovered default arm at 0xb228e0 */
            });
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v83 = (((((l.v83 as i64) >> 8) << 8) | ((((((l.v150.wrapping_add(16_i64)) as u64) >> 32) as i64) as u8) as i64)));
            return Some(282);
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part7(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_13edc00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_518e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b28e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b29340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b297e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2c4f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2c7a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2cc90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v83 = ((((l.v150.wrapping_add(16_i64)) as u64) >> 32) as i64);
            return Some(282);
        }
        282 => {
            return Some(if (l.v83 == 13_i64) { 283 } else { 331 });
        }
        283 => {
            return Some(if ((l.v82.wrapping_sub(2_i64)) >= 2_i64) { 284 } else { 288 });
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(if (l.v82 != 0_i64) { 286 } else { 287 });
        }
        286 => {
            let _ = ((l.v81 as i64).wrapping_sub(1_i64));
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v118 = l.v3;
            l.v84 = l.v131;
            l.v85 = l.v132;
            l.v132 = 0_i64;
            l.v86 = (40_i64.wrapping_mul(l.v85));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v131.wrapping_add((40_i64.wrapping_mul(l.v85)))));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v130);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v85);
            l.v156 = 0_i64;
            l.v133 = l.v1;
            return Some(if (l.v85 != 0_i64) { 289 } else { 292 });
        }
        289 => {
            l.v120 = (l.v131.wrapping_add((40_i64.wrapping_mul(l.v85))));
            l.v87 = 0_i64;
            return Some(290);
        }
        290 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), (l.v84.wrapping_add((l.v87.wrapping_add(32_i64)))));
            l.v88 = ((l.v84.wrapping_add(l.v87)) as i128);
            let _ = ((l.ptr.wrapping_add(16_i64)), (l.v84.wrapping_add((l.v87.wrapping_add(16_i64)))));
            let _ = (l.ptr, (l.v88 as i64));
            let _ = ((l.v142 as i64), l.dest);
            let _ = sub_b2c7a0(&[l.v126, l.ptr, l.dest]);
            l.v87 = (l.v87 as i64).wrapping_add(40_i64);
            return Some(if (l.v86 != l.v87) { 290 } else { 291 });
        }
        291 => {
            l.j = (1_i64 as i8);
            l.v1 = l.v133;
            l.v84 = l.v120;
            return Some(292);
        }
        292 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v84);
            let _ = sub_b2cc90(&[0_i64]);
            let _ = sub_b28e50(&[0_i64, l.v127, l.v128]);
            l.v89 = ((l.j as i64) as i8);
            l.v3 = l.v118;
            return Some(if ((0_i64.wrapping_add(0_i64)) != 2_i64) { 293 } else { 296 });
        }
        293 => {
            return Some(294);
        }
        294 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), l.v156);
            let _ = (l.ptr, 0_i64);
            let _ = ((l.v142 as i64), l.dest);
            let _ = sub_b2c7a0(&[l.v126, l.ptr, l.dest]);
            let _ = sub_b28e50(&[0_i64, l.v127, l.v128]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 2_i64) { 294 } else { 295 });
        }
        295 => {
            l.v89 = (1_i64 as i8);
            l.v1 = l.v133;
            return Some(296);
        }
        296 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) == 1_i64) { 297 } else { 304 });
        }
        297 => {
            return Some(298);
        }
        298 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), -1_i64);
            let _ = sub_b29340(&[0_i64, l.dest, l.v164, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = sub_b297e0(&[0_i64]);
            return Some(300);
        }
        300 => {
            let _ = sub_b2c4f0(&[l.ptr, l.dest, l.v164]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 301 } else { 302 });
        }
        301 => {
            let _ = sub_b297e0(&[l.ptr]);
            return Some(302);
        }
        302 => {
            l.v3 = l.v118;
            return Some(409);
        }
        303 => {
            return Some(304);
        }
        304 => {
            let _ = sub_b2c4f0(&[0_i64, l.dest, l.v164]);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 2_i64) { 305 } else { 329 });
        }
        305 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 2_i64) { 306 } else { 312 });
        }
        306 => {
            l.v107 = (0_i64.wrapping_add(1_i64));
            return Some(if (sub_518e50(&[(0_i64.wrapping_add(1_i64))]) != 13_i64) { 307 } else { 309 });
        }
        307 => {
            return Some(314);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(if ((((l.v107 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v107 & 3_i64) != 0_i64)) { 310 } else { 311 });
        }
        310 => {
            let _ = (l.v107.wrapping_sub(1_i64));
            l.v3 = l.v118;
            return Some(311);
        }
        311 => {
            return Some(319);
        }
        312 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 255_i64) { 313 } else { 318 });
        }
        313 => {
            return Some(314);
        }
        314 => {
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 > 1_i64) { 315 } else { 316 });
        }
        315 => {
            let _ = (l.v150, 0_i64);
            let _ = ((l.v150.wrapping_add(8_i64)), 0_i64);
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 22_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(24_i64)), 22_i64);
            let _ = ((l.ptr.wrapping_add(32_i64)), 0_i64);
            let _ = sub_13edc00(&[0_i64, l.v150, 2_i64, l.ptr]);
            return Some(316);
        }
        316 => {
            l.p_fd = 0_i64;
            return Some(317);
        }
        317 => {
            let _ = sub_b297e0(&[l.p_fd]);
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.j = (0_i64 as i8);
            return Some(if (((l.v89 as i64) & 1_i64) == 0_i64) { 320 } else { 327 });
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part8(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_b2c7a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2cd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7ff40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9dba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = sub_b2cd60(&[0_i64, l.v127, l.v128]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 2_i64) { 321 } else { 325 });
        }
        321 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(298);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(326);
        }
        325 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), l.v156);
            let _ = (l.ptr, 0_i64);
            let _ = ((l.v142 as i64), l.dest);
            let _ = sub_b2c7a0(&[l.v126, l.ptr, l.dest]);
            return Some(326);
        }
        326 => {
            l.j = (0_i64 as i8);
            return Some(327);
        }
        327 => {
            return Some(256);
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.p_fd = 0_i64;
            return Some(317);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(match l.v82 {
                0_i64 => 333, /* unrecovered variant at 0xb228e0 */
                1_i64 => 335, /* unrecovered variant at 0xb228e0 */
                _ => 337, /* unrecovered default arm at 0xb228e0 */
            });
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v108 = ((((((l.v108 as i64) >> 8) << 8) | ((((((l.v81 as i64) as u64) >> 32) as i64) as u8) as i64))) as u64);
            return Some(339);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v108 = (((((l.v81 as i64) as u64) >> 32) as i64) as u64);
            return Some(339);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(285);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if ((l.v108 as i64) != 35_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(263);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(if ((l.v82.wrapping_sub(2_i64)) >= 2_i64) { 343 } else { 347 });
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(if (l.v82 != 0_i64) { 345 } else { 346 });
        }
        345 => {
            let _ = ((l.v81 as i64).wrapping_sub(1_i64));
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(351);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(344);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(256);
        }
        352 => {
            return Some(if (l.v150 != 0_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(363);
        }
        354 => {
            return Some(355);
        }
        355 => {
            l.v118 = l.v3;
            l.v120 = (l.v150.wrapping_add(8_i64));
            l.v94 = (l.v150.wrapping_add(16_i64));
            l.v95 = ((l.v150.wrapping_add(24_i64)) as i128);
            let _ = sub_b7ff40(&[0_i64]);
            return Some(if (0_i64 != 0_i64) { 356 } else { 359 });
        }
        356 => {
            let _ = sub_b9dba0(&[l.ptr, l.v94, (l.v95 as i64)]);
            l.v96 = l.ptr;
            return Some(if (l.ptr != -1_i64) { 357 } else { 358 });
        }
        357 => {
            l.v136 = ((l.v142 as i64) as i128);
            l.v135 = ((l.ptr.wrapping_add(24_i64)) as i128);
            l.v134 = ((l.ptr.wrapping_add(8_i64)) as i128);
            return Some(358);
        }
        358 => {
            return Some(360);
        }
        359 => {
            l.v96 = -1_i64;
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part9(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_332ae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b249d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b256f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b297e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2bfa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2c4f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2c610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2c670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7ff40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9dba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9dfe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = memcpy(&[l.v143, 0_i64, 0_i64]);
            l.v144 = (l.v95 as i64);
            let _ = (l.ptr, l.v96);
            l.v142 = ((l.v136 as i64) as i128);
            let _ = ((l.ptr.wrapping_add(24_i64)), (l.v135 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), (l.v134 as i64));
            let _ = sub_b249d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 361 } else { 362 });
        }
        361 => {
            let _ = sub_b256f0(&[0_i64]);
            return Some(362);
        }
        362 => {
            let _ = ({ let _ = ((l.v95 as i64).wrapping_add(1_i64)); ({ let _ = l.v94; (l.v95 as i64) }) });
            l.v3 = l.v118;
            l.j = (1_i64 as i8);
            return Some(254);
        }
        363 => {
            return Some(if (l.v150 == 1_i64) { 364 } else { 366 });
        }
        364 => {
            return Some(379);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(if (l.v150 == 4_i64) { 367 } else { 374 });
        }
        367 => {
            l.v118 = l.v3;
            return Some(if ((l.v151 as i64) == 65535_i64) { 368 } else { 369 });
        }
        368 => {
            l.v93 = 1_i64;
            l.v125 = ((((((l.v125 as i64) >> 16) << 16) | ((1005_i64 as u16) as i64))) as u64);
            l.v92 = 0_i64;
            l.v122 = 0_i64;
            return Some(370);
        }
        369 => {
            l.v124 = (l.v150.wrapping_add(32_i64));
            l.v90 = (l.v150.wrapping_add(24_i64));
            l.v120 = (l.v150.wrapping_add(8_i64));
            l.v91 = (l.v150.wrapping_add(16_i64));
            l.v125 = ((((((l.v125 as i64) >> 16) << 16) | ((sub_b2c610(&[(l.v151 as i64), (l.v152 as i64)]) as u16) as i64))) as u64);
            let _ = sub_b2c670(&[l.ptr, l.v91, l.v90]);
            l.v92 = l.ptr;
            l.v93 = (l.ptr.wrapping_add(8_i64));
            l.v122 = (l.ptr.wrapping_add(16_i64));
            let _ = ({ let _ = l.v124; ({ let _ = l.v91; l.v90 }) });
            return Some(370);
        }
        370 => {
            return Some(if ((l.v123.wrapping_sub(1_i64)) > -3_i64) { 371 } else { 373 });
        }
        371 => {
            l.v123 = l.v92;
            l.v1 = l.v93;
            l.v3 = l.v118;
            return Some(376);
        }
        372 => {
            return Some(373);
        }
        373 => {
            let _ = free(&[l.v1]);
            l.v80 = l.v150;
            l.v1 = l.v93;
            l.v123 = l.v92;
            l.v3 = l.v118;
            return Some(374);
        }
        374 => {
            l.v101 = ((l.v80.wrapping_add(1_i64)) as u64);
            return Some(if (((l.v101 as i64) <= 5_i64) && ({ let _ = ({ l.v102 = 39_i64; (l.v102 as i64) }); (_bittest64(&[l.v102, (l.v101 as i64)]) != 0_i64) })) { 375 } else { 377 });
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.j = (1_i64 as i8);
            return Some(378);
        }
        377 => {
            let _ = ({ let _ = (l.v150.wrapping_add(32_i64)); ({ let _ = (l.v150.wrapping_add(16_i64)); (l.v150.wrapping_add(24_i64)) }) });
            l.j = (1_i64 as i8);
            return Some(378);
        }
        378 => {
            return Some(252);
        }
        379 => {
            l.v120 = (l.v150.wrapping_add(8_i64));
            l.v97 = (l.v150.wrapping_add(16_i64));
            l.v124 = (l.v150.wrapping_add(32_i64));
            l.v98 = (l.v150.wrapping_add(24_i64));
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v99 = 0_i64; (l.v99 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 380 } else { 381 });
        }
        380 => {
            let _ = sub_1a1370(&[0_i64]);
            return Some(381);
        }
        381 => {
            return Some(if (0_i64 != 0_i64) { 382 } else { 383 });
        }
        382 => {
            let _ = ({ let _ = (0_i64.wrapping_add(((((0_i64.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); ({ let _ = 0_i64; ({ let _ = l.v97; l.v98 }) }) });
            return Some(383);
        }
        383 => {
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 384 } else { 385 });
        }
        384 => {
            let _ = sub_1a1100(&[0_i64]);
            return Some(385);
        }
        385 => {
            let _ = sub_b7ff40(&[0_i64]);
            return Some(if (0_i64 != 0_i64) { 386 } else { 389 });
        }
        386 => {
            let _ = sub_b9dba0(&[l.ptr, l.v97, l.v98]);
            l.v100 = l.ptr;
            return Some(if (l.ptr != -1_i64) { 387 } else { 388 });
        }
        387 => {
            l.v136 = ((l.v142 as i64) as i128);
            l.v135 = ((l.ptr.wrapping_add(24_i64)) as i128);
            l.v134 = ((l.ptr.wrapping_add(8_i64)) as i128);
            return Some(388);
        }
        388 => {
            return Some(390);
        }
        389 => {
            l.v100 = -1_i64;
            return Some(390);
        }
        390 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 84_i64) { 391 } else { 392 });
        }
        391 => {
            l.v103 = (_InterlockedExchangeAdd8(&[(l.v126.wrapping_add(16_i64)), 2_i64]).wrapping_add(2_i64));
            l.v104 = 2_i64;
            l.v105 = 0_i64;
            return Some(396);
        }
        392 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 30_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(403);
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.v103 = (_InterlockedExchangeAdd8(&[(l.v126.wrapping_add(16_i64)), 2_i64]).wrapping_add(2_i64));
            l.v104 = 1_i64;
            l.v105 = 0_i64;
            return Some(396);
        }
        396 => {
            let _ = sub_b9dfe0(&[l.v140, l.v105, l.v104, 8_i64, 0_i64, l.v103]);
            return Some(if ((l.v140.wrapping_add(0_i64)) != -1_i64) { 397 } else { 402 });
        }
        397 => {
            let _ = sub_b2bef0(&[(l.v140.wrapping_add(1_i64)), (l.v140.wrapping_add(2_i64))]);
            let _ = sub_332ae0(&[(l.ptr.wrapping_add(8_i64)), l.v140]);
            let _ = (l.ptr, 1_i64);
            let _ = sub_b2bfa0(&[0_i64, l.dest, l.v164, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 398 } else { 399 });
        }
        398 => {
            let _ = sub_b297e0(&[0_i64]);
            return Some(399);
        }
        399 => {
            let _ = sub_b2c4f0(&[l.ptr, l.dest, l.v164]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0xb228e0 | source=crates/kr-net/src/socket/native.rs:228 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b228e0_part10(l: &mut LocalsB228E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __errno_location = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35c100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b249d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b256f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b25790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b258c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b29340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b297e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2c4f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b2d510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = sub_b297e0(&[l.ptr]);
            return Some(401);
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(403);
        }
        403 => {
            let _ = memcpy(&[l.v143, 0_i64, 0_i64]);
            l.v144 = l.v98;
            let _ = (l.ptr, l.v100);
            l.v142 = ((l.v136 as i64) as i128);
            let _ = ((l.ptr.wrapping_add(24_i64)), (l.v135 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), (l.v134 as i64));
            let _ = sub_b249d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 404 } else { 414 });
        }
        404 => {
            let _ = sub_b256f0(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(32_i64)), -1_i64);
            let _ = sub_b29340(&[0_i64, l.dest, l.v164, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 405 } else { 406 });
        }
        405 => {
            let _ = sub_b297e0(&[0_i64]);
            return Some(406);
        }
        406 => {
            let _ = sub_b2c4f0(&[l.ptr, l.dest, l.v164]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 407 } else { 408 });
        }
        407 => {
            let _ = sub_b297e0(&[l.ptr]);
            return Some(408);
        }
        408 => {
            let _ = ({ let _ = l.v124; ({ let _ = l.v97; l.v98 }) });
            return Some(409);
        }
        409 => {
            return Some(if ((l.v123.wrapping_sub(1_i64)) <= -3_i64) { 410 } else { 412 });
        }
        410 => {
            l.v74 = l.v1;
            return Some(211);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(213);
        }
        413 => {
            return Some(414);
        }
        414 => {
            let _ = ({ let _ = l.v124; ({ let _ = l.v97; l.v98 }) });
            return Some(249);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(if ((((l.v63 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v63 & 3_i64) != 0_i64)) { 417 } else { 418 });
        }
        417 => {
            let _ = (l.v63.wrapping_sub(1_i64));
            return Some(418);
        }
        418 => {
            l.v64 = malloc(&[22_i64]);
            return Some(if (l.v64 != 0_i64) { 419 } else { 421 });
        }
        419 => {
            let _ = qmemcpy(&[l.v64, ("set_nonblocking failed".as_ptr() as i64), 22_i64]);
            let _ = (l.ptr, 22_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v64);
            let _ = ((l.ptr.wrapping_add(16_i64)), 22_i64);
            let _ = sub_b2d440(&[l.v119, l.v121, l.ptr]);
            return Some(213);
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(422);
        }
        422 => {
            let _ = sub_16c973(&[1_i64, 22_i64]);
            return Some(45);
        }
        423 => {
            l.v55 = __errno_location(&[]);
            return Some(if (0_i64 != 0_i64) { 424 } else { 425 });
        }
        424 => {
            let _ = (0_i64, 0_i64);
            return Some(425);
        }
        425 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v55.wrapping_shl((32_i64 as u32))) | 2_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.dest.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((l.dest.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_35c100(&[0_i64, l.dest]) != 0_i64) { 426 } else { 428 });
        }
        426 => {
            return Some(156);
        }
        427 => {
            return Some(428);
        }
        428 => {
            let _ = ((l.ptr.wrapping_add(24_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = (l.ptr, -9223372036854775806_i64);
            let _ = sub_b249d0(&[l.dest]);
            return Some(if ((l.dest.wrapping_add(0_i64)) != -2_i64) { 429 } else { 430 });
        }
        429 => {
            let _ = sub_b256f0(&[l.dest]);
            return Some(430);
        }
        430 => {
            let _ = ((l.ptr.wrapping_add(32_i64)), 1006_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), 1_i64);
            let _ = (l.ptr, -9223372036854775805_i64);
            let _ = sub_b249d0(&[l.dest]);
            return Some(if ((l.dest.wrapping_add(0_i64)) != -2_i64) { 431 } else { 432 });
        }
        431 => {
            let _ = sub_b256f0(&[l.dest]);
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            let _ = close(&[(l.v18 as i64)]);
            return Some(if (_InterlockedDecrement64(&[l.v126]) == 0_i64) { 434 } else { 435 });
        }
        434 => {
            let _ = sub_1cf6440(&[l.v126]);
            return Some(435);
        }
        435 => {
            let _ = sub_b25790(&[l.v119, l.v22]);
            l.result = sub_b258c0(&[l.v127, l.v128]);
            return Some(if ((l.v50 as i64) == -1_i64) { 436 } else { 438 });
        }
        436 => {
            l._ret = sub_b2d510(&[l.v3]);
            return None;
        }
        437 => {
            return Some(438);
        }
        438 => {
            l._ret = l.result;
            return None;
        }
        439 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb228e0 | size=8427B | source=crates/kr-net/src/socket/native.rs:228
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b228e0(mut a1: i64) -> i64 {
    let mut l = LocalsB228E0 {
        a1,
        dest: 0_i64,
        i: 0_i64,
        j: 0_i8,
        p_fd: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i16,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i8,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_u64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i32,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i32,
        v140: 0_i64,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i32,
        v150: 0_i64,
        v151: 0_u16,
        v152: 0_u16,
        v154: 0_i16,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i8,
        v16: 0_i32,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i8,
        v164: 0_i64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i8,
        v29: 0_i8,
        v3: 0_i64,
        v30: 0_i8,
        v31: 0_i64,
        v32: 0_i32,
        v33: 0_i32,
        v34: 0_i64,
        v35: 0_i16,
        v36: 0_i16,
        v37: 0.0_f64,
        v38: 0.0_f64,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: false,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i16,
        v5: 0_i64,
        v50: 0_i32,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_u64,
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
        v77: 0_i64,
        v78: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i8,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i128,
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
            0 => sub_b228e0_part0(&mut l, _pc),
            1 => sub_b228e0_part1(&mut l, _pc),
            2 => sub_b228e0_part2(&mut l, _pc),
            3 => sub_b228e0_part3(&mut l, _pc),
            4 => sub_b228e0_part4(&mut l, _pc),
            5 => sub_b228e0_part5(&mut l, _pc),
            6 => sub_b228e0_part6(&mut l, _pc),
            7 => sub_b228e0_part7(&mut l, _pc),
            8 => sub_b228e0_part8(&mut l, _pc),
            9 => sub_b228e0_part9(&mut l, _pc),
            10 => sub_b228e0_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
