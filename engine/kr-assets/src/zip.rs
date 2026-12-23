// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/zip.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=482 | chunks=13
#[allow(dead_code)]
struct Locals135AC60 {
    a1: u64,
    a2: i64,
    a3: i64,
    a4: u32,
    n: i64,
    ptr: i64,
    si128: i128,
    size: i64,
    src: i64,
    v10: u64,
    v100: f64,
    v101: i8,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i32,
    v107: i64,
    v108: i64,
    v109: i32,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: i32,
    v113: i64,
    v114: f64,
    v115: i64,
    v116: u64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i128,
    v13: i8,
    v130: i64,
    v131: u64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: f64,
    v138: u64,
    v139: u64,
    v14: i64,
    v140: u64,
    v141: u64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i8,
    v146: i64,
    v147: u64,
    v148: u64,
    v149: i32,
    v15: bool,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: u64,
    v154: i64,
    v155: i64,
    v156: u32,
    v157: u32,
    v158: i128,
    v16: u64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: u64,
    v166: i64,
    v167: i64,
    v168: u64,
    v169: i64,
    v17: i64,
    v170: u64,
    v171: i64,
    v172: i128,
    v174: i64,
    v176: i64,
    v177: i64,
    v178: u64,
    v179: i64,
    v18: u64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: u64,
    v184: i128,
    v185: i128,
    v186: i64,
    v187: u64,
    v188: i128,
    v189: i128,
    v19: u64,
    v190: i64,
    v191: i128,
    v192: i128,
    v193: i64,
    v194: i64,
    v195: i128,
    v196: i128,
    v197: i64,
    v198: u64,
    v199: i128,
    v20: i64,
    v200: u64,
    v201: u64,
    v202: i64,
    v203: i32,
    v204: u64,
    v205: i8,
    v206: i8,
    v207: i64,
    v208: i128,
    v209: i128,
    v21: i64,
    v210: i64,
    v211: u64,
    v212: i128,
    v213: i8,
    v214: i64,
    v215: i64,
    v216: i128,
    v217: i128,
    v218: i64,
    v22: u64,
    v23: u64,
    v24: u64,
    v25: u64,
    v26: i32,
    v27: u64,
    v28: u64,
    v29: i32,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: i64,
    v39: i8,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i8,
    v44: i8,
    v45: i32,
    v46: i64,
    v48: u64,
    v49: u64,
    v50: i64,
    v51: u64,
    v52: u64,
    v53: u64,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i8,
    v60: i64,
    v61: i64,
    v62: u64,
    v63: u64,
    v64: i64,
    v65: u64,
    v66: u32,
    v67: u64,
    v68: i64,
    v69: u64,
    v7: i128,
    v70: i64,
    v71: i64,
    v72: u64,
    v73: u64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: u64,
    v79: i64,
    v8: i128,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i32,
    v97: i64,
    v98: i32,
    v99: i64,
    _ret: u64,
}

