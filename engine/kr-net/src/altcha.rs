// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/altcha.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=476 | chunks=12
#[allow(dead_code)]
struct LocalsB1ECE0 {
    a1: i64,
    a2: i64,
    dest: i64,
    n: u64,
    na: u64,
    nb: u64,
    nc: u64,
    ptr: i64,
    result: i64,
    s1: i64,
    s2: i64,
    si128: i128,
    src: i64,
    v10: i64,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: u64,
    v104: u64,
    v105: u64,
    v106: i64,
    v107: i32,
    v108: i8,
    v109: i64,
    v11: i32,
    v110: u64,
    v111: i8,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i128,
    v118: i64,
    v119: u64,
    v12: i8,
    v120: u64,
    v121: i64,
    v122: i64,
    v123: u64,
    v124: u64,
    v125: u64,
    v126: i64,
    v127: i32,
    v128: i8,
    v129: u64,
    v13: i64,
    v130: i8,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i128,
    v136: i64,
    v137: i64,
    v138: u64,
    v139: u64,
    v14: f64,
    v140: i64,
    v141: i64,
    v142: u64,
    v143: u64,
    v144: u64,
    v145: i64,
    v146: i32,
    v147: i8,
    v148: u64,
    v149: i8,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i128,
    v155: i64,
    v156: u64,
    v157: u64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: u64,
    v161: u64,
    v162: u64,
    v163: i64,
    v164: i32,
    v165: i8,
    v166: u64,
    v167: i8,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i128,
    v173: i64,
    v174: f64,
    v175: f64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i128,
    v182: i64,
    v183: u128,
    v184: u64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: u64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: u64,
    v194: u64,
    v195: i32,
    v196: i64,
    v197: i128,
    v198: i64,
    v2: i8,
    v20: u64,
    v203: i64,
    v204: f64,
    v205: f64,
    v206: i64,
    v207: f64,
    v209: u64,
    v21: i64,
    v210: i8,
    v211: i32,
    v212: i16,
    v213: i8,
    v215: i64,
    v216: u64,
    v217: i64,
    v218: i64,
    v219: u64,
    v22: i32,
    v222: i64,
    v223: i8,
    v224: i32,
    v225: i16,
    v226: i8,
    v227: i64,
    v228: i128,
    v229: i128,
    v23: i8,
    v230: i128,
    v231: i64,
    v232: u64,
    v234: i128,
    v235: i64,
    v236: i64,
    v237: f64,
    v24: i64,
    v25: f64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: f64,
    v30: u64,
    v31: u64,
    v32: i64,
    v33: i32,
    v34: i8,
    v35: i64,
    v36: f64,
    v37: i64,
    v38: i64,
    v39: f64,
    v4: i64,
    v40: i64,
    v41: u64,
    v42: u64,
    v43: i64,
    v44: i32,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i8,
    v5: i64,
    v50: bool,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: u64,
    v55: f64,
    v56: bool,
    v57: u64,
    v58: i64,
    v59: u64,
    v6: i64,
    v60: u64,
    v61: i128,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: i64,
    v66: u64,
    v67: bool,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: f64,
    v74: f64,
    v75: i64,
    v77: u64,
    v78: i64,
    v79: i128,
    v8: u64,
    v80: i128,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i32,
    v87: i8,
    v88: i8,
    v89: i64,
    v9: u64,
    v90: i8,
    v91: i32,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v97: i64,
    v98: i64,
    v99: u64,
    _ret: i64,
}

