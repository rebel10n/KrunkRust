// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/widgets.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=416 | chunks=11
#[allow(dead_code)]
struct Locals1317D80 {
    a1: i64,
    a2: i64,
    a3: i64,
    i: i64,
    j: i64,
    k: i64,
    ptr: i64,
    result: i64,
    v10: f64,
    v100: i64,
    v101: u64,
    v102: i64,
    v103: i64,
    v104: f64,
    v105: f64,
    v106: f64,
    v107: f64,
    v108: f64,
    v109: f64,
    v11: f64,
    v110: f64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: f64,
    v120: i64,
    v121: u64,
    v122: u64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: u64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i128,
    v133: i64,
    v134: i64,
    v135: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: u64,
    v140: u64,
    v141: i64,
    v15: u64,
    v16: u64,
    v17: u64,
    v18: i64,
    v19: i64,
    v20: i8,
    v21: i8,
    v22: u64,
    v23: i64,
    v24: u64,
    v25: u64,
    v26: i32,
    v27: u64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: u64,
    v31: u64,
    v32: i8,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: u64,
    v40: i64,
    v41: u64,
    v42: u64,
    v43: u64,
    v44: u64,
    v45: u64,
    v47: u64,
    v48: u64,
    v49: u64,
    v5: f64,
    v50: i64,
    v51: i64,
    v52: u64,
    v53: u64,
    v54: i64,
    v55: u64,
    v56: i64,
    v58: u64,
    v59: u64,
    v6: f64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: u64,
    v69: u64,
    v7: f64,
    v70: u64,
    v71: i64,
    v72: u64,
    v73: u64,
    v74: u64,
    v75: i64,
    v76: u64,
    v77: i64,
    v78: i64,
    v8: f64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i8,
    v88: i64,
    v89: i64,
    v9: f64,
    v90: i64,
    v91: i32,
    v92: i32,
    v93: i32,
    v94: i32,
    v95: bool,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: f64,
    _ret: i64,
}