// split-helper 1/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part0(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13540b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cf680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = sub_13540b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v6 = ((l.v213 as i64) as i8);
            return Some(if ((l.v213 as i64) != -1_i64) { 1 } else { 3 });
        }
        1 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = (((l.a1 as i64).wrapping_add(64_i64)), l.v218);
            l.v7 = ((l.v216 as i64) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.a1 as i64).wrapping_add(48_i64)), (l.v217 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = (((l.a1 as i64).wrapping_add(32_i64)), (l.v7 as i64));
            l.v8 = (_mm_loadu_si128(&[(l.v215.wrapping_add(1_i64))]) as i128);
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), _mm_loadu_si128(&[l.v214]));
            let _ = (((l.a1 as i64).wrapping_add(16_i64)), (l.v8 as i64));
            let _ = ((l.a1 as i64), (l.v6 as i64));
            l._ret = ((l.a1 as i64) as u64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            let _ = qmemcpy(&[l.v182, l.v215, 0_i64]);
            l.v142 = (l.a3.wrapping_add(448_i64));
            l.v181 = l.v142;
            let _ = sub_13cf680(&[0_i64, 0_i64]);
            l.v11 = (((l.v158 as i64).wrapping_add(1_i64)) as u64);
            l.v10 = ((l.v158 as i64) as u64);
            l.v12 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v13 = ((l.n.wrapping_add(1_i64)) as i8);
            l.v14 = (l.v182.wrapping_add(0_i64));
            return Some(if ((l.v182.wrapping_add(0_i64)) != -1_i64) { 4 } else { 8 });
        }
        4 => {
            l.v15 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(16);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.ptr = l.v14;
            l.v16 = ((((l.v182.wrapping_add(2_i64)) as u32) as i64) as u64);
            l.v17 = (l.v182.wrapping_add(1_i64));
            l.v174 = l.a3;
            return Some(if ((l.v182.wrapping_add(1_i64)) == 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(20);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if ((l.v182.wrapping_add(1_i64)) != (0_i64.wrapping_add(1_i64))) { 12 } else { 17 });
        }
        12 => {
            l.v15 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v15 as i64) != 0_i64)) { 13 } else { 15 });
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
            let _ = BUG(&[]);
            return Some(17);
        }
        17 => {
            l.v153 = ((l.v11 as i64) as u64);
            l.v18 = ((l.a1 as i64) as u64);
            l.v19 = ((l.v10 as i64) as u64);
            l.v20 = malloc(&[0_i64]);
            return Some(if (l.v20 == 0_i64) { 18 } else { 19 });
        }
        18 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(19);
        }
        19 => {
            l.v21 = l.v20;
            let _ = ((l.v20.wrapping_add(1_i64)), 1_i64);
            l.v17 = (l.v20.wrapping_add(2_i64));
            let _ = ((l.v182.wrapping_add(1_i64)), l.v17);
            let _ = (l.v21, 2_i64);
            l.v10 = ((l.v19 as i64) as u64);
            l.a1 = ((l.v18 as i64) as u64);
            l.v11 = ((l.v153 as i64) as u64);
            return Some(20);
        }
        20 => {
            l.v200 = ((l.v10 as i64) as u64);
            l.v201 = ((l.v11 as i64) as u64);
            let _ = ((l.v202.wrapping_add(0_i64)), l.ptr);
            let _ = ((l.v202.wrapping_add(1_i64)), l.v17);
            l.v203 = ((l.v16 as i64) as i32);
            l.v154 = (l.v12 as i64);
            l.v204 = ((l.v12 as i64) as u64);
            l.v145 = ((l.v13 as i64) as i8);
            l.v205 = ((l.v13 as i64) as i8);
            l.v22 = (((l.v11 as i64).wrapping_sub(65557_i64)) as u64);
            return Some(if ((l.v11 as i64) < 65557_i64) { 21 } else { 22 });
        }
        21 => {
            l.v22 = (0_i64 as u64);
            return Some(22);
        }
        22 => {
            l.v23 = (((l.v11 as i64).wrapping_sub(22_i64)) as u64);
            return Some(if ((l.v11 as i64) < 22_i64) { 23 } else { 24 });
        }
        23 => {
            l.v23 = (0_i64 as u64);
            return Some(24);
        }
        24 => {
            return Some(if ((l.v22 as i64) > (l.v23 as i64)) { 25 } else { 27 });
        }
        25 => {
            return Some(50);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if ((l.v22 as i64) >= (l.v23 as i64)) { 28 } else { 33 });
        }
        28 => {
            return Some(if (((l.v11 as i64).wrapping_sub((l.v22 as i64))) >= 4_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(48);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(50);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v139 = ((l.a1 as i64) as u64);
            l.v24 = (22_i64 as u64);
            return Some(if ((l.v11 as i64) < 22_i64) { 34 } else { 35 });
        }
        34 => {
            l.v24 = ((l.v11 as i64) as u64);
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if ((l.v23 as i64) > (l.v11 as i64)) { 37 } else { 38 });
        }
        37 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(38);
        }
        38 => {
            return Some(if ((l.v24 as i64) >= 4_i64) { 39 } else { 43 });
        }
        39 => {
            l.v16 = ((l.v11 as i64) as u64);
            l.v25 = ((l.v10 as i64) as u64);
            l.v26 = (bcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v10 as i64).wrapping_add((l.v23 as i64)))]); 0_i64 }), 0_i64]) as i32);
            l.v10 = ((l.v25 as i64) as u64);
            l.v11 = ((l.v16 as i64) as u64);
            return Some(if ((l.v26 as i64) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part1(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v22 = ((l.v23 as i64) as u64);
            l.a1 = ((l.v139 as i64) as u64);
            return Some(56);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v23 = (l.v23 as i64).wrapping_sub(1_i64) as u64;
            l.v24 = (l.v24 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v22 as i64) < (l.v23 as i64)) { 36 } else { 44 });
        }
        44 => {
            l.a1 = ((l.v139 as i64) as u64);
            return Some(if (((l.v11 as i64).wrapping_sub((l.v22 as i64))) < 4_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(50);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v27 = ((l.a1 as i64) as u64);
            l.v28 = ((l.v10 as i64) as u64);
            l.v29 = (bcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v10 as i64).wrapping_add((l.v22 as i64)))]); 0_i64 }), 0_i64]) as i32);
            l.v10 = ((l.v28 as i64) as u64);
            l.a1 = ((l.v27 as i64) as u64);
            return Some(if ((l.v29 as i64) != 0_i64) { 49 } else { 55 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v30 = malloc(&[0_i64]);
            return Some(if (l.v30 != 0_i64) { 51 } else { 53 });
        }
        51 => {
            l.v138 = (32_i64 as u64);
            l.v142 = l.v30;
            let _ = qmemcpy(&[l.v30, ("zip: no end of central directory".as_ptr() as i64), 32_i64]);
            l.v31 = (32_i64 as u64);
            return Some(112);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(61);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if ((((l.v22 as i64).wrapping_add(12_i64)) > (l.v11 as i64)) || (((l.v22 as i64).wrapping_add(20_i64)) > (l.v11 as i64))) { 57 } else { 64 });
        }
        57 => {
            l.v46 = malloc(&[0_i64]);
            return Some(if (l.v46 != 0_i64) { 58 } else { 60 });
        }
        58 => {
            l.v138 = (14_i64 as u64);
            l.v142 = l.v46;
            let _ = qmemcpy(&[l.v46, ("zip: truncated".as_ptr() as i64), 14_i64]);
            l.v31 = (14_i64 as u64);
            return Some(112);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(62);
        }
        62 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(63);
        }
        63 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(64);
        }
        64 => {
            l.v48 = (((l.v10 as i64).wrapping_add(((l.v22 as i64).wrapping_add(10_i64)))) as u64);
            return Some(if (((l.v10 as i64).wrapping_add(((l.v22 as i64).wrapping_add(10_i64)))) != 0_i64) { 65 } else { 189 });
        }
        65 => {
            l.v138 = ((l.v10 as i64) as u64);
            l.v49 = (((l.v10 as i64).wrapping_add(((l.v22 as i64).wrapping_add(16_i64)))) as u64);
            l.v23 = ((56_i64.wrapping_mul((l.v48 as i64))) as u64);
            l.v50 = malloc(&[(0_i64.wrapping_mul((l.v48 as i64)))]);
            return Some(if (l.v50 != 0_i64) { 66 } else { 187 });
        }
        66 => {
            l.v168 = ((l.v48 as i64) as u64);
            l.v176 = (l.v48 as i64);
            l.v177 = l.v50;
            l.v178 = (0_i64 as u64);
            l.v16 = (0_i64 as u64);
            l.v23 = (0_i64 as u64);
            l.v51 = ((l.v138 as i64) as u64);
            return Some(67);
        }
        67 => {
            return Some(if (((l.v11 as i64) >= (l.v49 as i64)) && ((((l.v11 as i64).wrapping_sub((l.v49 as i64))) >= 4_i64) && (((l.v51 as i64).wrapping_add((l.v49 as i64))) == 33639248_i64))) { 68 } else { 182 });
        }
        68 => {
            return Some(if ((((l.v49 as i64).wrapping_add(12_i64)) > (l.v11 as i64)) || ((((l.v49 as i64).wrapping_add(24_i64)) > (l.v11 as i64)) || ((((l.v49 as i64).wrapping_add(28_i64)) > (l.v11 as i64)) || ((((l.v49 as i64).wrapping_add(30_i64)) > (l.v11 as i64)) || ((((l.v49 as i64).wrapping_add(32_i64)) > (l.v11 as i64)) || ((((l.v49 as i64).wrapping_add(34_i64)) > (l.v11 as i64)) || ({ let _ = ({ l.v52 = (((l.v49 as i64).wrapping_add(46_i64)) as u64); (l.v52 as i64) }); (((l.v49 as i64).wrapping_add(46_i64)) > (l.v11 as i64)) }))))))) { 69 } else { 74 });
        }
        69 => {
            l.v11 = ((l.a1 as i64) as u64);
            l.v77 = malloc(&[0_i64]);
            return Some(if (l.v77 != 0_i64) { 70 } else { 72 });
        }
        70 => {
            l.v138 = (14_i64 as u64);
            l.v142 = l.v77;
            let _ = qmemcpy(&[l.v77, ("zip: truncated".as_ptr() as i64), 14_i64]);
            l.v31 = (14_i64 as u64);
            return Some(101);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(61);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v53 = (((l.v51 as i64).wrapping_add((l.v49 as i64))) as u64);
            l.v54 = ((l.v53 as i64).wrapping_add(28_i64));
            l.v55 = ((l.v52 as i64).wrapping_add(l.v54));
            return Some(if (((l.v52 as i64).wrapping_add(l.v54)) > (l.v11 as i64)) { 75 } else { 80 });
        }
        75 => {
            l.v118 = 14_i64;
            l.v122 = malloc(&[0_i64]);
            return Some(if (l.v122 != 0_i64) { 76 } else { 78 });
        }
        76 => {
            l.v120 = l.v122;
            l.v11 = ((l.a1 as i64) as u64);
            let _ = qmemcpy(&[l.v122, ("zip: truncated".as_ptr() as i64), 14_i64]);
            l.v31 = (14_i64 as u64);
            return Some(100);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(61);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part2(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v167 = (l.v23 as i64);
            l.v166 = l.v50;
            l.v140 = ((l.v16 as i64) as u64);
            l.v146 = ((l.v53 as i64).wrapping_add(10_i64));
            let _ = ((l.size.wrapping_add(0_i64)), ((l.v53 as i64).wrapping_add(20_i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v149 = (((l.v53 as i64).wrapping_add(24_i64)) as i32);
            l.v161 = ((l.v53 as i64).wrapping_add(30_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v155 = ((l.v53 as i64).wrapping_add(32_i64));
            l.v56 = (((l.v53 as i64).wrapping_add(42_i64)) as u64);
            let _ = sub_30b8b0(&[0_i64, (0_i64.wrapping_add((l.v52 as i64))), 0_i64]);
            return Some(if ((l.v158 as i64) == -1_i64) { 81 } else { 90 });
        }
        81 => {
            l.v23 = ((l.n.wrapping_add(0_i64)) as u64);
            return Some(if (((l.n.wrapping_add(0_i64)) & -9223372036854775808_i64) != 0_i64) { 82 } else { 83 });
        }
        82 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(83);
        }
        83 => {
            return Some(if ((l.n.wrapping_add(0_i64)) != 0_i64) { 84 } else { 88 });
        }
        84 => {
            l.src = ((l.v158 as i64).wrapping_add(1_i64));
            l.v61 = sub_308640(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(if (l.v61 == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(170);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v60 = l.v61;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(89);
        }
        88 => {
            l.v60 = (0_i64.wrapping_add(1_i64));
            return Some(89);
        }
        89 => {
            let _ = ((l.v164.wrapping_add(0_i64)), (l.v23 as i64));
            let _ = ((l.v164.wrapping_add(1_i64)), l.v60);
            l.v165 = ((l.v23 as i64) as u64);
            return Some(91);
        }
        90 => {
            let _ = (l.v164, (l.v158 as i64));
            l.v23 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v165 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v60 = ((l.v158 as i64).wrapping_add(1_i64));
            return Some(91);
        }
        91 => {
            l.v51 = ((l.v138 as i64) as u64);
            l.v62 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v23 as i64) != 0_i64) { 92 } else { 93 });
        }
        92 => {
            l.v59 = (((((l.v59 as i64) >> 8) << 8) | (((if ((l.v60.wrapping_add(((l.v23 as i64).wrapping_sub(1_i64)))) == 47_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(94);
        }
        93 => {
            l.v59 = 0_i64;
            return Some(94);
        }
        94 => {
            return Some(if (((l.v11 as i64) < (l.v56 as i64)) || ((((l.v11 as i64).wrapping_sub((l.v56 as i64))) < 4_i64) || (((l.v138 as i64).wrapping_add((l.v56 as i64))) != 67324752_i64))) { 95 } else { 147 });
        }
        95 => {
            l.v118 = 21_i64;
            l.v119 = malloc(&[0_i64]);
            return Some(if (l.v119 != 0_i64) { 96 } else { 143 });
        }
        96 => {
            l.v120 = l.v119;
            let _ = (l.v119, (0_i64.wrapping_add(26_i64)));
            let _ = ((l.v119.wrapping_add(13_i64)), 8243105062447489132_i64);
            l.v31 = (21_i64 as u64);
            l.v16 = ((l.v140 as i64) as u64);
            return Some(97);
        }
        97 => {
            l.v11 = ((l.a1 as i64) as u64);
            return Some(if ((l.v164.wrapping_add(0_i64)) != 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v142 = l.v120;
            l.v138 = (l.v118 as u64);
            return Some(101);
        }
        101 => {
            l.v126 = l.v177;
            return Some(if ((l.v16 as i64) != 0_i64) { 102 } else { 109 });
        }
        102 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v127 = (l.v177.wrapping_add(32_i64));
            return Some(103);
        }
        103 => {
            return Some(if ((l.v127.wrapping_sub(4_i64)) != 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v127.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(105);
        }
        105 => {
            return Some(if ((l.v127.wrapping_sub(1_i64)) != 0_i64) { 106 } else { 107 });
        }
        106 => {
            let _ = free(&[0_i64]);
            return Some(107);
        }
        107 => {
            l.v127 = (l.v127 as i64).wrapping_add(7_i64);
            l.v16 = (l.v16 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v16 as i64) != 0_i64) { 103 } else { 108 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if (l.v176 != 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = free(&[0_i64]);
            return Some(111);
        }
        111 => {
            l.a1 = ((l.v11 as i64) as u64);
            return Some(112);
        }
        112 => {
            l.v32 = l.v154;
            l.v33 = 0_i64;
            return Some(113);
        }
        113 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v34 = l.ptr;
            return Some(if ((l.ptr != -1_i64) && ({ let _ = ({ l.v15 = ((if ((l.ptr.wrapping_add(1_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v15 as i64) }); ({ let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_neg()).wrapping_neg()); ((l.v15 as i64) != 0_i64) }) })) { 114 } else { 129 });
        }
        114 => {
            let _ = free(&[0_i64]);
            return Some(if ((l.v145 as i64) != 0_i64) { 115 } else { 128 });
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if (((l.v32.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(442);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v35 = (l.v32.wrapping_add(4_i64));
            return Some(if (l.v35 == 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part3(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdeb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v35 = (l.v154.wrapping_add(3_i64));
            return Some(121);
        }
        121 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 122 } else { 126 });
        }
        122 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v32 = l.v154;
            return Some(if ((l.v158 as i64) == 255_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(134);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(127);
        }
        126 => {
            l.v158 = ((((((l.v158 as i64) >> 8) << 8) | ((7_i64 as u8) as i64))) as i128);
            l.v32 = l.v154;
            return Some(127);
        }
        127 => {
            let _ = sub_13cdeb0(&[0_i64]);
            return Some(128);
        }
        128 => {
            return Some(133);
        }
        129 => {
            return Some(if ((l.v145 as i64) != 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(116);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(136);
        }
        136 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v36 = (l.v182.wrapping_add(0_i64));
            l.v37 = ((l.v16 as i64) as u64);
            return Some(if ((l.v182.wrapping_add(0_i64)) != -1_i64) { 137 } else { 141 });
        }
        137 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 138 } else { 140 });
        }
        138 => {
            let _ = (l.size, _mm_unpacklo_epi64(&[(l.v11 as i64), (l.v31 as i64)]));
            l.v43 = (-1_i64 as i8);
            return Some(449);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(455);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(145);
        }
        145 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(350);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(if ((((l.v56 as i64).wrapping_add(28_i64)) > (l.v11 as i64)) || ({ let _ = ({ l.v23 = (((l.v56 as i64).wrapping_add(30_i64)) as u64); (l.v23 as i64) }); (((l.v56 as i64).wrapping_add(30_i64)) > (l.v11 as i64)) })) { 148 } else { 153 });
        }
        148 => {
            l.v121 = malloc(&[0_i64]);
            l.v16 = ((l.v140 as i64) as u64);
            return Some(if (l.v121 != 0_i64) { 149 } else { 151 });
        }
        149 => {
            l.v120 = l.v121;
            let _ = qmemcpy(&[l.v121, ("zip: truncated".as_ptr() as i64), 14_i64]);
            l.v118 = 14_i64;
            l.v31 = (14_i64 as u64);
            return Some(97);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(61);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v63 = (((l.v138 as i64).wrapping_add((l.v56 as i64))) as u64);
            l.v64 = ((l.v63 as i64).wrapping_add(28_i64));
            l.v65 = ((l.v64.wrapping_add((((l.v63 as i64).wrapping_add(26_i64)).wrapping_add((l.v23 as i64))))) as u64);
            return Some(if (((l.v65 as i64).wrapping_add((l.size.wrapping_add(0_i64)))) > (l.v11 as i64)) { 154 } else { 159 });
        }
        154 => {
            l.v118 = 20_i64;
            l.v123 = malloc(&[0_i64]);
            l.v16 = ((l.v140 as i64) as u64);
            return Some(if (l.v123 != 0_i64) { 155 } else { 157 });
        }
        155 => {
            l.v120 = l.v123;
            let _ = (l.v123, (0_i64.wrapping_add(6_i64)));
            let _ = ((l.v123.wrapping_add(4_i64)), 2037544046_i64);
            l.v31 = (20_i64 as u64);
            return Some(97);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(145);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v23 = (((l.v138 as i64).wrapping_add((l.v65 as i64))) as u64);
            l.v16 = ((l.v140 as i64) as u64);
            l.v143 = l.v55;
            return Some(if (l.v146 != 0_i64) { 160 } else { 167 });
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part4(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13c00c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_193a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_990dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if (l.v146 != 8_i64) { 161 } else { 163 });
        }
        161 => {
            let _ = ((l.v171.wrapping_add(0_i64)), l.v146);
            let _ = ((l.v158 as i64), l.v164);
            let _ = (((l.v158 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), l.v171);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v31 = ((l.v169.wrapping_add(0_i64)) as u64);
            l.v120 = (l.v169.wrapping_add(1_i64));
            l.v118 = (l.v170 as i64);
            return Some(97);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v66 = (l.v59 as u32);
            let _ = sub_13c00c0(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, ((0_i64.wrapping_mul(((if ((l.v149 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v149 as i64))))).wrapping_add(1024_i64))]);
            return Some(if ((l.v171.wrapping_add(0_i64)) != -1_i64) { 164 } else { 166 });
        }
        164 => {
            let _ = (l.n, (l.v171.wrapping_add(2_i64)));
            l.v158 = (l.v171 as i128);
            let _ = sub_990dc0(&[0_i64, 0_i64, 0_i64]);
            l.v120 = (l.v179.wrapping_add(8_i64));
            l.v31 = (l.v179 as u64);
            l.v118 = (l.v179.wrapping_add(16_i64));
            return Some(97);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v67 = ((l.v171.wrapping_add(1_i64)) as u64);
            l.v69 = ((l.v171.wrapping_add(3_i64)) as u64);
            l.v68 = (l.v171.wrapping_add(2_i64));
            l.v51 = ((l.v138 as i64) as u64);
            l.v59 = (l.v66 as i64);
            return Some(176);
        }
        167 => {
            return Some(if ((l.size.wrapping_add(0_i64)) != 0_i64) { 168 } else { 174 });
        }
        168 => {
            let _ = ((((l.size.wrapping_add(0_i64)) as u32) as i64), l.v59);
            l.v67 = ((l.v62 as i64) as u64);
            l.v70 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v70 == 0_i64) { 169 } else { 173 });
        }
        169 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(170);
        }
        170 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(171);
        }
        171 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(144);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v68 = l.v70;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v69 = ((l.v67 as i64) as u64);
            l.v51 = ((l.v138 as i64) as u64);
            l.v59 = (((l.size.wrapping_add(0_i64)) as u32) as i64);
            return Some(175);
        }
        174 => {
            l.v68 = 1_i64;
            l.v67 = (0_i64 as u64);
            l.v69 = (0_i64 as u64);
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            let _ = ((l.n.wrapping_add(0_i64)), (l.v165 as i64));
            l.v158 = (l.v164 as i128);
            l.v50 = l.v166;
            l.v71 = l.v167;
            return Some(if ((l.v140 as i64) == l.v176) { 177 } else { 178 });
        }
        177 => {
            l.v147 = ((l.v69 as i64) as u64);
            let _ = ((((l.size.wrapping_add(0_i64)) as u32) as i64), l.v59);
            let _ = sub_193a20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v69 = ((l.v147 as i64) as u64);
            l.v59 = (((((l.v59 as i64) >> 8) << 8) | (((l.size.wrapping_add(0_i64)) as u8) as i64)));
            l.v51 = ((l.v138 as i64) as u64);
            l.v50 = l.v177;
            return Some(178);
        }
        178 => {
            l.v72 = (((l.v140 as i64).wrapping_add(1_i64)) as u64);
            l.v73 = ((l.v155.wrapping_add((l.v161.wrapping_add(l.v143)))) as u64);
            let _ = ((l.v71.wrapping_add((l.v50.wrapping_add(16_i64)))), (l.n.wrapping_add(0_i64)));
            let _ = ((l.v71.wrapping_add(l.v50)), (l.v158 as i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v71.wrapping_add((l.v50.wrapping_add(24_i64)))), (l.v67 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v71.wrapping_add((l.v50.wrapping_add(32_i64)))), l.v68);
            let _ = ((l.v71.wrapping_add((l.v50.wrapping_add(40_i64)))), (l.v69 as i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v71.wrapping_add((l.v50.wrapping_add(48_i64)))), l.v59);
            l.v178 = (((l.v140 as i64).wrapping_add(1_i64)) as u64);
            l.v23 = ((l.v71.wrapping_add(56_i64)) as u64);
            l.v49 = ((l.v73 as i64) as u64);
            l.v16 = (((l.v140 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v168 as i64) == ((l.v140 as i64).wrapping_add(1_i64))) { 179 } else { 181 });
        }
        179 => {
            l.v166 = l.v176;
            l.v124 = l.v177;
            return Some(190);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(67);
        }
        182 => {
            l.v11 = ((l.a1 as i64) as u64);
            l.v115 = malloc(&[0_i64]);
            return Some(if (l.v115 != 0_i64) { 183 } else { 185 });
        }
        183 => {
            l.v138 = (26_i64 as u64);
            l.v142 = l.v115;
            let _ = qmemcpy(&[l.v115, ("zip: bad central directory".as_ptr() as i64), 26_i64]);
            l.v31 = (26_i64 as u64);
            return Some(101);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(171);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(62);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v124 = 0_i64;
            l.v72 = (0_i64 as u64);
            l.v166 = 0_i64;
            return Some(190);
        }
        190 => {
            l.v141 = ((l.a1 as i64) as u64);
            let _ = sub_13d99b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v43 = ((l.v206 as i64) as i8);
            return Some(if ((l.v206 as i64) != -1_i64) { 191 } else { 203 });
        }
        191 => {
            l.v142 = l.v210;
            l.v138 = ((l.v211 as i64) as u64);
            l.v172 = ((l.v212 as i64) as i128);
            let _ = (l.v152, l.v207);
            let _ = ((l.v152.wrapping_add(3_i64)), (l.v207.wrapping_add(3_i64)));
            l.v148 = (((l.v208 as i64).wrapping_add(1_i64)) as u64);
            l.v33 = (l.v208 as i64);
            let _ = (l.size, (l.v209 as i64));
            return Some(if ((l.v72 as i64) != 0_i64) { 192 } else { 199 });
        }
        192 => {
            l.v74 = (56_i64.wrapping_mul((l.v72 as i64)));
            l.v75 = 0_i64;
            return Some(193);
        }
        193 => {
            return Some(if ((l.v124.wrapping_add(l.v75)) != 0_i64) { 194 } else { 195 });
        }
        194 => {
            let _ = free(&[(0_i64.wrapping_add((l.v75.wrapping_add(8_i64))))]);
            return Some(195);
        }
        195 => {
            return Some(if ((l.v124.wrapping_add((l.v75.wrapping_add(24_i64)))) != 0_i64) { 196 } else { 197 });
        }
        196 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = free(&[(0_i64.wrapping_add((l.v75.wrapping_add(32_i64))))]);
            return Some(197);
        }
        197 => {
            l.v75 = (l.v75 as i64).wrapping_add(56_i64);
            return Some(if (l.v74 != l.v75) { 193 } else { 198 });
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(if (l.v166 != 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part5(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = free(&[0_i64]);
            return Some(201);
        }
        201 => {
            l.a1 = ((l.v141 as i64) as u64);
            l.v76 = l.v154;
            return Some(425);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v170 = ((l.v209 as i64) as u64);
            let _ = (l.v169, (l.v208 as i64));
            l.v78 = ((l.v72 as i64) as u64);
            l.v79 = (l.v124.wrapping_add((56_i64.wrapping_mul((l.v72 as i64)))));
            l.v80 = l.v124;
            return Some(if ((l.v78 as i64) == 0_i64) { 204 } else { 218 });
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(if (l.v79 != l.v80) { 206 } else { 213 });
        }
        206 => {
            l.v116 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v79.wrapping_sub(l.v80)).wrapping_div(_d) } }) as u64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v117 = (l.v80.wrapping_add(32_i64));
            return Some(207);
        }
        207 => {
            return Some(if ((l.v117.wrapping_sub(4_i64)) != 0_i64) { 208 } else { 209 });
        }
        208 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v117.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(209);
        }
        209 => {
            return Some(if ((l.v117.wrapping_sub(1_i64)) != 0_i64) { 210 } else { 211 });
        }
        210 => {
            let _ = free(&[0_i64]);
            return Some(211);
        }
        211 => {
            l.v117 = (l.v117 as i64).wrapping_add(7_i64);
            l.v116 = (l.v116 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v116 as i64) != 0_i64) { 207 } else { 212 });
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(if (l.v166 != 0_i64) { 215 } else { 216 });
        }
        215 => {
            let _ = free(&[0_i64]);
            return Some(216);
        }
        216 => {
            l.v33 = (l.v169.wrapping_add(0_i64));
            l.v16 = ((l.v169.wrapping_add(1_i64)) as u64);
            l.v11 = ((l.v170 as i64) as u64);
            l.v31 = (-1_i64 as u64);
            l.a1 = ((l.v141 as i64) as u64);
            l.v32 = l.v154;
            return Some(113);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v193 = (l.v142.wrapping_add(16_i64));
            l.v80 = (l.v124.wrapping_add(56_i64));
            l.v81 = 1_i64;
            l.v33 = (l.v158 as i64);
            l.v180 = l.v79;
            return Some(219);
        }
        219 => {
            return Some(if true { 220 } else { 396 });
        }
        220 => {
            l.v150 = l.v81;
            l.v161 = (l.v80.wrapping_sub(7_i64));
            return Some(if (l.v161 == -1_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(205);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v144 = l.v80;
            l.v82 = (l.v80.wrapping_sub(56_i64));
            l.v83 = (l.v80.wrapping_sub(6_i64));
            l.v84 = (l.v82.wrapping_add(2_i64));
            l.v168 = ((l.v82.wrapping_add(3_i64)) as u64);
            l.v167 = (l.v82.wrapping_add(4_i64));
            l.v148 = ((l.v82.wrapping_add(5_i64)) as u64);
            l.src = l.v82;
            let _ = ((((l.size.wrapping_add(0_i64)) as u8) as i64), (l.v82.wrapping_add(48_i64)));
            let _ = sub_13d99b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v43 = (l.v194 as i8);
            return Some(if (l.v194 != 255_i64) { 224 } else { 228 });
        }
        224 => {
            l.v142 = l.v197;
            l.v138 = ((l.v198 as i64) as u64);
            l.v172 = ((l.v199 as i64) as i128);
            let _ = (l.v152, (l.v194.wrapping_add(1_i64)));
            let _ = ((l.v152.wrapping_add(3_i64)), (((l.v194 as u64) >> 32) as i64));
            l.v148 = (((l.v195 as i64).wrapping_add(1_i64)) as u64);
            l.v33 = (l.v195 as i64);
            let _ = (l.size, (l.v196 as i64));
            return Some(if (l.v161 != 0_i64) { 225 } else { 226 });
        }
        225 => {
            let _ = free(&[0_i64]);
            return Some(226);
        }
        226 => {
            return Some(388);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v87 = (l.v195 as i64);
            l.v190 = (l.v196 as i64);
            l.v189 = ((l.v195 as i64) as i128);
            let _ = ((l.v171.wrapping_add(0_i64)), l.v161);
            let _ = ((l.v171.wrapping_add(1_i64)), l.v83);
            let _ = ((l.v171.wrapping_add(2_i64)), l.v84);
            l.v88 = (l.v195 as i64);
            return Some(if (((l.v195 as i64) == -1_i64) || ((l.v195 as i64) == 0_i64)) { 229 } else { 231 });
        }
        229 => {
            return Some(63);
        }
        230 => {
            return Some(231);
        }
        231 => {
            l.v89 = ((l.v195 as i64).wrapping_add(1_i64));
            let _ = ((l.v195 as i64), l.v89);
            return Some(if (l.v89 == 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(16);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(if (((l.v88.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 235 } else { 237 });
        }
        235 => {
            return Some(236);
        }
        236 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(237);
        }
        237 => {
            let _ = ((l.v164.wrapping_add(0_i64)), l.v88);
            l.v90 = (l.v88.wrapping_add(3_i64));
            l.v156 = (sub_1e47030(&[0_i64]) as u32);
            l.v91 = l.v90;
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) == 0_i64) { 238 } else { 244 });
        }
        238 => {
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v151 = l.v88;
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 239 } else { 240 });
        }
        239 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part6(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_133dcc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ab70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e79010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v43 = (7_i64 as i8);
            return Some(if (l.v161 != 0_i64) { 241 } else { 242 });
        }
        241 => {
            let _ = free(&[0_i64]);
            return Some(242);
        }
        242 => {
            return Some(253);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v92 = (l.v88.wrapping_add(2_i64));
            return Some(if ((l.v92.wrapping_add(464_i64)) != l.v88) { 245 } else { 247 });
        }
        245 => {
            return Some(328);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v138 = ((((((l.v138 as i64) >> 32) << 32) | ((l.v190 as u32) as i64))) as u64);
            let _ = sub_1e48f20(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v92.wrapping_add(552_i64))]); 0_i64 }), (0_i64.wrapping_add(3_i64)), 0_i64]);
            l.v93 = (l.v88.wrapping_add(2_i64));
            let _ = sub_e79010(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(2_i64))]);
            return Some(if ((l.v158 as i64) != 255_i64) { 248 } else { 256 });
        }
        248 => {
            l.v43 = ((l.v158 as i64) as i8);
            let _ = ((l.v162.wrapping_add(3_i64)), DWORD1(&[(l.v158 as i64)]));
            let _ = (l.v162, ((l.v158 as i64).wrapping_add(1_i64)));
            l.v33 = ((l.v158 as i64).wrapping_add(1_i64));
            l.v148 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = (l.size, (l.n.wrapping_add(1_i64)));
            l.v142 = (l.n.wrapping_add(3_i64));
            l.v138 = ((l.n.wrapping_add(4_i64)) as u64);
            l.v191 = ((l.n.wrapping_add(5_i64)) as i128);
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v151 = l.v88;
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 249 } else { 250 });
        }
        249 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(250);
        }
        250 => {
            return Some(if (l.v161 != 0_i64) { 251 } else { 252 });
        }
        251 => {
            let _ = free(&[0_i64]);
            return Some(252);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            return Some(254);
        }
        254 => {
            let _ = (l.v152, l.v162);
            let _ = ((l.v152.wrapping_add(3_i64)), (l.v162.wrapping_add(3_i64)));
            l.v129 = ((l.v191 as i64) as i128);
            return Some(404);
        }
        255 => {
            return Some(256);
        }
        256 => {
            let _ = sub_133dcc0(&[0_i64, 0_i64, (0_i64.wrapping_add(2_i64))]);
            l.v94 = (((((l.v94 as i64) >> 8) << 8) | (((l.v158 as i64) as u8) as i64)));
            return Some(if ((l.v158 as i64) != 255_i64) { 257 } else { 259 });
        }
        257 => {
            return Some(291);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(if (sub_1e48150(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v93.wrapping_add(552_i64))]); 0_i64 }), 0_i64]) != 0_i64) { 260 } else { 265 });
        }
        260 => {
            l.v151 = l.v88;
            l.v33 = (0_i64.wrapping_add(2_i64));
            l.v128 = malloc(&[0_i64]);
            return Some(if (l.v128 == 0_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(350);
        }
        262 => {
            return Some(263);
        }
        263 => {
            let _ = qmemcpy(&[l.v128, ("attempt to modify a readonly table".as_ptr() as i64), 34_i64]);
            l.v148 = (l.v128 as u64);
            let _ = (l.size, 34_i64);
            l.v43 = (1_i64 as i8);
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            return Some(292);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v95 = (l.v88.wrapping_add(3_i64));
            return Some(if ((l.v88.wrapping_add(40_i64)) != 0_i64) { 266 } else { 270 });
        }
        266 => {
            return Some(if ((l.v93.wrapping_add(630_i64)) == 0_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(289);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(277);
        }
        270 => {
            let _ = (l.v179, 0_i64);
            let _ = sub_1e4ab70(&[0_i64, 0_i64]);
            return Some(if (l.v179 == 0_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(358);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(if ((l.v179.wrapping_add(8_i64)) != 0_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(289);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v96 = (sub_1e472d0(&[0_i64, 0_i64]) as i32);
            return Some(if ((l.v96 as i64) != 0_i64) { 278 } else { 288 });
        }
        278 => {
            return Some(if ((l.v96 as i64) != 5_i64) { 279 } else { 284 });
        }
        279 => {
            return Some(if ((l.v96 as i64) == 3_i64) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part7(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_133b510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d13e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e474c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = sub_1e47590(&[0_i64, 0_i64, 0_i64]);
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            let _ = sub_1e48440(&[0_i64, 0_i64]);
            return Some(297);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if (sub_1e474c0(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(282);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v94 = (l.v158 as i64);
            return Some(if ((l.v158 as i64) != 255_i64) { 290 } else { 296 });
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v151 = l.v88;
            let _ = ((l.v162.wrapping_add(3_i64)), DWORD1(&[(l.v158 as i64)]));
            let _ = (l.v162, ((l.v158 as i64).wrapping_add(1_i64)));
            l.v33 = ((l.v158 as i64).wrapping_add(1_i64));
            l.v148 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = (l.size, (l.n.wrapping_add(1_i64)));
            l.v142 = (l.n.wrapping_add(3_i64));
            l.v138 = ((l.n.wrapping_add(4_i64)) as u64);
            l.v191 = (_mm_loadu_si128(&[(l.n.wrapping_add(5_i64))]) as i128);
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            l.v43 = (l.v94 as i8);
            return Some(292);
        }
        292 => {
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 293 } else { 294 });
        }
        293 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(294);
        }
        294 => {
            return Some(254);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v98 = (sub_1e47030(&[0_i64]) as i32);
            l.v33 = (l.v158 as i64);
            return Some(if ((l.v156 as i64) > (l.v98 as i64)) { 298 } else { 300 });
        }
        298 => {
            let _ = (l.v179, ((l.v156 as i64).wrapping_sub((l.v98 as i64))));
            l.v136 = l.v179;
            return Some(381);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(if ((l.v156 as i64) < (l.v98 as i64)) { 301 } else { 302 });
        }
        301 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_sub((l.v98 as i64)))]);
            return Some(302);
        }
        302 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 303 } else { 304 });
        }
        303 => {
            l.v100 = (sub_13ccd50(&[0_i64]) as f64);
            return Some(304);
        }
        304 => {
            let _ = sub_133b510(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, ({ let _ = (0_i64, [(l.size.wrapping_add(0_i64))]); 0_i64 }), 0_i64]);
            l.v101 = ((l.v158 as i64) as i8);
            return Some(if ((l.v158 as i64) != 255_i64) { 305 } else { 308 });
        }
        305 => {
            l.v151 = l.v88;
            let _ = ((l.v152.wrapping_add(3_i64)), DWORD1(&[(l.v158 as i64)]));
            let _ = (l.v152, ((l.v158 as i64).wrapping_add(1_i64)));
            l.v33 = ((l.v158 as i64).wrapping_add(1_i64));
            l.v148 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = (l.size, (l.n.wrapping_add(1_i64)));
            l.v142 = (l.n.wrapping_add(3_i64));
            l.v138 = ((l.n.wrapping_add(4_i64)) as u64);
            l.v172 = ((l.n.wrapping_add(5_i64)) as i128);
            return Some(306);
        }
        306 => {
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            l.v43 = ((l.v101 as i64) as i8);
            return Some(405);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(if ((l.v193.wrapping_add(635_i64)) == 1_i64) { 309 } else { 311 });
        }
        309 => {
            return Some(442);
        }
        310 => {
            return Some(311);
        }
        311 => {
            let _ = sub_13d13e0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v101 = ((l.v183 as i64) as i8);
            return Some(if ((l.v183 as i64) != 255_i64) { 312 } else { 314 });
        }
        312 => {
            l.v151 = l.v88;
            l.v142 = l.v186;
            l.v138 = ((l.v187 as i64) as u64);
            l.v172 = ((l.v188 as i64) as i128);
            let _ = (l.v152, ((l.v183 as i64).wrapping_add(1_i64)));
            let _ = ((l.v152.wrapping_add(3_i64)), ((((l.v183 as i64) as u64) >> 32) as i64));
            l.v148 = (((l.v184 as i64).wrapping_add(1_i64)) as u64);
            l.v33 = (l.v184 as i64);
            let _ = (l.size, (l.v185 as i64));
            return Some(306);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(if (l.v88 == 0_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(63);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v102 = (l.v184 as i64);
            l.v103 = (l.v88.wrapping_add(1_i64));
            let _ = (l.v88, l.v103);
            return Some(if (l.v103 == 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(16);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part8(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d1770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4ab70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e79010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(if ((l.v93.wrapping_add(635_i64)) != 0_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(236);
        }
        322 => {
            return Some(323);
        }
        323 => {
            let _ = ((l.v164.wrapping_add(0_i64)), l.v88);
            l.v104 = (l.v88.wrapping_add(3_i64));
            l.v157 = (sub_1e47030(&[0_i64]) as u32);
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) == 0_i64) { 324 } else { 326 });
        }
        324 => {
            return Some(396);
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v105 = (l.v88.wrapping_add(2_i64));
            return Some(if ((l.v105.wrapping_add(464_i64)) != l.v88) { 327 } else { 329 });
        }
        327 => {
            return Some(328);
        }
        328 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(329);
        }
        329 => {
            l.v161 = l.v104;
            let _ = sub_1e48f20(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v105.wrapping_add(552_i64))]); 0_i64 }), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_e79010(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(2_i64))]);
            return Some(if ((l.v158 as i64) != 255_i64) { 330 } else { 338 });
        }
        330 => {
            l.v43 = ((l.v158 as i64) as i8);
            let _ = ((l.v163.wrapping_add(3_i64)), DWORD1(&[(l.v158 as i64)]));
            let _ = (l.v163, ((l.v158 as i64).wrapping_add(1_i64)));
            l.v33 = ((l.v158 as i64).wrapping_add(1_i64));
            l.v148 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = (l.size, (l.n.wrapping_add(1_i64)));
            l.v142 = (l.n.wrapping_add(3_i64));
            l.v138 = ((l.n.wrapping_add(4_i64)) as u64);
            l.v192 = ((l.n.wrapping_add(5_i64)) as i128);
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v151 = l.v88;
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 331 } else { 332 });
        }
        331 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(332);
        }
        332 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v102 != -1_i64) { 333 } else { 336 });
        }
        333 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 334 } else { 335 });
        }
        334 => {
            let _ = free(&[0_i64]);
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            return Some(403);
        }
        337 => {
            return Some(338);
        }
        338 => {
            let _ = ((l.v179.wrapping_add(23_i64)), (l.v185 as i64));
            let _ = ((l.v179.wrapping_add(7_i64)), (l.v184 as i64));
            let _ = ((((l.v171.wrapping_add(0_i64)) as u8) as i64), 6_i64);
            let _ = ((l.v171.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.v179.wrapping_add(15_i64))]));
            let _ = ((l.v171.wrapping_add(1_i64)), l.v179);
            let _ = sub_13d1770(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e78350(&[0_i64]);
            return Some(if ((l.v158 as i64) != 255_i64) { 339 } else { 341 });
        }
        339 => {
            l.v151 = l.v88;
            let _ = ((l.v163.wrapping_add(3_i64)), DWORD1(&[(l.v158 as i64)]));
            let _ = (l.v163, ((l.v158 as i64).wrapping_add(1_i64)));
            l.v33 = ((l.v158 as i64).wrapping_add(1_i64));
            l.v148 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = (l.size, (l.n.wrapping_add(1_i64)));
            l.v142 = (l.n.wrapping_add(3_i64));
            l.v138 = ((l.n.wrapping_add(4_i64)) as u64);
            l.v192 = (_mm_loadu_si128(&[(l.n.wrapping_add(5_i64))]) as i128);
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            l.v43 = ((l.v158 as i64) as i8);
            l.v107 = l.v161;
            return Some(345);
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v106 = (sub_1e48150(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v93.wrapping_add(552_i64))]); 0_i64 }), 0_i64]) as i32);
            l.v107 = l.v161;
            return Some(if ((l.v106 as i64) != 0_i64) { 342 } else { 351 });
        }
        342 => {
            l.v151 = l.v88;
            l.v33 = (0_i64.wrapping_add(2_i64));
            l.v130 = malloc(&[0_i64]);
            return Some(if (l.v130 != 0_i64) { 343 } else { 349 });
        }
        343 => {
            let _ = qmemcpy(&[l.v130, ("attempt to modify a readonly table".as_ptr() as i64), 34_i64]);
            l.v148 = (l.v130 as u64);
            let _ = (l.size, 34_i64);
            l.v43 = (1_i64 as i8);
            return Some(344);
        }
        344 => {
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            return Some(345);
        }
        345 => {
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 346 } else { 347 });
        }
        346 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(347);
        }
        347 => {
            return Some(403);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v137 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_172823(&[0_i64]);
            return Some(351);
        }
        351 => {
            l.v108 = (l.v88.wrapping_add(3_i64));
            return Some(if ((l.v88.wrapping_add(40_i64)) != 0_i64) { 352 } else { 356 });
        }
        352 => {
            return Some(if ((l.v93.wrapping_add(630_i64)) == 0_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(375);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(363);
        }
        356 => {
            let _ = ((l.v171.wrapping_add(0_i64)), 0_i64);
            let _ = sub_1e4ab70(&[0_i64, 0_i64]);
            return Some(if ((l.v171.wrapping_add(0_i64)) == 0_i64) { 357 } else { 359 });
        }
        357 => {
            return Some(358);
        }
        358 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(359);
        }
        359 => {
            return Some(if (((l.v171.wrapping_add(0_i64)).wrapping_add(8_i64)) != 0_i64) { 360 } else { 362 });
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part9(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_135cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e474c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e492a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(375);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            l.v109 = (sub_1e472d0(&[0_i64, 0_i64]) as i32);
            return Some(if ((l.v109 as i64) != 0_i64) { 364 } else { 374 });
        }
        364 => {
            return Some(if ((l.v109 as i64) != 5_i64) { 365 } else { 370 });
        }
        365 => {
            return Some(if ((l.v109 as i64) == 3_i64) { 366 } else { 367 });
        }
        366 => {
            let _ = sub_1e47590(&[0_i64, 0_i64, 0_i64]);
            return Some(367);
        }
        367 => {
            return Some(368);
        }
        368 => {
            let _ = sub_1e48440(&[0_i64, 0_i64]);
            return Some(379);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(if (sub_1e474c0(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 371 } else { 373 });
        }
        371 => {
            return Some(368);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v43 = ((l.v158 as i64) as i8);
            return Some(if ((l.v158 as i64) != 255_i64) { 376 } else { 378 });
        }
        376 => {
            l.v151 = l.v88;
            let _ = ((l.v163.wrapping_add(3_i64)), DWORD1(&[(l.v158 as i64)]));
            let _ = (l.v163, ((l.v158 as i64).wrapping_add(1_i64)));
            l.v33 = ((l.v158 as i64).wrapping_add(1_i64));
            l.v148 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = (l.size, (l.n.wrapping_add(1_i64)));
            l.v142 = (l.n.wrapping_add(3_i64));
            l.v138 = ((l.n.wrapping_add(4_i64)) as u64);
            l.v192 = (_mm_loadu_si128(&[(l.n.wrapping_add(5_i64))]) as i128);
            return Some(344);
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(379);
        }
        379 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v112 = (sub_1e47030(&[0_i64]) as i32);
            l.v33 = (l.v158 as i64);
            return Some(if ((l.v157 as i64) > (l.v112 as i64)) { 380 } else { 382 });
        }
        380 => {
            let _ = ((((l.v171.wrapping_add(0_i64)) as u32) as i64), ((l.v157 as i64).wrapping_sub((l.v112 as i64))));
            l.v136 = l.v171;
            return Some(381);
        }
        381 => {
            let _ = ((l.v158 as i64), l.v136);
            let _ = (((l.v158 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(382);
        }
        382 => {
            return Some(if ((l.v157 as i64) < (l.v112 as i64)) { 383 } else { 384 });
        }
        383 => {
            let _ = sub_1e492a0(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_sub((l.v112 as i64)))]);
            return Some(384);
        }
        384 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 385 } else { 386 });
        }
        385 => {
            l.v114 = (sub_13ccd50(&[0_i64]) as f64);
            return Some(386);
        }
        386 => {
            let _ = sub_135cca0(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v43 = ((l.v158 as i64) as i8);
            return Some(if ((l.v158 as i64) != 255_i64) { 387 } else { 390 });
        }
        387 => {
            let _ = ((l.v152.wrapping_add(3_i64)), DWORD1(&[(l.v158 as i64)]));
            let _ = (l.v152, ((l.v158 as i64).wrapping_add(1_i64)));
            l.v33 = ((l.v158 as i64).wrapping_add(1_i64));
            l.v148 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = (l.size, (l.n.wrapping_add(1_i64)));
            l.v142 = (l.n.wrapping_add(3_i64));
            l.v138 = ((l.n.wrapping_add(4_i64)) as u64);
            l.v172 = ((l.n.wrapping_add(5_i64)) as i128);
            return Some(388);
        }
        388 => {
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            return Some(408);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(if ((l.v168 as i64) != 0_i64) { 391 } else { 392 });
        }
        391 => {
            let _ = free(&[0_i64]);
            return Some(392);
        }
        392 => {
            l.v81 = (l.v150.wrapping_add(1_i64));
            l.v79 = l.v180;
            l.v80 = (l.v144.wrapping_add(56_i64));
            return Some(if ((l.src.wrapping_add(56_i64)) == l.v180) { 393 } else { 395 });
        }
        393 => {
            return Some(214);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(219);
        }
        396 => {
            let _ = sub_13eb950(&[0_i64, 0_i64, 0_i64]);
            l.v151 = l.v88;
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 397 } else { 398 });
        }
        397 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(398);
        }
        398 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v102 != -1_i64) { 399 } else { 402 });
        }
        399 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part10(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdeb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = free(&[0_i64]);
            return Some(401);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.a1 = ((l.v141 as i64) as u64);
            l.v125 = l.v144;
            l.v43 = (7_i64 as i8);
            return Some(403);
        }
        403 => {
            let _ = ((l.v152.wrapping_add(3_i64)), (l.v163.wrapping_add(3_i64)));
            let _ = (l.v152, l.v163);
            l.v129 = ((l.v192 as i64) as i128);
            return Some(404);
        }
        404 => {
            l.v172 = ((l.v129 as i64) as i128);
            return Some(405);
        }
        405 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 406 } else { 407 });
        }
        406 => {
            let _ = free(&[0_i64]);
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(if ((l.v168 as i64) != 0_i64) { 409 } else { 410 });
        }
        409 => {
            let _ = free(&[0_i64]);
            return Some(410);
        }
        410 => {
            return Some(if (l.v180 != l.v125) { 411 } else { 418 });
        }
        411 => {
            l.v131 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v180.wrapping_sub(l.v125)).wrapping_div(_d) } }) as u64);
            l.v132 = (l.v125.wrapping_add(4_i64));
            return Some(412);
        }
        412 => {
            return Some(if ((l.v132.wrapping_sub(4_i64)) != 0_i64) { 413 } else { 414 });
        }
        413 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v132.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(414);
        }
        414 => {
            return Some(if ((l.v132.wrapping_sub(1_i64)) != 0_i64) { 415 } else { 416 });
        }
        415 => {
            let _ = free(&[0_i64]);
            return Some(416);
        }
        416 => {
            l.v132 = (l.v132 as i64).wrapping_add(7_i64);
            l.v131 = (l.v131 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v131 as i64) != 0_i64) { 412 } else { 417 });
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(if (l.v166 != 0_i64) { 419 } else { 420 });
        }
        419 => {
            let _ = free(&[0_i64]);
            return Some(420);
        }
        420 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v133 = (l.v169.wrapping_add(0_i64));
            l.v76 = l.v154;
            return Some(if ((l.v169.wrapping_add(0_i64)) != -1_i64) { 421 } else { 424 });
        }
        421 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 422 } else { 423 });
        }
        422 => {
            let _ = free(&[0_i64]);
            return Some(423);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(425);
        }
        425 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v134 = l.ptr;
            return Some(if (l.ptr != -1_i64) { 426 } else { 429 });
        }
        426 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 427 } else { 428 });
        }
        427 => {
            let _ = free(&[0_i64]);
            return Some(428);
        }
        428 => {
            return Some(429);
        }
        429 => {
            l.v37 = ((l.v148 as i64) as u64);
            return Some(if ((l.v145 as i64) != 0_i64) { 430 } else { 443 });
        }
        430 => {
            return Some(if (((l.v76.wrapping_add(2_i64)).wrapping_add(635_i64)) == 0_i64) { 431 } else { 441 });
        }
        431 => {
            l.v135 = (l.v76.wrapping_add(4_i64));
            return Some(if (l.v135 == 0_i64) { 432 } else { 433 });
        }
        432 => {
            l.v135 = (l.v154.wrapping_add(3_i64));
            return Some(433);
        }
        433 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 434 } else { 438 });
        }
        434 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v76 = l.v154;
            l.v37 = ((l.v148 as i64) as u64);
            return Some(if ((l.v158 as i64) == 255_i64) { 435 } else { 437 });
        }
        435 => {
            return Some(444);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(439);
        }
        438 => {
            l.v158 = ((((((l.v158 as i64) >> 8) << 8) | ((7_i64 as u8) as i64))) as i128);
            l.v76 = l.v154;
            l.v37 = ((l.v148 as i64) as u64);
            return Some(439);
        }
        439 => {
            let _ = sub_13cdeb0(&[0_i64]);
            return Some(444);
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part11(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_133dcc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d1770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(442);
        }
        442 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 445 } else { 446 });
        }
        445 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(446);
        }
        446 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v36 = (l.v182.wrapping_add(0_i64));
            return Some(if ((l.v182.wrapping_add(0_i64)) != -1_i64) { 447 } else { 451 });
        }
        447 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 448 } else { 450 });
        }
        448 => {
            return Some(449);
        }
        449 => {
            let _ = free(&[0_i64]);
            return Some(450);
        }
        450 => {
            return Some(451);
        }
        451 => {
            return Some(if ((l.v43 as i64) != -1_i64) { 452 } else { 454 });
        }
        452 => {
            let _ = (((l.a1 as i64).wrapping_add(4_i64)), (l.v152.wrapping_add(3_i64)));
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), l.v152);
            let _ = (((l.a1 as i64).wrapping_add(56_i64)), (l.v172 as i64));
            let _ = ((l.a1 as i64), (l.v43 as i64));
            let _ = (((l.a1 as i64).wrapping_add(8_i64)), l.v33);
            let _ = (((l.a1 as i64).wrapping_add(16_i64)), (l.v37 as i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = (((l.a1 as i64).wrapping_add(24_i64)), _mm_load_si128(&[l.size]));
            let _ = (((l.a1 as i64).wrapping_add(40_i64)), l.v142);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.a1 as i64).wrapping_add(48_i64)), (l.v138 as i64));
            l._ret = ((l.a1 as i64) as u64);
            return None;
        }
        453 => {
            return Some(454);
        }
        454 => {
            l.si128 = (_mm_load_si128(&[l.size]) as i128);
            l.v11 = (((l.si128 as i64).wrapping_add(0_i64)) as u64);
            l.v31 = ((_mm_shuffle_epi32(&[(l.si128 as i64), 238_i64]).wrapping_add(0_i64)) as u64);
            return Some(455);
        }
        455 => {
            l.v194 = l.v33;
            let _ = ((l.v195 as i64), (l.v37 as i64));
            let _ = (((l.v195 as i64).wrapping_add(1_i64)), (l.v11 as i64));
            return Some(if (sub_1e46ef0(&[(0_i64.wrapping_add(1_i64)), 0_i64]) != 0_i64) { 456 } else { 472 });
        }
        456 => {
            return Some(if (l.v33 != 0_i64) { 457 } else { 463 });
        }
        457 => {
            let _ = (((l.v184 as i64).wrapping_add(1_i64)), (l.v37 as i64));
            let _ = ((l.v185 as i64), (l.v11 as i64));
            l.v183 = ((((((l.v183 as i64) >> 8) << 8) | ((7_i64 as u8) as i64))) as u64);
            let _ = ((l.v184 as i64), l.v33);
            l.v38 = l.v174;
            let _ = sub_13d1770(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e78350(&[0_i64]);
            l.v39 = ((l.v158 as i64) as i8);
            return Some(if ((l.v158 as i64) != 255_i64) { 458 } else { 462 });
        }
        458 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = (((l.a1 as i64).wrapping_add(64_i64)), (l.n.wrapping_add(6_i64)));
            l.v40 = (_mm_loadu_si128(&[((l.v158 as i64).wrapping_add(1_i64))]) as i128);
            l.v41 = (_mm_loadu_si128(&[(l.n.wrapping_add(1_i64))]) as i128);
            l.v42 = (((l.n.wrapping_add(2_i64)).wrapping_add(1_i64)) as i128);
            let _ = (((l.a1 as i64).wrapping_add(49_i64)), ((l.n.wrapping_add(4_i64)).wrapping_add(1_i64)));
            let _ = (((l.a1 as i64).wrapping_add(33_i64)), (l.v42 as i64));
            let _ = (((l.a1 as i64).wrapping_add(17_i64)), (l.v41 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (l.v40 as i64));
            let _ = ((l.a1 as i64), (l.v39 as i64));
            return Some(if (((l.v31 as i64).wrapping_sub(1_i64)) <= -3_i64) { 459 } else { 460 });
        }
        459 => {
            let _ = free(&[0_i64]);
            return Some(460);
        }
        460 => {
            l._ret = ((l.a1 as i64) as u64);
            return None;
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(464);
        }
        463 => {
            l.v38 = l.v174;
            let _ = sub_1e490f0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(464);
        }
        464 => {
            l.v183 = ((l.v31 as i64) as u64);
            let _ = ((l.v184 as i64), l.v142);
            let _ = (((l.v184 as i64).wrapping_add(1_i64)), (l.v138 as i64));
            return Some(if ((l.v31 as i64) == -1_i64) { 465 } else { 466 });
        }
        465 => {
            let _ = sub_1e490f0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(470);
        }
        466 => {
            let _ = sub_133dcc0(&[0_i64, 0_i64, 0_i64]);
            l.v44 = ((l.v158 as i64) as i8);
            return Some(if ((l.v158 as i64) != 255_i64) { 467 } else { 469 });
        }
        467 => {
            let _ = (((l.a1 as i64).wrapping_add(3_i64)), (((((l.v158 as i64) as u64) >> 24) as u8) as i64));
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), ((l.v158 as i64).wrapping_add(1_i64)));
            l.v45 = (DWORD1(&[(l.v158 as i64)]) as i32);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = (((l.a1 as i64).wrapping_add(24_i64)), (l.n.wrapping_add(1_i64)));
            let _ = (((l.a1 as i64).wrapping_add(40_i64)), (l.n.wrapping_add(3_i64)));
            let _ = (((l.a1 as i64).wrapping_add(56_i64)), (l.n.wrapping_add(5_i64)));
            let _ = (((l.a1 as i64).wrapping_add(8_i64)), _mm_loadu_si128(&[((l.v158 as i64).wrapping_add(8_i64))]));
            let _ = ((l.a1 as i64), (l.v44 as i64));
            let _ = (((l.a1 as i64).wrapping_add(4_i64)), (l.v45 as i64));
            l._ret = ((l.a1 as i64) as u64);
            return None;
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            let _ = (((l.a1 as i64).wrapping_add(4_i64)), 2_i64);
            let _ = ((l.a1 as i64), -1_i64);
            l._ret = ((l.a1 as i64) as u64);
            return None;
        }
        471 => {
            return Some(472);
        }
        472 => {
            let _ = ((l.a1 as i64), 7_i64);
            return Some(if (((l.v31 as i64).wrapping_sub(1_i64)) <= -3_i64) { 473 } else { 474 });
        }
        473 => {
            let _ = free(&[0_i64]);
            l.v33 = l.v194;
            return Some(474);
        }
        474 => {
            return Some(if (l.v33 != 0_i64) { 475 } else { 480 });
        }
        475 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v33 != -1_i64) { 476 } else { 479 });
        }
        476 => {
            l.v15 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) != 0_i64) { 477 } else { 478 });
        }
        477 => {
            let _ = free(&[0_i64]);
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0x135ac60 | source=crates/kr-assets/src/zip.rs:17 | blocks=480..482
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_135ac60_part12(l: &mut Locals135AC60, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            l._ret = ((l.a1 as i64) as u64);
            return None;
        }
        481 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x135ac60 | size=8244B | source=crates/kr-assets/src/zip.rs:17
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_135ac60(mut a1: u64, mut a2: i64, mut a3: i64, mut a4: u32) -> u64 {
    let mut l = Locals135AC60 {
        a1,
        a2,
        a3,
        a4,
        n: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        size: 0_i64,
        src: 0_i64,
        v10: 0_u64,
        v100: 0.0_f64,
        v101: 0_i8,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i32,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i32,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i32,
        v113: 0_i64,
        v114: 0.0_f64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i128,
        v13: 0_i8,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0.0_f64,
        v138: 0_u64,
        v139: 0_u64,
        v14: 0_i64,
        v140: 0_u64,
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i8,
        v146: 0_i64,
        v147: 0_u64,
        v148: 0_u64,
        v149: 0_i32,
        v15: false,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_u32,
        v157: 0_u32,
        v158: 0_i128,
        v16: 0_u64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_u64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0_i64,
        v172: 0_i128,
        v174: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_u64,
        v179: 0_i64,
        v18: 0_u64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_u64,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i64,
        v187: 0_u64,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_u64,
        v190: 0_i64,
        v191: 0_i128,
        v192: 0_i128,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i128,
        v196: 0_i128,
        v197: 0_i64,
        v198: 0_u64,
        v199: 0_i128,
        v20: 0_i64,
        v200: 0_u64,
        v201: 0_u64,
        v202: 0_i64,
        v203: 0_i32,
        v204: 0_u64,
        v205: 0_i8,
        v206: 0_i8,
        v207: 0_i64,
        v208: 0_i128,
        v209: 0_i128,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_u64,
        v212: 0_i128,
        v213: 0_i8,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i64,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i32,
        v27: 0_u64,
        v28: 0_u64,
        v29: 0_i32,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_i8,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i8,
        v44: 0_i8,
        v45: 0_i32,
        v46: 0_i64,
        v48: 0_u64,
        v49: 0_u64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_u64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i8,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_u32,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_u64,
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_u64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i32,
        v97: 0_i64,
        v98: 0_i32,
        v99: 0_i64,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_135ac60_part0(&mut l, _pc),
            1 => sub_135ac60_part1(&mut l, _pc),
            2 => sub_135ac60_part2(&mut l, _pc),
            3 => sub_135ac60_part3(&mut l, _pc),
            4 => sub_135ac60_part4(&mut l, _pc),
            5 => sub_135ac60_part5(&mut l, _pc),
            6 => sub_135ac60_part6(&mut l, _pc),
            7 => sub_135ac60_part7(&mut l, _pc),
            8 => sub_135ac60_part8(&mut l, _pc),
            9 => sub_135ac60_part9(&mut l, _pc),
            10 => sub_135ac60_part10(&mut l, _pc),
            11 => sub_135ac60_part11(&mut l, _pc),
            12 => sub_135ac60_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