// split-helper 1/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part0(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v220;
            l.v2 = (l.a2 as i8);
            l.v227 = l.a1;
            return Some(if ((l.v2 as i64) != 5_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = bcmp(&[0_i64, 0_i64, 7_i64]);
            return Some(474);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v3 = ((l.a2.wrapping_add(8_i64)) as f64);
            l.v215 = l.a2;
            return Some(if ((l.v3 as i64) == ((0.0_f64).to_bits() as i64)) { 4 } else { 8 });
        }
        4 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 7_i64]) != 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(474);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(35);
        }
        8 => {
            l.n = ((l.a2.wrapping_add(16_i64)) as u64);
            l.s1 = 0_i64;
            return Some(9);
        }
        9 => {
            l.v4 = ((l.v3 as i64).wrapping_add(360_i64));
            l.v207 = ((l.v3 as i64) as f64);
            l.v203 = ((l.v3 as i64).wrapping_add(626_i64));
            l.v5 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v203))));
            l.v6 = -1_i64;
            return Some(10);
        }
        10 => {
            return Some(if (l.v5 == 0_i64) { 11 } else { 17 });
        }
        11 => {
            l.v6 = l.v203;
            return Some(12);
        }
        12 => {
            return Some(if ((l.n as i64) == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(31);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.n = (l.n as i64).wrapping_sub(1_i64) as u64;
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v3 = (((l.v207 as i64).wrapping_add(((8_i64.wrapping_mul(l.v6)).wrapping_add(632_i64)))) as f64);
            return Some(9);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v7 = (l.v4.wrapping_add(24_i64));
            l.v8 = ((l.v4.wrapping_add(16_i64)) as u64);
            l.v9 = (((l.v8 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v8 as i64) >= 9_i64) { 18 } else { 19 });
        }
        18 => {
            l.v8 = (9_i64 as u64);
            return Some(19);
        }
        19 => {
            l.v10 = ((l.v9 as i64).wrapping_neg());
            l.v11 = (memcmp(&[0_i64, (l.v4.wrapping_add(8_i64)), (l.v8 as i64)]) as i32);
            return Some(if ((l.v11 as i64) != 0_i64) { 20 } else { 21 });
        }
        20 => {
            l.v10 = (l.v11 as i64);
            return Some(21);
        }
        21 => {
            l.v12 = (((if (l.v10 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v10 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v6 = (l.v6 as i64).wrapping_add(1_i64) as i64;
            l.v5 = (l.v5 as i64).wrapping_sub(24_i64);
            l.v4 = l.v7;
            return Some(if ((l.v12 as i64) == 1_i64) { 10 } else { 22 });
        }
        22 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(12);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v13 = (32_i64.wrapping_mul(l.v6));
            return Some(if (((l.v207 as i64).wrapping_add(l.v13)) == 3_i64) { 26 } else { 30 });
        }
        26 => {
            return Some(if ((l.v13.wrapping_add(((l.v207 as i64).wrapping_add(24_i64)))) != 7_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(474);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.s1 = (l.v13.wrapping_add(((l.v207 as i64).wrapping_add(16_i64))));
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if (bcmp(&[l.s1, 0_i64, 7_i64]) != 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(474);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v204 = ((l.v215.wrapping_add(8_i64)) as f64);
            return Some(if ((l.v204 as i64) == ((0.0_f64).to_bits() as i64)) { 36 } else { 38 });
        }
        36 => {
            return Some(474);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v219 = ((l.v215.wrapping_add(16_i64)) as u64);
            l.na = ((l.v219 as i64) as u64);
            l.v14 = ((l.v204 as i64) as f64);
            return Some(39);
        }
        39 => {
            l.v15 = ((l.v14 as i64).wrapping_add(360_i64));
            l.v207 = ((l.v14 as i64) as f64);
            l.s1 = ((l.v14 as i64).wrapping_add(626_i64));
            l.v16 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s1))));
            l.v17 = -1_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part1(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (l.v16 == 0_i64) { 41 } else { 47 });
        }
        41 => {
            l.v17 = l.s1;
            return Some(42);
        }
        42 => {
            return Some(if ((l.na as i64) == 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(474);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.na = (l.na as i64).wrapping_sub(1_i64) as u64;
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v14 = (((l.v207 as i64).wrapping_add(((8_i64.wrapping_mul(l.v17)).wrapping_add(632_i64)))) as f64);
            return Some(39);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v18 = (l.v15.wrapping_add(24_i64));
            l.v19 = ((l.v15.wrapping_add(16_i64)) as u64);
            l.v20 = (((l.v19 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v19 as i64) >= 9_i64) { 48 } else { 49 });
        }
        48 => {
            l.v19 = (9_i64 as u64);
            return Some(49);
        }
        49 => {
            l.v21 = ((l.v20 as i64).wrapping_neg());
            l.v22 = (memcmp(&[0_i64, (l.v15.wrapping_add(8_i64)), (l.v19 as i64)]) as i32);
            return Some(if ((l.v22 as i64) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            l.v21 = (l.v22 as i64);
            return Some(51);
        }
        51 => {
            l.v23 = (((if (l.v21 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v21 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v17 = (l.v17 as i64).wrapping_add(1_i64) as i64;
            l.v16 = (l.v16 as i64).wrapping_sub(24_i64);
            l.v15 = l.v18;
            return Some(if ((l.v23 as i64) == 1_i64) { 40 } else { 52 });
        }
        52 => {
            return Some(if ((l.v23 as i64) != 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(42);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v24 = (32_i64.wrapping_mul(l.v17));
            return Some(if (((l.v207 as i64).wrapping_add(l.v24)) != 3_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(474);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.s2 = (l.v24.wrapping_add(((l.v207 as i64).wrapping_add(16_i64))));
            l.s1 = (l.v24.wrapping_add(((l.v207 as i64).wrapping_add(24_i64))));
            l.nb = ((l.v219 as i64) as u64);
            l.v25 = ((l.v204 as i64) as f64);
            return Some(59);
        }
        59 => {
            l.v26 = ((l.v25 as i64).wrapping_add(360_i64));
            l.v207 = ((l.v25 as i64) as f64);
            l.src = ((l.v25 as i64).wrapping_add(626_i64));
            l.v27 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.src))));
            l.v28 = -1_i64;
            return Some(60);
        }
        60 => {
            return Some(if (l.v27 == 0_i64) { 61 } else { 67 });
        }
        61 => {
            l.v28 = l.src;
            return Some(62);
        }
        62 => {
            return Some(if ((l.nb as i64) == 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(474);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.nb = (l.nb as i64).wrapping_sub(1_i64) as u64;
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v25 = (((l.v207 as i64).wrapping_add(((8_i64.wrapping_mul(l.v28)).wrapping_add(632_i64)))) as f64);
            return Some(59);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v29 = (l.v26.wrapping_add(24_i64));
            l.v30 = ((l.v26.wrapping_add(16_i64)) as u64);
            l.v31 = (((l.v30 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v30 as i64) >= 4_i64) { 68 } else { 69 });
        }
        68 => {
            l.v30 = (4_i64 as u64);
            return Some(69);
        }
        69 => {
            l.v32 = ((l.v31 as i64).wrapping_neg());
            l.v33 = (memcmp(&[0_i64, (l.v26.wrapping_add(8_i64)), (l.v30 as i64)]) as i32);
            return Some(if ((l.v33 as i64) != 0_i64) { 70 } else { 71 });
        }
        70 => {
            l.v32 = (l.v33 as i64);
            return Some(71);
        }
        71 => {
            l.v34 = (((if (l.v32 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v32 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v28 = (l.v28 as i64).wrapping_add(1_i64) as i64;
            l.v27 = (l.v27 as i64).wrapping_sub(24_i64);
            l.v26 = l.v29;
            return Some(if ((l.v34 as i64) == 1_i64) { 60 } else { 72 });
        }
        72 => {
            return Some(if ((l.v34 as i64) != 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(62);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v35 = (32_i64.wrapping_mul(l.v28));
            return Some(if (((l.v207 as i64).wrapping_add(l.v35)) != 3_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(474);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.src = (l.v35.wrapping_add(((l.v207 as i64).wrapping_add(16_i64))));
            l.nc = ((l.v35.wrapping_add(((l.v207 as i64).wrapping_add(24_i64)))) as u64);
            l.v36 = ((l.v204 as i64) as f64);
            return Some(79);
        }
        79 => {
            return Some(if (2_i64 != 0_i64) { 80 } else { 98 });
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part2(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a71d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v37 = ((l.v36 as i64).wrapping_add(360_i64));
            l.v205 = ((l.v36 as i64) as f64);
            let _ = ((l.v207 as i64), ((l.v36 as i64).wrapping_add(626_i64)));
            l.v38 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v207 as i64) as u32) as i64)))));
            l.v39 = (0_i64 as f64);
            return Some(81);
        }
        81 => {
            return Some(if (l.v38 == 0_i64) { 82 } else { 84 });
        }
        82 => {
            l.v39 = ((l.v207 as i64) as f64);
            return Some(93);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v40 = (l.v37.wrapping_add(24_i64));
            l.v41 = ((l.v37.wrapping_add(16_i64)) as u64);
            l.v42 = (((l.v41 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v41 as i64) >= 9_i64) { 85 } else { 86 });
        }
        85 => {
            l.v41 = (9_i64 as u64);
            return Some(86);
        }
        86 => {
            l.v43 = ((l.v42 as i64).wrapping_neg());
            l.v44 = (memcmp(&[0_i64, (l.v37.wrapping_add(8_i64)), (l.v41 as i64)]) as i32);
            return Some(if ((l.v44 as i64) != 0_i64) { 87 } else { 88 });
        }
        87 => {
            l.v43 = (l.v44 as i64);
            return Some(88);
        }
        88 => {
            l.v49 = (((if (l.v43 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v43 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            // ++*(_QWORD *)&v39;
            l.v38 = (l.v38 as i64).wrapping_sub(24_i64);
            l.v37 = l.v40;
            return Some(if ((l.v49 as i64) == 1_i64) { 81 } else { 89 });
        }
        89 => {
            return Some(if ((l.v49 as i64) == 0_i64) { 90 } else { 92 });
        }
        90 => {
            l.v51 = ((32_i64.wrapping_mul((l.v39 as i64))).wrapping_add((l.v205 as i64)));
            l.v52 = ((l.nc as i64) as u64);
            return Some(102);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v50 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v52 = ((l.nc as i64) as u64);
            return Some(if (!((l.v50 as i64) != 0_i64)) { 94 } else { 96 });
        }
        94 => {
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v36 = (((l.v205 as i64).wrapping_add(((8_i64.wrapping_mul((l.v39 as i64))).wrapping_add(632_i64)))) as f64);
            return Some(79);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(98);
        }
        97 => {
            return Some(79);
        }
        98 => {
            l.v51 = sub_177ccd0(&[0_i64, 9_i64]);
            return Some(if (l.v51 == 0_i64) { 99 } else { 101 });
        }
        99 => {
            l.v53 = 1000001_i64;
            return Some(104);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v206 = 1000001_i64;
            return Some(if ((l.v51 == 2_i64) && ((l.v51.wrapping_add(8_i64)) == 0_i64)) { 103 } else { 105 });
        }
        103 => {
            l.v53 = ((l.v51.wrapping_add(16_i64)).wrapping_add(1_i64));
            return Some(104);
        }
        104 => {
            l.v206 = l.v53;
            return Some(105);
        }
        105 => {
            l.v55 = (sub_b68290(&[l.v46, l.v47, l.v45, l.v51, l.v48]) as f64);
            l.v237 = ((l.v55 as i64) as f64);
            l.v56 = ((if ((l.v52 as i64) == -20_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v57 = (((l.v52 as i64).wrapping_add(20_i64)) as u64);
            return Some(if (((l.v52 as i64).wrapping_add(20_i64)) < 0_i64) { 106 } else { 107 });
        }
        106 => {
            l.v55 = (sub_16c973(&[0_i64, ((l.v52 as i64).wrapping_add(20_i64))]) as f64);
            return Some(107);
        }
        107 => {
            return Some(if (!((l.v56 as i64) != 0_i64)) { 108 } else { 113 });
        }
        108 => {
            l.v58 = malloc(&[((l.v52 as i64).wrapping_add(20_i64))]);
            return Some(if (l.v58 != 0_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(114);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v55 = (sub_16c973(&[1_i64, (l.v57 as i64)]) as f64);
            return Some(113);
        }
        113 => {
            l.v58 = (0_i64.wrapping_add(1_i64));
            l.v57 = (0_i64 as u64);
            return Some(114);
        }
        114 => {
            l.v216 = ((l.v57 as i64) as u64);
            l.v217 = l.v58;
            l.v59 = (0_i64 as u64);
            l.v60 = (3777893186295716171_i64 as u64);
            l.v61 = (0_i64 as i128);
            return Some(115);
        }
        115 => {
            l.v218 = 0_i64;
            return Some(if ((l.v52 as i64) > (l.v216 as i64)) { 116 } else { 117 });
        }
        116 => {
            let _ = sub_1a71d0(&[(l.v216 as i64), 0_i64, (l.v52 as i64), 1_i64, 1_i64, (l.v55 as i64), (l.v61 as i64)]);
            l.v62 = l.v218;
            return Some(121);
        }
        117 => {
            l.v62 = 0_i64;
            l.v63 = 0_i64;
            return Some(if ((l.v52 as i64) == 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(122);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part3(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _byteswap_uint64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packus_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflehi_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_177e280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a71d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            let _ = memcpy(&[(l.v217.wrapping_add(l.v62)), l.src, (l.v52 as i64)]);
            l.v61 = (0_i64 as i128);
            l.v63 = l.v62;
            return Some(122);
        }
        122 => {
            l.v64 = (((l.v52 as i64).wrapping_add(l.v63)) as u64);
            l.v218 = (l.v64 as i64);
            l.v65 = 20_i64;
            l.v66 = ((l.v59 as i64) as u64);
            return Some(if ((l.v59 as i64) >= 1000_i64) { 123 } else { 126 });
        }
        123 => {
            l.v54 = ((l.v59 as i64) as u64);
            return Some(124);
        }
        124 => {
            l.v66 = (({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v54 as i64).wrapping_div(_d) } }) as u64);
            let _ = (((l.v207 as i64).wrapping_add((l.v65.wrapping_add(4_i64)))), _mm_cvtsi128_si32(&[_mm_insert_epi16(&[({ let _ = _mm_cvtsi32_si128(&[(0_i64.wrapping_add(((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v54 as i64).wrapping_rem(_d) } }))).wrapping_shr((19_i64 as u32)))))]); ({ let _ = (0_i64.wrapping_add((({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v54 as i64).wrapping_rem(_d) } }).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v54 as i64).wrapping_rem(_d) } }))).wrapping_shr((16_i64 as u32))).wrapping_shr((3_i64 as u32))))))))); 1_i64 }) })])]));
            l.v65 = (l.v65 as i64).wrapping_sub(4_i64);
            l.v67 = ((if ((l.v54 as i64) <= (0_i64.wrapping_add(11_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            // v54 /= 0x2710u;
            return Some(if (!((l.v67 as i64) != 0_i64)) { 124 } else { 125 });
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if ((l.v66 as i64) >= 10_i64) { 127 } else { 128 });
        }
        127 => {
            l.v54 = (((5243_i64.wrapping_mul(((l.v66 as i64).wrapping_shr((2_i64 as u32))))).wrapping_shr((17_i64 as u32))) as u64);
            let _ = (((l.v207 as i64).wrapping_add((l.v65.wrapping_add(6_i64)))), (0_i64.wrapping_add(((l.v66 as i64).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(((l.v66 as i64).wrapping_shr((2_i64 as u32))))).wrapping_shr((16_i64 as u32))).wrapping_shr((1_i64 as u32))))))))));
            l.v65 = (l.v65 as i64).wrapping_sub(2_i64);
            l.v66 = ((l.v54 as i64) as u64);
            return Some(128);
        }
        128 => {
            return Some(if (((l.v59 as i64) == 0_i64) || ((l.v66 as i64) != 0_i64)) { 129 } else { 130 });
        }
        129 => {
            l.v69 = ((l.v207 as i64).wrapping_add((l.v65.wrapping_add(7_i64))));
            let _ = (((l.v207 as i64).wrapping_add((l.v65.wrapping_add(7_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(((l.v66 as i64) & 15_i64))).wrapping_add(1_i64)))));
            l.v70 = 21_i64;
            return Some(134);
        }
        130 => {
            return Some(if (l.v65 == 20_i64) { 131 } else { 133 });
        }
        131 => {
            l.v218 = (l.v64 as i64);
            l.v68 = l.v217;
            return Some(140);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v69 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v65));
            l.v70 = 20_i64;
            return Some(134);
        }
        134 => {
            l.v60 = ((l.v70.wrapping_sub(l.v65)) as u64);
            l.v71 = malloc(&[(l.v60 as i64)]);
            return Some(if (l.v71 == 0_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(148);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v72 = l.v71;
            let _ = memcpy(&[l.v71, l.v69, (l.v60 as i64)]);
            return Some(if ((l.v60 as i64) > ((l.v216 as i64).wrapping_sub((l.v64 as i64)))) { 138 } else { 139 });
        }
        138 => {
            let _ = sub_1a71d0(&[(l.v216 as i64), (l.v64 as i64), (l.v60 as i64), 1_i64, 1_i64, (l.v73 as i64), (l.v74 as i64)]);
            l.v64 = (l.v218 as u64);
            return Some(139);
        }
        139 => {
            l.v68 = l.v217;
            let _ = memcpy(&[(l.v217.wrapping_add((l.v64 as i64))), l.v72, (l.v60 as i64)]);
            l.v64 = ((l.v64 as i64).wrapping_add((l.v60 as i64)) as u64);
            l.v218 = (l.v64 as i64);
            let _ = free(&[l.v72]);
            l.v61 = (0_i64 as i128);
            return Some(140);
        }
        140 => {
            let _ = ((l.v222.wrapping_add(32_i64)), (l.v61 as i64));
            let _ = ((l.v222.wrapping_add(16_i64)), (l.v61 as i64));
            let _ = (l.v222, (l.v61 as i64));
            let _ = ((l.dest.wrapping_add(8_i64)), (l.v61 as i64));
            l.v223 = (0_i64 as i8);
            let _ = (0_i64, 0_i64);
            let _ = (l.dest, 0_i64);
            return Some(if ((l.v64 as i64) >= 64_i64) { 141 } else { 142 });
        }
        141 => {
            l.v60 = ((l.v68.wrapping_add(((l.v64 as i64) & 9223372036854775744_i64))) as u64);
            let _ = (l.dest, ((l.v64 as i64).wrapping_shr((6_i64 as u32))));
            let _ = sub_177e280(&[0_i64, l.v68, ({ let _ = ((l.v64 as i64).wrapping_shr((6_i64 as u32))); (l.v54 as i64) })]);
            let _ = memcpy(&[(l.dest.wrapping_add(8_i64)), (l.v60 as i64), ((l.v64 as i64) & 63_i64)]);
            l.v64 = ((((((l.v64 as i64) >> 8) << 8) | ((((l.v64 as i64) & 63_i64) as u8) as i64))) as u64);
            return Some(143);
        }
        142 => {
            let _ = memcpy(&[(l.dest.wrapping_add(8_i64)), l.v68, (l.v64 as i64)]);
            return Some(143);
        }
        143 => {
            l.v223 = ((l.v64 as i64) as i8);
            l.v209 = ((l.v222.wrapping_add(40_i64)) as u64);
            l.v210 = ((l.v64 as i64) as i8);
            l.v211 = ((l.v224 as i64) as i32);
            l.v212 = ((l.v225 as i64) as i16);
            l.v213 = ((l.v226 as i64) as i8);
            l.si128 = (_mm_load_si128(&[(l.dest.wrapping_add(16_i64))]) as i128);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.dest);
            let _ = ((l.ptr.wrapping_add(5_i64)), (l.v222.wrapping_add(24_i64)));
            let _ = ((l.ptr.wrapping_add(4_i64)), (l.v222.wrapping_add(8_i64)));
            let _ = ((l.ptr.wrapping_add(3_i64)), (l.si128 as i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.v77 = (_byteswap_uint64(&[((l.dest.wrapping_shl((9_i64 as u32))) | (8_i64.wrapping_mul((l.v64 as i64))))]) as u64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(((l.v64 as i64).wrapping_add(8_i64)))), 128_i64);
            return Some(if (((l.v64 as i64) == 63_i64) || ({ let _ = memset(&[(((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)).wrapping_add(((l.v64 as i64).wrapping_add(1_i64)))), 0_i64, ((l.v64 as i64) ^ 63_i64)]); (((l.v64 as i64) ^ 56_i64) <= 7_i64) })) { 144 } else { 145 });
        }
        144 => {
            let _ = sub_177e280(&[l.ptr, ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 1_i64, l.v75]);
            l.v230 = (0_i64 as i128);
            l.v229 = (0_i64 as i128);
            l.v228 = (0_i64 as i128);
            l.v231 = 0_i64;
            l.v232 = ((l.v77 as i64) as u64);
            l.v78 = (l.v228 as i64);
            return Some(146);
        }
        145 => {
            l.v209 = ((l.v77 as i64) as u64);
            l.v78 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64));
            return Some(146);
        }
        146 => {
            let _ = sub_177e280(&[l.ptr, l.v78, 1_i64, l.v75]);
            l.v79 = (_mm_load_si128(&[l.ptr]) as i128);
            l.v80 = (_mm_load_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            let _ = (l.v236, _mm_packus_epi16(&[_mm_shufflehi_epi16(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v79 as i64), 0_i64]), 27_i64]), 27_i64]), _mm_shufflehi_epi16(&[_mm_shufflelo_epi16(&[_mm_unpackhi_epi8(&[(l.v79 as i64), 0_i64]), 27_i64]), 27_i64])]));
            let _ = ((l.v236.wrapping_add(2_i64)), _mm_packus_epi16(&[_mm_shufflehi_epi16(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v80 as i64), 0_i64]), 27_i64]), 27_i64]), _mm_shufflehi_epi16(&[_mm_shufflelo_epi16(&[_mm_unpackhi_epi8(&[(l.v80 as i64), 0_i64]), 27_i64]), 27_i64])]));
            l.v81 = malloc(&[64_i64]);
            return Some(if (l.v81 == 0_i64) { 147 } else { 151 });
        }
        147 => {
            let _ = sub_16c973(&[1_i64, 64_i64]);
            return Some(148);
        }
        148 => {
            let _ = sub_16c973(&[1_i64, (l.v60 as i64)]);
            return Some(149);
        }
        149 => {
            let _ = sub_16c973(&[1_i64, 9_i64]);
            return Some(446);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v82 = l.v81;
            l.v219 = ((l.v59 as i64) as u64);
            let _ = ((l.v207 as i64), ((l.v59 as i64).wrapping_add(1_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 64_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v81);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            l.v83 = 64_i64;
            l.v84 = l.v236;
            l.v85 = 0_i64;
            l.v61 = (0_i64 as i128);
            return Some(152);
        }
        152 => {
            l.v86 = (l.v84 as i32);
            l.v87 = ((l.v84.wrapping_shr((4_i64 as u32))) as i8);
            l.v88 = (((l.v87 as i64).wrapping_add(87_i64)) as i8);
            return Some(if ((l.v86 as i64) < 160_i64) { 153 } else { 154 });
        }
        153 => {
            l.v88 = (((l.v87 as i64).wrapping_add(48_i64)) as i8);
            return Some(154);
        }
        154 => {
            return Some(if (l.v85 == l.v83) { 155 } else { 156 });
        }
        155 => {
            let _ = sub_1a71d0(&[l.ptr, l.v83, 1_i64, 1_i64, 1_i64, (l.v55 as i64), (l.v61 as i64)]);
            l.v61 = (0_i64 as i128);
            l.v82 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(156);
        }
        156 => {
            let _ = ((l.v82.wrapping_add(l.v85)), (l.v88 as i64));
            l.v89 = (l.v85.wrapping_add(1_i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v85.wrapping_add(1_i64)));
            l.v86 = ((((((l.v86 as i64) >> 8) << 8) | ((((l.v86 as i64) & 15_i64) as u8) as i64))) as i32);
            l.v54 = (((l.v86 as i64).wrapping_add(87_i64)) as u64);
            l.v50 = ((if ((l.v86 as i64) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v90 = (((l.v86 as i64).wrapping_add(48_i64)) as i8);
            l.v86 = ((((((l.v86 as i64) >> 8) << 8) | ((((l.v86 as i64).wrapping_add(87_i64)) as u8) as i64))) as i32);
            return Some(if ((l.v50 as i64) != 0_i64) { 157 } else { 158 });
        }
        157 => {
            l.v86 = ((((((l.v86 as i64) >> 8) << 8) | (((l.v90 as i64) as u8) as i64))) as i32);
            return Some(158);
        }
        158 => {
            l.v83 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (l.v89 == ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64))) { 159 } else { 160 });
        }
        159 => {
            let _ = sub_1a71d0(&[l.ptr, l.v89, 1_i64, 1_i64, 1_i64, (l.v55 as i64), (l.v61 as i64)]);
            l.v61 = (0_i64 as i128);
            l.v83 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part4(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v82 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v85.wrapping_add(1_i64)))), (l.v86 as i64));
            l.v85 = (l.v85 as i64).wrapping_add(2_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v85);
            l.v84 = (l.v84 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v85 != 64_i64) { 152 } else { 161 });
        }
        161 => {
            return Some(if (l.s1 == 0_i64) { 162 } else { 468 });
        }
        162 => {
            l.v91 = (bcmp(&[l.v82, l.s2, 64_i64]) as i32);
            l.v61 = (0_i64 as i128);
            return Some(if ((l.v91 as i64) == 0_i64) { 163 } else { 467 });
        }
        163 => {
            return Some(if (l.v83 != 0_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = free(&[l.v82]);
            return Some(165);
        }
        165 => {
            l.v207 = (sub_b68290(&[l.v93, l.v94, l.v92, (l.v54 as i64), l.v95]) as f64);
            l.v97 = (l.v219 as i64);
            return Some(if ((l.v216 as i64) != 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = free(&[l.v217]);
            return Some(167);
        }
        167 => {
            let _ = ((l.v234 as i64), 0_i64);
            l.v235 = 0_i64;
            l.v98 = malloc(&[9_i64]);
            return Some(if (l.v98 == 0_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(149);
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = (l.v98, 7526756817459178593_i64);
            let _ = ((l.v98.wrapping_add(8_i64)), 109_i64);
            l.v216 = (9_i64 as u64);
            l.v217 = l.v98;
            l.v218 = 9_i64;
            l.v99 = ((l.v215.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v99 as i64) != 0_i64) { 171 } else { 219 });
        }
        171 => {
            l.v206 = (l.v215.wrapping_add(16_i64));
            return Some(172);
        }
        172 => {
            l.v100 = (((l.v99 as i64).wrapping_add(360_i64)) as u64);
            l.nc = ((l.v99 as i64) as u64);
            l.s1 = ((l.v99 as i64).wrapping_add(626_i64));
            l.v101 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s1))));
            l.v102 = -1_i64;
            return Some(173);
        }
        173 => {
            return Some(if (l.v101 == 0_i64) { 174 } else { 180 });
        }
        174 => {
            l.v102 = l.s1;
            return Some(175);
        }
        175 => {
            l.v97 = (l.v219 as i64);
            return Some(if (l.v206 == 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(220);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v206 = (l.v206 as i64).wrapping_sub(1_i64) as i64;
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v99 = (((l.nc as i64).wrapping_add(((8_i64.wrapping_mul(l.v102)).wrapping_add(632_i64)))) as u64);
            return Some(172);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v103 = (((l.v100 as i64).wrapping_add(24_i64)) as u64);
            l.v104 = (((l.v100 as i64).wrapping_add(16_i64)) as u64);
            l.v105 = (((l.v104 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v104 as i64) >= 9_i64) { 181 } else { 182 });
        }
        181 => {
            l.v104 = (9_i64 as u64);
            return Some(182);
        }
        182 => {
            l.v106 = ((l.v105 as i64).wrapping_neg());
            l.v107 = (memcmp(&[0_i64, ((l.v100 as i64).wrapping_add(8_i64)), (l.v104 as i64)]) as i32);
            return Some(if ((l.v107 as i64) != 0_i64) { 183 } else { 184 });
        }
        183 => {
            l.v106 = (l.v107 as i64);
            return Some(184);
        }
        184 => {
            l.v108 = (((if (l.v106 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v106 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v102 = (l.v102 as i64).wrapping_add(1_i64) as i64;
            l.v101 = (l.v101 as i64).wrapping_sub(24_i64);
            l.v100 = ((l.v103 as i64) as u64);
            return Some(if ((l.v108 as i64) == 1_i64) { 173 } else { 185 });
        }
        185 => {
            return Some(if ((l.v108 as i64) != 0_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(175);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v52 = ((32_i64.wrapping_mul(l.v102)) as u64);
            l.v110 = (((l.nc as i64).wrapping_add((l.v52 as i64))) as u64);
            l.v111 = (((l.nc as i64).wrapping_add((l.v52 as i64))) as i8);
            return Some(match (l.v111 as i64) {
                0_i64 => 190, /* unrecovered variant at 0xb1ece0 */
                1_i64 => 192, /* unrecovered variant at 0xb1ece0 */
                2_i64 => 194, /* unrecovered variant at 0xb1ece0 */
                3_i64 => 196, /* unrecovered variant at 0xb1ece0 */
                4_i64 => 208, /* unrecovered variant at 0xb1ece0 */
                5_i64 => 210, /* unrecovered variant at 0xb1ece0 */
                _ => 218, /* unrecovered default arm at 0xb1ece0 */
            });
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(203);
        }
        191 => {
            return Some(192);
        }
        192 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v110 as i64).wrapping_add(1_i64)));
            return Some(203);
        }
        193 => {
            return Some(194);
        }
        194 => {
            let _ = ((l.ptr.wrapping_add(8_i64)), _mm_loadu_si128(&[((l.v110 as i64).wrapping_add(8_i64))]));
            return Some(203);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v57 = (((l.v110 as i64).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v57 as i64) != 0_i64) { 197 } else { 201 });
        }
        197 => {
            l.v112 = ((l.v110 as i64).wrapping_add(16_i64));
            l.v113 = malloc(&[((l.v110 as i64).wrapping_add(24_i64))]);
            return Some(if (l.v113 == 0_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(112);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part5(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR16__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0c9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0d850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b21640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v114 = l.v113;
            let _ = memcpy(&[l.v113, l.v112, (l.v57 as i64)]);
            return Some(202);
        }
        201 => {
            l.v114 = 1_i64;
            return Some(202);
        }
        202 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v57 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v114);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v57 as i64));
            return Some(203);
        }
        203 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v111 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), __PAIR16__(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v111 as i64)]));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            l.v116 = malloc(&[7_i64]);
            return Some(if (l.v116 == 0_i64) { 204 } else { 206 });
        }
        204 => {
            return Some(447);
        }
        205 => {
            return Some(206);
        }
        206 => {
            let _ = ((l.v116.wrapping_add(3_i64)), 909455917_i64);
            let _ = (l.v116, 759253075_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 7_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v116);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 7_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = sub_b0c9e0(&[l.ptr]);
            l.v97 = (l.v219 as i64);
            return Some(218);
        }
        207 => {
            return Some(208);
        }
        208 => {
            let _ = sub_b20d40(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v110 as i64).wrapping_add(16_i64)), ((l.v110 as i64).wrapping_add(24_i64))]);
            return Some(203);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(if (((l.v110 as i64).wrapping_add(24_i64)) != 0_i64) { 211 } else { 215 });
        }
        211 => {
            l.v115 = ((l.v110 as i64).wrapping_add(8_i64));
            return Some(if (l.v115 == 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(460);
        }
        213 => {
            return Some(214);
        }
        214 => {
            let _ = sub_b20f40(&[0_i64, l.v115, ((l.v110 as i64).wrapping_add(16_i64))]);
            return Some(216);
        }
        215 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(216);
        }
        216 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(203);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(224);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v109 = malloc(&[7_i64]);
            return Some(if (l.v109 == 0_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(447);
        }
        222 => {
            return Some(223);
        }
        223 => {
            let _ = ((l.v109.wrapping_add(3_i64)), 909455917_i64);
            let _ = (l.v109, 759253075_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 7_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v109);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 7_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(7_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(7_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 7_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v109);
            let _ = ((0_i64.wrapping_add(3_i64)), 7_i64);
            return Some(224);
        }
        224 => {
            let _ = sub_b21640(&[l.ptr, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(384);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v117 = (_mm_loadu_si128(&[l.ptr]) as i128);
            l.v229 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            l.v228 = ((l.v117 as i64) as i128);
            let _ = sub_b0d850(&[l.ptr, (l.v234 as i64), (l.v216 as i64), (l.v228 as i64)]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 228 } else { 229 });
        }
        228 => {
            let _ = sub_b0c9e0(&[l.ptr]);
            return Some(229);
        }
        229 => {
            let _ = sub_b0c9e0(&[0_i64]);
            l.v118 = malloc(&[9_i64]);
            return Some(if (l.v118 == 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(149);
        }
        231 => {
            return Some(232);
        }
        232 => {
            let _ = (l.v118, 7453005949693945955_i64);
            let _ = ((l.v118.wrapping_add(8_i64)), 101_i64);
            l.v216 = (9_i64 as u64);
            l.v217 = l.v118;
            l.v218 = 9_i64;
            l.v119 = ((l.v215.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v119 as i64) != 0_i64) { 233 } else { 278 });
        }
        233 => {
            l.v206 = (l.v215.wrapping_add(16_i64));
            return Some(234);
        }
        234 => {
            l.v120 = (((l.v119 as i64).wrapping_add(360_i64)) as u64);
            l.nc = ((l.v119 as i64) as u64);
            l.s1 = ((l.v119 as i64).wrapping_add(626_i64));
            l.v121 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s1))));
            l.v122 = -1_i64;
            return Some(235);
        }
        235 => {
            return Some(if (l.v121 == 0_i64) { 236 } else { 242 });
        }
        236 => {
            l.v122 = l.s1;
            return Some(237);
        }
        237 => {
            l.v97 = (l.v219 as i64);
            return Some(if (l.v206 == 0_i64) { 238 } else { 240 });
        }
        238 => {
            return Some(279);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part6(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0c9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v206 = (l.v206 as i64).wrapping_sub(1_i64) as i64;
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v119 = (((l.nc as i64).wrapping_add(((8_i64.wrapping_mul(l.v122)).wrapping_add(632_i64)))) as u64);
            return Some(234);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v123 = (((l.v120 as i64).wrapping_add(24_i64)) as u64);
            l.v124 = (((l.v120 as i64).wrapping_add(16_i64)) as u64);
            l.v125 = (((l.v124 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v124 as i64) >= 9_i64) { 243 } else { 244 });
        }
        243 => {
            l.v124 = (9_i64 as u64);
            return Some(244);
        }
        244 => {
            l.v126 = ((l.v125 as i64).wrapping_neg());
            l.v127 = (memcmp(&[0_i64, ((l.v120 as i64).wrapping_add(8_i64)), (l.v124 as i64)]) as i32);
            return Some(if ((l.v127 as i64) != 0_i64) { 245 } else { 246 });
        }
        245 => {
            l.v126 = (l.v127 as i64);
            return Some(246);
        }
        246 => {
            l.v128 = (((if (l.v126 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v126 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v122 = (l.v122 as i64).wrapping_add(1_i64) as i64;
            l.v121 = (l.v121 as i64).wrapping_sub(24_i64);
            l.v120 = ((l.v123 as i64) as u64);
            return Some(if ((l.v128 as i64) == 1_i64) { 235 } else { 247 });
        }
        247 => {
            return Some(if ((l.v128 as i64) != 0_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(237);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v52 = ((32_i64.wrapping_mul(l.v122)) as u64);
            l.v129 = (((l.nc as i64).wrapping_add((l.v52 as i64))) as u64);
            l.v130 = (((l.nc as i64).wrapping_add((l.v52 as i64))) as i8);
            return Some(match (l.v130 as i64) {
                0_i64 => 252, /* unrecovered variant at 0xb1ece0 */
                1_i64 => 254, /* unrecovered variant at 0xb1ece0 */
                2_i64 => 256, /* unrecovered variant at 0xb1ece0 */
                3_i64 => 258, /* unrecovered variant at 0xb1ece0 */
                4_i64 => 267, /* unrecovered variant at 0xb1ece0 */
                5_i64 => 269, /* unrecovered variant at 0xb1ece0 */
                _ => 277, /* unrecovered default arm at 0xb1ece0 */
            });
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(265);
        }
        253 => {
            return Some(254);
        }
        254 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v129 as i64).wrapping_add(1_i64)));
            return Some(265);
        }
        255 => {
            return Some(256);
        }
        256 => {
            let _ = ((l.ptr.wrapping_add(8_i64)), _mm_loadu_si128(&[((l.v129 as i64).wrapping_add(8_i64))]));
            return Some(265);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v57 = (((l.v129 as i64).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v57 as i64) != 0_i64) { 259 } else { 263 });
        }
        259 => {
            l.v131 = ((l.v129 as i64).wrapping_add(16_i64));
            l.v132 = malloc(&[((l.v129 as i64).wrapping_add(24_i64))]);
            return Some(if (l.v132 == 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(112);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v133 = l.v132;
            let _ = memcpy(&[l.v132, l.v131, (l.v57 as i64)]);
            return Some(264);
        }
        263 => {
            l.v133 = 1_i64;
            return Some(264);
        }
        264 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v57 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v133);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v57 as i64));
            return Some(265);
        }
        265 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v130 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_b0c9e0(&[l.ptr]);
            l.v97 = (l.v219 as i64);
            return Some(277);
        }
        266 => {
            return Some(267);
        }
        267 => {
            let _ = sub_b20d40(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v129 as i64).wrapping_add(16_i64)), ((l.v129 as i64).wrapping_add(24_i64))]);
            return Some(265);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(if (((l.v129 as i64).wrapping_add(24_i64)) != 0_i64) { 270 } else { 274 });
        }
        270 => {
            l.v134 = ((l.v129 as i64).wrapping_add(8_i64));
            return Some(if (l.v134 == 0_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(460);
        }
        272 => {
            return Some(273);
        }
        273 => {
            let _ = sub_b20f40(&[0_i64, l.v134, ((l.v129 as i64).wrapping_add(16_i64))]);
            return Some(275);
        }
        274 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(275);
        }
        275 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(265);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(280);
        }
        278 => {
            return Some(279);
        }
        279 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(6_i64)).wrapping_add(1_i64)), (((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(15_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(15_i64)));
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part7(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0c9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0d850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b21640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = sub_b21640(&[l.ptr, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(384);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v135 = (_mm_loadu_si128(&[l.ptr]) as i128);
            l.v229 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            l.v228 = ((l.v135 as i64) as i128);
            let _ = sub_b0d850(&[l.ptr, (l.v234 as i64), (l.v216 as i64), (l.v228 as i64)]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 284 } else { 285 });
        }
        284 => {
            let _ = sub_b0c9e0(&[l.ptr]);
            return Some(285);
        }
        285 => {
            let _ = sub_b0c9e0(&[0_i64]);
            l.v136 = malloc(&[6_i64]);
            return Some(if (l.v136 == 0_i64) { 286 } else { 288 });
        }
        286 => {
            return Some(448);
        }
        287 => {
            return Some(288);
        }
        288 => {
            let _ = ((l.v136.wrapping_add(2_i64)), 29285_i64);
            let _ = (l.v136, 1651340654_i64);
            let _ = (((l.v228 as i64).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.v228 as i64).wrapping_add(1_i64)), l.v136);
            let _ = (((l.v229 as i64).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v97);
            let _ = sub_b0d850(&[0_i64, (l.v234 as i64), (l.v228 as i64), l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = sub_b0c9e0(&[0_i64]);
            return Some(290);
        }
        290 => {
            l.v137 = malloc(&[4_i64]);
            return Some(if (l.v137 == 0_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(446);
        }
        292 => {
            return Some(293);
        }
        293 => {
            let _ = (l.v137, 1953259891_i64);
            l.v216 = (4_i64 as u64);
            l.v217 = l.v137;
            l.v218 = 4_i64;
            l.v138 = ((l.v215.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v138 as i64) != 0_i64) { 294 } else { 339 });
        }
        294 => {
            l.v206 = (l.v215.wrapping_add(16_i64));
            return Some(295);
        }
        295 => {
            l.v139 = (((l.v138 as i64).wrapping_add(360_i64)) as u64);
            l.nc = ((l.v138 as i64) as u64);
            l.s1 = ((l.v138 as i64).wrapping_add(626_i64));
            l.v140 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s1))));
            l.v141 = -1_i64;
            return Some(296);
        }
        296 => {
            return Some(if (l.v140 == 0_i64) { 297 } else { 303 });
        }
        297 => {
            l.v141 = l.s1;
            return Some(298);
        }
        298 => {
            return Some(if (l.v206 == 0_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(340);
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.v206 = (l.v206 as i64).wrapping_sub(1_i64) as i64;
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v138 = (((l.nc as i64).wrapping_add(((8_i64.wrapping_mul(l.v141)).wrapping_add(632_i64)))) as u64);
            return Some(295);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v142 = (((l.v139 as i64).wrapping_add(24_i64)) as u64);
            l.v143 = (((l.v139 as i64).wrapping_add(16_i64)) as u64);
            l.v144 = (((l.v143 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v143 as i64) >= 4_i64) { 304 } else { 305 });
        }
        304 => {
            l.v143 = (4_i64 as u64);
            return Some(305);
        }
        305 => {
            l.v145 = ((l.v144 as i64).wrapping_neg());
            l.v146 = (memcmp(&[0_i64, ((l.v139 as i64).wrapping_add(8_i64)), (l.v143 as i64)]) as i32);
            return Some(if ((l.v146 as i64) != 0_i64) { 306 } else { 307 });
        }
        306 => {
            l.v145 = (l.v146 as i64);
            return Some(307);
        }
        307 => {
            l.v147 = (((if (l.v145 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v145 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v141 = (l.v141 as i64).wrapping_add(1_i64) as i64;
            l.v140 = (l.v140 as i64).wrapping_sub(24_i64);
            l.v139 = ((l.v142 as i64) as u64);
            return Some(if ((l.v147 as i64) == 1_i64) { 296 } else { 308 });
        }
        308 => {
            return Some(if ((l.v147 as i64) != 0_i64) { 309 } else { 311 });
        }
        309 => {
            return Some(298);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v52 = ((32_i64.wrapping_mul(l.v141)) as u64);
            l.v148 = (((l.nc as i64).wrapping_add((l.v52 as i64))) as u64);
            l.v149 = (((l.nc as i64).wrapping_add((l.v52 as i64))) as i8);
            return Some(match (l.v149 as i64) {
                0_i64 => 313, /* unrecovered variant at 0xb1ece0 */
                1_i64 => 315, /* unrecovered variant at 0xb1ece0 */
                2_i64 => 317, /* unrecovered variant at 0xb1ece0 */
                3_i64 => 319, /* unrecovered variant at 0xb1ece0 */
                4_i64 => 328, /* unrecovered variant at 0xb1ece0 */
                5_i64 => 330, /* unrecovered variant at 0xb1ece0 */
                _ => 338, /* unrecovered default arm at 0xb1ece0 */
            });
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(326);
        }
        314 => {
            return Some(315);
        }
        315 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v148 as i64).wrapping_add(1_i64)));
            return Some(326);
        }
        316 => {
            return Some(317);
        }
        317 => {
            let _ = ((l.ptr.wrapping_add(8_i64)), _mm_loadu_si128(&[((l.v148 as i64).wrapping_add(8_i64))]));
            return Some(326);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v57 = (((l.v148 as i64).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v57 as i64) != 0_i64) { 320 } else { 324 });
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part8(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0c9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0d850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b21640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v150 = ((l.v148 as i64).wrapping_add(16_i64));
            l.v151 = malloc(&[((l.v148 as i64).wrapping_add(24_i64))]);
            return Some(if (l.v151 == 0_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(112);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v152 = l.v151;
            let _ = memcpy(&[l.v151, l.v150, (l.v57 as i64)]);
            return Some(325);
        }
        324 => {
            l.v152 = 1_i64;
            return Some(325);
        }
        325 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v57 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v152);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v57 as i64));
            return Some(326);
        }
        326 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v149 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_b0c9e0(&[l.ptr]);
            return Some(338);
        }
        327 => {
            return Some(328);
        }
        328 => {
            let _ = sub_b20d40(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v148 as i64).wrapping_add(16_i64)), ((l.v148 as i64).wrapping_add(24_i64))]);
            return Some(326);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(if (((l.v148 as i64).wrapping_add(24_i64)) != 0_i64) { 331 } else { 335 });
        }
        331 => {
            l.v153 = ((l.v148 as i64).wrapping_add(8_i64));
            return Some(if (l.v153 == 0_i64) { 332 } else { 334 });
        }
        332 => {
            return Some(460);
        }
        333 => {
            return Some(334);
        }
        334 => {
            let _ = sub_b20f40(&[0_i64, l.v153, ((l.v148 as i64).wrapping_add(16_i64))]);
            return Some(336);
        }
        335 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(336);
        }
        336 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(326);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(341);
        }
        339 => {
            return Some(340);
        }
        340 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(6_i64)).wrapping_add(1_i64)), (((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(15_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(15_i64)));
            return Some(341);
        }
        341 => {
            let _ = sub_b21640(&[l.ptr, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(384);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v154 = (_mm_loadu_si128(&[l.ptr]) as i128);
            l.v229 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            l.v228 = ((l.v154 as i64) as i128);
            let _ = sub_b0d850(&[l.ptr, (l.v234 as i64), (l.v216 as i64), (l.v228 as i64)]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 345 } else { 346 });
        }
        345 => {
            let _ = sub_b0c9e0(&[l.ptr]);
            return Some(346);
        }
        346 => {
            let _ = sub_b0c9e0(&[0_i64]);
            l.v155 = malloc(&[9_i64]);
            return Some(if (l.v155 == 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(149);
        }
        348 => {
            return Some(349);
        }
        349 => {
            let _ = (l.v155, 8247626254411852147_i64);
            let _ = ((l.v155.wrapping_add(8_i64)), 101_i64);
            l.v216 = (9_i64 as u64);
            l.v217 = l.v155;
            l.v218 = 9_i64;
            return Some(if ((l.v215 != 5_i64) || (({ l.v156 = ((l.v215.wrapping_add(8_i64)) as u64); (l.v156 as i64) }) == 0_i64)) { 350 } else { 353 });
        }
        350 => {
            return Some(351);
        }
        351 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(6_i64)).wrapping_add(1_i64)), (((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(15_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(15_i64)));
            return Some(382);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v206 = (l.v215.wrapping_add(16_i64));
            return Some(354);
        }
        354 => {
            l.v157 = (((l.v156 as i64).wrapping_add(360_i64)) as u64);
            l.nc = ((l.v156 as i64) as u64);
            l.v215 = ((l.v156 as i64).wrapping_add(626_i64));
            l.v158 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v215))));
            l.v159 = -1_i64;
            return Some(355);
        }
        355 => {
            return Some(if (l.v158 == 0_i64) { 356 } else { 362 });
        }
        356 => {
            l.v159 = l.v215;
            return Some(357);
        }
        357 => {
            return Some(if (l.v206 == 0_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(351);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part9(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0c9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0d850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b21640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b21eb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v206 = (l.v206 as i64).wrapping_sub(1_i64) as i64;
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v156 = (((l.nc as i64).wrapping_add(((8_i64.wrapping_mul(l.v159)).wrapping_add(632_i64)))) as u64);
            return Some(354);
        }
        361 => {
            return Some(362);
        }
        362 => {
            l.v160 = (((l.v157 as i64).wrapping_add(24_i64)) as u64);
            l.v161 = (((l.v157 as i64).wrapping_add(16_i64)) as u64);
            l.v162 = (((l.v161 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v161 as i64) >= 9_i64) { 363 } else { 364 });
        }
        363 => {
            l.v161 = (9_i64 as u64);
            return Some(364);
        }
        364 => {
            l.v163 = ((l.v162 as i64).wrapping_neg());
            l.v164 = (memcmp(&[0_i64, ((l.v157 as i64).wrapping_add(8_i64)), (l.v161 as i64)]) as i32);
            return Some(if ((l.v164 as i64) != 0_i64) { 365 } else { 366 });
        }
        365 => {
            l.v163 = (l.v164 as i64);
            return Some(366);
        }
        366 => {
            l.v165 = (((if (l.v163 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v163 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v159 = (l.v159 as i64).wrapping_add(1_i64) as i64;
            l.v158 = (l.v158 as i64).wrapping_sub(24_i64);
            l.v157 = ((l.v160 as i64) as u64);
            return Some(if ((l.v165 as i64) == 1_i64) { 355 } else { 367 });
        }
        367 => {
            return Some(if ((l.v165 as i64) != 0_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(357);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v52 = ((32_i64.wrapping_mul(l.v159)) as u64);
            l.v166 = (((l.nc as i64).wrapping_add((l.v52 as i64))) as u64);
            l.v167 = (((l.nc as i64).wrapping_add((l.v52 as i64))) as i8);
            return Some(match (l.v167 as i64) {
                0_i64 => 372, /* unrecovered variant at 0xb1ece0 */
                1_i64 => 374, /* unrecovered variant at 0xb1ece0 */
                2_i64 => 376, /* unrecovered variant at 0xb1ece0 */
                3_i64 => 378, /* unrecovered variant at 0xb1ece0 */
                4_i64 => 455, /* unrecovered variant at 0xb1ece0 */
                5_i64 => 457, /* unrecovered variant at 0xb1ece0 */
                _ => 465, /* unrecovered default arm at 0xb1ece0 */
            });
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(381);
        }
        373 => {
            return Some(374);
        }
        374 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v166 as i64).wrapping_add(1_i64)));
            return Some(381);
        }
        375 => {
            return Some(376);
        }
        376 => {
            let _ = ((l.ptr.wrapping_add(8_i64)), _mm_loadu_si128(&[((l.v166 as i64).wrapping_add(8_i64))]));
            return Some(381);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v57 = (((l.v166 as i64).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v57 as i64) == 0_i64) { 379 } else { 450 });
        }
        379 => {
            l.v170 = 1_i64;
            return Some(380);
        }
        380 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v57 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v170);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v57 as i64));
            return Some(381);
        }
        381 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v167 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_b0c9e0(&[l.ptr]);
            return Some(382);
        }
        382 => {
            let _ = sub_b21640(&[l.ptr, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(384);
        }
        384 => {
            let _ = (((l.v228 as i64).wrapping_add(0_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v228 as i64), 0_i64, 0_i64]);
            return Some(385);
        }
        385 => {
            l.v172 = (_mm_loadu_si128(&[l.ptr]) as i128);
            l.v229 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            l.v228 = ((l.v172 as i64) as i128);
            let _ = sub_b0d850(&[l.ptr, (l.v234 as i64), (l.v216 as i64), (l.v228 as i64)]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 386 } else { 387 });
        }
        386 => {
            let _ = sub_b0c9e0(&[l.ptr]);
            return Some(387);
        }
        387 => {
            let _ = sub_b0c9e0(&[0_i64]);
            l.v173 = malloc(&[4_i64]);
            return Some(if (l.v173 != 0_i64) { 388 } else { 445 });
        }
        388 => {
            l.v174 = (((l.v207 as i64).wrapping_sub((l.v237 as i64))) as f64);
            let _ = (l.v173, 1802465140_i64);
            let _ = (((l.v228 as i64).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.v228 as i64).wrapping_add(1_i64)), l.v173);
            let _ = (((l.v229 as i64).wrapping_add(0_i64)), 4_i64);
            l.v175 = (sub_1fa1e30(&[(l.v174 as i64)]) as f64);
            l.v176 = 0_i64;
            return Some(if ((l.v175 as i64) >= ((0.0_f64).to_bits() as i64)) { 389 } else { 390 });
        }
        389 => {
            l.v176 = (l.v175 as i64);
            return Some(390);
        }
        390 => {
            l.v177 = -1_i64;
            return Some(if ((l.v175 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 391 } else { 392 });
        }
        391 => {
            l.v177 = l.v176;
            return Some(392);
        }
        392 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v177);
            let _ = sub_b0d850(&[0_i64, (l.v234 as i64), (l.v228 as i64), l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 393 } else { 394 });
        }
        393 => {
            let _ = sub_b0c9e0(&[0_i64]);
            return Some(394);
        }
        394 => {
            let _ = ((l.v236.wrapping_add(1_i64)), (l.v234 as i64));
            let _ = ((l.v236.wrapping_add(3_i64)), l.v235);
            let _ = ((((l.v236.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            l.v178 = malloc(&[128_i64]);
            return Some(if (l.v178 != 0_i64) { 395 } else { 442 });
        }
        395 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 128_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v178);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.ptr);
            let _ = sub_b21eb0(&[l.v236, 0_i64]);
            l.v181 = ((l.ptr.wrapping_add(0_i64)) as i128);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 396 } else { 405 });
        }
        396 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) == 1_i64) { 397 } else { 400 });
        }
        397 => {
            l.v192 = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v192.wrapping_sub(2_i64)) >= 2_i64) && (l.v192 != 0_i64)) { 398 } else { 399 });
        }
        398 => {
            let _ = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(399);
        }
        399 => {
            return Some(403);
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part10(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_32ee50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0c9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) == 0_i64) && ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)) != 0_i64)) { 401 } else { 402 });
        }
        401 => {
            let _ = free(&[(((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64))]);
            return Some(402);
        }
        402 => {
            return Some(403);
        }
        403 => {
            let _ = free(&[((l.v181 as i64).wrapping_add(1_i64))]);
            let _ = (((l.v181 as i64).wrapping_add(0_i64)), -1_i64);
            l._ret = sub_b0c9e0(&[l.v236]);
            return None;
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v182 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v183 = ((-6148914691236517205_i64.wrapping_mul(((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)))) as u128);
            l.v184 = (((2_i64.wrapping_mul(((l.v183 as i64).wrapping_add(1_i64)))) & -4_i64) as u64);
            l.v185 = ((l.v184 as i64).wrapping_add(4_i64));
            return Some(if ((l.v183 as i64) < 6148914691236517206_i64) { 406 } else { 407 });
        }
        406 => {
            l.v185 = (l.v184 as i64);
            return Some(407);
        }
        407 => {
            return Some(if (l.v185 < 0_i64) { 408 } else { 409 });
        }
        408 => {
            let _ = sub_16c9a0(&[l.v179, l.v180, (l.v184 as i64)]);
            return Some(409);
        }
        409 => {
            return Some(if (l.v185 != 0_i64) { 410 } else { 414 });
        }
        410 => {
            l.v186 = calloc(&[l.v185, 1_i64]);
            return Some(if (l.v186 == 0_i64) { 411 } else { 413 });
        }
        411 => {
            let _ = sub_16c973(&[1_i64, l.v185]);
            l._ret = sub_b20bc0(&[l.v198]);
            return None;
        }
        412 => {
            return Some(413);
        }
        413 => {
            l.v187 = l.v186;
            l.v188 = ((l.v181 as i64).wrapping_add(1_i64));
            l.v189 = l.v182;
            l.v190 = l.v186;
            l.v191 = l.v185;
            return Some(415);
        }
        414 => {
            l.v187 = 1_i64;
            l.v190 = 1_i64;
            l.v188 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v189 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v191 = 0_i64;
            return Some(415);
        }
        415 => {
            l.v193 = (sub_32ee50(&[0_i64, l.v188, l.v189, l.v190, l.v191]) as u64);
            l.v194 = ((l.v185.wrapping_sub((l.v193 as i64))) as u64);
            return Some(if (l.v185 < (l.v193 as i64)) { 416 } else { 417 });
        }
        416 => {
            let _ = sub_172550(&[(l.v193 as i64), l.v185, l.v185, 0_i64]);
            return Some(417);
        }
        417 => {
            l.v195 = ((((l.v193 as i64).wrapping_neg()) & 3_i64) as i32);
            return Some(if ((l.v195 as i64) == 0_i64) { 418 } else { 420 });
        }
        418 => {
            return Some(431);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(if (l.v185 == (l.v193 as i64)) { 421 } else { 423 });
        }
        421 => {
            return Some(441);
        }
        422 => {
            return Some(423);
        }
        423 => {
            let _ = ((l.v187.wrapping_add((l.v193 as i64))), 61_i64);
            return Some(if ((l.v195 as i64) == 1_i64) { 424 } else { 426 });
        }
        424 => {
            return Some(431);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(if ((l.v194 as i64) == 1_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(441);
        }
        428 => {
            return Some(429);
        }
        429 => {
            let _ = ((l.v187.wrapping_add(((l.v193 as i64).wrapping_add(1_i64)))), 61_i64);
            return Some(if ((l.v195 as i64) == 2_i64) { 430 } else { 437 });
        }
        430 => {
            return Some(431);
        }
        431 => {
            let _ = sub_34ea90(&[l.ptr, l.v187, l.v185]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 1_i64) { 432 } else { 433 });
        }
        432 => {
            l.v197 = ((l.ptr.wrapping_add(8_i64)) as i128);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v185);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v187);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v185);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(8_i64)), (l.v197 as i64));
            let _ = sub_172770(&[0_i64, 12_i64, l.ptr, 0_i64, 0_i64]);
            return Some(433);
        }
        433 => {
            return Some(if (((l.v181 as i64).wrapping_add(0_i64)) != 0_i64) { 434 } else { 435 });
        }
        434 => {
            let _ = free(&[((l.v181 as i64).wrapping_add(1_i64))]);
            return Some(435);
        }
        435 => {
            l.v196 = l.v227;
            let _ = (l.v227, l.v185);
            let _ = ((l.v196.wrapping_add(1_i64)), l.v187);
            let _ = ((l.v196.wrapping_add(2_i64)), l.v185);
            l._ret = sub_b0c9e0(&[l.v236]);
            return None;
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(if ((l.v194 as i64) != 2_i64) { 438 } else { 440 });
        }
        438 => {
            let _ = ((l.v187.wrapping_add(((l.v193 as i64).wrapping_add(2_i64)))), 61_i64);
            return Some(431);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0xb1ece0 | source=crates/kr-net/src/altcha.rs:38 | blocks=440..476
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b1ece0_part11(l: &mut LocalsB1ECE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            let _ = sub_172658(&[(l.v194 as i64), (l.v194 as i64), 0_i64]);
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            let _ = sub_16c973(&[1_i64, 128_i64]);
            return Some(441);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(446);
        }
        446 => {
            let _ = sub_16c973(&[1_i64, 4_i64]);
            return Some(447);
        }
        447 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(448);
        }
        448 => {
            let _ = sub_16c973(&[1_i64, 6_i64]);
            return Some(443);
        }
        449 => {
            return Some(450);
        }
        450 => {
            l.v168 = ((l.v166 as i64).wrapping_add(16_i64));
            l.v169 = malloc(&[((l.v166 as i64).wrapping_add(24_i64))]);
            return Some(if (l.v169 != 0_i64) { 451 } else { 453 });
        }
        451 => {
            l.v170 = l.v169;
            let _ = memcpy(&[l.v169, l.v168, (l.v57 as i64)]);
            return Some(380);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return Some(465);
        }
        454 => {
            return Some(455);
        }
        455 => {
            let _ = sub_b20d40(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v166 as i64).wrapping_add(16_i64)), ((l.v166 as i64).wrapping_add(24_i64))]);
            return Some(381);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(if (((l.v166 as i64).wrapping_add(24_i64)) != 0_i64) { 458 } else { 462 });
        }
        458 => {
            l.v171 = ((l.v166 as i64).wrapping_add(8_i64));
            return Some(if (l.v171 == 0_i64) { 459 } else { 461 });
        }
        459 => {
            return Some(460);
        }
        460 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(461);
        }
        461 => {
            let _ = sub_b20f40(&[0_i64, l.v171, ((l.v166 as i64).wrapping_add(16_i64))]);
            return Some(463);
        }
        462 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(463);
        }
        463 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(381);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(112);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(468);
        }
        468 => {
            return Some(if (l.v83 != 0_i64) { 469 } else { 470 });
        }
        469 => {
            let _ = free(&[l.v82]);
            l.v61 = (0_i64 as i128);
            return Some(470);
        }
        470 => {
            l.v59 = ((l.v207 as i64) as u64);
            l.v52 = ((l.nc as i64) as u64);
            l.v60 = (3777893186295716171_i64 as u64);
            return Some(if ((l.v207 as i64) != l.v206) { 115 } else { 471 });
        }
        471 => {
            return Some(if ((l.v216 as i64) != 0_i64) { 472 } else { 473 });
        }
        472 => {
            let _ = free(&[l.v217]);
            return Some(473);
        }
        473 => {
            return Some(474);
        }
        474 => {
            l.result = l.v227;
            let _ = (l.v227, -1_i64);
            l._ret = l.result;
            return None;
        }
        475 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb1ece0 | size=7900B | source=crates/kr-net/src/altcha.rs:38