// split-helper 1/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part0(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v139 = l.a1;
            l.v3 = sub_a05910(&[0_i64, 0_i64]);
            l.v13 = l.v3;
            let _ = ((l.v132 as i64), 0_i64);
            let _ = (((l.v132 as i64).wrapping_add(1_i64)), 8_i64);
            l.v133 = 0_i64;
            return Some(if (((l.v4 as i64) == 0_i64) || ((l.v3 != 123_i64) || (((l.v4 as i64) == 1_i64) || ((l.v3.wrapping_add(((l.v4 as i64).wrapping_sub(1_i64)))) != 125_i64)))) { 1 } else { 211 });
        }
        1 => {
            l.v130 = (l.v3.wrapping_add(8_i64));
            l.v134 = 8_i64;
            l.v29 = 0_i64;
            l.v127 = 0_i64;
            l.v30 = (0_i64 as u64);
            l.v31 = (0_i64 as u64);
            l.v125 = l.v3;
            l.v122 = ((l.v4 as i64) as u64);
            l.v32 = (0_i64 as i8);
            return Some(if (l.v13 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(153);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 203 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if (((l.v32 as i64) & 1_i64) != 0_i64) { 8 } else { 11 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.result = l.v133;
            l.v80 = l.v139;
            let _ = ((l.v139.wrapping_add(16_i64)), l.v133);
            let _ = (l.v80, (l.v132 as i64));
            l._ret = l.result;
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v42 = ((l.v31 as i64) as u64);
            l.v32 = (1_i64 as i8);
            return Some(if ((l.v4 as i64) < (l.v30 as i64)) { 12 } else { 15 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v29 = (((((l.v29 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(23);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v43 = ((l.v30 as i64) as u64);
            return Some(16);
        }
        16 => {
            return Some(if true { 17 } else { 45 });
        }
        17 => {
            l.v44 = (((l.v4 as i64).wrapping_sub((l.v43 as i64))) as u64);
            l.v45 = (((l.v43 as i64).wrapping_add(l.v13)) as u64);
            return Some(if (((l.v4 as i64).wrapping_sub((l.v43 as i64))) > 15_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(45);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((l.v4 as i64) == (l.v43 as i64)) { 21 } else { 28 });
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v29 = (((((l.v29 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v30 = ((l.v4 as i64) as u64);
            return Some(23);
        }
        23 => {
            l.v41 = ((l.v4 as i64) as u64);
            l.v22 = (((l.v4 as i64).wrapping_sub((l.v31 as i64))) as u64);
            return Some(if ((l.v4 as i64) == (l.v31 as i64)) { 24 } else { 26 });
        }
        24 => {
            return Some(7);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(72);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.i = 0_i64;
            return Some(29);
        }
        29 => {
            return Some(if (((l.v45 as i64).wrapping_add(l.i)) != 38_i64) { 30 } else { 34 });
        }
        30 => {
            return Some(if ((l.v44 as i64) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(22);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(29);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v30 = (((l.v43 as i64).wrapping_add((l.i.wrapping_add(1_i64)))) as u64);
            l.v41 = ((l.i.wrapping_add((l.v43 as i64))) as u64);
            return Some(if (((l.v41 as i64) < (l.v4 as i64)) && ((l.v13.wrapping_add((l.v41 as i64))) == 38_i64)) { 36 } else { 41 });
        }
        36 => {
            l.v32 = (0_i64 as i8);
            l.v31 = ((l.v30 as i64) as u64);
            l.v22 = (((l.v41 as i64).wrapping_sub((l.v42 as i64))) as u64);
            return Some(if ((l.v41 as i64) == (l.v42 as i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(7);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(72);
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part1(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v43 = ((l.v30 as i64) as u64);
            return Some(if ((l.v30 as i64) > (l.v4 as i64)) { 42 } else { 44 });
        }
        42 => {
            return Some(13);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(16);
        }
        45 => {
            l.v47 = (((((l.v45 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v45 as i64))) as u64);
            return Some(if ((l.v47 as i64) == 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(203);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.i = 0_i64;
            return Some(49);
        }
        49 => {
            return Some(if (l.i != (l.v47 as i64)) { 50 } else { 55 });
        }
        50 => {
            return Some(if (((l.v45 as i64).wrapping_add(l.i)) == 38_i64) { 52 } else { 54 });
        }
        51 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(49);
        }
        52 => {
            return Some(35);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(49);
        }
        55 => {
            l.v48 = (((l.v44 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v47 as i64) <= ((l.v44 as i64).wrapping_sub(16_i64))) { 56 } else { 58 });
        }
        56 => {
            return Some(205);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if ((l.v44 as i64) != (l.v47 as i64)) { 60 } else { 68 });
        }
        60 => {
            l.v49 = (((l.v47 as i64).wrapping_add((l.v45 as i64))) as u64);
            l.v4 = ((l.v122 as i64) as u64);
            l.v50 = 0_i64;
            l.v13 = l.v125;
            return Some(61);
        }
        61 => {
            return Some(if (((l.v49 as i64).wrapping_add(l.v50)) != 38_i64) { 62 } else { 66 });
        }
        62 => {
            return Some(if (((l.v122 as i64).wrapping_sub(((l.v47 as i64).wrapping_sub((l.v43 as i64))))) == 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(22);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(61);
        }
        66 => {
            l.i = ((l.v47 as i64).wrapping_add(l.v50));
            return Some(35);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v29 = (((((l.v29 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v4 = ((l.v122 as i64) as u64);
            l.v30 = ((l.v122 as i64) as u64);
            l.v41 = ((l.v122 as i64) as u64);
            l.v13 = l.v125;
            l.v22 = (((l.v122 as i64).wrapping_sub((l.v31 as i64))) as u64);
            return Some(if ((l.v122 as i64) == (l.v31 as i64)) { 69 } else { 71 });
        }
        69 => {
            return Some(5);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v140 = ((l.v31 as i64) as u64);
            l.v141 = l.v29;
            l.v51 = ((l.v42 as i64).wrapping_add(l.v13));
            l.v52 = (l.v130 as u64);
            l.v138 = (l.v130.wrapping_add((l.v42 as i64)));
            l.v53 = (((l.v41 as i64).wrapping_sub((l.v42 as i64))) as u64);
            l.v54 = 0_i64;
            return Some(73);
        }
        73 => {
            return Some(if (2_i64 != 0_i64) { 74 } else { 129 });
        }
        74 => {
            l.v55 = (((l.v22 as i64).wrapping_sub(l.v54)) as u64);
            l.v56 = (l.v54.wrapping_add(l.v51));
            return Some(if (((l.v22 as i64).wrapping_sub(l.v54)) > 15_i64) { 75 } else { 111 });
        }
        75 => {
            l.v58 = ((((l.v56.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v56)) as u64);
            return Some(if ((l.v58 as i64) == 0_i64) { 76 } else { 78 });
        }
        76 => {
            l.v59 = (((l.v55 as i64).wrapping_sub(16_i64)) as u64);
            l.v58 = (0_i64 as u64);
            return Some(87);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.j = 0_i64;
            return Some(79);
        }
        79 => {
            return Some(if (l.j != (l.v58 as i64)) { 80 } else { 85 });
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part2(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    match pc {
        80 => {
            return Some(if ((l.v56.wrapping_add(l.j)) == 61_i64) { 82 } else { 84 });
        }
        81 => {
            l.j = (l.j as i64).wrapping_add(1_i64) as i64;
            return Some(79);
        }
        82 => {
            return Some(121);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(79);
        }
        85 => {
            l.v59 = (((l.v55 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v58 as i64) <= ((l.v55 as i64).wrapping_sub(16_i64))) { 86 } else { 93 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v60 = (l.v54.wrapping_add(l.v138));
            return Some(88);
        }
        88 => {
            l.v13 = (((l.v60.wrapping_add((l.v58 as i64))) ^ 4412750543122677053_i64) | (72340172838076672_i64.wrapping_sub(((l.v60.wrapping_add((l.v58 as i64))) ^ 4412750543122677053_i64))));
            l.v52 = (-9187201950435737472_i64 as u64);
            return Some(if ((l.v13 & (((l.v60.wrapping_add(((l.v58 as i64).wrapping_sub(8_i64)))) | (72340172838076672_i64.wrapping_sub(((l.v60.wrapping_add(((l.v58 as i64).wrapping_sub(8_i64)))) ^ 4412750543122677053_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(92);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v58 = ((l.v58 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v58 as i64) <= (l.v59 as i64)) { 88 } else { 92 });
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(if ((l.v55 as i64) != (l.v58 as i64)) { 94 } else { 102 });
        }
        94 => {
            l.v61 = (l.v56.wrapping_add((l.v58 as i64)));
            l.v62 = 0_i64;
            return Some(95);
        }
        95 => {
            return Some(if ((l.v61.wrapping_add(l.v62)) != 61_i64) { 96 } else { 100 });
        }
        96 => {
            return Some(if (((l.v53 as i64).wrapping_sub((l.v54.wrapping_sub((l.v58 as i64))))) == 0_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(103);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(95);
        }
        100 => {
            l.j = ((l.v58 as i64).wrapping_add(l.v62));
            return Some(121);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(if (((l.v22 as i64) & -9223372036854775808_i64) == 0_i64) { 104 } else { 109 });
        }
        104 => {
            l.v34 = l.v51;
            l.v35 = malloc(&[0_i64]);
            return Some(if (l.v35 != 0_i64) { 105 } else { 107 });
        }
        105 => {
            l.v13 = l.v35;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v36 = 1_i64;
            l.v37 = (l.v22 as i64);
            l.v22 = (0_i64 as u64);
            return Some(149);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(146);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(111);
        }
        111 => {
            return Some(if ((l.v22 as i64) == l.v54) { 112 } else { 114 });
        }
        112 => {
            return Some(103);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.j = 0_i64;
            return Some(115);
        }
        115 => {
            return Some(if ((l.v56.wrapping_add(l.j)) != 61_i64) { 116 } else { 120 });
        }
        116 => {
            return Some(if (((l.v53 as i64).wrapping_sub(l.v54)) == 0_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(103);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(115);
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part3(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_178a98d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v63 = ((l.v54.wrapping_add((l.j.wrapping_add(1_i64)))) as u64);
            l.v37 = (l.v54.wrapping_add(l.j));
            return Some(if ((l.v37 >= (l.v22 as i64)) || ((l.v51.wrapping_add(l.v37)) != 61_i64)) { 122 } else { 127 });
        }
        122 => {
            l.v54 = (l.v63 as i64);
            return Some(if ((l.v22 as i64) < (l.v63 as i64)) { 123 } else { 125 });
        }
        123 => {
            return Some(103);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(73);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(129);
        }
        128 => {
            return Some(73);
        }
        129 => {
            l.v22 = ((l.v22 as i64).wrapping_sub((l.v63 as i64)) as u64);
            l.v64 = (l.v51.wrapping_add((l.v63 as i64)));
            return Some(if (l.v37 < 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(110);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(if (l.v37 != 0_i64) { 133 } else { 137 });
        }
        133 => {
            l.v138 = l.v64;
            l.v65 = l.v51;
            l.v66 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v66 == 0_i64) { 134 } else { 136 });
        }
        134 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(400);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v13 = l.v66;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v64 = l.v138;
            return Some(138);
        }
        137 => {
            l.v13 = 1_i64;
            return Some(138);
        }
        138 => {
            return Some(if (((l.v22 as i64) & -9223372036854775808_i64) != 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(110);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(if ((l.v22 as i64) != 0_i64) { 142 } else { 148 });
        }
        142 => {
            l.v40 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v40 != 0_i64) { 143 } else { 145 });
        }
        143 => {
            l.v36 = l.v40;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(149);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v5 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            return Some(289);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v36 = 1_i64;
            return Some(149);
        }
        149 => {
            return Some(if (l.v127 == (l.v132 as i64)) { 150 } else { 151 });
        }
        150 => {
            let _ = sub_178a98d(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v134 = ((l.v132 as i64).wrapping_add(1_i64));
            return Some(151);
        }
        151 => {
            l.v38 = (48_i64.wrapping_mul(l.v127));
            l.v39 = l.v134;
            let _ = ((l.v134.wrapping_add(l.v38)), l.v37);
            let _ = ((l.v39.wrapping_add((l.v38.wrapping_add(8_i64)))), l.v13);
            let _ = ((l.v39.wrapping_add((l.v38.wrapping_add(16_i64)))), l.v37);
            let _ = ((l.v39.wrapping_add((l.v38.wrapping_add(24_i64)))), (l.v22 as i64));
            let _ = ((l.v39.wrapping_add((l.v38.wrapping_add(32_i64)))), l.v36);
            let _ = ((l.v39.wrapping_add((l.v38.wrapping_add(40_i64)))), (l.v22 as i64));
            l.v133 = 0_i64;
            l.v4 = ((l.v122 as i64) as u64);
            l.v13 = l.v125;
            l.v29 = l.v141;
            l.v31 = ((l.v140 as i64) as u64);
            l.v32 = (l.v141 as i8);
            return Some(if (l.v125 == 0_i64) { 152 } else { 202 });
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v33 = 0_i64;
            return Some(154);
        }
        154 => {
            return Some(if true { 155 } else { 201 });
        }
        155 => {
            l.v67 = (((l.v4 as i64).wrapping_sub(l.v33)) as u64);
            return Some(if (((l.v4 as i64).wrapping_sub(l.v33)) >= 16_i64) { 156 } else { 183 });
        }
        156 => {
            l.v69 = ((((l.v33.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v33)) as u64);
            return Some(if ((l.v69 as i64) == 0_i64) { 157 } else { 159 });
        }
        157 => {
            l.v70 = (((l.v67 as i64).wrapping_sub(16_i64)) as u64);
            l.v69 = (0_i64 as u64);
            return Some(169);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.k = 0_i64;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part4(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(if (l.k != (l.v69 as i64)) { 161 } else { 166 });
        }
        161 => {
            return Some(if ((l.v33.wrapping_add(l.k)) == 38_i64) { 163 } else { 165 });
        }
        162 => {
            l.k = (l.k as i64).wrapping_add(1_i64) as i64;
            return Some(160);
        }
        163 => {
            return Some(194);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(160);
        }
        166 => {
            l.v70 = (((l.v67 as i64).wrapping_sub(16_i64)) as u64);
            return Some(167);
        }
        167 => {
            return Some(if ((l.v69 as i64) <= (l.v70 as i64)) { 168 } else { 173 });
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(if (((((l.v33.wrapping_add(((l.v69 as i64).wrapping_add(8_i64)))) ^ 2748926567846913574_i64) | (72340172838076672_i64.wrapping_sub(((l.v33.wrapping_add(((l.v69 as i64).wrapping_add(8_i64)))) ^ 2748926567846913574_i64)))) & (((l.v33.wrapping_add((l.v69 as i64))) | (72340172838076672_i64.wrapping_sub(((l.v33.wrapping_add((l.v69 as i64))) ^ 2748926567846913574_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(173);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v69 = ((l.v69 as i64).wrapping_add(16_i64) as u64);
            return Some(167);
        }
        173 => {
            return Some(if ((l.v67 as i64) == (l.v69 as i64)) { 174 } else { 176 });
        }
        174 => {
            return Some(9);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v71 = 0_i64;
            return Some(177);
        }
        177 => {
            return Some(if ((l.v33.wrapping_add(((l.v69 as i64).wrapping_add(l.v71)))) != 38_i64) { 178 } else { 182 });
        }
        178 => {
            return Some(if (((l.v4 as i64).wrapping_sub(((l.v69 as i64).wrapping_sub(l.v33)))) == 0_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(9);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(177);
        }
        182 => {
            l.k = ((l.v69 as i64).wrapping_add(l.v71));
            return Some(193);
        }
        183 => {
            return Some(if ((l.v4 as i64) == l.v33) { 184 } else { 186 });
        }
        184 => {
            return Some(9);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.k = 0_i64;
            return Some(187);
        }
        187 => {
            return Some(if ((l.v33.wrapping_add(l.k)) != 38_i64) { 188 } else { 192 });
        }
        188 => {
            return Some(if ((l.v67 as i64) == 0_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(9);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(187);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v72 = ((l.v33.wrapping_add((l.k.wrapping_add(1_i64)))) as u64);
            return Some(if (((l.k.wrapping_add(l.v33)) >= (l.v4 as i64)) || ((l.v33.wrapping_add(l.k)) != 38_i64)) { 195 } else { 199 });
        }
        195 => {
            l.v33 = (l.v33 as i64).wrapping_add((l.k.wrapping_add(1_i64)));
            return Some(if ((l.v72 as i64) <= (l.v4 as i64)) { 196 } else { 198 });
        }
        196 => {
            return Some(154);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(9);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part5(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(154);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(5);
        }
        203 => {
            l.v48 = (((l.v44 as i64).wrapping_sub(16_i64)) as u64);
            l.v47 = (0_i64 as u64);
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(if (((((l.v130.wrapping_add(((l.v43 as i64).wrapping_add((l.v47 as i64))))) ^ 2748926567846913574_i64) | (72340172838076672_i64.wrapping_sub(((l.v130.wrapping_add(((l.v43 as i64).wrapping_add((l.v47 as i64))))) ^ 2748926567846913574_i64)))) & (((l.v130.wrapping_add((((l.v43 as i64).wrapping_sub(8_i64)).wrapping_add((l.v47 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v130.wrapping_add((((l.v43 as i64).wrapping_sub(8_i64)).wrapping_add((l.v47 as i64))))) ^ 2748926567846913574_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(209);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v47 = ((l.v47 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v47 as i64) <= (l.v48 as i64)) { 204 } else { 209 });
        }
        209 => {
            return Some(59);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v13 = (l.v3.wrapping_add(1_i64));
            l.v14 = (0_i64 as u64);
            l.v135 = 0_i64;
            l.ptr = 0_i64;
            l.v137 = 0_i64;
            l.v15 = (((l.v4 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v15 as i64) == 0_i64) { 212 } else { 214 });
        }
        212 => {
            l.v19 = 0_i64;
            return Some(296);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v16 = ((l.v15 as i64) as u64);
            l.v17 = (((l.v15 as i64).wrapping_add(l.v13)) as u64);
            l.v18 = 0_i64;
            l.v19 = 0_i64;
            l.v20 = (0_i64 as i8);
            l.v21 = (0_i64 as i8);
            l.v22 = (0_i64 as u64);
            l.v23 = (l.v3.wrapping_add(1_i64));
            l.v24 = (0_i64 as u64);
            return Some(215);
        }
        215 => {
            l.v25 = (0_i64 as u64);
            l.v26 = (0_i64 as i32);
            return Some(if (((l.v20 as i64) & 1_i64) != 0_i64) { 216 } else { 227 });
        }
        216 => {
            l.v20 = (1_i64 as i8);
            return Some(if (((l.v21 as i64) & 1_i64) != 0_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(223);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(if ((l.v26 as i64) == 34_i64) { 220 } else { 221 });
        }
        220 => {
            l.v21 = (0_i64 as i8);
            l.v20 = (0_i64 as i8);
            return Some(226);
        }
        221 => {
            return Some(if ((l.v26 as i64) != 92_i64) { 222 } else { 225 });
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v21 = (0_i64 as i8);
            return Some(215);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v21 = (1_i64 as i8);
            l.v20 = (1_i64 as i8);
            return Some(226);
        }
        226 => {
            return Some(282);
        }
        227 => {
            l.v20 = (0_i64 as i8);
            return Some(match (l.v26 as i64) {
                0_i64 => 229, /* unrecovered variant at 0x1317d80 */
                _ => 267, /* unrecovered default arm at 0x1317d80 */
            });
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v14 = ((((((l.v14 as i64) >> 32) << 32) | ((((l.v14 as i64).wrapping_add(1_i64)) as u32) as i64))) as u64);
            l.v20 = (0_i64 as i8);
            return Some(281);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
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
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part6(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16f4262 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(248);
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
            return Some(253);
        }
        253 => {
            return Some(254);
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
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(281);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v14 = ((((((l.v14 as i64) >> 32) << 32) | ((((l.v14 as i64).wrapping_sub(1_i64)) as u32) as i64))) as u64);
            l.v20 = (0_i64 as i8);
            return Some(281);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(if ((l.v26 as i64) == 34_i64) { 268 } else { 269 });
        }
        268 => {
            l.v20 = (1_i64 as i8);
            return Some(279);
        }
        269 => {
            return Some(if ((l.v26 as i64) == 44_i64) { 270 } else { 278 });
        }
        270 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 271 } else { 272 });
        }
        271 => {
            l.v20 = (0_i64 as i8);
            return Some(277);
        }
        272 => {
            return Some(if (((l.v25 as i64) > (l.v16 as i64)) || (({ let _ = ({ l.v27 = (((l.v25 as i64).wrapping_sub((l.v22 as i64))) as u64); (l.v27 as i64) }); ((l.v25 as i64) < (l.v22 as i64)) }) || (((l.v22 as i64) != (l.v16 as i64)) && ((((l.v22 as i64) != 0_i64) && ((l.v23.wrapping_add((l.v22 as i64))) <= -65_i64)) || (((l.v25 as i64) != (l.v16 as i64)) && ((l.v23.wrapping_add((l.v25 as i64))) <= -65_i64)))))) { 273 } else { 274 });
        }
        273 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(274);
        }
        274 => {
            return Some(if (l.v19 == l.v135) { 275 } else { 276 });
        }
        275 => {
            l.v121 = ((l.v16 as i64) as u64);
            l.v124 = l.v23;
            l.v129 = (((l.v25 as i64).wrapping_sub((l.v22 as i64))) as u64);
            let _ = sub_16f4262(&[0_i64]);
            l.v27 = ((l.v129 as i64) as u64);
            l.v23 = l.v124;
            l.v16 = ((l.v121 as i64) as u64);
            l.v18 = l.ptr;
            return Some(276);
        }
        276 => {
            l.v28 = (16_i64.wrapping_mul(l.v19));
            let _ = ((l.v18.wrapping_add(l.v28)), (l.v23.wrapping_add((l.v22 as i64))));
            let _ = ((l.v18.wrapping_add((l.v28.wrapping_add(8_i64)))), (l.v27 as i64));
            l.v137 = 0_i64;
            l.v20 = (0_i64 as i8);
            l.v22 = ((l.v24 as i64) as u64);
            l.v14 = ((((((l.v14 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(277);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(281);
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part7(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16f4262 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(if (l.v13 != (l.v17 as i64)) { 215 } else { 283 });
        }
        283 => {
            return Some(if ((l.v22 as i64) != 0_i64) { 284 } else { 294 });
        }
        284 => {
            l.v15 = ((l.v16 as i64) as u64);
            l.v13 = l.v23;
            return Some(if ((l.v22 as i64) < (l.v16 as i64)) { 285 } else { 290 });
        }
        285 => {
            return Some(if ((l.v23.wrapping_add((l.v22 as i64))) >= -64_i64) { 286 } else { 288 });
        }
        286 => {
            l.v14 = ((l.v22 as i64) as u64);
            return Some(296);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(290);
        }
        290 => {
            l.v14 = ((l.v16 as i64) as u64);
            return Some(if ((l.v22 as i64) != (l.v16 as i64)) { 291 } else { 293 });
        }
        291 => {
            return Some(289);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(295);
        }
        294 => {
            l.v14 = (0_i64 as u64);
            l.v13 = l.v23;
            l.v15 = ((l.v16 as i64) as u64);
            return Some(295);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v73 = (((l.v15 as i64).wrapping_sub((l.v14 as i64))) as u64);
            l.v74 = (((l.v14 as i64).wrapping_add(l.v13)) as u64);
            l.v75 = l.v135;
            return Some(if (l.v19 == l.v135) { 297 } else { 298 });
        }
        297 => {
            l.v76 = ((l.v73 as i64) as u64);
            let _ = sub_16f4262(&[0_i64]);
            l.v73 = ((l.v76 as i64) as u64);
            l.v75 = l.v135;
            return Some(298);
        }
        298 => {
            l.v77 = l.ptr;
            l.v78 = (16_i64.wrapping_mul(l.v19));
            let _ = ((l.ptr.wrapping_add(l.v78)), (l.v74 as i64));
            let _ = ((l.v77.wrapping_add((l.v78.wrapping_add(8_i64)))), (l.v73 as i64));
            l.v137 = (l.v19.wrapping_add(1_i64));
            return Some(if (l.v19 == -1_i64) { 299 } else { 304 });
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(if (l.v75 != 0_i64) { 301 } else { 302 });
        }
        301 => {
            let _ = free(&[0_i64]);
            return Some(302);
        }
        302 => {
            return Some(9);
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v81 = (l.v77.wrapping_add(((16_i64.wrapping_mul(l.v19)).wrapping_add(16_i64))));
            l.v82 = l.v77;
            l.v123 = l.v75;
            l.v126 = l.v77;
            return Some(305);
        }
        305 => {
            return Some(if (2_i64 != 0_i64) { 306 } else { 415 });
        }
        306 => {
            l.v85 = (l.v82.wrapping_add(1_i64));
            return Some(if (l.v85 == 0_i64) { 307 } else { 309 });
        }
        307 => {
            return Some(410);
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v86 = l.v82;
            l.v87 = (0_i64 as i8);
            l.v88 = l.v82;
            l.v89 = 0_i64;
            return Some(310);
        }
        310 => {
            return Some(if (2_i64 != 0_i64) { 311 } else { 336 });
        }
        311 => {
            l.v90 = l.v88;
            l.v91 = (l.v88 as i32);
            return Some(if (((l.v91 as i64) & 128_i64) != 0_i64) { 312 } else { 334 });
        }
        312 => {
            l.v92 = (((l.v91 as i64) & 31_i64) as i32);
            l.v93 = (((l.v88.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v91 as i64) <= 223_i64) { 313 } else { 317 });
        }
        313 => {
            l.v88 = (l.v88 as i64).wrapping_add(2_i64);
            l.v91 = (((l.v93 as i64) | ((l.v92 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(if ((l.v91 as i64) != 34_i64) { 314 } else { 316 });
        }
        314 => {
            return Some(340);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(327);
        }
        317 => {
            l.v94 = ((((l.v93 as i64).wrapping_shl((6_i64 as u32))) | ((l.v88.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v91 as i64) < 240_i64) { 318 } else { 323 });
        }
        318 => {
            l.v88 = (l.v88 as i64).wrapping_add(3_i64);
            l.v91 = ((((l.v92 as i64).wrapping_shl((12_i64 as u32))) | (l.v94 as i64)) as i32);
            return Some(if ((l.v91 as i64) == 34_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(328);
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part8(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1178c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(340);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v88 = (l.v88 as i64).wrapping_add(4_i64);
            l.v91 = (((((l.v91 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v94 as i64).wrapping_shl((6_i64 as u32))) | ((l.v90.wrapping_add(3_i64)) & 63_i64))) as i32);
            return Some(if ((l.v91 as i64) != 34_i64) { 324 } else { 326 });
        }
        324 => {
            return Some(340);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(327);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v87 = (((l.v87 as i64) ^ 1_i64) as i8);
            return Some(329);
        }
        329 => {
            l.v89 = (l.v88.wrapping_add((l.v89.wrapping_sub(l.v90))));
            return Some(if (l.v88 == (l.v82.wrapping_add(l.v85))) { 330 } else { 332 });
        }
        330 => {
            return Some(410);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(310);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(336);
        }
        335 => {
            return Some(310);
        }
        336 => {
            l.v88 = (l.v88 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v91 as i64) == 34_i64) { 337 } else { 339 });
        }
        337 => {
            return Some(328);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(if ((l.v91 as i64) != 58_i64) { 341 } else { 343 });
        }
        341 => {
            return Some(329);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v95 = ((if (((l.v87 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v87 = (1_i64 as i8);
            return Some(if (!((l.v95 as i64) != 0_i64)) { 344 } else { 346 });
        }
        344 => {
            return Some(329);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(if (l.v89 != 0_i64) { 347 } else { 357 });
        }
        347 => {
            return Some(if (l.v89 >= l.v85) { 348 } else { 352 });
        }
        348 => {
            return Some(if (l.v89 != l.v85) { 349 } else { 351 });
        }
        349 => {
            return Some(354);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(356);
        }
        352 => {
            return Some(if ((l.v89.wrapping_add(l.v86)) < -64_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(354);
        }
        354 => {
            let _ = sub_1726a0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(355);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v96 = sub_a05910(&[0_i64, 0_i64]);
            l.v98 = sub_1178c60(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v51 < 0_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(110);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part9(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v131 = l.v51;
            return Some(if (l.v51 != 0_i64) { 361 } else { 366 });
        }
        361 => {
            l.v100 = l.v98;
            l.v134 = l.v81;
            l.v101 = (l.v51 as u64);
            l.v102 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v102 != 0_i64) { 362 } else { 364 });
        }
        362 => {
            l.v128 = l.v102;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v81 = l.v134;
            return Some(367);
        }
        363 => {
            return Some(364);
        }
        364 => {
            l.v99 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            return Some(365);
        }
        365 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(366);
        }
        366 => {
            l.v128 = 1_i64;
            return Some(367);
        }
        367 => {
            l.v89 = (l.v89 as i64).wrapping_add(1_i64) as i64;
            l.v77 = l.v126;
            return Some(if (l.v89 != 0_i64) { 368 } else { 378 });
        }
        368 => {
            return Some(if (l.v85 <= l.v89) { 369 } else { 373 });
        }
        369 => {
            return Some(if (l.v85 != l.v89) { 370 } else { 372 });
        }
        370 => {
            return Some(365);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(377);
        }
        373 => {
            return Some(if ((l.v89.wrapping_add(l.v86)) <= -65_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(365);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v103 = sub_a05910(&[(0_i64.wrapping_add(l.v89)), (0_i64.wrapping_sub(l.v89))]);
            l.v75 = l.v123;
            return Some(if (l.v51 != 0_i64) { 379 } else { 403 });
        }
        379 => {
            return Some(if (l.v103 == 34_i64) { 380 } else { 388 });
        }
        380 => {
            return Some(if (l.v51 == 1_i64) { 381 } else { 382 });
        }
        381 => {
            l.v111 = -1_i64;
            l.v54 = 0_i64;
            return Some(385);
        }
        382 => {
            l.v54 = (l.v103.wrapping_add(1_i64));
            l.v111 = (l.v51.wrapping_sub(2_i64));
            l.v52 = (0_i64 as u64);
            return Some(if ((l.v103.wrapping_add((l.v51.wrapping_sub(1_i64)))) != 34_i64) { 383 } else { 384 });
        }
        383 => {
            l.v54 = 0_i64;
            return Some(384);
        }
        384 => {
            return Some(385);
        }
        385 => {
            return Some(if (l.v54 != 0_i64) { 386 } else { 387 });
        }
        386 => {
            l.v103 = l.v54;
            l.v51 = l.v111;
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(if (l.v51 < 0_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(110);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(if (l.v51 != 0_i64) { 392 } else { 402 });
        }
        392 => {
            l.v112 = l.v103;
            l.v30 = (l.v51 as u64);
            l.v113 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v113 != 0_i64) { 393 } else { 399 });
        }
        393 => {
            l.v114 = l.v113;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v115 = l.v131;
            return Some(if (l.v131 != 0_i64) { 394 } else { 396 });
        }
        394 => {
            l.v75 = l.v123;
            return Some(405);
        }
        395 => {
            return Some(396);
        }
        396 => {
            let _ = free(&[0_i64]);
            l.v75 = l.v123;
            return Some(397);
        }
        397 => {
            l.v77 = l.v126;
            return Some(410);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=400..416
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1317d80_part10(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_13189b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_178a98d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = sub_13189b0(&[0_i64, 0_i64]);
            return None;
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v115 = l.v131;
            return Some(if (l.v131 != 0_i64) { 404 } else { 409 });
        }
        404 => {
            l.v114 = (0_i64.wrapping_add(1_i64));
            l.v30 = (0_i64 as u64);
            return Some(405);
        }
        405 => {
            l.v116 = l.v133;
            return Some(if (l.v133 == (l.v132 as i64)) { 406 } else { 407 });
        }
        406 => {
            l.v117 = l.v81;
            l.v118 = l.v115;
            let _ = sub_178a98d(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v115 = l.v118;
            l.v81 = l.v117;
            l.v75 = l.v123;
            return Some(407);
        }
        407 => {
            l.v83 = ((l.v132 as i64).wrapping_add(1_i64));
            l.v84 = (48_i64.wrapping_mul(l.v116));
            let _ = ((((l.v132 as i64).wrapping_add(1_i64)).wrapping_add(l.v84)), l.v115);
            let _ = ((l.v83.wrapping_add((l.v84.wrapping_add(8_i64)))), l.v128);
            let _ = ((l.v83.wrapping_add((l.v84.wrapping_add(16_i64)))), l.v115);
            let _ = ((l.v83.wrapping_add((l.v84.wrapping_add(24_i64)))), (l.v30 as i64));
            let _ = ((l.v83.wrapping_add((l.v84.wrapping_add(32_i64)))), l.v114);
            let _ = ((l.v83.wrapping_add((l.v84.wrapping_add(40_i64)))), (l.v30 as i64));
            l.v133 = (l.v116.wrapping_add(1_i64));
            return Some(397);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v82 = (l.v82 as i64).wrapping_add(2_i64);
            return Some(if (l.v82 == l.v81) { 411 } else { 413 });
        }
        411 => {
            return Some(300);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(305);
        }
        414 => {
            return Some(305);
        }
        415 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1317d80 | size=3111B | source=crates/kr-ui/src/widgets.rs:222
// attributed_module=kr_ui::widgets | attr_crate=kr-ui | attr_source=crates/kr-ui/src/widgets.rs:222 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1317d80(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = Locals1317D80 {
        a1,
        a2,
        a3,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        v10: 0.0_f64,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0.0_f64,
        v105: 0.0_f64,
        v106: 0.0_f64,
        v107: 0.0_f64,
        v108: 0.0_f64,
        v109: 0.0_f64,
        v11: 0.0_f64,
        v110: 0.0_f64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0.0_f64,
        v120: 0_i64,
        v121: 0_u64,
        v122: 0_u64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_u64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i128,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_u64,
        v140: 0_u64,
        v141: 0_i64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i8,
        v21: 0_i8,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i32,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_i8,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_u64,
        v43: 0_u64,
        v44: 0_u64,
        v45: 0_u64,
        v47: 0_u64,
        v48: 0_u64,
        v49: 0_u64,
        v5: 0.0_f64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_i64,
        v58: 0_u64,
        v59: 0_u64,
        v6: 0.0_f64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_u64,
        v69: 0_u64,
        v7: 0.0_f64,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_u64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_i64,
        v8: 0.0_f64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i8,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: 0_i32,
        v92: 0_i32,
        v93: 0_i32,
        v94: 0_i32,
        v95: false,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0.0_f64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1317d80_part0(&mut l, _pc),
            1 => sub_1317d80_part1(&mut l, _pc),
            2 => sub_1317d80_part2(&mut l, _pc),
            3 => sub_1317d80_part3(&mut l, _pc),
            4 => sub_1317d80_part4(&mut l, _pc),
            5 => sub_1317d80_part5(&mut l, _pc),
            6 => sub_1317d80_part6(&mut l, _pc),
            7 => sub_1317d80_part7(&mut l, _pc),
            8 => sub_1317d80_part8(&mut l, _pc),
            9 => sub_1317d80_part9(&mut l, _pc),
            10 => sub_1317d80_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1320d00 | source=crates/kr-ui/src/widgets.rs:994 | blocks=126 | chunks=4
#[allow(dead_code)]
struct Locals1320D00 {
    a1: u64,
    a2: i64,
    a3: i64,
    a4: i64,
    result: u64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: bool,
    v17: u64,
    v18: i64,
    v19: i64,
    v20: i32,
    v21: i64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i128,
    v35: i128,
    v36: i64,
    v37: i64,
    v38: u64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i128,
    v43: i128,
    v44: i64,
    v45: u64,
    v46: u64,
    v47: i64,
    v50: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i32,
    v57: i32,
    v58: i32,
    v59: i8,
    v6: i64,
    v60: i64,
    v61: i128,
    v62: i64,
    v64: i64,
    v65: i128,
    v66: i64,
    v67: i32,
    v68: i32,
    v69: i32,
    v7: i64,
    v70: i8,
    v71: i32,
    v72: i8,
    v73: i16,
    v8: i8,
    v9: i64,
    _ret: u64,
}

// split-helper 1/4 | addr=0x1320d00 | source=crates/kr-ui/src/widgets.rs:994 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1320d00_part0(l: &mut Locals1320D00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v4 = ((l.a1 as i64).wrapping_add(40_i64));
            l.result = (4294967295_i64 as u64);
            return Some(if (l.v4 == 4294967295_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.result = ((l.v4 & 16777215_i64) as u64);
            return Some(if ((l.a2.wrapping_add(386_i64)) <= (l.result as i64)) { 4 } else { 6 });
        }
        4 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v6 = (l.a2.wrapping_add(385_i64));
            l.result = ((l.result as i64).wrapping_mul(2184_i64) as u64);
            return Some(if ((l.v6.wrapping_add(((l.result as i64).wrapping_add(2170_i64)))) != 1_i64) { 7 } else { 9 });
        }
        7 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v7 = ((l.result as i64).wrapping_add(l.v6));
            l.v8 = ((l.v7.wrapping_add(2175_i64)) as i8);
            l.result = (((((l.v4 as u64) >> 24) as u8) as i64) as u64);
            return Some(if ((l.v8 as i64) != ((((((l.a1 as i64).wrapping_add(40_i64)) as u64) >> 8) as u8) as i64)) { 10 } else { 12 });
        }
        10 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v9 = (l.v7.wrapping_add(2104_i64));
            return Some(if (l.v9 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.result = (l.a2 as u64);
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.v61 as i64)]), 0_i64])]) != 65535_i64) { 16 } else { 18 });
        }
        16 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v10 = ((l.a1 as i64).wrapping_add(24_i64));
            l.v11 = ((l.a1 as i64).wrapping_add(32_i64));
            return Some(if (l.v10 > l.v11) { 19 } else { 20 });
        }
        19 => {
            l.v60 = ((l.a1 as i64).wrapping_add(24_i64));
            let _ = ((l.v53.wrapping_add(0_i64)), l.v11);
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), l.v60);
            let _ = (((l.v61 as i64).wrapping_add(1_i64)), 0_i64);
            l.v62 = l.v53;
            let _ = (0_i64, 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(20);
        }
        20 => {
            l.v12 = (l.v9.wrapping_add(2_i64));
            l.v13 = (l.v12.wrapping_add((((l.a1 as i64).wrapping_add(16_i64)).wrapping_mul(((4_i64.wrapping_mul((if (l.v12 >= 20_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(1_i64))))));
            l.v14 = ((l.a1 as i64).wrapping_add(32_i64));
            return Some(if (l.v13 < l.v11) { 21 } else { 22 });
        }
        21 => {
            l.v14 = (l.v12.wrapping_add((((l.a1 as i64).wrapping_add(16_i64)).wrapping_mul(((4_i64.wrapping_mul((if (l.v12 >= 20_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(1_i64))))));
            return Some(22);
        }
        22 => {
            return Some(if (l.v13 < l.v10) { 23 } else { 24 });
        }
        23 => {
            l.v14 = ((l.a1 as i64).wrapping_add(24_i64));
            return Some(24);
        }
        24 => {
            return Some(if (l.v14 == l.v12) { 25 } else { 69 });
        }
        25 => {
            l.v15 = (l.v9.wrapping_add(1_i64));
            l.v16 = ((if (l.v9 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (l.v9, 0_i64);
            return Some(if (!((l.v16 as i64) != 0_i64)) { 26 } else { 67 });
        }
        26 => {
            l.v17 = ((l.a2.wrapping_add(728_i64)) as u64);
            return Some(if ((l.v17 as i64) != 0_i64) { 27 } else { 66 });
        }
        27 => {
            l.v18 = (l.a2.wrapping_add(727_i64));
            return Some(if ((l.v17 as i64) >= 4_i64) { 28 } else { 46 });
        }
        28 => {
            l.v25 = (l.v18.wrapping_add(96_i64));
            l.v19 = 0_i64;
            return Some(29);
        }
        29 => {
            return Some(if ((l.v25.wrapping_sub(64_i64)) == l.v15) { 30 } else { 32 });
        }
        30 => {
            l.v26 = (l.v25.wrapping_sub(96_i64));
            return Some(54);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if ((l.v25.wrapping_sub(16_i64)) == l.v15) { 33 } else { 35 });
        }
        33 => {
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as i64;
            l.v26 = (l.v18.wrapping_add((48_i64.wrapping_mul(l.v19))));
            return Some(54);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.v25.wrapping_add(32_i64)) == l.v15) { 36 } else { 38 });
        }
        36 => {
            l.v26 = (l.v18.wrapping_add((48_i64.wrapping_mul((l.v19.wrapping_add(2_i64))))));
            l.v19 = (l.v19 as i64).wrapping_add(2_i64);
            return Some(54);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if ((l.v25.wrapping_add(80_i64)) == l.v15) { 39 } else { 41 });
        }
        39 => {
            l.v26 = (l.v18.wrapping_add((48_i64.wrapping_mul((l.v19.wrapping_add(3_i64))))));
            l.v19 = (l.v19 as i64).wrapping_add(3_i64);
            return Some(54);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x1320d00 | source=crates/kr-ui/src/widgets.rs:994 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1320d00_part1(l: &mut Locals1320D00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v19 = (l.v19 as i64).wrapping_add(4_i64);
            l.v25 = (l.v25 as i64).wrapping_add(192_i64);
            return Some(if (((l.v17 as i64) & 288230376151711740_i64) != l.v19) { 29 } else { 42 });
        }
        42 => {
            return Some(if (((l.v17 as i64) & 3_i64) == 0_i64) { 43 } else { 45 });
        }
        43 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(47);
        }
        46 => {
            l.v19 = 0_i64;
            return Some(47);
        }
        47 => {
            l.v26 = (l.v18.wrapping_add((48_i64.wrapping_mul(l.v19))));
            l.v27 = 0_i64;
            return Some(48);
        }
        48 => {
            return Some(if ((l.v26.wrapping_add(32_i64)) != l.v15) { 49 } else { 53 });
        }
        49 => {
            l.v27 = (l.v27 as i64).wrapping_sub(1_i64) as i64;
            l.v26 = (l.v26 as i64).wrapping_add(48_i64);
            return Some(if ((((l.a2.wrapping_add(728_i64)) & 3_i64).wrapping_neg()) == l.v27) { 50 } else { 52 });
        }
        50 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(48);
        }
        53 => {
            l.v19 = (l.v19 as i64).wrapping_sub(l.v27);
            return Some(54);
        }
        54 => {
            l.v30 = (l.v26.wrapping_add(16_i64));
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_1307e60(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v26.wrapping_add(16_i64))]); 0_i64 })]);
            l.result = (l.a2 as u64);
            return Some(56);
        }
        56 => {
            return Some(if ((l.v19.wrapping_add(1_i64)) < (l.v17 as i64)) { 57 } else { 65 });
        }
        57 => {
            l.v31 = (((l.v17 as i64).wrapping_add((!l.v19))) as u64);
            l.v32 = ((48_i64.wrapping_mul(l.v19)).wrapping_add((l.v18.wrapping_add(80_i64))));
            return Some(58);
        }
        58 => {
            return Some(if ((l.v32.wrapping_add(0_i64)) == l.v15) { 59 } else { 62 });
        }
        59 => {
            l.v36 = ((l.v32.wrapping_add(-1_i64)).wrapping_add(0_i64));
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = sub_1307e60(&[((0_i64.wrapping_add(-1_i64)).wrapping_add(0_i64))]);
            l.result = (l.a2 as u64);
            return Some(61);
        }
        61 => {
            return Some(63);
        }
        62 => {
            l.v33 = (48_i64.wrapping_mul(l.v19));
            l.v34 = (_mm_loadu_si128(&[(l.v32.wrapping_sub(2_i64))]) as i128);
            l.v35 = ((l.v32.wrapping_add(-1_i64)) as i128);
            let _ = ((l.v18.wrapping_add((l.v33.wrapping_add(32_i64)))), l.v32);
            let _ = ((l.v18.wrapping_add((l.v33.wrapping_add(16_i64)))), (l.v35 as i64));
            let _ = ((l.v18.wrapping_add(l.v33)), (l.v34 as i64));
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as i64;
            return Some(63);
        }
        63 => {
            l.v32 = (l.v32 as i64).wrapping_add(3_i64);
            l.v31 = (l.v31 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v31 as i64) != 0_i64) { 58 } else { 64 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = (((l.result as i64).wrapping_add(5824_i64)), l.v19);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(if (((l.v14 != l.v10) && (l.v14 != l.v11)) || (({ let _ = ({ l.v20 = (l.v9 as i32); (l.v20 as i64) }); ({ let _ = ({ l.v21 = (l.v9.wrapping_add(1_i64)); (l.v21 as i64) }); ({ let _ = ({ let _ = l.v9; 0_i64 }); ((l.v20 as i64) != 1_i64) }) }) }) || (({ l.v22 = ((l.a2.wrapping_add(728_i64)) as u64); (l.v22 as i64) }) == 0_i64))) { 70 } else { 76 });
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(if ((l.v7.wrapping_add(2170_i64)) != 1_i64) { 72 } else { 74 });
        }
        72 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(116);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v23 = (l.a2.wrapping_add(727_i64));
            return Some(if ((l.v22 as i64) >= 4_i64) { 77 } else { 95 });
        }
        77 => {
            l.result = ((l.v23.wrapping_add(96_i64)) as u64);
            l.v24 = 0_i64;
            return Some(78);
        }
        78 => {
            return Some(if (((l.result as i64).wrapping_sub(64_i64)) == l.v21) { 79 } else { 81 });
        }
        79 => {
            l.v45 = ((l.a2.wrapping_add(728_i64)) as u64);
            l.v47 = (l.a2.wrapping_add(727_i64));
            l.result = ((l.result as i64).wrapping_sub(96_i64) as u64);
            return Some(103);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x1320d00 | source=crates/kr-ui/src/widgets.rs:994 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1320d00_part2(l: &mut Locals1320D00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11ac550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1307e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if (((l.result as i64).wrapping_sub(16_i64)) == l.v21) { 82 } else { 84 });
        }
        82 => {
            l.v45 = ((l.a2.wrapping_add(728_i64)) as u64);
            l.v24 = (l.v24 as i64).wrapping_add(1_i64) as i64;
            l.v47 = (l.a2.wrapping_add(727_i64));
            l.result = ((l.v23.wrapping_add((48_i64.wrapping_mul(l.v24)))) as u64);
            return Some(103);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if (((l.result as i64).wrapping_add(32_i64)) == l.v21) { 85 } else { 87 });
        }
        85 => {
            l.v45 = ((l.a2.wrapping_add(728_i64)) as u64);
            l.v47 = (l.a2.wrapping_add(727_i64));
            l.result = ((l.v23.wrapping_add((48_i64.wrapping_mul((l.v24.wrapping_add(2_i64)))))) as u64);
            l.v24 = (l.v24 as i64).wrapping_add(2_i64);
            return Some(103);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (((l.result as i64).wrapping_add(80_i64)) == l.v21) { 88 } else { 90 });
        }
        88 => {
            l.v45 = ((l.a2.wrapping_add(728_i64)) as u64);
            l.v47 = (l.a2.wrapping_add(727_i64));
            l.result = ((l.v23.wrapping_add((48_i64.wrapping_mul((l.v24.wrapping_add(3_i64)))))) as u64);
            l.v24 = (l.v24 as i64).wrapping_add(3_i64);
            return Some(103);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v24 = (l.v24 as i64).wrapping_add(4_i64);
            l.result = ((l.result as i64).wrapping_add(192_i64) as u64);
            return Some(if (((l.v22 as i64) & 288230376151711740_i64) != l.v24) { 78 } else { 91 });
        }
        91 => {
            return Some(if (((l.v22 as i64) & 3_i64) == 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(71);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(96);
        }
        95 => {
            l.v24 = 0_i64;
            return Some(96);
        }
        96 => {
            l.result = ((l.v23.wrapping_add((48_i64.wrapping_mul(l.v24)))) as u64);
            l.v28 = 0_i64;
            return Some(97);
        }
        97 => {
            return Some(if (((l.result as i64).wrapping_add(32_i64)) != l.v21) { 98 } else { 102 });
        }
        98 => {
            l.v28 = (l.v28 as i64).wrapping_sub(1_i64) as i64;
            l.result = ((l.result as i64).wrapping_add(48_i64) as u64);
            return Some(if ((((l.a2.wrapping_add(728_i64)) & 3_i64).wrapping_neg()) == l.v28) { 99 } else { 101 });
        }
        99 => {
            return Some(71);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(97);
        }
        102 => {
            l.v45 = ((l.a2.wrapping_add(728_i64)) as u64);
            l.v47 = (l.a2.wrapping_add(727_i64));
            l.v24 = (l.v24 as i64).wrapping_sub(l.v28);
            return Some(103);
        }
        103 => {
            l.v37 = ((l.result as i64).wrapping_add(16_i64));
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = sub_1307e60(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.result as i64).wrapping_add(16_i64))]); 0_i64 })]);
            return Some(105);
        }
        105 => {
            return Some(if ((l.v24.wrapping_add(1_i64)) < (l.v45 as i64)) { 106 } else { 114 });
        }
        106 => {
            l.v38 = (((l.v45 as i64).wrapping_add((!l.v24))) as u64);
            l.v39 = l.v47;
            l.v40 = ((48_i64.wrapping_mul(l.v24)).wrapping_add((l.v47.wrapping_add(80_i64))));
            return Some(107);
        }
        107 => {
            return Some(if ((l.v40.wrapping_add(0_i64)) == l.v21) { 108 } else { 111 });
        }
        108 => {
            l.v44 = ((l.v40.wrapping_add(-1_i64)).wrapping_add(0_i64));
            l.v16 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) != 0_i64) { 109 } else { 110 });
        }
        109 => {
            l.v46 = ((l.v38 as i64) as u64);
            l.v50 = l.v40;
            let _ = sub_1307e60(&[((0_i64.wrapping_add(-1_i64)).wrapping_add(0_i64))]);
            l.v40 = l.v50;
            l.v38 = ((l.v46 as i64) as u64);
            l.v39 = l.v47;
            return Some(110);
        }
        110 => {
            return Some(112);
        }
        111 => {
            l.v41 = (48_i64.wrapping_mul(l.v24));
            l.v42 = (_mm_loadu_si128(&[(l.v40.wrapping_sub(2_i64))]) as i128);
            l.v43 = ((l.v40.wrapping_add(-1_i64)) as i128);
            let _ = ((l.v39.wrapping_add((l.v41.wrapping_add(32_i64)))), l.v40);
            let _ = ((l.v39.wrapping_add((l.v41.wrapping_add(16_i64)))), (l.v43 as i64));
            let _ = ((l.v39.wrapping_add(l.v41)), (l.v42 as i64));
            l.v24 = (l.v24 as i64).wrapping_add(1_i64) as i64;
            return Some(112);
        }
        112 => {
            l.v40 = (l.v40 as i64).wrapping_add(3_i64);
            l.v38 = (l.v38 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v38 as i64) != 0_i64) { 107 } else { 113 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.result = (l.a2 as u64);
            let _ = ((l.a2.wrapping_add(728_i64)), l.v24);
            return Some(if ((l.v7.wrapping_add(2170_i64)) == 1_i64) { 115 } else { 124 });
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if ((l.v7.wrapping_add(2175_i64)) == (l.v8 as i64)) { 117 } else { 123 });
        }
        117 => {
            l.v29 = (l.v7.wrapping_add(2104_i64));
            return Some(if (l.v29 != 0_i64) { 118 } else { 122 });
        }
        118 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.result = ((l.a1 as i64) as u64);
            return Some(if (((((l.v61 as i64).wrapping_add(1_i64)) ^ -3115496593608653842_i64) | (((l.v61 as i64).wrapping_add(0_i64)) ^ 623853976511158646_i64)) == 0_i64) { 119 } else { 121 });
        }
        119 => {
            let _ = ((l.v29.wrapping_add(16_i64)), l.v14);
            let _ = memset(&[l.v64, 0_i64, 23_i64]);
            let _ = memset(&[(l.v64.wrapping_add(24_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v64.wrapping_add(48_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v64.wrapping_add(72_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v64.wrapping_add(96_i64)), 0_i64, 23_i64]);
            let _ = memset(&[(l.v64.wrapping_add(120_i64)), 0_i64, 23_i64]);
            l.v69 = (0_i64 as i32);
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), 0_i64);
            l.v70 = (0_i64 as i8);
            l.v65 = (0_i64 as i128);
            l.v66 = 0_i64;
            let _ = ((l.v64.wrapping_add(23_i64)), -64_i64);
            let _ = ((l.v64.wrapping_add(47_i64)), -64_i64);
            l.v67 = (0_i64 as i32);
            l.v72 = (0_i64 as i8);
            l.v71 = (0_i64 as i32);
            let _ = ((l.v64.wrapping_add(71_i64)), -64_i64);
            l.v73 = (0_i64 as i16);
            let _ = ((l.v64.wrapping_add(95_i64)), -64_i64);
            let _ = ((l.v64.wrapping_add(119_i64)), -64_i64);
            l.v68 = (0_i64 as i32);
            let _ = ((l.v64.wrapping_add(143_i64)), -64_i64);
            let _ = (((((0_i64 as u64) >> 8) as u8) as i64), -1_i64);
            l.v54 = l.a2;
            let _ = ((l.v53.wrapping_add(0_i64)), l.a3);
            let _ = ((l.v53.wrapping_add(1_i64)), l.a4);
            l.v55 = (l.v61 as i64);
            l.v56 = (l.v4 as i32);
            l.v57 = (l.v4 as i32);
            l.v58 = (32_i64 as i32);
            l.v59 = (1_i64 as i8);
            let _ = ({ let _ = (0_i64.wrapping_add(((((((l.a1 as i64).wrapping_add(8_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); ({ let _ = 0_i64; 0_i64 }) });
            let _ = ((l.v54.wrapping_add(7136_i64)), 1_i64);
            l._ret = (sub_11ac550(&[0_i64]) as u64);
            return None;
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x1320d00 | source=crates/kr-ui/src/widgets.rs:994 | blocks=120..126
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1320d00_part3(l: &mut Locals1320D00, pc: usize) -> Option<usize> {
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
            return Some(124);
        }
        124 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        125 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1320d00 | size=1832B | source=crates/kr-ui/src/widgets.rs:994
// attributed_module=kr_ui::widgets | attr_crate=kr-ui | attr_source=crates/kr-ui/src/widgets.rs:994 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1320d00(mut a1: u64, mut a2: i64, mut a3: i64, mut a4: i64) -> u64 {
    let mut l = Locals1320D00 {
        a1,
        a2,
        a3,
        a4,
        result: 0_u64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: false,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i32,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_u64,
        v47: 0_i64,
        v50: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i32,
        v57: 0_i32,
        v58: 0_i32,
        v59: 0_i8,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i64,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i32,
        v68: 0_i32,
        v69: 0_i32,
        v7: 0_i64,
        v70: 0_i8,
        v71: 0_i32,
        v72: 0_i8,
        v73: 0_i16,
        v8: 0_i8,
        v9: 0_i64,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1320d00_part0(&mut l, _pc),
            1 => sub_1320d00_part1(&mut l, _pc),
            2 => sub_1320d00_part2(&mut l, _pc),
            3 => sub_1320d00_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
