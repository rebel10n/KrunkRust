// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-script/src/check.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=491 | chunks=13
#[allow(dead_code)]
struct LocalsE70860 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: u64,
    a5: f64,
    n: u64,
    ptr: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v104: i64,
    v105: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: u64,
    v111: i64,
    v112: u64,
    v113: u64,
    v12: u8,
    v13: u64,
    v14: u64,
    v15: i32,
    v16: i8,
    v17: i8,
    v18: i64,
    v19: i8,
    v20: i64,
    v21: i64,
    v22: i32,
    v23: u64,
    v24: u64,
    v25: u64,
    v26: i8,
    v27: u64,
    v28: i64,
    v29: u64,
    v30: u64,
    v31: i32,
    v32: u64,
    v33: u64,
    v34: u64,
    v35: i32,
    v36: i64,
    v37: i8,
    v38: i32,
    v39: u64,
    v40: u64,
    v41: i64,
    v42: u8,
    v43: bool,
    v44: u32,
    v45: bool,
    v46: u64,
    v47: u64,
    v48: i64,
    v49: u64,
    v50: u64,
    v51: u64,
    v52: u64,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: u64,
    v57: u64,
    v58: i8,
    v59: u64,
    v60: i32,
    v61: u64,
    v62: i32,
    v63: i32,
    v64: i64,
    v65: i32,
    v66: i32,
    v67: i64,
    v68: i32,
    v69: i32,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: bool,
    v77: u64,
    v78: u64,
    v79: i32,
    v8: u64,
    v80: i64,
    v81: i64,
    v82: i8,
    v83: u64,
    v84: i64,
    v85: i32,
    v86: bool,
    v87: i64,
    v88: i32,
    v89: i64,
    v9: i8,
    v90: i32,
    v91: i64,
    v92: i32,
    v93: i32,
    v94: i64,
    v95: u64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part0(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v111 = l.a1;
            l.v102 = 0_i64;
            l.ptr = (0_i64.wrapping_add(1_i64));
            l.v104 = 0_i64;
            l.v108 = (0_i64.wrapping_add(1_i64));
            l.v113 = ((1_i64.wrapping_sub((l.a3 as i64))) as u64);
            l.v112 = ((3_i64.wrapping_sub((l.a3 as i64))) as u64);
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v92 = (1_i64 as i32);
            l.v100 = 0_i64;
            l.v107 = 0_i64;
            l.v101 = 0_i64;
            l.v105 = 0_i64;
            l.v98 = 0_i64;
            l.v97 = 0_i64;
            l.v96 = 0_i64;
            l.v94 = 0_i64;
            l.v7 = 0_i64;
            l.v95 = (0_i64 as u64);
            l.v8 = (0_i64 as u64);
            l.v9 = (0_i64 as i8);
            l.v99 = 0_i64;
            l.v109 = 0_i64;
            return Some(1);
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 487 });
        }
        3 => {
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | (((l.a4 as i64) as u32) as i64)));
            return Some(4);
        }
        4 => {
            return Some(if ((l.v8 as i64) >= (l.a3 as i64)) { 5 } else { 7 });
        }
        5 => {
            return Some(487);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v11 = ((l.v8 as i64) as u64);
            l.v12 = ((l.a2.wrapping_add((l.v8 as i64))) as u8);
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | (((l.v12 as i64) as u32) as i64))) as u64);
            return Some(match (l.v12 as i64) {
                9_i64 => 9, /* unrecovered variant at 0xe70860 */
                12_i64 => 10, /* unrecovered variant at 0xe70860 */
                13_i64 => 11, /* unrecovered variant at 0xe70860 */
                32_i64 => 12, /* unrecovered variant at 0xe70860 */
                10_i64 => 14, /* unrecovered variant at 0xe70860 */
                34_i64 => 17, /* unrecovered variant at 0xe70860 */
                39_i64 => 18, /* unrecovered variant at 0xe70860 */
                96_i64 => 19, /* unrecovered variant at 0xe70860 */
                45_i64 => 41, /* unrecovered variant at 0xe70860 */
                91_i64 => 118, /* unrecovered variant at 0xe70860 */
                _ => 429, /* unrecovered default arm at 0xe70860 */
            });
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v40 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(15);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v92 = (l.v92 as i64).wrapping_add(1_i64) as i32;
            l.v40 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            l.v95 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(15);
        }
        15 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | ((l.v10 as u32) as i64))) as u64);
            l.v8 = ((l.v40 as i64) as u64);
            return Some(2);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if true { 21 } else { 39 });
        }
        21 => {
            l.v24 = (((l.v11 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v11 as i64).wrapping_add(1_i64)) >= (l.a3 as i64)) { 22 } else { 24 });
        }
        22 => {
            return Some(39);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | (((l.a2.wrapping_add((l.v24 as i64))) as u32) as i64))) as u64);
            return Some(if ((l.a4 as i64) == (l.v12 as i64)) { 25 } else { 27 });
        }
        25 => {
            return Some(39);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if ((l.a4 as i64) == 92_i64) { 28 } else { 32 });
        }
        28 => {
            l.v11 = ((l.v11 as i64).wrapping_add(2_i64) as u64);
            return Some(if ((l.v11 as i64) >= (l.a3 as i64)) { 29 } else { 31 });
        }
        29 => {
            return Some(20);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(36);
        }
        32 => {
            l.v11 = (l.v11 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v24 as i64) >= (l.a3 as i64)) { 33 } else { 35 });
        }
        33 => {
            return Some(20);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if ((l.a2.wrapping_add((l.v11 as i64))) == 10_i64) { 37 } else { 38 });
        }
        37 => {
            l.v92 = (l.v92 as i64).wrapping_add(1_i64) as i32;
            l.v95 = (((l.v11 as i64).wrapping_add(1_i64)) as u64);
            return Some(38);
        }
        38 => {
            return Some(20);
        }
        39 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v8 = (((l.v11 as i64).wrapping_add(2_i64)) as u64);
            l.v9 = (1_i64 as i8);
            return Some(2);
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part1(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v13 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((((l.v8 as i64).wrapping_add(1_i64)) >= (l.a3 as i64)) || ((l.a2.wrapping_add((l.v13 as i64))) != 45_i64)) { 42 } else { 44 });
        }
        42 => {
            return Some(162);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v49 = (((l.v8 as i64).wrapping_add(2_i64)) as u64);
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | ((l.v10 as u32) as i64))) as u64);
            l.v8 = ((l.v8 as i64).wrapping_add(2_i64) as u64);
            return Some(if (((l.v11 as i64).wrapping_add(2_i64)) >= (l.a3 as i64)) { 45 } else { 47 });
        }
        45 => {
            return Some(2);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if ((l.a2.wrapping_add((l.v49 as i64))) != 91_i64) { 48 } else { 50 });
        }
        48 => {
            l.v8 = (((l.v11 as i64).wrapping_add(2_i64)) as u64);
            return Some(109);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.n = (((l.v11 as i64).wrapping_add(2_i64)) as u64);
            l.v50 = (((l.v11 as i64).wrapping_add((l.a2.wrapping_add(5_i64)))) as u64);
            l.v51 = (((l.a3 as i64).wrapping_sub((5_i64.wrapping_sub((l.v11 as i64))))) as u64);
            l.v52 = (((l.v11 as i64).wrapping_add(5_i64)) as u64);
            l.v53 = 1_i64;
            return Some(51);
        }
        51 => {
            return Some(if true { 52 } else { 116 });
        }
        52 => {
            l.v54 = ((l.v50 as i64) as u64);
            return Some(if (((l.v13 as i64).wrapping_add((l.v112 as i64))) == 1_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(116);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v55 = l.v53;
            l.v56 = ((l.v51 as i64) as u64);
            l.v57 = ((l.v52 as i64) as u64);
            l.v58 = ((l.a2.wrapping_add((3_i64.wrapping_add((0_i64.wrapping_sub(1_i64)))))) as i8);
            l.v53 = (l.v53 as i64).wrapping_sub(1_i64) as i64;
            l.v50 = (l.v50 as i64).wrapping_add(1_i64) as u64;
            l.v51 = (l.v51 as i64).wrapping_sub(1_i64) as u64;
            l.v52 = (l.v52 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v58 as i64) != 61_i64) { 56 } else { 115 });
        }
        56 => {
            return Some(if ((l.v58 as i64) == 91_i64) { 57 } else { 107 });
        }
        57 => {
            l.v8 = (((l.v13 as i64).wrapping_add(2_i64)) as u64);
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | ((l.v10 as u32) as i64))) as u64);
            return Some(if (((l.v13 as i64).wrapping_add(2_i64)) >= (l.a3 as i64)) { 58 } else { 60 });
        }
        58 => {
            return Some(1);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v59 = (((l.v13 as i64).wrapping_sub((l.n as i64))) as u64);
            return Some(if ((l.v59 as i64) != 0_i64) { 61 } else { 94 });
        }
        61 => {
            l.v60 = ((l.v92 as i64) as i32);
            l.v61 = ((l.v95 as i64) as u64);
            return Some(62);
        }
        62 => {
            return Some(if true { 63 } else { 91 });
        }
        63 => {
            l.v79 = ((l.a2.wrapping_add((l.v8 as i64))) as i32);
            return Some(if ((l.v79 as i64) == 10_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(91);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if ((l.v79 as i64) != 93_i64) { 67 } else { 69 });
        }
        67 => {
            l.v77 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(92);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v93 = ((l.v60 as i64) as i32);
            l.v80 = 0_i64;
            l.v81 = l.v55;
            return Some(70);
        }
        70 => {
            return Some(if ((l.v56 as i64) == l.v80) { 71 } else { 73 });
        }
        71 => {
            return Some(79);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v82 = ((2_i64.wrapping_sub((if (((l.v54 as i64).wrapping_add(l.v80)) != 61_i64) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(if (l.v81 == 0_i64) { 74 } else { 75 });
        }
        74 => {
            l.v82 = ((if (((l.v54 as i64).wrapping_add(l.v80)) != 61_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(75);
        }
        75 => {
            l.v81 = (l.v81 as i64).wrapping_add(1_i64) as i64;
            l.v80 = (l.v80 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v82 as i64) == 2_i64) { 70 } else { 76 });
        }
        76 => {
            return Some(if ((l.v82 as i64) != 0_i64) { 77 } else { 78 });
        }
        77 => {
            l.v60 = ((l.v93 as i64) as i32);
            l.v78 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(86);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v78 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            l.v83 = (((l.v8 as i64).wrapping_add((1_i64.wrapping_add((l.v59 as i64))))) as u64);
            return Some(if ((l.v83 as i64) >= (l.a3 as i64)) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part2(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v60 = ((l.v93 as i64) as i32);
            return Some(85);
        }
        81 => {
            l.v60 = ((l.v93 as i64) as i32);
            return Some(if ((l.a2.wrapping_add((l.v83 as i64))) == 93_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(99);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v54 = (l.v54 as i64).wrapping_add(1_i64) as u64;
            l.v56 = (l.v56 as i64).wrapping_sub(1_i64) as u64;
            l.v8 = ((l.v78 as i64) as u64);
            return Some(if ((l.v78 as i64) >= (l.a3 as i64)) { 88 } else { 90 });
        }
        88 => {
            return Some(104);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(62);
        }
        91 => {
            l.v60 = (l.v60 as i64).wrapping_add(1_i64) as i32;
            l.v77 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            l.v61 = ((l.v77 as i64) as u64);
            return Some(92);
        }
        92 => {
            l.v78 = ((l.v77 as i64) as u64);
            return Some(87);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v60 = ((l.v92 as i64) as i32);
            l.v61 = ((l.v95 as i64) as u64);
            return Some(95);
        }
        95 => {
            l.v90 = ((l.a2.wrapping_add(((l.v57 as i64).wrapping_sub(1_i64)))) as i32);
            return Some(if ((l.v90 as i64) == 10_i64) { 96 } else { 97 });
        }
        96 => {
            l.v60 = (l.v60 as i64).wrapping_add(1_i64) as i32;
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as u64;
            l.v61 = ((l.v57 as i64) as u64);
            return Some(102);
        }
        97 => {
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as u64;
            return Some(if (((l.v90 as i64) == 93_i64) && (((l.v57 as i64) < (l.a3 as i64)) && ((l.a2.wrapping_add((l.v57 as i64))) == 93_i64))) { 98 } else { 101 });
        }
        98 => {
            l.v8 = (((l.v57 as i64).wrapping_sub(1_i64)) as u64);
            return Some(99);
        }
        99 => {
            l.v95 = ((l.v61 as i64) as u64);
            l.v92 = ((l.v60 as i64) as i32);
            l.v8 = ((l.v8 as i64).wrapping_add(((l.v59 as i64).wrapping_add(2_i64))) as u64);
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | ((l.v10 as u32) as i64))) as u64);
            return Some(1);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v76 = ((if (0_i64 < (l.a3 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v76 as i64) != 0_i64) { 95 } else { 103 });
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v95 = ((l.v61 as i64) as u64);
            l.v92 = ((l.v60 as i64) as i32);
            return Some(105);
        }
        105 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | ((l.v10 as u32) as i64))) as u64);
            l.v8 = ((l.a3 as i64) as u64);
            return Some(1);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v8 = ((l.n as i64) as u64);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if ((l.a2.wrapping_add((l.v8 as i64))) == 10_i64) { 110 } else { 112 });
        }
        110 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | ((l.v10 as u32) as i64))) as u64);
            return Some(1);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.a3 as i64) != (l.v8 as i64)) { 108 } else { 113 });
        }
        113 => {
            return Some(105);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(51);
        }
        116 => {
            l.v8 = ((l.n as i64) as u64);
            return Some(109);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v14 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(119);
        }
        119 => {
            return Some(if ((l.a3 as i64) == (l.v14 as i64)) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part3(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        120 => {
            return Some(125);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v15 = ((l.a2.wrapping_add(0_i64)) as i32);
            return Some(if ((l.v15 as i64) == 61_i64) { 119 } else { 123 });
        }
        123 => {
            return Some(if ((l.v15 as i64) != 91_i64) { 124 } else { 427 });
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(if (((l.v12 as i64).wrapping_sub(48_i64)) <= 9_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(133);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if ((l.v12 as i64) == 46_i64) { 129 } else { 160 });
        }
        129 => {
            l.v16 = (1_i64 as i8);
            return Some(if ((((l.v8 as i64).wrapping_add(1_i64)) < (l.a3 as i64)) && (((l.a2.wrapping_add(((l.v8 as i64).wrapping_add(1_i64)))).wrapping_sub(48_i64)) < 10_i64)) { 130 } else { 158 });
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if true { 132 } else { 157 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v44 = ((l.a2.wrapping_add((l.v8 as i64))) as u32);
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | (((if ((l.v44 as i64) < 123_i64) { 1_i64 } else { 0_i64 }) as u32) as i64))) as u64);
            l.v45 = ((if (((l.v44 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v44 as i64) >= 65_i64) { 134 } else { 135 });
        }
        134 => {
            l.v45 = ((if ((l.v44 as i64) < 91_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(135);
        }
        135 => {
            return Some(if ((l.v44 as i64) < 97_i64) { 136 } else { 137 });
        }
        136 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | (((l.v45 as i64) as u32) as i64))) as u64);
            return Some(137);
        }
        137 => {
            return Some(if ((l.a4 as i64) == 0_i64) { 138 } else { 153 });
        }
        138 => {
            return Some(if ((l.a2.wrapping_add((l.v8 as i64))) > 45_i64) { 139 } else { 143 });
        }
        139 => {
            return Some(if (((l.v44 as i64) != 95_i64) && ((l.v44 as i64) != 46_i64)) { 140 } else { 142 });
        }
        140 => {
            return Some(460);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(152);
        }
        143 => {
            return Some(if (((l.v44 as i64) != 43_i64) && ((l.v44 as i64) != 45_i64)) { 144 } else { 146 });
        }
        144 => {
            return Some(460);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(if (((l.v8 as i64).wrapping_sub(1_i64)) >= (l.a3 as i64)) { 147 } else { 148 });
        }
        147 => {
            let _ = sub_172658(&[(0_i64.wrapping_sub(1_i64)), 0_i64, 0_i64]);
            return Some(148);
        }
        148 => {
            return Some(if (((l.a2.wrapping_add(((l.v8 as i64).wrapping_sub(1_i64)))) | 32_i64) != 101_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(460);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 154 } else { 156 });
        }
        154 => {
            return Some(484);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(131);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(163);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part4(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if (((l.v12 as i64).wrapping_sub(65_i64)) > 25_i64) { 161 } else { 226 });
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v16 = (0_i64 as i8);
            return Some(163);
        }
        163 => {
            return Some(if (((l.v12 as i64) != 95_i64) && (((l.v12 as i64).wrapping_sub(97_i64)) >= 26_i64)) { 164 } else { 225 });
        }
        164 => {
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((((l.v11 as i64).wrapping_add(1_i64)) < (l.a3 as i64)) && (((if ((l.a2.wrapping_add((l.v8 as i64))) == 46_i64) { 1_i64 } else { 0_i64 }) & (l.v16 as i64)) != 0_i64)) { 165 } else { 168 });
        }
        165 => {
            l.v8 = (((l.v11 as i64).wrapping_add(2_i64)) as u64);
            l.v10 = 1_i64;
            return Some(if ((((l.v11 as i64).wrapping_add(2_i64)) < (l.a3 as i64)) && ((l.a2.wrapping_add(((l.v11 as i64).wrapping_add(2_i64)))) == 46_i64)) { 166 } else { 167 });
        }
        166 => {
            l.v8 = (((l.v11 as i64).wrapping_add(3_i64)) as u64);
            return Some(167);
        }
        167 => {
            return Some(169);
        }
        168 => {
            l.v10 = 0_i64;
            return Some(169);
        }
        169 => {
            return Some(match (l.v12 as i64) {
                0_i64 => 171, /* unrecovered variant at 0xe70860 */
                _ => 222, /* unrecovered default arm at 0xe70860 */
            });
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v17 = (0_i64 as i8);
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (((l.v9 as i64) & 1_i64) != 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(216);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(194);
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
            l.v10 = l.v108;
            return Some(if (l.v94 == l.v102) { 180 } else { 181 });
        }
        180 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v10 = l.ptr;
            return Some(181);
        }
        181 => {
            l.v108 = l.v10;
            let _ = ((l.v10.wrapping_add(l.v94)), (l.v12 as i64));
            l.v7 = (l.v94.wrapping_add(1_i64));
            l.v104 = (l.v94.wrapping_add(1_i64));
            l.v109 = (l.v109 as i64).wrapping_add(1_i64) as i64;
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v100 = (l.v94.wrapping_add(1_i64));
            l.v107 = (l.v94.wrapping_add(1_i64));
            l.v101 = (l.v94.wrapping_add(1_i64));
            l.v105 = (l.v94.wrapping_add(1_i64));
            l.v98 = (l.v94.wrapping_add(1_i64));
            l.v97 = (l.v94.wrapping_add(1_i64));
            l.v96 = 0_i64;
            l.v17 = (0_i64 as i8);
            return Some(216);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v19 = (40_i64 as i8);
            return Some(198);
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
            l.v10 = (((((l.v10 as i64) >> 8) << 8) | (((if ((l.v12 as i64) == 59_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v17 = (0_i64 as i8);
            l.v18 = 0_i64;
            return Some(217);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v18 = (l.v10.wrapping_add(l.v99));
            return Some(195);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v19 = (91_i64 as i8);
            return Some(198);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v18 = (l.v99.wrapping_add(1_i64));
            return Some(195);
        }
        195 => {
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v17 = (0_i64 as i8);
            return Some(217);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v19 = (123_i64 as i8);
            return Some(198);
        }
        198 => {
            l.v20 = 1125899906842641_i64;
            l.v21 = l.v94;
            return Some(if (l.v7 != 0_i64) { 199 } else { 213 });
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part5(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if true { 201 } else { 212 });
        }
        201 => {
            l.v22 = ((l.v108.wrapping_add((l.v7.wrapping_sub(1_i64)))) as i32);
            return Some(if ((l.v22 as i64) == (l.v19 as i64)) { 202 } else { 204 });
        }
        202 => {
            return Some(212);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v23 = (((l.v22 as i64).wrapping_sub(69_i64)) as u64);
            return Some(if (((l.v23 as i64) > 50_i64) || (!(_bittest64(&[l.v20, (l.v23 as i64)]) != 0_i64))) { 205 } else { 207 });
        }
        205 => {
            return Some(209);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v21 = ((l.v7.wrapping_neg()).wrapping_neg());
            return Some(if (l.v7 == 0_i64) { 208 } else { 211 });
        }
        208 => {
            l.v21 = 0_i64;
            return Some(209);
        }
        209 => {
            l.v104 = l.v21;
            l.v10 = (((((l.v10 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v100 = l.v21;
            l.v107 = l.v21;
            l.v101 = l.v21;
            l.v105 = l.v21;
            l.v98 = l.v21;
            l.v97 = l.v21;
            l.v96 = l.v21;
            l.v94 = l.v21;
            l.v7 = l.v21;
            return Some(215);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(200);
        }
        212 => {
            l.v104 = ((l.v7.wrapping_neg()).wrapping_neg());
            l.v109 = (l.v109 as i64).wrapping_sub(1_i64) as i64;
            l.v10 = (((((l.v10 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v100 = l.v7;
            l.v107 = l.v7;
            l.v101 = l.v7;
            l.v105 = l.v7;
            l.v98 = l.v7;
            l.v97 = l.v7;
            l.v96 = l.v7;
            l.v94 = l.v7;
            return Some(214);
        }
        213 => {
            l.v10 = (((((l.v10 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v7 = 0_i64;
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v17 = (1_i64 as i8);
            return Some(216);
        }
        216 => {
            l.v18 = l.v99;
            return Some(217);
        }
        217 => {
            l.v99 = l.v18;
            l.v9 = ((l.v17 as i64) as i8);
            return Some(if ((l.v109.wrapping_add(l.v18)) > 256_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(333);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(4);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v17 = (0_i64 as i8);
            return Some(216);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v41 = (l.a2.wrapping_add((l.v8 as i64)));
            return Some(227);
        }
        227 => {
            return Some(if true { 228 } else { 239 });
        }
        228 => {
            l.v42 = ((l.a2.wrapping_add((l.v8 as i64))) as u8);
            l.v43 = ((if (((l.v42 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v42 as i64) >= 65_i64) { 229 } else { 230 });
        }
        229 => {
            l.v43 = ((if ((l.v42 as i64) < 91_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(230);
        }
        230 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | (((if ((l.v42 as i64) < 123_i64) { 1_i64 } else { 0_i64 }) as u32) as i64))) as u64);
            return Some(if ((l.v42 as i64) < 97_i64) { 231 } else { 232 });
        }
        231 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | (((l.v43 as i64) as u32) as i64))) as u64);
            return Some(232);
        }
        232 => {
            return Some(if (((l.v42 as i64) != 95_i64) && ((l.a4 as i64) == 0_i64)) { 233 } else { 235 });
        }
        233 => {
            return Some(239);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 236 } else { 238 });
        }
        236 => {
            l.v8 = ((l.a3 as i64) as u64);
            return Some(239);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(227);
        }
        239 => {
            l.v46 = (((l.v8 as i64).wrapping_sub((l.v11 as i64))) as u64);
            return Some(if (((l.v8 as i64) < (l.v11 as i64)) || (((l.v8 as i64) > (l.a3 as i64)) || ((((l.v12 as i64) < -64_i64) && ((l.v11 as i64) != 0_i64)) || (((l.v8 as i64) != (l.a3 as i64)) && ((l.a2.wrapping_add((l.v8 as i64))) <= -65_i64))))) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part6(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(241);
        }
        241 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.n = (((l.v8 as i64).wrapping_sub((l.v11 as i64))) as u64);
            l.v47 = (((l.v46 as i64).wrapping_sub(2_i64)) as u64);
            l.v110 = (((l.v46 as i64).wrapping_sub(2_i64)) as u64);
            return Some(match (l.v46 as i64) {
                0_i64 => 243, /* unrecovered variant at 0xe70860 */
                _ => 424, /* unrecovered default arm at 0xe70860 */
            });
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(if ((l.v41 != 28516_i64) && ((l.v41 != 26217_i64) && (l.v41 != 28265_i64))) { 244 } else { 248 });
        }
        244 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if (l.v41 != 29295_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(2);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(if (l.v41 == 28516_i64) { 249 } else { 257 });
        }
        249 => {
            l.v71 = l.v101;
            return Some(if (l.v101 != 0_i64) { 250 } else { 253 });
        }
        250 => {
            l.v72 = l.v102;
            return Some(if ((l.ptr.wrapping_add((l.v101.wrapping_sub(1_i64)))) == 119_i64) { 251 } else { 252 });
        }
        251 => {
            l.v71 = (l.v101.wrapping_sub(1_i64));
            l.v104 = (l.v101.wrapping_sub(1_i64));
            return Some(252);
        }
        252 => {
            return Some(254);
        }
        253 => {
            l.v72 = l.v102;
            l.v71 = 0_i64;
            return Some(254);
        }
        254 => {
            return Some(if (l.v71 == l.v72) { 255 } else { 256 });
        }
        255 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(256);
        }
        256 => {
            l.v108 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v71)), 98_i64);
            l.v7 = (l.v71.wrapping_add(1_i64));
            l.v104 = l.v7;
            l.v109 = (l.v109 as i64).wrapping_add(1_i64) as i64;
            return Some(268);
        }
        257 => {
            return Some(if (l.v41 != 26217_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(269);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(if ((l.v10 & 1_i64) != 0_i64) { 261 } else { 264 });
        }
        261 => {
            l.v48 = l.v101;
            return Some(if (l.v101 == l.v102) { 262 } else { 263 });
        }
        262 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(263);
        }
        263 => {
            l.v108 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v101)), 73_i64);
            return Some(267);
        }
        264 => {
            l.v48 = l.v101;
            return Some(if (l.v101 == l.v102) { 265 } else { 266 });
        }
        265 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(266);
        }
        266 => {
            l.v108 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v101)), 69_i64);
            return Some(267);
        }
        267 => {
            l.v7 = (l.v48.wrapping_add(1_i64));
            l.v104 = l.v7;
            return Some(268);
        }
        268 => {
            l.v100 = l.v7;
            l.v107 = l.v7;
            l.v105 = l.v7;
            l.v98 = l.v7;
            l.v97 = l.v7;
            l.v96 = l.v7;
            l.v94 = l.v7;
            l.v101 = l.v7;
            return Some(269);
        }
        269 => {
            l.v84 = l.v99;
            return Some(if (bcmp(&[0_i64, 0_i64, (l.n as i64)]) != 0_i64) { 270 } else { 271 });
        }
        270 => {
            l.v84 = 0_i64;
            return Some(271);
        }
        271 => {
            l.v85 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, (l.n as i64)]) as i32);
            return Some(272);
        }
        272 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | (((if ((l.v85 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(329);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(if ((bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) && ((bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) && ((bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) && (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64)))) { 275 } else { 279 });
        }
        275 => {
            l.v68 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if ((l.v68 as i64) != 0_i64) { 276 } else { 278 });
        }
        276 => {
            return Some(2);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v69 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.v67 = (l.a2.wrapping_add((l.v11 as i64)));
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if ((l.v69 as i64) == 0_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part7(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(2);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(if (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(366);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(if (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64) { 286 } else { 288 });
        }
        286 => {
            return Some(352);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(289);
        }
        289 => {
            return Some(if (bcmp(&[0_i64, 0_i64, (l.n as i64)]) != 0_i64) { 290 } else { 293 });
        }
        290 => {
            l.v88 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.v89 = l.v99;
            return Some(if ((l.v88 as i64) != 0_i64) { 291 } else { 292 });
        }
        291 => {
            l.v89 = 0_i64;
            return Some(292);
        }
        292 => {
            return Some(294);
        }
        293 => {
            l.v89 = (l.v99.wrapping_add(1_i64));
            return Some(294);
        }
        294 => {
            l.v84 = l.v89;
            l.v85 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, (l.n as i64)]) as i32);
            return Some(272);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(if ((l.v41 != 1702063205_i64) && (l.v41 != 1852139636_i64)) { 297 } else { 301 });
        }
        297 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if (l.v41 != 1702195828_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(2);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(match l.v41 {
                1702195828_i64 => 303, /* unrecovered variant at 0xe70860 */
                1852139636_i64 => 305, /* unrecovered variant at 0xe70860 */
                1702063205_i64 => 313, /* unrecovered variant at 0xe70860 */
                _ => 321, /* unrecovered default arm at 0xe70860 */
            });
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(2);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v7 = l.v105;
            return Some(if (l.v105 != 0_i64) { 306 } else { 311 });
        }
        306 => {
            l.v86 = ((if ((l.ptr.wrapping_add((l.v105.wrapping_sub(1_i64)))) == 73_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v108 = l.ptr;
            return Some(if ((l.v86 as i64) != 0_i64) { 307 } else { 308 });
        }
        307 => {
            let _ = ((l.ptr.wrapping_add((l.v105.wrapping_sub(1_i64)))), 98_i64);
            l.v104 = l.v7;
            l.v109 = (l.v109 as i64).wrapping_add(1_i64) as i64;
            l.v100 = l.v7;
            l.v107 = l.v7;
            l.v101 = l.v7;
            return Some(308);
        }
        308 => {
            l.v98 = l.v7;
            return Some(309);
        }
        309 => {
            l.v97 = l.v7;
            l.v96 = l.v7;
            l.v94 = l.v7;
            return Some(324);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v105 = 0_i64;
            return Some(323);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v7 = l.v98;
            return Some(if (l.v98 != 0_i64) { 314 } else { 319 });
        }
        314 => {
            l.v108 = l.ptr;
            return Some(if ((l.ptr.wrapping_add((l.v98.wrapping_sub(1_i64)))) == 69_i64) { 315 } else { 317 });
        }
        315 => {
            l.v7 = (l.v98.wrapping_sub(1_i64));
            l.v104 = (l.v98.wrapping_sub(1_i64));
            l.v100 = (l.v98.wrapping_sub(1_i64));
            l.v107 = (l.v98.wrapping_sub(1_i64));
            l.v101 = (l.v98.wrapping_sub(1_i64));
            l.v105 = (l.v98.wrapping_sub(1_i64));
            l.v97 = (l.v98.wrapping_sub(1_i64));
            l.v96 = (l.v98.wrapping_sub(1_i64));
            l.v94 = ((l.v98.wrapping_neg()).wrapping_neg());
            return Some(324);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(309);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(323);
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part8(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(324);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v98 = 0_i64;
            l.v97 = 0_i64;
            l.v96 = 0_i64;
            l.v94 = 0_i64;
            l.v7 = 0_i64;
            return Some(324);
        }
        324 => {
            return Some(if (l.v41 == 1852139636_i64) { 325 } else { 326 });
        }
        325 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(328);
        }
        326 => {
            l.v86 = ((if (l.v41 == 1702063205_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(327);
        }
        327 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | (((l.v86 as i64) as u8) as i64))) as u64);
            return Some(328);
        }
        328 => {
            l.v84 = 0_i64;
            return Some(329);
        }
        329 => {
            l.v9 = (0_i64 as i8);
            l.v99 = l.v84;
            return Some(if ((l.v84.wrapping_add(l.v109)) <= 256_i64) { 330 } else { 332 });
        }
        330 => {
            return Some(2);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v91 = l.v111;
            let _ = ((l.v111.wrapping_add(1_i64)), (l.v92 as i64));
            let _ = ((l.v91.wrapping_add(2_i64)), (((l.v11 as i64).wrapping_sub((l.v95 as i64))).wrapping_add(1_i64)));
            let _ = (l.v91, 1_i64);
            return Some(if (l.v102 == 0_i64) { 334 } else { 336 });
        }
        334 => {
            return None;
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(489);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(if ((bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) && ((bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) && ((bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) && (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64)))) { 339 } else { 343 });
        }
        339 => {
            l.v65 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if ((l.v65 as i64) != 0_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(2);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v66 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.v67 = (l.a2.wrapping_add((l.v11 as i64)));
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if ((l.v66 as i64) == 0_i64) { 344 } else { 346 });
        }
        344 => {
            return Some(2);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(if (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) { 347 } else { 365 });
        }
        347 => {
            return Some(if (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) { 348 } else { 351 });
        }
        348 => {
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(349);
        }
        349 => {
            l.v87 = 0_i64;
            return Some(398);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(if (l.v107 != 0_i64) { 353 } else { 363 });
        }
        353 => {
            l.v70 = l.ptr;
            l.v73 = (l.v107.wrapping_sub(1_i64));
            l.v74 = 1125899906842641_i64;
            l.v47 = ((l.v110 as i64) as u64);
            return Some(354);
        }
        354 => {
            return Some(if true { 355 } else { 362 });
        }
        355 => {
            l.v75 = (((l.ptr.wrapping_add(l.v73)).wrapping_sub(69_i64)) as u64);
            return Some(if (((l.v75 as i64) > 50_i64) || (!(_bittest64(&[l.v74, (l.v75 as i64)]) != 0_i64))) { 356 } else { 358 });
        }
        356 => {
            return Some(362);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v76 = ((if (0_i64 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v76 as i64) != 0_i64)) { 359 } else { 361 });
        }
        359 => {
            l.v104 = 0_i64;
            l.v100 = 0_i64;
            l.v7 = 0_i64;
            return Some(404);
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part9(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(354);
        }
        362 => {
            l.v104 = l.v73;
            l.v109 = (l.v109 as i64).wrapping_sub(1_i64) as i64;
            l.v100 = l.v73;
            l.v7 = l.v73;
            return Some(364);
        }
        363 => {
            l.v7 = 0_i64;
            l.v70 = l.v108;
            l.v47 = ((l.v110 as i64) as u64);
            return Some(364);
        }
        364 => {
            return Some(369);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v41 = l.v67;
            return Some(if (l.v100 == l.v102) { 367 } else { 368 });
        }
        367 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(368);
        }
        368 => {
            l.v70 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v100)), 119_i64);
            l.v7 = (l.v100.wrapping_add(1_i64));
            l.v104 = 0_i64;
            l.v47 = ((l.v110 as i64) as u64);
            return Some(369);
        }
        369 => {
            return Some(404);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(if ((bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) && (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64)) { 372 } else { 376 });
        }
        372 => {
            l.v62 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if ((l.v62 as i64) != 0_i64) { 373 } else { 375 });
        }
        373 => {
            return Some(2);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v63 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add((l.v11 as i64)))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.v47 = ((l.v110 as i64) as u64);
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(if ((l.v63 as i64) == 0_i64) { 377 } else { 379 });
        }
        377 => {
            return Some(401);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(if (({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) != 0_i64) { 380 } else { 381 });
        }
        380 => {
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(387);
        }
        381 => {
            l.v7 = l.v96;
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(if (l.v96 != 0_i64) { 382 } else { 385 });
        }
        382 => {
            l.v86 = ((if ((l.ptr.wrapping_add((l.v96.wrapping_sub(1_i64)))) == 98_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v108 = l.ptr;
            return Some(if ((l.v86 as i64) != 0_i64) { 383 } else { 384 });
        }
        383 => {
            l.v109 = (l.v109 as i64).wrapping_sub(1_i64) as i64;
            let _ = ((l.ptr.wrapping_add((l.v96.wrapping_sub(1_i64)))), 73_i64);
            l.v104 = l.v96;
            l.v100 = l.v96;
            l.v107 = l.v96;
            l.v101 = l.v96;
            l.v105 = l.v96;
            l.v98 = l.v96;
            l.v97 = l.v96;
            return Some(384);
        }
        384 => {
            l.v94 = l.v96;
            return Some(386);
        }
        385 => {
            l.v96 = 0_i64;
            l.v94 = 0_i64;
            l.v7 = 0_i64;
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v87 = 0_i64;
            return Some(398);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(if (l.v41 != 7957695015192261990_i64) { 391 } else { 395 });
        }
        391 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if (l.v41 != 7310870969309884259_i64) { 392 } else { 394 });
        }
        392 => {
            return Some(2);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(if (l.v41 != 7957695015192261990_i64) { 396 } else { 400 });
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v87 = 0_i64;
            return Some(398);
        }
        398 => {
            l.v86 = ((if (bcmp(&[0_i64, 0_i64, (l.n as i64)]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(327);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part10(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(if (l.v97 == l.v102) { 402 } else { 403 });
        }
        402 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v47 = ((l.v110 as i64) as u64);
            l.v41 = (l.a2.wrapping_add((l.v11 as i64)));
            return Some(403);
        }
        403 => {
            l.v70 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v97)), 98_i64);
            l.v7 = (l.v97.wrapping_add(1_i64));
            l.v104 = (l.v97.wrapping_add(1_i64));
            l.v109 = (l.v109 as i64).wrapping_add(1_i64) as i64;
            l.v100 = (l.v97.wrapping_add(1_i64));
            return Some(404);
        }
        404 => {
            l.v108 = l.v70;
            l.v84 = 0_i64;
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v107 = l.v7;
            l.v101 = l.v7;
            l.v105 = l.v7;
            l.v98 = l.v7;
            l.v97 = l.v7;
            l.v96 = l.v7;
            l.v94 = l.v7;
            return Some(match (l.v47 as i64) {
                0_i64 => 406, /* unrecovered variant at 0xe70860 */
                _ => 420, /* unrecovered default arm at 0xe70860 */
            });
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(269);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(289);
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(324);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(349);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(388);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(329);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(397);
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v101 = l.v7;
            l.v105 = l.v7;
            l.v98 = l.v7;
            l.v97 = l.v7;
            l.v96 = l.v7;
            l.v94 = l.v7;
            return Some(422);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(329);
        }
        423 => {
            return Some(424);
        }
        424 => {
            l.v9 = (1_i64 as i8);
            return Some(2);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(427);
        }
        427 => {
            l.v25 = (((l.v8 as i64).wrapping_sub(1_i64)) as u64);
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | (((l.v113 as i64) as u32) as i64))) as u64);
            return Some(431);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(125);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(if (((l.v113 as i64).wrapping_add((l.v25 as i64))) == -1_i64) { 433 } else { 438 });
        }
        433 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v28 = 2_i64;
            l.v8 = ((l.v8 as i64).wrapping_add(2_i64) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if ((l.v8 as i64) >= (l.a3 as i64)) { 434 } else { 436 });
        }
        434 => {
            return Some(1);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(473);
        }
        437 => {
            return Some(438);
        }
        438 => {
            l.v26 = ((l.a2.wrapping_add((0_i64.wrapping_add(2_i64)))) as i8);
            return Some(if ((l.v26 as i64) == 61_i64) { 432 } else { 439 });
        }
        439 => {
            l.v27 = (((l.v25 as i64).wrapping_sub((l.v8 as i64))) as u64);
            return Some(if ((l.v26 as i64) != 91_i64) { 440 } else { 441 });
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part11(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            l.v27 = (0_i64 as u64);
            return Some(441);
        }
        441 => {
            l.v8 = ((l.v8 as i64).wrapping_add(((l.v27 as i64).wrapping_add(2_i64))) as u64);
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(if ((l.v8 as i64) < (l.a3 as i64)) { 442 } else { 486 });
        }
        442 => {
            l.v28 = ((l.v27 as i64).wrapping_add(2_i64));
            return Some(if ((l.v27 as i64) != 0_i64) { 443 } else { 472 });
        }
        443 => {
            l.a4 = (((l.v27 as i64).wrapping_sub(1_i64)) as u64);
            l.v29 = (((l.v11 as i64).wrapping_add(((l.v27 as i64).wrapping_add((l.a2.wrapping_add(3_i64)))))) as u64);
            l.v30 = (((l.a3 as i64).wrapping_sub((3_i64.wrapping_sub(((l.v27 as i64).wrapping_sub((l.v11 as i64))))))) as u64);
            l.v31 = ((l.v92 as i64) as i32);
            l.v32 = ((l.v95 as i64) as u64);
            return Some(444);
        }
        444 => {
            return Some(if true { 445 } else { 471 });
        }
        445 => {
            l.v35 = ((l.a2.wrapping_add((l.v8 as i64))) as i32);
            return Some(if ((l.v35 as i64) == 10_i64) { 446 } else { 447 });
        }
        446 => {
            l.v31 = (l.v31 as i64).wrapping_add(1_i64) as i32;
            l.v33 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            l.v32 = ((l.v33 as i64) as u64);
            return Some(466);
        }
        447 => {
            return Some(if ((l.v35 as i64) == 93_i64) { 448 } else { 465 });
        }
        448 => {
            l.v34 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            l.v36 = 0_i64;
            return Some(449);
        }
        449 => {
            return Some(if ((l.v30 as i64) == l.v36) { 450 } else { 452 });
        }
        450 => {
            return Some(457);
        }
        451 => {
            return Some(452);
        }
        452 => {
            l.v37 = ((2_i64.wrapping_sub((if (((l.v29 as i64).wrapping_add(l.v36)) != 61_i64) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(if ((l.a4 as i64) == l.v36) { 453 } else { 454 });
        }
        453 => {
            l.v37 = ((if (((l.v29 as i64).wrapping_add(l.v36)) != 61_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(454);
        }
        454 => {
            l.v36 = (l.v36 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v37 as i64) == 2_i64) { 449 } else { 455 });
        }
        455 => {
            return Some(if ((l.v37 as i64) == 0_i64) { 456 } else { 463 });
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(if ((((l.v34 as i64).wrapping_add((l.v27 as i64))) < (l.a3 as i64)) && ((l.a2.wrapping_add(((l.v34 as i64).wrapping_add((l.v27 as i64))))) == 93_i64)) { 458 } else { 462 });
        }
        458 => {
            l.v95 = ((l.v32 as i64) as u64);
            l.v92 = ((l.v31 as i64) as i32);
            return Some(459);
        }
        459 => {
            l.v8 = ((l.v8 as i64).wrapping_add(l.v28) as u64);
            return Some(460);
        }
        460 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v9 = (1_i64 as i8);
            return Some(1);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(463);
        }
        463 => {
            return Some(467);
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v33 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(466);
        }
        466 => {
            l.v34 = ((l.v33 as i64) as u64);
            return Some(467);
        }
        467 => {
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as u64;
            l.v30 = (l.v30 as i64).wrapping_sub(1_i64) as u64;
            l.v8 = ((l.v34 as i64) as u64);
            return Some(if ((l.v34 as i64) >= (l.a3 as i64)) { 468 } else { 470 });
        }
        468 => {
            l.v95 = ((l.v32 as i64) as u64);
            l.v92 = ((l.v31 as i64) as i32);
            return Some(484);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(444);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(473);
        }
        473 => {
            l.v38 = ((l.v92 as i64) as i32);
            l.v39 = ((l.v95 as i64) as u64);
            return Some(474);
        }
        474 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | (((l.a2.wrapping_add((l.v8 as i64))) as u32) as i64))) as u64);
            return Some(if ((l.a4 as i64) == 10_i64) { 475 } else { 476 });
        }
        475 => {
            l.v38 = (l.v38 as i64).wrapping_add(1_i64) as i32;
            l.v39 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(482);
        }
        476 => {
            return Some(if ((l.a4 as i64) == 93_i64) { 477 } else { 481 });
        }
        477 => {
            l.a4 = ((((((l.a4 as i64) >> 32) << 32) | ((((l.v8 as i64).wrapping_add(1_i64)) as u32) as i64))) as u64);
            return Some(if ((((l.v8 as i64).wrapping_add(1_i64)) < (l.a3 as i64)) && ((l.a2.wrapping_add(((l.v8 as i64).wrapping_add(1_i64)))) == 93_i64)) { 478 } else { 480 });
        }
        478 => {
            l.v95 = ((l.v39 as i64) as u64);
            l.v92 = ((l.v38 as i64) as i32);
            return Some(459);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0xe70860 | source=crates/kr-script/src/check.rs:275 | blocks=480..491
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e70860_part12(l: &mut LocalsE70860, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            return Some(482);
        }
        482 => {
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v8 as i64) < (l.a3 as i64)) { 474 } else { 483 });
        }
        483 => {
            l.v95 = ((l.v39 as i64) as u64);
            l.v92 = ((l.v38 as i64) as i32);
            return Some(484);
        }
        484 => {
            l.a4 = ((((((l.a4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v8 = ((l.a3 as i64) as u64);
            l.v9 = (1_i64 as i8);
            return Some(2);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(2);
        }
        487 => {
            let _ = (l.v111, 0_i64);
            return Some(if (l.v102 != 0_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(489);
        }
        489 => {
            let _ = free(&[l.ptr]);
            return Some(490);
        }
        490 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe70860 | size=4679B | source=crates/kr-script/src/check.rs:275
// attributed_module=kr_script::check | attr_crate=kr-script | attr_source=crates/kr-script/src/check.rs:264 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e70860(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: u64, mut a5: f64) {
    let mut l = LocalsE70860 {
        a1,
        a2,
        a3,
        a4,
        a5,
        n: 0_u64,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_u64,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_u64,
        v12: 0_u8,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_i32,
        v16: 0_i8,
        v17: 0_i8,
        v18: 0_i64,
        v19: 0_i8,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i32,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i8,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_u64,
        v31: 0_i32,
        v32: 0_u64,
        v33: 0_u64,
        v34: 0_u64,
        v35: 0_i32,
        v36: 0_i64,
        v37: 0_i8,
        v38: 0_i32,
        v39: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_u8,
        v43: false,
        v44: 0_u32,
        v45: false,
        v46: 0_u64,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_u64,
        v50: 0_u64,
        v51: 0_u64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_u64,
        v58: 0_i8,
        v59: 0_u64,
        v60: 0_i32,
        v61: 0_u64,
        v62: 0_i32,
        v63: 0_i32,
        v64: 0_i64,
        v65: 0_i32,
        v66: 0_i32,
        v67: 0_i64,
        v68: 0_i32,
        v69: 0_i32,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: false,
        v77: 0_u64,
        v78: 0_u64,
        v79: 0_i32,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i8,
        v83: 0_u64,
        v84: 0_i64,
        v85: 0_i32,
        v86: false,
        v87: 0_i64,
        v88: 0_i32,
        v89: 0_i64,
        v9: 0_i8,
        v90: 0_i32,
        v91: 0_i64,
        v92: 0_i32,
        v93: 0_i32,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_i64,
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
            0 => sub_e70860_part0(&mut l, _pc),
            1 => sub_e70860_part1(&mut l, _pc),
            2 => sub_e70860_part2(&mut l, _pc),
            3 => sub_e70860_part3(&mut l, _pc),
            4 => sub_e70860_part4(&mut l, _pc),
            5 => sub_e70860_part5(&mut l, _pc),
            6 => sub_e70860_part6(&mut l, _pc),
            7 => sub_e70860_part7(&mut l, _pc),
            8 => sub_e70860_part8(&mut l, _pc),
            9 => sub_e70860_part9(&mut l, _pc),
            10 => sub_e70860_part10(&mut l, _pc),
            11 => sub_e70860_part11(&mut l, _pc),
            12 => sub_e70860_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=287 | chunks=8
#[allow(dead_code)]
struct LocalsE93520 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    ptr: i64,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: i64,
    v118: u64,
    v119: i128,
    v12: i64,
    v120: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i32,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i32,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i8,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: bool,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i128,
    v49: i64,
    v5: i64,
    v50: i32,
    v51: i8,
    v52: i64,
    v53: i8,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: u64,
    v58: u64,
    v59: i64,
    v6: u64,
    v60: i64,
    v61: i8,
    v62: i64,
    v63: i64,
    v64: i32,
    v65: i64,
    v66: i64,
    v67: i8,
    v68: i64,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: u64,
    v74: i32,
    v75: u64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: u64,
    v80: u8,
    v81: i64,
    v82: u8,
    v83: i64,
    v84: i64,
    v85: bool,
    v86: i64,
    v87: i128,
    v88: i64,
    v89: i64,
    v9: bool,
    v90: i32,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: i64,
    v99: i64,
}

// split-helper 1/8 | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e93520_part0(l: &mut LocalsE93520, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3e40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e563f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e93430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e942b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v8 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v9 = ((if ((l.v8 as i64) < -5_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v10 = (((l.v8 as i64).wrapping_add(5_i64)) as u64);
            return Some(if ((!((l.v9 as i64) != 0_i64)) || ((l.v10 as i64) > (l.a2.wrapping_add(1_i64)))) { 1 } else { 3 });
        }
        1 => {
            return Some(8);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v105 = l.a3;
            l.v106 = l.a4;
            l.v114 = l.a5;
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v10 as i64));
            let _ = sub_e93430(&[0_i64, l.a2]);
            l.v13 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 != -1_i64) { 4 } else { 6 });
        }
        4 => {
            l.v14 = (l.v95.wrapping_add(1_i64));
            let _ = (l.a1, l.v94);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v13);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v14);
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v15 = ((l.a2.wrapping_add(2_i64)).wrapping_add((l.v95.wrapping_add(0_i64))));
            return Some(if (((if ((l.a2.wrapping_add(2_i64)) as u64).overflowing_add((l.v95.wrapping_add(0_i64)) as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) || (l.v15 > (l.a2.wrapping_add(1_i64)))) { 7 } else { 13 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v12 = malloc(&[0_i64]);
            return Some(if (l.v12 != 0_i64) { 9 } else { 11 });
        }
        9 => {
            let _ = qmemcpy(&[l.v12, ("truncated bytecode".as_ptr() as i64), 18_i64]);
            let _ = (l.a1, 18_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v12);
            let _ = ((l.a1.wrapping_add(16_i64)), 18_i64);
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(121);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = ((l.a2.wrapping_add(2_i64)), l.v15);
            let _ = sub_e93430(&[0_i64, l.a2]);
            l.v16 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 != -1_i64) { 14 } else { 16 });
        }
        14 => {
            l.v17 = (l.v95.wrapping_add(1_i64));
            let _ = (l.a1, l.v94);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v16);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v17);
            return None;
        }
        15 => {
            return Some(16);
        }
        16 => {
            let _ = sub_e563f0(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v18 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 == 1_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(187);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v19 = (l.v95.wrapping_add(1_i64));
            l.v107 = (l.v95.wrapping_add(0_i64));
            l.v108 = (l.v95.wrapping_add(1_i64));
            l.v109 = 0_i64;
            l.v96 = l.v16;
            return Some(if (l.v16 != 0_i64) { 20 } else { 28 });
        }
        20 => {
            l.v5 = 0_i64;
            return Some(21);
        }
        21 => {
            let _ = sub_e94230(&[0_i64, l.a2]);
            l.v20 = l.v94;
            return Some(if (l.v94 != -1_i64) { 22 } else { 24 });
        }
        22 => {
            l.v25 = ((l.v95.wrapping_add(0_i64)) as i32);
            let _ = ((l.a1.wrapping_add(20_i64)), ((((l.v95.wrapping_add(1_i64)) as u64) >> 32) as i64));
            let _ = ((l.a1.wrapping_add(12_i64)), (l.v95.wrapping_add(4_i64)));
            let _ = (l.a1, l.v20);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v25 as i64));
            return Some(137);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v21 = ((l.v95.wrapping_add(0_i64)) as i32);
            return Some(if (l.v5 == l.v107) { 25 } else { 26 });
        }
        25 => {
            let _ = sub_1a3e40(&[0_i64]);
            l.v19 = l.v108;
            return Some(26);
        }
        26 => {
            let _ = ((l.v19.wrapping_add(0_i64)), (l.v21 as i64));
            l.v109 = l.v5;
            l.v22 = l.v96;
            return Some(if (l.v96 != l.v5) { 21 } else { 27 });
        }
        27 => {
            return Some(29);
        }
        28 => {
            l.v22 = 0_i64;
            return Some(29);
        }
        29 => {
            let _ = sub_e93430(&[0_i64, l.a2]);
            l.v23 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 != -1_i64) { 30 } else { 32 });
        }
        30 => {
            l.v24 = (l.v95.wrapping_add(1_i64));
            let _ = (l.a1, l.v94);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v23);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v24);
            return Some(137);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v113 = (l.v22 as u64);
            let _ = sub_e563f0(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v18 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 == 1_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(187);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v110 = (l.v95.wrapping_add(0_i64));
            l.v111 = (l.v95.wrapping_add(1_i64));
            l.v112 = 0_i64;
            return Some(if (l.v23 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(130);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v6 = (0_i64 as u64);
            l.v97 = (l.v23 as u64);
            return Some(39);
        }
        39 => {
            let _ = sub_e942b0(&[0_i64, l.a2]);
            l.v28 = l.v94;
            l.v29 = ((l.v95.wrapping_add(0_i64)) as i8);
            return Some(if (l.v94 != -1_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e93520_part1(l: &mut LocalsE93520, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_e93430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e942b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v49 = (l.v95.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v95.wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(9_i64)), l.v49);
            let _ = (l.a1, l.v28);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v29 as i64));
            return Some(134);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v30 = (((l.v95.wrapping_add(0_i64)) as u8) as i64);
            l.v98 = (((((l.v98 as i64) >> 8) << 8) | (((l.v95.wrapping_add(0_i64)) as u8) as i64)));
            return Some(match (((l.v95.wrapping_add(0_i64)) as u8) as i64) {
                0_i64 => 44, /* unrecovered variant at 0xe93520 */
                1_i64 => 46, /* unrecovered variant at 0xe93520 */
                2_i64 => 51, /* unrecovered variant at 0xe93520 */
                3_i64 => 53, /* unrecovered variant at 0xe93520 */
                4_i64 => 58, /* unrecovered variant at 0xe93520 */
                5_i64 => 63, /* unrecovered variant at 0xe93520 */
                6_i64 => 71, /* unrecovered variant at 0xe93520 */
                7_i64 => 73, /* unrecovered variant at 0xe93520 */
                8_i64 => 75, /* unrecovered variant at 0xe93520 */
                9_i64 => 95, /* unrecovered variant at 0xe93520 */
                11_i64 => 107, /* unrecovered variant at 0xe93520 */
                _ => 110, /* unrecovered default arm at 0xe93520 */
            });
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(126);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = sub_e942b0(&[0_i64, l.a2]);
            l.v33 = l.v94;
            return Some(if (l.v94 != -1_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(97);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(103);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v32 = 8_i64;
            return Some(108);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = sub_e94320(&[0_i64, l.a2]);
            l.v31 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 == -1_i64) { 54 } else { 56 });
        }
        54 => {
            l.v5 = ((l.v95.wrapping_add(0_i64)).wrapping_sub(1_i64));
            l.v30 = (if ((l.v95.wrapping_add(0_i64)) != 0_i64) { 1_i64 } else { 0_i64 });
            return Some(126);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v46 = (l.v95.wrapping_add(1_i64));
            let _ = (l.a1, l.v94);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v31);
            return Some(133);
        }
        57 => {
            return Some(58);
        }
        58 => {
            let _ = sub_e94230(&[0_i64, l.a2]);
            l.v34 = l.v94;
            return Some(if (l.v94 != -1_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(88);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(103);
        }
        62 => {
            return Some(63);
        }
        63 => {
            let _ = sub_e93430(&[0_i64, l.a2]);
            l.v28 = l.v94;
            l.v38 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 != -1_i64) { 64 } else { 66 });
        }
        64 => {
            l.v55 = (l.v95.wrapping_add(1_i64));
            let _ = (l.a1, l.v94);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v38);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v55);
            return Some(134);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if ((l.v95.wrapping_add(0_i64)) == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(103);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v28 = l.a2;
            l.v26 = (l.a2.wrapping_add(1_i64));
            l.v39 = (l.a2.wrapping_add(2_i64));
            l.v27 = 0_i64;
            return Some(112);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(100);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v32 = 16_i64;
            return Some(108);
        }
        74 => {
            return Some(75);
        }
        75 => {
            let _ = sub_e93430(&[0_i64, l.a2]);
            l.v35 = l.v94;
            l.v36 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 != -1_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(132);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(if ((l.v95.wrapping_add(0_i64)) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(103);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e93520_part2(l: &mut LocalsE93520, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e941b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e942b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if true { 83 } else { 94 });
        }
        83 => {
            let _ = sub_e94320(&[0_i64, l.a2]);
            l.v37 = l.v94;
            return Some(if (l.v94 != -1_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(150);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_e94230(&[0_i64, l.a2]);
            l.v34 = l.v94;
            return Some(if (l.v94 != -1_i64) { 87 } else { 90 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v50 = ((l.v95.wrapping_add(0_i64)) as i32);
            let _ = ((l.a1.wrapping_add(20_i64)), ((((l.v95.wrapping_add(1_i64)) as u64) >> 32) as i64));
            let _ = ((l.a1.wrapping_add(12_i64)), (l.v95.wrapping_add(4_i64)));
            let _ = (l.a1, l.v34);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v50 as i64));
            return Some(134);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v30 = 0_i64;
            return Some(if (((l.v36.wrapping_neg()).wrapping_neg()) == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(126);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(82);
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = sub_e942b0(&[0_i64, l.a2]);
            l.v33 = l.v94;
            return Some(if (l.v94 != -1_i64) { 96 } else { 99 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v51 = ((l.v95.wrapping_add(0_i64)) as i8);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v95.wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(9_i64)), (l.v95.wrapping_add(1_i64)));
            let _ = (l.a1, l.v33);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v51 as i64));
            return Some(134);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            let _ = sub_e94320(&[0_i64, l.a2]);
            return Some(101);
        }
        101 => {
            l.v37 = l.v94;
            return Some(if (l.v94 == -1_i64) { 102 } else { 105 });
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v30 = 0_i64;
            return Some(126);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(150);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v32 = 32_i64;
            return Some(108);
        }
        108 => {
            let _ = sub_e941b0(&[0_i64, l.a2, 0_i64]);
            return Some(101);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v94 = l.v98;
            let _ = ((l.v95.wrapping_add(0_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v120);
            let _ = (l.a1, (l.v119 as i64));
            return Some(134);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v40 = l.v26;
            return Some(if (l.v39 > l.v26) { 114 } else { 115 });
        }
        114 => {
            l.v40 = l.v39;
            return Some(115);
        }
        115 => {
            l.v41 = l.v39;
            return Some(116);
        }
        116 => {
            return Some(if (l.v40 == l.v41) { 117 } else { 123 });
        }
        117 => {
            l.v47 = malloc(&[0_i64]);
            return Some(if (l.v47 != 0_i64) { 118 } else { 120 });
        }
        118 => {
            let _ = qmemcpy(&[l.v47, ("truncated bytecode".as_ptr() as i64), 18_i64]);
            let _ = (l.a1, 18_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v47);
            let _ = ((l.a1.wrapping_add(16_i64)), 18_i64);
            return Some(134);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e93520_part3(l: &mut LocalsE93520, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c2930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e93430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e942b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e943e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(122);
        }
        122 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(123);
        }
        123 => {
            l.v39 = (l.v41.wrapping_add(1_i64));
            l.v42 = ((if ((l.v41.wrapping_add(l.v28)) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v41.wrapping_add(1_i64)));
            l.v41 = (l.v41.wrapping_add(1_i64));
            return Some(if ((l.v42 as i64) != 0_i64) { 116 } else { 124 });
        }
        124 => {
            l.v27 = (l.v27 as i64).wrapping_add(1_i64) as i64;
            l.v30 = 0_i64;
            return Some(if (l.v27 != l.v38) { 113 } else { 125 });
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v43 = l.v112;
            return Some(if (l.v112 == l.v110) { 127 } else { 128 });
        }
        127 => {
            let _ = sub_1c2930(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(128);
        }
        128 => {
            l.v6 = (l.v6 as i64).wrapping_add(1_i64) as u64;
            l.v44 = l.v111;
            l.v45 = (16_i64.wrapping_mul(l.v43));
            let _ = ((l.v111.wrapping_add(l.v45)), l.v30);
            let _ = ((l.v44.wrapping_add((l.v45.wrapping_add(8_i64)))), l.v5);
            l.v112 = (l.v43.wrapping_add(1_i64));
            return Some(if ((l.v6 as i64) != (l.v97 as i64)) { 39 } else { 129 });
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = sub_e93430(&[0_i64, l.a2]);
            l.v35 = l.v94;
            l.v36 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 != -1_i64) { 131 } else { 141 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v46 = (l.v95.wrapping_add(1_i64));
            let _ = (l.a1, l.v35);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v36);
            return Some(133);
        }
        133 => {
            let _ = ((l.a1.wrapping_add(16_i64)), l.v46);
            return Some(134);
        }
        134 => {
            return Some(if (l.v110 != 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = free(&[0_i64]);
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(if (l.v107 != 0_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = free(&[0_i64]);
            return Some(139);
        }
        139 => {
            return None;
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(if ((l.v95.wrapping_add(0_i64)) != 0_i64) { 142 } else { 148 });
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = sub_e94320(&[0_i64, l.a2]);
            l.v37 = l.v94;
            return Some(if (l.v94 != -1_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(150);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(if (((l.v36.wrapping_neg()).wrapping_neg()) != 0_i64) { 143 } else { 147 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            let _ = sub_e94320(&[0_i64, l.a2]);
            l.v37 = l.v94;
            return Some(if ((l.v94 != -1_i64) || ({ let _ = sub_e94320(&[0_i64, l.a2]); ({ let _ = ({ l.v37 = l.v94; (l.v37 as i64) }); (l.v94 != -1_i64) }) })) { 149 } else { 152 });
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v48 = (l.v95 as i128);
            let _ = (l.a1, l.v37);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v48 as i64));
            return Some(134);
        }
        151 => {
            return Some(152);
        }
        152 => {
            let _ = sub_e943e0(&[0_i64, 0_i64]);
            let _ = sub_e942b0(&[0_i64, l.a2]);
            l.v52 = l.v94;
            l.v53 = ((l.v95.wrapping_add(0_i64)) as i8);
            return Some(if (l.v94 != -1_i64) { 153 } else { 156 });
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v54 = (l.v95.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v95.wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(9_i64)), l.v54);
            let _ = (l.a1, l.v52);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v53 as i64));
            return Some(228);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(if ((((l.v95.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 157 } else { 225 });
        }
        157 => {
            let _ = sub_e942b0(&[0_i64, l.a2]);
            l.v52 = l.v94;
            l.v53 = ((l.v95.wrapping_add(0_i64)) as i8);
            return Some(if (l.v94 != -1_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(154);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e93520_part4(l: &mut LocalsE93520, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e563f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e942b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((((l.v95.wrapping_add(0_i64)) as u8) as i64) > 24_i64) { 161 } else { 167 });
        }
        161 => {
            l.v56 = malloc(&[0_i64]);
            return Some(if (l.v56 == 0_i64) { 162 } else { 165 });
        }
        162 => {
            return Some(163);
        }
        163 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(286);
        }
        164 => {
            return Some(165);
        }
        165 => {
            let _ = qmemcpy(&[l.v56, ("bad line info".as_ptr() as i64), 13_i64]);
            let _ = (l.a1, 13_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v56);
            let _ = ((l.a1.wrapping_add(16_i64)), 13_i64);
            return Some(228);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v97 = ((((l.v95.wrapping_add(0_i64)) as u8) as i64) as u64);
            return Some(if (l.v96 != 0_i64) { 168 } else { 189 });
        }
        168 => {
            l.v57 = (((l.v96.wrapping_sub(1_i64)).wrapping_shr(((l.v97 as i64) as u32))) as u64);
            let _ = sub_e563f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v18 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 != 1_i64) { 169 } else { 186 });
        }
        169 => {
            l.v58 = (((l.v57 as i64).wrapping_add(1_i64)) as u64);
            l.v59 = (l.v95.wrapping_add(1_i64));
            l.v101 = (l.v95.wrapping_add(0_i64));
            l.v102 = (l.v95.wrapping_add(1_i64));
            l.v103 = 0_i64;
            l.v60 = 0_i64;
            l.v61 = (0_i64 as i8);
            return Some(170);
        }
        170 => {
            return Some(if true { 171 } else { 180 });
        }
        171 => {
            let _ = sub_e942b0(&[0_i64, l.a2]);
            l.v62 = l.v94;
            return Some(if (l.v94 != -1_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(180);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v61 = ((l.v61 as i64).wrapping_add((((l.v95.wrapping_add(0_i64)) as u8) as i64)) as i8);
            return Some(if (l.v60 == l.v101) { 175 } else { 176 });
        }
        175 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v59 = l.v102;
            return Some(176);
        }
        176 => {
            let _ = ((0_i64.wrapping_add(l.v59)), (l.v61 as i64));
            l.v103 = l.v60;
            return Some(if (l.v96 == l.v60) { 177 } else { 179 });
        }
        177 => {
            return Some(190);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(170);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v67 = ((l.v95.wrapping_add(0_i64)) as i8);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v95.wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(9_i64)), (l.v95.wrapping_add(1_i64)));
            let _ = (l.a1, l.v62);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v67 as i64));
            return Some(182);
        }
        182 => {
            return Some(if (l.v101 != 0_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = free(&[0_i64]);
            return Some(184);
        }
        184 => {
            return Some(228);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(181);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v101 = 0_i64;
            l.v102 = (0_i64.wrapping_add(1_i64));
            l.v103 = 0_i64;
            l.v58 = (0_i64 as u64);
            return Some(190);
        }
        190 => {
            let _ = sub_e563f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v18 = (l.v95.wrapping_add(0_i64));
            return Some(if (l.v94 != 0_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(187);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v63 = (l.v95.wrapping_add(1_i64));
            l.v98 = (l.v95.wrapping_add(0_i64));
            l.v99 = (l.v95.wrapping_add(1_i64));
            l.v100 = 0_i64;
            l.v64 = (0_i64 as i32);
            return Some(if ((l.v58 as i64) != 0_i64) { 194 } else { 209 });
        }
        194 => {
            l.v65 = 0_i64;
            return Some(195);
        }
        195 => {
            return Some(if true { 196 } else { 205 });
        }
        196 => {
            let _ = sub_e94230(&[0_i64, l.a2]);
            l.v66 = l.v94;
            return Some(if (l.v94 != -1_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(205);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v64 = ((l.v64 as i64).wrapping_add((((l.v95.wrapping_add(0_i64)) as u32) as i64)) as i32);
            return Some(if (l.v65 == l.v98) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e93520_part5(l: &mut LocalsE93520, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1e7c30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_1e7c30(&[0_i64]);
            l.v63 = l.v99;
            return Some(201);
        }
        201 => {
            let _ = ((l.v63.wrapping_add(l.v65)), (l.v64 as i64));
            l.v65 = (l.v65.wrapping_add(1_i64));
            l.v100 = l.v65;
            return Some(if ((l.v58 as i64) == l.v65) { 202 } else { 204 });
        }
        202 => {
            return Some(210);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(195);
        }
        205 => {
            l.v90 = ((l.v95.wrapping_add(0_i64)) as i32);
            let _ = ((l.a1.wrapping_add(20_i64)), ((((l.v95.wrapping_add(1_i64)) as u64) >> 32) as i64));
            let _ = ((l.a1.wrapping_add(12_i64)), (l.v95.wrapping_add(4_i64)));
            let _ = (l.a1, l.v66);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v90 as i64));
            return Some(if (l.v98 != 0_i64) { 206 } else { 207 });
        }
        206 => {
            let _ = free(&[0_i64]);
            return Some(207);
        }
        207 => {
            return Some(182);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v58 = (0_i64 as u64);
            return Some(210);
        }
        210 => {
            return Some(if ((l.v118 as i64) != 0_i64) { 211 } else { 220 });
        }
        211 => {
            l.v68 = l.ptr;
            l.v69 = (4_i64.wrapping_mul((l.v118 as i64)));
            l.v70 = l.v99;
            l.v71 = l.v102;
            l.v72 = l.v103;
            l.v73 = (0_i64 as u64);
            return Some(212);
        }
        212 => {
            l.v74 = (0_i64 as i32);
            return Some(if (((l.v73 as i64).wrapping_shr(((l.v97 as i64) as u32))) < (l.v58 as i64)) { 213 } else { 218 });
        }
        213 => {
            return Some(if ((l.v73 as i64) >= l.v72) { 214 } else { 215 });
        }
        214 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(215);
        }
        215 => {
            l.v74 = (((l.v70.wrapping_add(((l.v73 as i64).wrapping_shr(((l.v97 as i64) as u32))))).wrapping_add((l.v71.wrapping_add((l.v73 as i64))))) as i32);
            return Some(if ((l.v74 as i64) <= 0_i64) { 216 } else { 217 });
        }
        216 => {
            l.v74 = (0_i64 as i32);
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = ((l.v68.wrapping_add(0_i64)), (l.v74 as i64));
            l.v69 = (l.v69 as i64).wrapping_sub(4_i64);
            return Some(if (l.v69 != 0_i64) { 212 } else { 219 });
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if (l.v98 != 0_i64) { 221 } else { 222 });
        }
        221 => {
            let _ = free(&[0_i64]);
            return Some(222);
        }
        222 => {
            return Some(if (l.v101 != 0_i64) { 223 } else { 224 });
        }
        223 => {
            let _ = free(&[0_i64]);
            return Some(224);
        }
        224 => {
            l.v113 = (l.v109 as u64);
            return Some(225);
        }
        225 => {
            l.v98 = l.v110;
            l.v99 = l.v105;
            l.v100 = l.v106;
            l.v75 = ((l.v113 as i64) as u64);
            return Some(if ((l.v113 as i64) == 0_i64) { 226 } else { 232 });
        }
        226 => {
            return Some(227);
        }
        227 => {
            let _ = (l.a1, -1_i64);
            return Some(228);
        }
        228 => {
            return Some(if (l.v116 != 0_i64) { 229 } else { 230 });
        }
        229 => {
            let _ = free(&[l.ptr]);
            return Some(230);
        }
        230 => {
            return Some(134);
        }
        231 => {
            return Some(232);
        }
        232 => {
            l.v115 = l.ptr;
            l.v104 = ((l.v118 as i64) as u64);
            l.v76 = l.v108;
            l.v6 = (0_i64 as u64);
            l.v97 = (l.v108 as u64);
            return Some(233);
        }
        233 => {
            return Some(if (2_i64 != 0_i64) { 234 } else { 271 });
        }
        234 => {
            l.v80 = ((l.v76.wrapping_add((4_i64.wrapping_mul((l.v6 as i64))))) as u8);
            l.v81 = ((l.v6 as i64).wrapping_add(1_i64));
            l.v82 = ((l.v80 as i64) as u8);
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) < (l.v75 as i64)) { 235 } else { 269 });
        }
        235 => {
            l.v83 = (l.v76.wrapping_add(((4_i64.wrapping_mul((l.v6 as i64))).wrapping_add(4_i64))));
            return Some(if (((l.v80 as i64).wrapping_sub(7_i64)) < 2_i64) { 236 } else { 247 });
        }
        236 => {
            let _ = sub_e94460(&[0_i64, 0_i64, 0_i64]);
            l.v84 = l.v94;
            return Some(if (l.v94 == -1_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(273);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(if ((l.v6 as i64) >= (l.v104 as i64)) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e93520_part6(l: &mut LocalsE93520, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c2030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(122);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v106 = (l.v95.wrapping_add(0_i64));
            l.v105 = (l.v95.wrapping_add(1_i64));
            l.v96 = (((((l.v96 as i64) >> 32) << 32) | (((l.v115.wrapping_add((l.v6 as i64))) as u32) as i64)));
            l.v85 = ((if ((l.v80 as i64) == 8_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v77 = l.v114;
            l.v86 = (l.v114.wrapping_add(2_i64));
            return Some(if (l.v86 == l.v114) { 243 } else { 245 });
        }
        243 => {
            return Some(260);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(262);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v76 = (l.v97 as i64);
            return Some(if ((l.v80 as i64) == 12_i64) { 248 } else { 263 });
        }
        248 => {
            let _ = sub_e94460(&[0_i64, 0_i64, (({ let _ = (0_i64, [(l.v83.wrapping_shr((20_i64 as u32)))]); 0_i64 }) & 1023_i64)]);
            l.v84 = l.v94;
            return Some(if (l.v94 == -1_i64) { 249 } else { 256 });
        }
        249 => {
            l.v88 = 19_i64;
            l.v89 = malloc(&[0_i64]);
            return Some(if (l.v89 != 0_i64) { 250 } else { 254 });
        }
        250 => {
            l.v87 = (0_i64 as i128);
            return Some(251);
        }
        251 => {
            let _ = (l.v89, (l.v87 as i64));
            let _ = ((l.v89.wrapping_add(15_i64)), 1953390964_i64);
            return Some(252);
        }
        252 => {
            let _ = (l.a1, l.v88);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v89);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v88);
            return Some(228);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(277);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(if ((l.v6 as i64) >= (l.v104 as i64)) { 257 } else { 258 });
        }
        257 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(258);
        }
        258 => {
            l.v106 = (l.v95.wrapping_add(0_i64));
            l.v105 = (l.v95.wrapping_add(1_i64));
            l.v96 = (((((l.v96 as i64) >> 32) << 32) | (((l.v115.wrapping_add((l.v6 as i64))) as u32) as i64)));
            l.v77 = l.v114;
            l.v86 = (l.v114.wrapping_add(2_i64));
            l.v85 = (0_i64 != 0_i64);
            return Some(if (l.v86 == l.v114) { 259 } else { 261 });
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = sub_1c2030(&[0_i64]);
            l.v77 = l.v114;
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v78 = (l.v77.wrapping_add(1_i64));
            l.v79 = (32_i64.wrapping_mul(l.v86));
            let _ = ((l.v78.wrapping_add(l.v79)), l.v84);
            let _ = ((l.v78.wrapping_add((l.v79.wrapping_add(8_i64)))), l.v106);
            let _ = ((l.v78.wrapping_add((l.v79.wrapping_add(16_i64)))), l.v105);
            let _ = ((l.v78.wrapping_add((l.v79.wrapping_add(24_i64)))), l.v96);
            let _ = ((l.v78.wrapping_add((l.v79.wrapping_add(28_i64)))), (l.v85 as i64));
            let _ = ((l.v77.wrapping_add(2_i64)), (l.v86.wrapping_add(1_i64)));
            l.v76 = (l.v97 as i64);
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v6 = ((l.v81.wrapping_add(sub_352c50(&[0_i64, 0_i64, 0_i64]))) as u64);
            l.v75 = ((l.v113 as i64) as u64);
            return Some(if ((l.v6 as i64) >= (l.v113 as i64)) { 265 } else { 267 });
        }
        265 => {
            return Some(227);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(233);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(271);
        }
        270 => {
            return Some(233);
        }
        271 => {
            return Some(if (((l.v80 as i64).wrapping_sub(7_i64)) < 2_i64) { 272 } else { 279 });
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v88 = 19_i64;
            l.v89 = malloc(&[0_i64]);
            return Some(if (l.v89 != 0_i64) { 274 } else { 276 });
        }
        274 => {
            l.v87 = (0_i64 as i128);
            return Some(251);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(277);
        }
        277 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(163);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(if ((l.v80 as i64) != 12_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xe93520 | source=crates/kr-script/src/check.rs:596 | blocks=280..287
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_e93520_part7(l: &mut LocalsE93520, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e941b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(264);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v88 = 10_i64;
            l.v89 = malloc(&[0_i64]);
            return Some(if (l.v89 != 0_i64) { 283 } else { 285 });
        }
        283 => {
            let _ = qmemcpy(&[l.v89, ("bad import".as_ptr() as i64), 10_i64]);
            return Some(252);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            let _ = sub_e941b0(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xe93520 | size=3212B | source=crates/kr-script/src/check.rs:596
// attributed_module=kr_script::check | attr_crate=kr-script | attr_source=crates/kr-script/src/check.rs:596 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_e93520(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) {
    let mut l = LocalsE93520 {
        a1,
        a2,
        a3,
        a4,
        a5,
        ptr: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v118: 0_u64,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i32,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i8,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: false,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i32,
        v51: 0_i8,
        v52: 0_i64,
        v53: 0_i8,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i8,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i32,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i8,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_u64,
        v74: 0_i32,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_u8,
        v81: 0_i64,
        v82: 0_u8,
        v83: 0_i64,
        v84: 0_i64,
        v85: false,
        v86: 0_i64,
        v87: 0_i128,
        v88: 0_i64,
        v89: 0_i64,
        v9: false,
        v90: 0_i32,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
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
            0 => sub_e93520_part0(&mut l, _pc),
            1 => sub_e93520_part1(&mut l, _pc),
            2 => sub_e93520_part2(&mut l, _pc),
            3 => sub_e93520_part3(&mut l, _pc),
            4 => sub_e93520_part4(&mut l, _pc),
            5 => sub_e93520_part5(&mut l, _pc),
            6 => sub_e93520_part6(&mut l, _pc),
            7 => sub_e93520_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