// attributed_module=kr_net::altcha | attr_crate=kr-net | attr_source=crates/kr-net/src/altcha.rs:38 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b1ece0(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsB1ECE0 {
        a1,
        a2,
        dest: 0_i64,
        n: 0_u64,
        na: 0_u64,
        nb: 0_u64,
        nc: 0_u64,
        ptr: 0_i64,
        result: 0_i64,
        s1: 0_i64,
        s2: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_u64,
        v104: 0_u64,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_i8,
        v109: 0_i64,
        v11: 0_i32,
        v110: 0_u64,
        v111: 0_i8,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_u64,
        v12: 0_i8,
        v120: 0_u64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_u64,
        v124: 0_u64,
        v125: 0_u64,
        v126: 0_i64,
        v127: 0_i32,
        v128: 0_i8,
        v129: 0_u64,
        v13: 0_i64,
        v130: 0_i8,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i128,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_u64,
        v139: 0_u64,
        v14: 0.0_f64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_u64,
        v143: 0_u64,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i32,
        v147: 0_i8,
        v148: 0_u64,
        v149: 0_i8,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i128,
        v155: 0_i64,
        v156: 0_u64,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_u64,
        v161: 0_u64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_i32,
        v165: 0_i8,
        v166: 0_u64,
        v167: 0_i8,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i128,
        v173: 0_i64,
        v174: 0.0_f64,
        v175: 0.0_f64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i128,
        v182: 0_i64,
        v183: 0_u128,
        v184: 0_u64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_u64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_u64,
        v194: 0_u64,
        v195: 0_i32,
        v196: 0_i64,
        v197: 0_i128,
        v198: 0_i64,
        v2: 0_i8,
        v20: 0_u64,
        v203: 0_i64,
        v204: 0.0_f64,
        v205: 0.0_f64,
        v206: 0_i64,
        v207: 0.0_f64,
        v209: 0_u64,
        v21: 0_i64,
        v210: 0_i8,
        v211: 0_i32,
        v212: 0_i16,
        v213: 0_i8,
        v215: 0_i64,
        v216: 0_u64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_u64,
        v22: 0_i32,
        v222: 0_i64,
        v223: 0_i8,
        v224: 0_i32,
        v225: 0_i16,
        v226: 0_i8,
        v227: 0_i64,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_i8,
        v230: 0_i128,
        v231: 0_i64,
        v232: 0_u64,
        v234: 0_i128,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0.0_f64,
        v24: 0_i64,
        v25: 0.0_f64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0.0_f64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i32,
        v34: 0_i8,
        v35: 0_i64,
        v36: 0.0_f64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0.0_f64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i8,
        v5: 0_i64,
        v50: false,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0.0_f64,
        v56: false,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_u64,
        v6: 0_i64,
        v60: 0_u64,
        v61: 0_i128,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_u64,
        v67: false,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0.0_f64,
        v74: 0.0_f64,
        v75: 0_i64,
        v77: 0_u64,
        v78: 0_i64,
        v79: 0_i128,
        v8: 0_u64,
        v80: 0_i128,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i32,
        v87: 0_i8,
        v88: 0_i8,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i8,
        v91: 0_i32,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b1ece0_part0(&mut l, _pc),
            1 => sub_b1ece0_part1(&mut l, _pc),
            2 => sub_b1ece0_part2(&mut l, _pc),
            3 => sub_b1ece0_part3(&mut l, _pc),
            4 => sub_b1ece0_part4(&mut l, _pc),
            5 => sub_b1ece0_part5(&mut l, _pc),
            6 => sub_b1ece0_part6(&mut l, _pc),
            7 => sub_b1ece0_part7(&mut l, _pc),
            8 => sub_b1ece0_part8(&mut l, _pc),
            9 => sub_b1ece0_part9(&mut l, _pc),
            10 => sub_b1ece0_part10(&mut l, _pc),
            11 => sub_b1ece0_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
