// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/battlepass.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xdee9e8 | source=crates/kr-services/src/battlepass.rs:93 | blocks=278 | chunks=7
#[allow(dead_code)]
struct LocalsDEE9E8 {
    a1: i64,
    a2: i64,
    i: i64,
    j: i64,
    v10: i128,
    v100: f64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i8,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: f64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i128,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i32,
    v127: f64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: u32,
    v136: i32,
    v137: i32,
    v138: u32,
    v139: i8,
    v14: i128,
    v140: u32,
    v141: i64,
    v142: u64,
    v143: u64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: u8,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: u32,
    v157: i32,
    v158: u32,
    v159: u32,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: f64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: u64,
    v168: u32,
    v169: i32,
    v17: i64,
    v170: u32,
    v171: i32,
    v172: u32,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: u32,
    v178: i32,
    v179: u32,
    v18: i64,
    v180: u32,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: u32,
    v186: i32,
    v187: i32,
    v188: u32,
    v189: i8,
    v19: i64,
    v190: u32,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: f64,
    v196: f64,
    v197: i64,
    v198: i64,
    v20: i128,
    v201: i128,
    v202: i128,
    v203: i128,
    v204: i128,
    v205: u64,
    v206: i64,
    v207: f64,
    v208: f64,
    v209: f64,
    v21: i64,
    v210: f64,
    v211: f64,
    v212: i64,
    v213: i32,
    v214: i64,
    v215: i32,
    v216: f64,
    v217: f64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: f64,
    v222: f64,
    v223: f64,
    v224: f64,
    v225: f64,
    v226: i64,
    v227: u64,
    v228: u64,
    v229: i64,
    v23: i64,
    v230: i128,
    v231: i64,
    v232: i128,
    v233: i64,
    v234: i128,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i32,
    v239: i8,
    v24: i64,
    v240: f64,
    v241: i64,
    v242: i64,
    v243: i128,
    v244: i64,
    v245: i128,
    v246: i128,
    v247: i64,
    v248: i64,
    v249: i32,
    v25: i64,
    v250: i8,
    v251: i64,
    v252: i64,
    v253: i128,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i32,
    v266: i8,
    v267: i64,
    v268: i64,
    v269: u64,
    v27: i64,
    v270: i64,
    v271: i128,
    v272: i64,
    v273: i64,
    v274: i32,
    v275: i8,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: f64,
    v28: i8,
    v280: i64,
    v281: u64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i32,
    v288: i8,
    v29: i64,
    v30: i8,
    v31: f64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i128,
    v38: i64,
    v39: u64,
    v4: i32,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: u64,
    v52: i64,
    v53: i128,
    v54: u64,
    v55: u64,
    v56: i64,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i8,
    v65: i8,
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
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: f64,
    v84: i8,
    v85: i64,
    v86: i128,
    v87: i64,
    v88: i64,
    v89: i8,
    v9: i64,
    v90: i64,
    v91: bool,
    v92: i8,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/7 | addr=0xdee9e8 | source=crates/kr-services/src/battlepass.rs:93 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_dee9e8_part0(l: &mut LocalsDEE9E8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3407 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df0efb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df0fe8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df1ce7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = sub_13120b0(&[l.a1]);
            let _ = ((l.a1.wrapping_add(60_i64)), 1_i64);
            l.v4 = ((l.a1.wrapping_add(56_i64)) as i32);
            l.v231 = l.a1;
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v5 = (l.a1.wrapping_add(32_i64));
            let _ = sub_130e130(&[0_i64, 0_i64]);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v252 = (l.a2.wrapping_add(24_i64));
            return Some(if ((l.a2.wrapping_add(48_i64)) != 0_i64) { 1 } else { 172 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(40_i64)) != 0_i64) { 2 } else { 171 });
        }
        2 => {
            return Some(if (((l.a2.wrapping_add(32_i64)).wrapping_add(3936_i64)) != 255_i64) { 3 } else { 31 });
        }
        3 => {
            l.v6 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if ((l.v6 != 0_i64) && (l.v6 == 4_i64)) { 4 } else { 30 });
        }
        4 => {
            l.v7 = (l.v6.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v8 = (l.v7.wrapping_add((32_i64.wrapping_mul((l.v6.wrapping_add(24_i64))))));
            let _ = ((l.v246 as i64), l.v7);
            let _ = (((l.v246 as i64).wrapping_add(1_i64)), l.v8);
            let _ = sub_df1ce7(&[0_i64]);
            return Some(if ((((l.v229.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 5 } else { 6 });
        }
        5 => {
            l.v11 = 8_i64;
            l.v96 = 0_i64;
            l.v97 = (0_i64 as u64);
            return Some(19);
        }
        6 => {
            l.v9 = 1_i64;
            let _ = ((l.v10 as i64), sub_cd54bf(&[0_i64, 0_i64]));
            l.v11 = ((l.v10 as i64).wrapping_add(1_i64));
            let _ = qmemcpy(&[((l.v10 as i64).wrapping_add(1_i64)), l.v229, 0_i64]);
            let _ = (l.v236, (l.v10 as i64));
            let _ = ((l.v236.wrapping_add(2_i64)), 1_i64);
            let _ = (l.v264, (l.v246 as i64));
            l.i = 0_i64;
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 15 });
        }
        8 => {
            let _ = sub_df1ce7(&[0_i64]);
            return Some(if ((l.v257.wrapping_add(0_i64)) == 255_i64) { 10 } else { 12 });
        }
        9 => {
            l.i = (l.i as i64).wrapping_add(32_i64);
            return Some(7);
        }
        10 => {
            return Some(15);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v13 = l.v9;
            return Some(if (l.v9 == (l.v236.wrapping_add(0_i64))) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_ef0d90(&[0_i64, 0_i64]);
            l.v13 = l.v9;
            l.v11 = (l.v236.wrapping_add(1_i64));
            return Some(14);
        }
        14 => {
            l.v14 = (l.v257 as i128);
            let _ = ((l.i.wrapping_add((l.v11.wrapping_add(48_i64)))), (l.v257.wrapping_add(16_i64)));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.i.wrapping_add((l.v11.wrapping_add(32_i64)))), (l.v14 as i64));
            l.v9 = (l.v13.wrapping_add(1_i64));
            let _ = ((l.v236.wrapping_add(2_i64)), (l.v13.wrapping_add(1_i64)));
            return Some(7);
        }
        15 => {
            l.v96 = (l.v236.wrapping_add(0_i64));
            l.v97 = (l.v9 as u64);
            return Some(if ((l.v236.wrapping_add(0_i64)) == -1_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(32);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v267 = l.v96;
            l.v268 = l.v11;
            l.v269 = ((l.v97 as i64) as u64);
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), (l.v97 as i64));
            return Some(if ((l.v97 as i64) >= 2_i64) { 20 } else { 28 });
        }
        20 => {
            return Some(if ((l.v97 as i64) >= 21_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_df0efb(&[0_i64, 0_i64]);
            return Some(27);
        }
        22 => {
            l.j = 32_i64;
            return Some(23);
        }
        23 => {
            return Some(if ((32_i64.wrapping_mul((l.v97 as i64))) != l.j) { 24 } else { 26 });
        }
        24 => {
            let _ = sub_df0fe8(&[0_i64, (0_i64.wrapping_add(l.v11))]);
            return Some(23);
        }
        25 => {
            l.j = (l.j as i64).wrapping_add(32_i64);
            return Some(23);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(33);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v267 = 0_i64;
            l.v268 = 8_i64;
            l.v269 = (0_i64 as u64);
            l.v11 = 8_i64;
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(33);
        }
        33 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v239 = (1_i64 as i8);
            l.v98 = l.v237;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v229.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v99 = (l.v229.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3450(&[0_i64, (0_i64.wrapping_add(18_i64)), 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v288 = (1_i64 as i8);
            l.v220 = l.v286;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v100 as i64), (l.v11.wrapping_add((32_i64.wrapping_mul(((l.v245 as i64).wrapping_add(0_i64)))))));
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), (l.v100 as i64));
            return Some(34);
        }
        34 => {
            return Some(if true { 35 } else { 168 });
        }
        35 => {
            return Some(if (l.v11 == (l.v100 as i64)) { 37 } else { 39 });
        }
        36 => {
            l.v100 = (((l.v245 as i64).wrapping_add(0_i64)) as f64);
            return Some(34);
        }
        37 => {
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_cd6a53(&[0_i64]);
            return Some(276);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v101 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v101 == 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0xdee9e8 | source=crates/kr-services/src/battlepass.rs:93 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_dee9e8_part1(l: &mut LocalsDEE9E8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a376e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6dcd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a097 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a0ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f31e85 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v101 = 0_i64;
            return Some(41);
        }
        41 => {
            let _ = sub_a06f70(&[0_i64, 0_i64]);
            l.v102 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v102 != 0_i64) { 42 } else { 45 });
        }
        42 => {
            l.v103 = l.v102;
            return Some(if (sub_cf6ddb(&[0_i64]) == 0_i64) { 43 } else { 44 });
        }
        43 => {
            l.v103 = 0_i64;
            return Some(44);
        }
        44 => {
            return Some(46);
        }
        45 => {
            l.v103 = 0_i64;
            return Some(46);
        }
        46 => {
            let _ = sub_cf6dcd(&[0_i64, 0_i64]);
            return Some(if (l.v257 == -1_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            return Some(49);
        }
        48 => {
            let _ = qmemcpy(&[l.v263, l.v257, 24_i64]);
            return Some(49);
        }
        49 => {
            let _ = ((l.v229.wrapping_add(0_i64)), l.v263);
            let _ = ((l.v229.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            l.v104 = (l.v257.wrapping_add(8_i64));
            let _ = sub_a376e0(&[0_i64, (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64)), 0_i64, 0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v105 = sub_177ccd0(&[0_i64, 0_i64]);
            l.v106 = (sub_d00bc3(&[0_i64]) as i8);
            l.v107 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v107 != 0_i64) { 50 } else { 53 });
        }
        50 => {
            l.v108 = l.v107;
            return Some(if (sub_cf6ddb(&[0_i64]) == 0_i64) { 51 } else { 52 });
        }
        51 => {
            l.v108 = 0_i64;
            return Some(52);
        }
        52 => {
            return Some(54);
        }
        53 => {
            l.v108 = 0_i64;
            return Some(54);
        }
        54 => {
            return Some(if ((sub_d0a0ab(&[0_i64]) & 1_i64) == 0_i64) { 55 } else { 56 });
        }
        55 => {
            l.v109 = 0_i64;
            return Some(56);
        }
        56 => {
            let _ = ((l.v230 as i64), l.v109);
            l.v110 = (if (sub_177ccd0(&[0_i64, 0_i64]) != 0_i64) { sub_177ccd0(&[0_i64, 0_i64]) } else { 0_i64 });
            let _ = sub_d0a097(&[0_i64]);
            l.v111 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v111 != 0_i64) { 57 } else { 60 });
        }
        57 => {
            l.v112 = l.v111;
            return Some(if (sub_cf6ddb(&[0_i64]) == 0_i64) { 58 } else { 59 });
        }
        58 => {
            l.v112 = 0_i64;
            return Some(59);
        }
        59 => {
            return Some(61);
        }
        60 => {
            l.v112 = 0_i64;
            return Some(61);
        }
        61 => {
            return Some(if ((sub_d0a0ab(&[0_i64]) & 1_i64) == 0_i64) { 62 } else { 63 });
        }
        62 => {
            l.v113 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(63);
        }
        63 => {
            l.v211 = ((l.v113 as i64) as f64);
            l.v114 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v114 == 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(168);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v115 = l.v114;
            return Some(if (sub_cf6ddb(&[0_i64]) == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(168);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v116 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v116 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(169);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v117 = l.v116;
            return Some(if (sub_cf6ddb(&[0_i64]) == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(169);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(if (l.v117 == 4_i64) { 76 } else { 77 });
        }
        76 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = sub_f31e85(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v117.wrapping_add(16_i64))]); 0_i64 }), (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v117.wrapping_add(16_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v117.wrapping_add(24_i64))))))]);
            return Some(92);
        }
        77 => {
            return Some(if (l.v117 == 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(169);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0xdee9e8 | source=crates/kr-services/src/battlepass.rs:93 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_dee9e8_part2(l: &mut LocalsDEE9E8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1310d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13147d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13148d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1315470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_184b37e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf304b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3407 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf36ee = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5b55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6d5f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_dcf832 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_dd3c6f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_deb6e4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df0ec8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df0fa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df0fe1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df53c4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_a06f70(&[0_i64, 0_i64]);
            l.v118 = ((l.v271 as i64).wrapping_add(1_i64));
            let _ = sub_df0ec8(&[0_i64, ({ let _ = (0_i64, [((l.v271 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            let _ = sub_df53c4(&[0_i64, 0_i64]);
            return Some(if (l.v264 == -1_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = ((l.v232 as i64), 0_i64);
            let _ = (((l.v232 as i64).wrapping_add(1_i64)), 8_i64);
            l.v233 = 0_i64;
            return Some(91);
        }
        82 => {
            let _ = ((l.v119 as i64), sub_cd54bf(&[0_i64, 0_i64]));
            l.v120 = ((l.v119 as i64).wrapping_add(1_i64));
            let _ = qmemcpy(&[((l.v119 as i64).wrapping_add(1_i64)), l.v264, 24_i64]);
            l.v246 = ((l.v119 as i64) as i128);
            l.v247 = 1_i64;
            let _ = qmemcpy(&[l.v257, l.v229, 0_i64]);
            l.v121 = 0_i64;
            l.v122 = 1_i64;
            return Some(83);
        }
        83 => {
            return Some(if true { 84 } else { 90 });
        }
        84 => {
            let _ = sub_df53c4(&[0_i64, 0_i64]);
            return Some(if ((l.v236.wrapping_add(0_i64)) == -1_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(90);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (l.v122 == (l.v246 as i64)) { 88 } else { 89 });
        }
        88 => {
            let _ = sub_184b37e(&[0_i64, 0_i64]);
            l.v120 = ((l.v246 as i64).wrapping_add(1_i64));
            return Some(89);
        }
        89 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = qmemcpy(&[(l.v121.wrapping_add((l.v120.wrapping_add(24_i64)))), l.v236, 24_i64]);
            l.v247 = 0_i64;
            l.v121 = (l.v121 as i64).wrapping_add(24_i64);
            return Some(83);
        }
        90 => {
            l.v232 = ((l.v246 as i64) as i128);
            l.v233 = l.v247;
            l.v118 = ((l.v271 as i64).wrapping_add(1_i64));
            return Some(91);
        }
        91 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v222 = (sub_df0fa0(&[0_i64, 0_i64, 0_i64]) as f64);
            l.v224 = (sub_df0fa0(&[0_i64, 0_i64, 0_i64]) as f64);
            l.v217 = (sub_df0fa0(&[0_i64, 0_i64, 0_i64]) as f64);
            return Some(if (((l.v106 as i64) & 1_i64) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            let _ = sub_dd3c6f(&[0_i64, 0_i64, 0_i64]);
            return Some(96);
        }
        95 => {
            let _ = sub_a53c60(&[0_i64]);
            let _ = sub_a53c60(&[0_i64]);
            let _ = (l.v257, l.v236);
            let _ = ((l.v257.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v257.wrapping_add(16_i64)), l.v229);
            let _ = ((l.v257.wrapping_add(24_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            return Some(96);
        }
        96 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v242 = (l.v11.wrapping_add(32_i64));
            let _ = sub_a53c60(&[0_i64]);
            let _ = ((l.v229.wrapping_add(0_i64)), l.v257);
            let _ = ((l.v229.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v275 = (1_i64 as i8);
            l.v123 = l.v273;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v229.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v124 = (l.v229.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            l.v125 = (3_i64 as i32);
            return Some(97);
        }
        97 => {
            return Some(if (0_i64 != 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1310d10(&[0_i64]);
            return Some(97);
        }
        99 => {
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v127 = ((l.v278.wrapping_add(1_i64)) as f64);
            l.v128 = (l.v278.wrapping_add(2_i64));
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((l.v257.wrapping_add(60_i64)), 1_i64);
            l.v129 = (l.v257.wrapping_add(32_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(32_i64)), (0_i64.wrapping_add(56_i64))]);
            l.v240 = ((l.v127 as i64) as f64);
            let _ = sub_deb6e4(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            l.v241 = l.v123;
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v250 = (1_i64 as i8);
            l.v130 = l.v248;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            l.v226 = l.v130;
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v131 = (l.v282.wrapping_add(1_i64));
            l.v132 = (l.v282.wrapping_add(2_i64));
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v229.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v133 = (l.v229.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v219 = l.v131;
            let _ = sub_cf36ee(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v264.wrapping_add(23_i64)), -2_i64);
            let _ = sub_1315470(&[0_i64]);
            l.v135 = (0_i64 as u32);
            l.v137 = (sub_130e290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            l.v139 = ((l.v137 as i64) as i8);
            return Some(if ((l.v137 as i64) == 1_i64) { 100 } else { 101 });
        }
        100 => {
            l.v140 = ((l.v138 as i64) as u32);
            return Some(105);
        }
        101 => {
            l.v140 = (sub_13148d0(&[0_i64, 0_i64, 0_i64]) as u32);
            l.v141 = (l.v133.wrapping_add(9_i64));
            l.v142 = (((l.v140 as i64) & 16777215_i64) as u64);
            l.v143 = ((l.v141.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v143 as i64) <= (l.v142 as i64)) { 102 } else { 104 });
        }
        102 => {
            return Some(161);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v144 = ((l.v141.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v142 as i64))).wrapping_add(1864_i64))));
            let _ = sub_cf304b(&[0_i64]);
            let _ = qmemcpy(&[l.v144, l.v264, 24_i64]);
            return Some(105);
        }
        105 => {
            let _ = sub_13147d0(&[0_i64, 0_i64]);
            let _ = sub_130e130(&[0_i64, 0_i64]);
            return Some(if ((l.v211 as i64) != ((0.0_f64).to_bits() as i64)) { 106 } else { 107 });
        }
        106 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_df0fe1(&[0_i64, 0_i64]);
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            return Some(107);
        }
        107 => {
            let _ = sub_13130d0(&[0_i64]);
            return Some(if (((l.v139 as i64) & 1_i64) != 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = sub_cf304b(&[0_i64]);
            return Some(109);
        }
        109 => {
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v266 = (1_i64 as i8);
            l.v145 = (l.v264.wrapping_add(32_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(32_i64)), 0_i64]);
            l.v147 = ((l.v232 as i64).wrapping_add(1_i64));
            l.v148 = (24_i64.wrapping_mul(l.v233));
            l.v206 = l.v145;
            return Some(110);
        }
        110 => {
            return Some(if (l.v148 != 0_i64) { 111 } else { 137 });
        }
        111 => {
            let _ = ((l.v230 as i64), l.v148);
            l.v149 = sub_cf6d5f(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            l.v151 = l.v150;
            l.v212 = l.v147;
            l.v152 = (sub_dcf832(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v147.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v147.wrapping_add(16_i64))]); 0_i64 })]) as u8);
            l.v154 = l.v153;
            // ++*v151;
            let _ = (((((l.v235 as u64) >> 8) as u8) as i64), -2_i64);
            let _ = sub_1315470(&[0_i64]);
            l.v156 = (0_i64 as u32);
            l.v215 = (sub_130e290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v215 as i64) == 1_i64) { 112 } else { 113 });
        }
        112 => {
            l.v159 = ((l.v158 as i64) as u32);
            return Some(117);
        }
        113 => {
            l.v159 = (sub_13148d0(&[0_i64, 0_i64, 0_i64]) as u32);
            l.v160 = (l.v145.wrapping_add(9_i64));
            l.v142 = (((l.v159 as i64) & 16777215_i64) as u64);
            l.v143 = ((l.v160.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v143 as i64) <= (l.v142 as i64)) { 114 } else { 116 });
        }
        114 => {
            return Some(161);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v161 = ((l.v160.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v142 as i64))).wrapping_add(1864_i64))));
            let _ = sub_cf304b(&[0_i64]);
            let _ = ((l.v161.wrapping_add(16_i64)), l.v235);
            let _ = (l.v161, (l.v234 as i64));
            return Some(117);
        }
        117 => {
            let _ = sub_13147d0(&[0_i64, 0_i64]);
            let _ = sub_130e130(&[0_i64, 0_i64]);
            return Some(if (((l.v152 as i64) & (if (l.v154 != 0_i64) { 1_i64 } else { 0_i64 })) == 1_i64) { 118 } else { 134 });
        }
        118 => {
            return Some(if ((l.v154.wrapping_add(48_i64)) == 1_i64) { 119 } else { 129 });
        }
        119 => {
            l.v162 = ((l.v154.wrapping_add(56_i64)) as f64);
            l.v163 = (l.v162 as i64);
            return Some(if ((l.v162 as i64) < ((0.0_f64).to_bits() as i64)) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0xdee9e8 | source=crates/kr-services/src/battlepass.rs:93 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_dee9e8_part3(l: &mut LocalsDEE9E8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1310d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13147d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13148d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1315470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5b5c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a91 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf304b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3077 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3407 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5b55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf7162 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v163 = 0_i64;
            return Some(121);
        }
        121 => {
            return Some(if ((l.v162 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 122 } else { 123 });
        }
        122 => {
            l.v163 = -1_i64;
            return Some(123);
        }
        123 => {
            l.v164 = sub_a5b5c0(&[0_i64]);
            l.v165 = 0_i64;
            l.v166 = (0_i64.wrapping_add(1_i64));
            l.v167 = (0_i64 as u64);
            return Some(if (l.v164 != 0_i64) { 124 } else { 128 });
        }
        124 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v164.wrapping_add(72_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v164.wrapping_add(80_i64))]); 0_i64 })]);
            l.v165 = l.v257;
            return Some(if (l.v257 == -1_i64) { 125 } else { 126 });
        }
        125 => {
            l.v165 = 0_i64;
            l.v166 = (0_i64.wrapping_add(1_i64));
            l.v167 = (0_i64 as u64);
            return Some(127);
        }
        126 => {
            l.v166 = (l.v257.wrapping_add(8_i64));
            l.v167 = ((l.v257.wrapping_add(16_i64)) as u64);
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(130);
        }
        129 => {
            l.v165 = 0_i64;
            l.v166 = (0_i64.wrapping_add(1_i64));
            l.v167 = (0_i64 as u64);
            return Some(130);
        }
        130 => {
            l.v228 = ((l.v167 as i64) as u64);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(152_i64))]);
            return Some(if ((l.v229.wrapping_add(0_i64)) == -1_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = ((l.v236.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v236.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v236.wrapping_add(2_i64)), 0_i64);
            return Some(133);
        }
        132 => {
            let _ = qmemcpy(&[l.v236, l.v229, 24_i64]);
            return Some(133);
        }
        133 => {
            let _ = ((l.v229.wrapping_add(0_i64)), l.v236);
            let _ = ((l.v229.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            let _ = sub_cf7162(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1310d10(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_cd7a91(&[0_i64]);
            l.v145 = l.v206;
            return Some(134);
        }
        134 => {
            let _ = sub_13130d0(&[0_i64]);
            return Some(if (((l.v215 as i64) & 1_i64) != 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = sub_cf304b(&[0_i64]);
            return Some(136);
        }
        136 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v147 = (l.v212.wrapping_add(24_i64));
            l.v148 = ((l.v230 as i64).wrapping_sub(24_i64));
            return Some(110);
        }
        137 => {
            let _ = (((((l.v254 as u64) >> 8) as u8) as i64), -2_i64);
            let _ = sub_1315470(&[0_i64]);
            l.v168 = (0_i64 as u32);
            l.v171 = (sub_130e290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v171 as i64) == 1_i64) { 138 } else { 139 });
        }
        138 => {
            l.v172 = ((l.v170 as i64) as u32);
            return Some(143);
        }
        139 => {
            l.v172 = (sub_13148d0(&[0_i64, 0_i64, 0_i64]) as u32);
            l.v173 = (l.v145.wrapping_add(9_i64));
            l.v142 = (((l.v172 as i64) & 16777215_i64) as u64);
            l.v143 = ((l.v173.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v143 as i64) <= (l.v142 as i64)) { 140 } else { 142 });
        }
        140 => {
            return Some(161);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v174 = ((l.v173.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v142 as i64))).wrapping_add(1864_i64))));
            let _ = sub_cf304b(&[0_i64]);
            let _ = ((l.v174.wrapping_add(16_i64)), l.v254);
            let _ = (l.v174, (l.v253 as i64));
            return Some(143);
        }
        143 => {
            let _ = sub_13147d0(&[0_i64, 0_i64]);
            let _ = sub_130e130(&[0_i64, 0_i64]);
            return Some(if ((l.v224 as i64) != ((0.0_f64).to_bits() as i64)) { 144 } else { 145 });
        }
        144 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v239 = (1_i64 as i8);
            l.v175 = l.v237;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a53c60(&[0_i64]);
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3450(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            return Some(145);
        }
        145 => {
            let _ = sub_13130d0(&[0_i64]);
            return Some(if (((l.v171 as i64) & 1_i64) != 0_i64) { 146 } else { 147 });
        }
        146 => {
            let _ = sub_cf304b(&[0_i64]);
            return Some(147);
        }
        147 => {
            let _ = (((((l.v235 as u64) >> 8) as u8) as i64), -2_i64);
            let _ = sub_1315470(&[0_i64]);
            l.v177 = (0_i64 as u32);
            l.v213 = (sub_130e290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v213 as i64) == 1_i64) { 148 } else { 149 });
        }
        148 => {
            l.v180 = ((l.v179 as i64) as u32);
            return Some(153);
        }
        149 => {
            l.v180 = (sub_13148d0(&[0_i64, 0_i64, 0_i64]) as u32);
            l.v181 = (l.v206.wrapping_add(9_i64));
            l.v142 = (((l.v180 as i64) & 16777215_i64) as u64);
            l.v143 = ((l.v181.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v143 as i64) <= (l.v142 as i64)) { 150 } else { 152 });
        }
        150 => {
            return Some(161);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v182 = ((l.v181.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v142 as i64))).wrapping_add(1864_i64))));
            let _ = sub_cf304b(&[0_i64]);
            let _ = ((l.v182.wrapping_add(16_i64)), l.v235);
            let _ = (l.v182, (l.v234 as i64));
            return Some(153);
        }
        153 => {
            let _ = sub_13147d0(&[0_i64, 0_i64]);
            let _ = sub_130e130(&[0_i64, 0_i64]);
            return Some(if ((l.v222 as i64) != ((0.0_f64).to_bits() as i64)) { 154 } else { 155 });
        }
        154 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v239 = (1_i64 as i8);
            l.v183 = l.v237;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a53c60(&[0_i64]);
            l.v255 = l.v229;
            l.v256 = 0_i64;
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf3450(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            return Some(155);
        }
        155 => {
            let _ = sub_13130d0(&[0_i64]);
            return Some(if (((l.v213 as i64) & 1_i64) != 0_i64) { 156 } else { 157 });
        }
        156 => {
            let _ = sub_cf304b(&[0_i64]);
            return Some(157);
        }
        157 => {
            let _ = (((((l.v235 as u64) >> 8) as u8) as i64), -2_i64);
            let _ = sub_1315470(&[0_i64]);
            l.v185 = (0_i64 as u32);
            l.v187 = (sub_130e290(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            l.v189 = ((l.v187 as i64) as i8);
            return Some(if ((l.v187 as i64) == 1_i64) { 158 } else { 159 });
        }
        158 => {
            l.v190 = ((l.v188 as i64) as u32);
            return Some(163);
        }
        159 => {
            l.v190 = (sub_13148d0(&[0_i64, 0_i64, 0_i64]) as u32);
            l.v191 = (l.v206.wrapping_add(9_i64));
            l.v142 = (((l.v190 as i64) & 16777215_i64) as u64);
            l.v143 = ((l.v191.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v143 as i64) <= (l.v142 as i64)) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0xdee9e8 | source=crates/kr-services/src/battlepass.rs:93 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_dee9e8_part4(l: &mut LocalsDEE9E8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1310d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13147d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_176ed0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_184b37e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a66950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced1b5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf304b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3077 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3407 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf36ee = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5b55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d08980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a097 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a0ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df0e08 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df0ec8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df53c4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(162);
        }
        162 => {
            l.v192 = ((l.v191.wrapping_add(3080_i64)).wrapping_add(((2184_i64.wrapping_mul((l.v142 as i64))).wrapping_add(1864_i64))));
            let _ = sub_cf304b(&[0_i64]);
            let _ = ((l.v192.wrapping_add(16_i64)), l.v235);
            let _ = (l.v192, (l.v234 as i64));
            return Some(163);
        }
        163 => {
            let _ = sub_13147d0(&[0_i64, 0_i64]);
            let _ = sub_130e130(&[0_i64, 0_i64]);
            return Some(if ((l.v217 as i64) != ((0.0_f64).to_bits() as i64)) { 164 } else { 165 });
        }
        164 => {
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v229.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v193 = (l.v229.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a53c60(&[0_i64]);
            l.v255 = l.v236;
            l.v256 = 0_i64;
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            let _ = sub_cf5b55(&[0_i64, 0_i64]);
            let _ = sub_d08980(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            return Some(165);
        }
        165 => {
            let _ = sub_13130d0(&[0_i64]);
            return Some(if (((l.v189 as i64) & 1_i64) != 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = sub_cf304b(&[0_i64]);
            return Some(167);
        }
        167 => {
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v194 = l.v280;
            let _ = sub_cf3077(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v195 = ((l.v270.wrapping_add(1_i64)) as f64);
            l.v196 = ((l.v270.wrapping_add(2_i64)) as f64);
            let _ = sub_13120b0(&[0_i64]);
            let _ = ((((((l.v229.wrapping_add(7_i64)) as u64) >> 32) as u8) as i64), 1_i64);
            l.v197 = (l.v229.wrapping_add(4_i64));
            let _ = sub_130e130(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(7_i64))]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1310d10(&[0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cf36ee(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = sub_176ed0d(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            l.v11 = l.v242;
            return Some(34);
        }
        168 => {
            l.v115 = 0_i64;
            return Some(169);
        }
        169 => {
            let _ = ((l.v232 as i64), 0_i64);
            let _ = (((l.v232 as i64).wrapping_add(1_i64)), 8_i64);
            l.v233 = 0_i64;
            return Some(93);
        }
        170 => {
            return Some(171);
        }
        171 => {
            let _ = sub_df0e08(&[0_i64, 0_i64, 0_i64]);
            return Some(275);
        }
        172 => {
            return Some(if ((l.a2 == 255_i64) || (({ l.v15 = (l.a2.wrapping_add(8_i64)); (l.v15 as i64) }) == 255_i64)) { 173 } else { 174 });
        }
        173 => {
            let _ = sub_df0e08(&[0_i64, 0_i64, 0_i64]);
            return Some(274);
        }
        174 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v277 = (l.a2.wrapping_add(32_i64));
            l.v276 = (l.a2.wrapping_add(16_i64));
            l.v16 = sub_177ccd0(&[0_i64, 0_i64]);
            l.v207 = (sub_d0a097(&[0_i64]) as f64);
            l.v17 = sub_177ccd0(&[0_i64, 0_i64]);
            let _ = ((l.v230 as i64), sub_d0a097(&[0_i64]));
            let _ = ((l.v232 as i64), (l.v230 as i64));
            l.v18 = sub_177ccd0(&[0_i64, 0_i64]);
            let _ = ((l.v270.wrapping_add(0_i64)), sub_d0a097(&[0_i64]));
            l.v240 = ((sub_1fa22b0(&[({ let _d = (l.v230 as i64); if _d == 0 { 0_i64 } else { (0_i64.wrapping_add(0_i64)).wrapping_div(_d) } })]).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v279 = ((l.v240 as i64) as f64);
            l.v19 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v19 == 0_i64) { 175 } else { 176 });
        }
        175 => {
            l.v19 = 0_i64;
            return Some(176);
        }
        176 => {
            let _ = sub_a06f70(&[0_i64, 0_i64]);
            let _ = sub_df0ec8(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_df53c4(&[0_i64, 0_i64]);
            l.v251 = l.v15;
            l.v218 = l.v5;
            return Some(if (l.v264 == -1_i64) { 177 } else { 178 });
        }
        177 => {
            let _ = ((l.v271 as i64), 0_i64);
            let _ = (((l.v271 as i64).wrapping_add(1_i64)), 8_i64);
            l.v272 = 0_i64;
            return Some(187);
        }
        178 => {
            let _ = ((l.v20 as i64), sub_cd54bf(&[0_i64, 0_i64]));
            l.v21 = ((l.v20 as i64).wrapping_add(1_i64));
            let _ = qmemcpy(&[((l.v20 as i64).wrapping_add(1_i64)), l.v264, 24_i64]);
            l.v246 = ((l.v20 as i64) as i128);
            l.v247 = 1_i64;
            let _ = qmemcpy(&[l.v257, l.v229, 0_i64]);
            l.v22 = 0_i64;
            l.v23 = 1_i64;
            return Some(179);
        }
        179 => {
            return Some(if true { 180 } else { 186 });
        }
        180 => {
            let _ = sub_df53c4(&[0_i64, 0_i64]);
            return Some(if ((l.v236.wrapping_add(0_i64)) == -1_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(186);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(if (l.v23 == (l.v246 as i64)) { 184 } else { 185 });
        }
        184 => {
            let _ = sub_184b37e(&[0_i64, 0_i64]);
            l.v21 = ((l.v246 as i64).wrapping_add(1_i64));
            return Some(185);
        }
        185 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = qmemcpy(&[(l.v22.wrapping_add((l.v21.wrapping_add(24_i64)))), l.v236, 24_i64]);
            l.v247 = 0_i64;
            l.v22 = (l.v22 as i64).wrapping_add(24_i64);
            return Some(179);
        }
        186 => {
            l.v271 = ((l.v246 as i64) as i128);
            l.v272 = l.v247;
            return Some(187);
        }
        187 => {
            l.v24 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v24 == 0_i64) { 188 } else { 189 });
        }
        188 => {
            l.v24 = 0_i64;
            return Some(189);
        }
        189 => {
            let _ = ((l.v234 as i64), sub_a66950(&[0_i64]));
            l.v25 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v25 == 0_i64) { 190 } else { 191 });
        }
        190 => {
            l.v25 = 0_i64;
            return Some(191);
        }
        191 => {
            let _ = ((l.v253 as i64), sub_a66950(&[0_i64]));
            l.v26 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v26 != 0_i64) { 192 } else { 195 });
        }
        192 => {
            l.v27 = l.v26;
            l.v28 = (sub_cf6ddb(&[0_i64]) as i8);
            l.v29 = 0_i64;
            return Some(if ((l.v28 as i64) != 0_i64) { 193 } else { 194 });
        }
        193 => {
            l.v29 = l.v27;
            return Some(194);
        }
        194 => {
            return Some(196);
        }
        195 => {
            l.v29 = 0_i64;
            return Some(196);
        }
        196 => {
            l.v30 = (sub_d0a0ab(&[0_i64]) as i8);
            l.v216 = ((l.v31 as i64) as f64);
            l.v32 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v32 != 0_i64) { 197 } else { 198 });
        }
        197 => {
            l.v34 = sub_ced1b5(&[0_i64]);
            return Some(199);
        }
        198 => {
            l.v34 = 0_i64;
            return Some(199);
        }
        199 => {
            l.v35 = (l.v207 as i64);
            return Some(if ((l.v207 as i64) < ((0.0_f64).to_bits() as i64)) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0xdee9e8 | source=crates/kr-services/src/battlepass.rs:93 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_dee9e8_part5(l: &mut LocalsDEE9E8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d09f8b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb78ba = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0927e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f092b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2fe8a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2ffee = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f37098 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f37a05 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f39556 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v35 = 0_i64;
            return Some(201);
        }
        201 => {
            return Some(if ((l.v207 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 202 } else { 203 });
        }
        202 => {
            l.v35 = -1_i64;
            return Some(203);
        }
        203 => {
            return Some(if ((l.v207 as i64) < ((0.0_f64).to_bits() as i64)) { 204 } else { 205 });
        }
        204 => {
            l.v35 = 0_i64;
            return Some(205);
        }
        205 => {
            return Some(if (((l.v30 as i64) & 1_i64) == 0_i64) { 206 } else { 207 });
        }
        206 => {
            l.v216 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(207);
        }
        207 => {
            l.v36 = l.v34;
            return Some(if (l.v34 == 0_i64) { 208 } else { 209 });
        }
        208 => {
            l.v36 = 1_i64;
            l.v33 = 0_i64;
            return Some(209);
        }
        209 => {
            l.v242 = ((l.v271 as i64).wrapping_add(1_i64));
            l.v241 = (24_i64.wrapping_mul(l.v272));
            let _ = sub_f0927e(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_f092b0(&[0_i64, 0_i64]);
            let _ = (l.v257, -1_i64);
            let _ = ((l.v257.wrapping_add(64_i64)), -1_i64);
            let _ = ((l.v37 as i64), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
            let _ = (l.v236, (l.v37 as i64));
            let _ = ((l.v236.wrapping_add(2_i64)), 0_i64);
            let _ = sub_f2fe8a(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v229.wrapping_add(2_i64)), (l.v236.wrapping_add(2_i64)));
            let _ = (l.v229, l.v236);
            let _ = ((l.v229.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v229.wrapping_add(5_i64)), 0_i64);
            let _ = ((((l.v229.wrapping_add(6_i64)) as u8) as i64), 0_i64);
            let _ = sub_f37098(&[0_i64, 0_i64]);
            let _ = sub_f39556(&[0_i64, 0_i64]);
            l.v38 = ((l.v246 as i64).wrapping_add(1_i64));
            l.v39 = (l.v247 as u64);
            l.v245 = (_mm_cmpeq_sd(&[(l.v216 as i64), 0_i64]) as i128);
            return Some(210);
        }
        210 => {
            return Some(if ((l.v39 as i64) != 0_i64) { 211 } else { 269 });
        }
        211 => {
            l.v40 = 7_i64;
            return Some(if ((l.v39 as i64) < 7_i64) { 212 } else { 213 });
        }
        212 => {
            l.v40 = (l.v39 as i64);
            return Some(213);
        }
        213 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if ((l.v39 as i64) == 1_i64) { 214 } else { 215 });
        }
        214 => {
            l.v44 = 0_i64;
            return Some(216);
        }
        215 => {
            l.v44 = (l.v38.wrapping_add(2_i64));
            l.v43 = (l.v38.wrapping_add(3_i64));
            return Some(216);
        }
        216 => {
            l.v45 = l.v44;
            return Some(if (l.v44 == 0_i64) { 217 } else { 218 });
        }
        217 => {
            l.v45 = 1_i64;
            l.v43 = 0_i64;
            return Some(218);
        }
        218 => {
            l.v208 = (sub_f37a05(&[0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            return Some(if ((l.v39 as i64) < 3_i64) { 219 } else { 220 });
        }
        219 => {
            l.v48 = 0_i64;
            return Some(221);
        }
        220 => {
            l.v48 = (l.v38.wrapping_add(4_i64));
            l.v47 = (l.v38.wrapping_add(5_i64));
            return Some(221);
        }
        221 => {
            l.v49 = (l.v38.wrapping_add((16_i64.wrapping_mul(l.v40))));
            l.v50 = (((l.v39 as i64).wrapping_sub(l.v40)) as u64);
            l.v51 = (((l.v39 as i64).wrapping_sub(l.v40)) as u64);
            l.v52 = l.v48;
            return Some(if (l.v48 == 0_i64) { 222 } else { 223 });
        }
        222 => {
            l.v52 = 1_i64;
            l.v47 = 0_i64;
            return Some(223);
        }
        223 => {
            let _ = ((l.v53 as i64), sub_f37a05(&[0_i64, 0_i64, 0_i64, 0_i64]));
            return Some(if ((l.v53 as i64) >= ((0.0_f64).to_bits() as i64)) { 224 } else { 267 });
        }
        224 => {
            l.v54 = ((l.v53 as i64) as u64);
            l.v55 = ((l.v54 as i64) as u64);
            l.v230 = ((l.v53 as i64) as i128);
            return Some(if ((l.v53 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 225 } else { 226 });
        }
        225 => {
            l.v55 = (-1_i64 as u64);
            return Some(226);
        }
        226 => {
            l.v56 = (l.v229.wrapping_add(2_i64));
            return Some(if ((l.v229.wrapping_add(2_i64)) <= (l.v55 as i64)) { 227 } else { 231 });
        }
        227 => {
            let _ = (l.v257, -1_i64);
            let _ = ((l.v257.wrapping_add(64_i64)), -1_i64);
            l.v57 = (((l.v55 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v55 as i64).wrapping_add(1_i64)) <= (l.v229.wrapping_add(2_i64))) { 228 } else { 229 });
        }
        228 => {
            l.v58 = ((l.v229.wrapping_add(2_i64)).wrapping_sub((l.v57 as i64)));
            let _ = ((l.v229.wrapping_add(2_i64)), ((l.v55 as i64).wrapping_add(1_i64)));
            let _ = sub_f37098(&[((0_i64.wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul((l.v57 as i64))))), 0_i64]);
            let _ = sub_f2ffee(&[0_i64]);
            return Some(230);
        }
        229 => {
            let _ = sub_f2fe8a(&[0_i64, (0_i64.wrapping_add((1_i64.wrapping_sub((l.v229.wrapping_add(2_i64)))))), 0_i64]);
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            l.v205 = ((l.v55 as i64) as u64);
            l.v227 = ((l.v51 as i64) as u64);
            l.v214 = l.v49;
            l.v59 = ((l.v243 as i64).wrapping_add(1_i64));
            l.v60 = l.v244;
            l.v61 = l.v241;
            l.v62 = l.v242;
            return Some(232);
        }
        232 => {
            return Some(if (l.v61 != 0_i64) { 233 } else { 237 });
        }
        233 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v63 = (l.v62.wrapping_add(24_i64));
            l.v64 = (sub_d09f8b(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v62.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v62.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) as i8);
            l.v61 = (l.v61 as i64).wrapping_sub(24_i64);
            l.v62 = l.v63;
            return Some(if ((l.v64 as i64) != 0_i64) { 234 } else { 236 });
        }
        234 => {
            l.v65 = (1_i64 as i8);
            return Some(240);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(232);
        }
        237 => {
            l.v65 = (0_i64 as i8);
            return Some(if (((l.v216 as i64) >= (l.v208 as i64)) && ((l.v240 as i64) > (l.v230 as i64))) { 238 } else { 239 });
        }
        238 => {
            let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eb78ba(&[(0_i64.wrapping_add(3_i64)), 0_i64]);
            l.v62 = _mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmpeq_sd(&[(l.v208 as i64), 0_i64]), (l.v245 as i64)])]);
            l.v62 = (((((l.v62 as i64) >> 8) << 8) | ((((if ((l.v230 as i64) > ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & l.v62) as u8) as i64)));
            let _ = ((((l.v229.wrapping_add(6_i64)) as u8) as i64), l.v62);
            l.v65 = (0_i64 as i8);
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0xdee9e8 | source=crates/kr-services/src/battlepass.rs:93 | blocks=240..278
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_dee9e8_part6(l: &mut LocalsDEE9E8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13120b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13144b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176ed0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f07 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf3407 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a097 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2af70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_df1d8d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f37098 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f37a05 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f39556 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f39563 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.v39 as i64) < 4_i64) { 241 } else { 242 });
        }
        241 => {
            l.v66 = 0_i64;
            return Some(243);
        }
        242 => {
            l.v66 = (l.v38.wrapping_add(6_i64));
            l.v56 = (l.v38.wrapping_add(7_i64));
            return Some(243);
        }
        243 => {
            l.v67 = l.v66;
            return Some(if (l.v66 == 0_i64) { 244 } else { 245 });
        }
        244 => {
            l.v67 = 1_i64;
            l.v56 = 0_i64;
            return Some(245);
        }
        245 => {
            l.v225 = (sub_f37a05(&[0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            return Some(if ((l.v39 as i64) < 5_i64) { 246 } else { 247 });
        }
        246 => {
            l.v71 = 0_i64;
            return Some(248);
        }
        247 => {
            l.v71 = (l.v38.wrapping_add(8_i64));
            l.v70 = (l.v38.wrapping_add(9_i64));
            return Some(248);
        }
        248 => {
            l.v72 = l.v71;
            return Some(if (l.v71 == 0_i64) { 249 } else { 250 });
        }
        249 => {
            l.v72 = 1_i64;
            l.v70 = 0_i64;
            return Some(250);
        }
        250 => {
            l.v223 = (sub_f37a05(&[0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            return Some(if ((l.v39 as i64) < 6_i64) { 251 } else { 252 });
        }
        251 => {
            l.v76 = 0_i64;
            return Some(253);
        }
        252 => {
            l.v76 = (l.v38.wrapping_add(10_i64));
            l.v75 = (l.v38.wrapping_add(11_i64));
            return Some(253);
        }
        253 => {
            l.v77 = l.v76;
            return Some(if (l.v76 == 0_i64) { 254 } else { 255 });
        }
        254 => {
            l.v77 = 1_i64;
            l.v75 = 0_i64;
            return Some(255);
        }
        255 => {
            l.v221 = (sub_f37a05(&[0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            return Some(if ((l.v39 as i64) < 7_i64) { 256 } else { 257 });
        }
        256 => {
            l.v81 = 0_i64;
            return Some(258);
        }
        257 => {
            l.v81 = (l.v38.wrapping_add(12_i64));
            l.v80 = (l.v38.wrapping_add(13_i64));
            return Some(258);
        }
        258 => {
            l.v82 = l.v81;
            return Some(if (l.v81 == 0_i64) { 259 } else { 260 });
        }
        259 => {
            l.v82 = 1_i64;
            l.v80 = 0_i64;
            return Some(260);
        }
        260 => {
            l.v83 = (sub_f37a05(&[0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            return Some(if ((l.v208 as i64) == ((0.0_f64).to_bits() as i64)) { 261 } else { 262 });
        }
        261 => {
            l.v84 = (((if ((l.v216 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & (((l.v65 as i64) ^ 1_i64) & (if ((l.v230 as i64) > ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))) as i8);
            l.v209 = ((l.v83 as i64) as f64);
            l.v85 = sub_f39563(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = sub_cd2f07(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v85.wrapping_add(8_i64))]); 0_i64 })]);
            l.v86 = ((l.v243 as i64) as i128);
            let _ = ((l.v85.wrapping_add(16_i64)), l.v244);
            let _ = (l.v85, (l.v86 as i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v85.wrapping_add(24_i64)), (l.v225 as i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v85.wrapping_add(32_i64)), (l.v223 as i64));
            let _ = ((l.v85.wrapping_add(40_i64)), (l.v221 as i64));
            let _ = ((l.v85.wrapping_add(48_i64)), (l.v209 as i64));
            let _ = ((l.v85.wrapping_add(56_i64)), (l.v65 as i64));
            let _ = ((l.v85.wrapping_add(57_i64)), (l.v84 as i64));
            return Some(266);
        }
        262 => {
            return Some(if ((l.v208 as i64) == ((1.0_f64).to_bits() as i64)) { 263 } else { 264 });
        }
        263 => {
            l.v210 = ((l.v83 as i64) as f64);
            l.v87 = sub_f39563(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = sub_cd2f07(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v87.wrapping_add(64_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v87.wrapping_add(72_i64))]); 0_i64 })]);
            let _ = ((l.v87.wrapping_add(80_i64)), l.v244);
            let _ = ((l.v87.wrapping_add(64_i64)), (l.v243 as i64));
            let _ = ((l.v87.wrapping_add(88_i64)), (l.v225 as i64));
            let _ = ((l.v87.wrapping_add(96_i64)), (l.v223 as i64));
            let _ = ((l.v87.wrapping_add(104_i64)), (l.v221 as i64));
            let _ = ((l.v87.wrapping_add(112_i64)), (l.v210 as i64));
            let _ = ((l.v87.wrapping_add(120_i64)), (l.v65 as i64));
            let _ = ((l.v87.wrapping_add(121_i64)), 0_i64);
            return Some(265);
        }
        264 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v38 = l.v214;
            l.v39 = ((l.v227 as i64) as u64);
            return Some(268);
        }
        267 => {
            let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((l.v243 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v38 = l.v49;
            l.v39 = ((l.v51 as i64) as u64);
            return Some(268);
        }
        268 => {
            return Some(210);
        }
        269 => {
            let _ = qmemcpy(&[l.v264, l.v229, 0_i64]);
            let _ = sub_d2af70(&[0_i64, ({ let _ = (0_i64, [((l.v246 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v88 = sub_177ccd0(&[0_i64, 0_i64]);
            let _ = ((((l.v263.wrapping_add(0_i64)) as u8) as i64), (if (sub_d0a097(&[0_i64]) >= ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            l.v89 = ((l.v263.wrapping_add(0_i64)) as i8);
            l.v90 = l.v277;
            l.v91 = ((if (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v277.wrapping_add(5616_i64))]); 0_i64 }) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v92 = (1_i64 as i8);
            return Some(if ((l.v91 as i64) != 0_i64) { 270 } else { 271 });
        }
        270 => {
            l.v92 = ((l.v89 as i64) as i8);
            return Some(271);
        }
        271 => {
            let _ = ((((l.v278.wrapping_add(0_i64)) as u8) as i64), (l.v92 as i64));
            l.v93 = sub_177ccd0(&[0_i64, 0_i64]);
            l.v94 = 0_i64;
            return Some(if (l.v93 != 0_i64) { 272 } else { 273 });
        }
        272 => {
            l.v94 = l.v93;
            return Some(273);
        }
        273 => {
            let _ = sub_a06f70(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_13120b0(&[0_i64]);
            l.v239 = (1_i64 as i8);
            l.v95 = l.v237;
            let _ = sub_130e130(&[0_i64, 0_i64]);
            let _ = sub_13144b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = (l.v257, (l.v246 as i64));
            let _ = ((l.v257.wrapping_add(8_i64)), (l.v234 as i64));
            let _ = ((l.v257.wrapping_add(16_i64)), (l.v253 as i64));
            let _ = ((l.v257.wrapping_add(24_i64)), (l.v279 as i64));
            let _ = ((l.v257.wrapping_add(32_i64)), l.v270);
            let _ = ((l.v257.wrapping_add(40_i64)), (l.v232 as i64));
            let _ = ((l.v257.wrapping_add(48_i64)), l.v278);
            let _ = ((l.v257.wrapping_add(56_i64)), l.v263);
            let _ = ((l.v257.wrapping_add(64_i64)), l.v264);
            l.v258 = (l.v264.wrapping_add(24_i64));
            l.v259 = (l.v264.wrapping_add(48_i64));
            l.v260 = l.v276;
            l.v261 = l.v90;
            l.v262 = l.v252;
            let _ = sub_df1d8d(&[0_i64, 0_i64]);
            let _ = sub_13130d0(&[0_i64]);
            let _ = sub_cf3407(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((l.v246 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            let _ = sub_f37098(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            let _ = sub_f39556(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            let _ = sub_176ed0d(&[(0_i64.wrapping_add(24_i64))]);
            let _ = sub_176ed0d(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v198 = l.v231;
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = sub_13130d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v231.wrapping_add(32_i64))]); 0_i64 })]);
            l._ret = sub_cf3407(&[0_i64]);
            return None;
        }
        277 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xdee9e8 | size=8989B | source=crates/kr-services/src/battlepass.rs:93
// attributed_module=kr_services::battlepass | attr_crate=kr-services | attr_source=crates/kr-services/src/battlepass.rs:93 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_dee9e8(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsDEE9E8 {
        a1,
        a2,
        i: 0_i64,
        j: 0_i64,
        v10: 0_i128,
        v100: 0.0_f64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i8,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0.0_f64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i128,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i32,
        v127: 0.0_f64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u32,
        v136: 0_i32,
        v137: 0_i32,
        v138: 0_u32,
        v139: 0_i8,
        v14: 0_i128,
        v140: 0_u32,
        v141: 0_i64,
        v142: 0_u64,
        v143: 0_u64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u8,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_u32,
        v157: 0_i32,
        v158: 0_u32,
        v159: 0_u32,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0.0_f64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_u64,
        v168: 0_u32,
        v169: 0_i32,
        v17: 0_i64,
        v170: 0_u32,
        v171: 0_i32,
        v172: 0_u32,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_u32,
        v178: 0_i32,
        v179: 0_u32,
        v18: 0_i64,
        v180: 0_u32,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_u32,
        v186: 0_i32,
        v187: 0_i32,
        v188: 0_u32,
        v189: 0_i8,
        v19: 0_i64,
        v190: 0_u32,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0.0_f64,
        v196: 0.0_f64,
        v197: 0_i64,
        v198: 0_i64,
        v20: 0_i128,
        v201: 0_i128,
        v202: 0_i128,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0_u64,
        v206: 0_i64,
        v207: 0.0_f64,
        v208: 0.0_f64,
        v209: 0.0_f64,
        v21: 0_i64,
        v210: 0.0_f64,
        v211: 0.0_f64,
        v212: 0_i64,
        v213: 0_i32,
        v214: 0_i64,
        v215: 0_i32,
        v216: 0.0_f64,
        v217: 0.0_f64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0.0_f64,
        v222: 0.0_f64,
        v223: 0.0_f64,
        v224: 0.0_f64,
        v225: 0.0_f64,
        v226: 0_i64,
        v227: 0_u64,
        v228: 0_u64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i128,
        v231: 0_i64,
        v232: 0_i128,
        v233: 0_i64,
        v234: 0_i128,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i32,
        v239: 0_i8,
        v24: 0_i64,
        v240: 0.0_f64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i128,
        v244: 0_i64,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i32,
        v25: 0_i64,
        v250: 0_i8,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i128,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i32,
        v266: 0_i8,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_u64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i128,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i32,
        v275: 0_i8,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0.0_f64,
        v28: 0_i8,
        v280: 0_i64,
        v281: 0_u64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i32,
        v288: 0_i8,
        v29: 0_i64,
        v30: 0_i8,
        v31: 0.0_f64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0_i32,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i128,
        v54: 0_u64,
        v55: 0_u64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i8,
        v65: 0_i8,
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
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0.0_f64,
        v84: 0_i8,
        v85: 0_i64,
        v86: 0_i128,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i8,
        v9: 0_i64,
        v90: 0_i64,
        v91: false,
        v92: 0_i8,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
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
            0 => sub_dee9e8_part0(&mut l, _pc),
            1 => sub_dee9e8_part1(&mut l, _pc),
            2 => sub_dee9e8_part2(&mut l, _pc),
            3 => sub_dee9e8_part3(&mut l, _pc),
            4 => sub_dee9e8_part4(&mut l, _pc),
            5 => sub_dee9e8_part5(&mut l, _pc),
            6 => sub_dee9e8_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xf2d326 | size=204B | source=crates/kr-services/src/battlepass.rs:157
// attributed_module=kr_services::battlepass | attr_crate=kr-services | attr_source=crates/kr-services/src/battlepass.rs:157 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f2d326(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb3f19 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2d3f2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2d485 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v4 = (a2.wrapping_add(16_i64));
    if (v4 != 0_i64) {
        v5 = (a2.wrapping_add(8_i64));
        v6 = v5;
        v10 = ((v5.wrapping_add(1_i64)) as i128);
        let _ = memmove(&[0_i64, (0_i64.wrapping_add(3_i64)), ((0_i64.wrapping_mul(v4)).wrapping_sub(24_i64))]);
        v7 = (v4.wrapping_sub(1_i64));
        let _ = ((a2.wrapping_add(16_i64)), v7);
        if (v6 == -1_i64) {
            let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
        }
        let _ = ((v11.wrapping_add(0_i64)), v6);
        let _ = ((v11.wrapping_add(1_i64)), (v10 as i64));
        v8 = sub_ea9107(&[0_i64, 0_i64]);
        let _ = (v8, a2);
        let _ = ((v8.wrapping_add(16_i64)), (a2.wrapping_add(16_i64)));
        return sub_f2d3f2(&[a1, 0_i64, 0_i64, 0_i64]);
    } else {
        let _ = sub_f2d485(&[(0_i64.wrapping_add(5440_i64))]);
        let _ = ((a1.wrapping_add(5440_i64)), -1_i64);
        return sub_eb3f19(&[0_i64]);
    }
    0_i64
}
