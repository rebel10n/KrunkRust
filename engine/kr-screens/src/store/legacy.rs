// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/store/legacy.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xd0a246 | size=113B | source=crates/kr-screens/src/store/legacy.rs:115
// attributed_module=kr_screens::store::legacy | attr_crate=kr-screens | attr_source=crates/kr-screens/src/store/legacy.rs:115 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d0a246(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    // function_d0a2b7(a1, a2, &g307);
    v1 = (0_i64 as i128);
    if (v2 != 0_i64) {
        v1 = (0_i64 as i128);
    }
    v3 = 0_i64;
    v4 = 0_i64;
    if (v2 != 0_i64) {
        v5 = (0_i64 as i128);
    } else {
        v5 = (0_i64 as i128);
    }
    // __asm_ucomisd_93(v5, v3);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xdbf187 | size=216B | source=crates/kr-screens/src/store/legacy.rs:229
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dbf187(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i32 = 0_i32;
    let mut v5: i32 = 0_i32;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    v1 = 1_i64;
    v2 = 0_i64;
    v3 = 0_i64;
    if (0_i64 != 0_i64) {
        // function_cd7810((int64_t)&v4, *(int64_t *)(a2 + 192) + 88);
        v5 = ((v4 as i64) as i32);
        v1 = 0_i64;
        v2 = 0_i64;
        v3 = 0_i64;
    }
    v7 = 0_i64;
    // function_d0a2b7(v7, *(int64_t *)(a2 + 224), (char (**)[41])&g459);
    if (0_i64 != 0_i64) {
        v8 = (0_i64 as i128);
    } else {
        v8 = (0_i64 as i128);
    }
    v9 = 0_i64;
    v10 = 0_i64;
    v11 = 0_i64;
    // function_d0a1ea(v10, v11, v1, v3);
    v12 = 0_i64;
    result = 0_i64;
    // __asm_movsd(v12);
    return result;
    0_i64
}

// split-locals | addr=0xdbd9fd | source=crates/kr-screens/src/store/legacy.rs:241 | blocks=185 | chunks=5
#[allow(dead_code)]
struct LocalsDBD9FD {
    a1: i64,
    a2: i64,
    a3: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i128,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i128,
    v137: i64,
    v138: i128,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i128,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i128,
    v146: i128,
    v147: i64,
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
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: u64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: bool,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: u32,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: u64,
    v191: i64,
    v192: i64,
    v193: u64,
    v194: i64,
    v195: u64,
    v196: u64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i64,
    v20: i32,
    v200: i64,
    v201: u64,
    v202: i64,
    v203: i64,
    v204: u64,
    v205: i64,
    v206: u64,
    v207: u64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: u64,
    v212: i64,
    v213: i64,
    v214: u64,
    v215: i64,
    v216: u64,
    v217: u64,
    v218: i64,
    v219: i64,
    v22: u64,
    v220: i64,
    v221: u32,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: u64,
    v226: i64,
    v227: i64,
    v228: u64,
    v229: i64,
    v23: i64,
    v230: u64,
    v231: u64,
    v232: i64,
    v233: i64,
    v234: i8,
    v235: i64,
    v236: i64,
    v237: u64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: u64,
    v241: i64,
    v242: u64,
    v243: u64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: u64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: u64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: u64,
    v263: i64,
    v264: u64,
    v265: u64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: u64,
    v270: i64,
    v28: u64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i128,
    v35: u64,
    v36: i64,
    v37: u64,
    v38: u64,
    v39: i64,
    v4: i64,
    v40: i128,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: i64,
    v57: u64,
    v58: i64,
    v59: u64,
    v6: i128,
    v60: u64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i128,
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
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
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

// split-helper 1/5 | addr=0xdbd9fd | source=crates/kr-screens/src/store/legacy.rs:241 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dbd9fd_part0(l: &mut LocalsDBD9FD, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = 0_i64;
            // function_d9a646(&v3, a3);
            l.v4 = 0_i64;
            l.v5 = 0_i64;
            l.v6 = (-1_i64 as i128);
            // function_d9b372(a2, &v3, v4 + 16, v5, (int64_t *)&v6);
            l.v7 = (l.a1.wrapping_add(16_i64));
            return Some(if (0_i64 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(183);
        }
        2 => {
            return Some(172);
        }
        3 => {
            return Some(if (0_i64 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(183);
        }
        5 => {
            return Some(171);
        }
        6 => {
            // function_dd3c6f((int64_t)&v10, &g272, 22, v5, v11);
            // function_d9a646(&v12, a3);
            l.v13 = 2_i64;
            // __asm_movups_92(v11, __asm_movups(v11));
            // function_cf99af(&v14, "#000000Your Ad Here", 7);
            l.v16 = 0_i64;
            // function_13144b0(v16, a2, &g107, 19);
            l.v17 = 0_i64;
            // function_1315340(v17, v16, 1, &g108, 30);
            // __asm_rep_movsb_memcpy((char *)&v15, (char *)&v6, 72);
            // function_13120b0(v16, (v18 ? -72 : 72) + v16);
            // function_130e130(v19, (int64_t)v20, 1, 0);
            // function_1315470();
            l.v21 = 0_i64;
            l.v22 = (0_i64 as u64);
            l.v23 = 0_i64;
            l.v24 = l.v21;
            return Some(if ((l.v22 as i64) != 1_i64) { 7 } else { 11 });
        }
        7 => {
            l.v25 = (0_i64 as u64);
            l.v26 = 0_i64;
            l.v27 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v25 as i64).wrapping_rem(_d) } }) as u64);
            l.v28 = (0_i64 as u64);
            return Some(if ((l.v28 as i64) <= (l.v27 as i64)) { 8 } else { 10 });
        }
        8 => {
            panic!("index out of bounds");
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v23 = 0_i64;
            l.v29 = 0_i64;
            // function_cf304b(v29, v28);
            // __asm_movups_92(*(int128_t *)v29, __asm_movups(0));
            l.v24 = 0_i64;
            return Some(11);
        }
        11 => {
            // function_13147d0(v19, v24);
            // function_130e130(v19, v24, v21, v23);
            // function_13130d0(v19);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v22 as i64).wrapping_rem(_d) } }) != 0_i64) { 12 } else { 13 });
        }
        12 => {
            // function_cf304b(v17, v24);
            return Some(13);
        }
        13 => {
            // function_1315470();
            l.v30 = 0_i64;
            l.v31 = (0_i64 as u64);
            l.v32 = 0_i64;
            l.v33 = l.v30;
            return Some(if ((l.v31 as i64) != 1_i64) { 14 } else { 18 });
        }
        14 => {
            l.v35 = (0_i64 as u64);
            l.v36 = 0_i64;
            l.v37 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v35 as i64).wrapping_rem(_d) } }) as u64);
            l.v38 = (0_i64 as u64);
            return Some(if ((l.v38 as i64) <= (l.v37 as i64)) { 15 } else { 17 });
        }
        15 => {
            panic!("index out of bounds");
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v32 = 0_i64;
            l.v39 = 0_i64;
            // function_cf304b(v39, v38);
            // __asm_movups_92(*(int128_t *)v39, __asm_movups(v34));
            l.v33 = 0_i64;
            return Some(18);
        }
        18 => {
            // function_13147d0(v19, v33);
            // function_130e130(v19, v33, v30, v32);
            // function_13144b0(v17, v19, &g115, 27);
            l.v41 = 0_i64;
            // function_cf6e4e(v41, v17, &g59, 16, (int64_t)&v14);
            l.v43 = 0_i64;
            // function_1315340(v43, v41, (int32_t)&g59 ^ (int32_t)&g59, &g116, 36);
            // function_13120b0(v43, v41);
            // function_130e130(v19, (int64_t)v20, (int64_t)((int32_t)&g59 ^ (int32_t)&g59), (int64_t)&g116);
            // function_1315470();
            l.v44 = 0_i64;
            l.v45 = (0_i64 as u64);
            l.v46 = 0_i64;
            l.v47 = l.v44;
            return Some(if ((l.v45 as i64) != 1_i64) { 19 } else { 23 });
        }
        19 => {
            l.v48 = (0_i64 as u64);
            l.v49 = 0_i64;
            l.v50 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v48 as i64).wrapping_rem(_d) } }) as u64);
            l.v51 = (0_i64 as u64);
            return Some(if ((l.v51 as i64) <= (l.v50 as i64)) { 20 } else { 22 });
        }
        20 => {
            panic!("index out of bounds");
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v46 = 0_i64;
            l.v52 = 0_i64;
            // function_cf304b(v52, v51);
            // __asm_movups_92(*(int128_t *)v52, __asm_movups(0));
            l.v47 = 0_i64;
            return Some(23);
        }
        23 => {
            // function_13147d0(v19, v47);
            // function_130e130(v19, v47, v44, v46);
            // function_13144b0(v17, v19, &g126, 26);
            // function_13120b0(v17, v19);
            // function_130e130(v19, (int64_t)v20, (int64_t)&g126, 26);
            // function_d9c869(v19, &v13);
            // function_13130d0(v19);
            // function_cf3407(v17);
            // function_13130d0(v19);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v45 as i64).wrapping_rem(_d) } }) != 0_i64) { 24 } else { 25 });
        }
        24 => {
            // function_cf304b(v41, (int64_t)&v13);
            return Some(25);
        }
        25 => {
            // function_1315470();
            l.v53 = 0_i64;
            l.v54 = (0_i64 as u64);
            l.v55 = 0_i64;
            l.v56 = l.v53;
            return Some(if ((l.v54 as i64) != 1_i64) { 26 } else { 30 });
        }
        26 => {
            l.v57 = (0_i64 as u64);
            l.v58 = 0_i64;
            l.v59 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v57 as i64).wrapping_rem(_d) } }) as u64);
            l.v60 = (0_i64 as u64);
            return Some(if ((l.v60 as i64) <= (l.v59 as i64)) { 27 } else { 29 });
        }
        27 => {
            panic!("index out of bounds");
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v55 = 0_i64;
            l.v61 = 0_i64;
            // function_cf304b(v61, v60);
            // __asm_movups_92(*(int128_t *)v61, __asm_movups(0));
            l.v56 = 0_i64;
            return Some(30);
        }
        30 => {
            // function_13147d0(v19, v56);
            // function_130e130(v19, v56, v53, v55);
            // function_13130d0(v19);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v54 as i64).wrapping_rem(_d) } }) != 0_i64) { 31 } else { 32 });
        }
        31 => {
            // function_cf304b(v17, v56);
            return Some(32);
        }
        32 => {
            // function_13130d0(v19);
            // function_cf3407(v43);
            // function_13130d0(v19);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v31 as i64).wrapping_rem(_d) } }) != 0_i64) { 33 } else { 34 });
        }
        33 => {
            // function_cf304b((int64_t)&v34, v56);
            return Some(34);
        }
        34 => {
            l.v63 = 0_i64;
            // function_13144b0(v63, v19, &g111, 28);
            l.v64 = 0_i64;
            l.v65 = 0_i64;
            // function_13120b0(v63, v19);
            // function_130e130(v19, (int64_t)v20, (int64_t)&g111, 28);
            // function_a376e0(&v66, &g360, 29, 0, 2);
            l.v67 = (0_i64 as i128);
            // __asm_movsd_93(v67);
            return Some(if (l.v65 == 0_i64) { 35 } else { 37 });
        }
        35 => {
            l.v9 = (l.v2.wrapping_sub(8_i64));
            l.v8 = (l.v2.wrapping_add(616_i64));
            return Some(173);
        }
        36 => {
            return Some(170);
        }
        37 => {
            // function_dbf187((int64_t)&g111, v64);
            // __asm_movsd_93(v67);
            l.v68 = 0_i64;
            return Some(if (l.v68 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            l.v9 = (l.v2.wrapping_sub(8_i64));
            l.v8 = (l.v2.wrapping_add(616_i64));
            return Some(173);
        }
        39 => {
            return Some(169);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xdbd9fd | source=crates/kr-screens/src/store/legacy.rs:241 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dbd9fd_part1(l: &mut LocalsDBD9FD, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v69 = (l.v2.wrapping_add(600_i64));
            l.v70 = (l.v2.wrapping_add(48_i64));
            l.v71 = (l.v2.wrapping_add(336_i64));
            l.v72 = (l.v2.wrapping_add(240_i64));
            l.v73 = (l.v2.wrapping_add(576_i64));
            l.v74 = (l.v2.wrapping_add(80_i64));
            l.v75 = l.v74;
            l.v76 = (l.v2.wrapping_add(88_i64));
            l.v77 = (l.v2.wrapping_add(344_i64));
            l.v78 = l.v77;
            l.v79 = (l.v2.wrapping_add(352_i64));
            l.v80 = (l.v2.wrapping_sub(8_i64));
            l.v81 = (l.v2.wrapping_add(656_i64));
            l.v82 = (l.v2.wrapping_add(232_i64));
            l.v83 = (l.v2.wrapping_add(616_i64));
            l.v84 = (l.v2.wrapping_add(568_i64));
            l.v85 = (l.v2.wrapping_add(96_i64));
            l.v86 = l.v85;
            l.v87 = l.v74;
            l.v88 = (l.v2.wrapping_add(40_i64));
            l.v89 = (l.v2.wrapping_add(32_i64));
            l.v90 = l.v89;
            l.v91 = (l.v2.wrapping_add(64_i64));
            l.v92 = (l.v2.wrapping_add(288_i64));
            l.v93 = (l.v2.wrapping_add(152_i64));
            l.v94 = l.v93;
            l.v95 = (l.v2.wrapping_add(160_i64));
            l.v96 = (l.v2.wrapping_add(560_i64));
            l.v97 = (l.v2.wrapping_add(72_i64));
            l.v98 = (l.v2.wrapping_add(256_i64));
            l.v99 = (l.v2.wrapping_add(728_i64));
            l.v100 = (l.v2.wrapping_add(1056_i64));
            l.v101 = (l.v2.wrapping_add(264_i64));
            l.v102 = (l.v2.wrapping_add(168_i64));
            l.v103 = l.v93;
            l.v104 = l.v101;
            l.v105 = (l.v2.wrapping_add(280_i64));
            l.v106 = (l.v2.wrapping_add(16_i64));
            l.v107 = (l.v2.wrapping_add(704_i64));
            l.v108 = (l.v2.wrapping_add(248_i64));
            l.v109 = l.v92;
            l.v110 = (l.v2.wrapping_add(296_i64));
            l.v111 = (l.v2.wrapping_add(304_i64));
            l.v112 = l.v89;
            l.v113 = (l.v2.wrapping_add(824_i64));
            l.v114 = l.v113;
            l.v115 = (l.v2.wrapping_add(856_i64));
            l.v116 = (l.v2.wrapping_add(880_i64));
            l.v117 = (l.v2.wrapping_add(552_i64));
            l.v118 = (l.v2.wrapping_add(312_i64));
            l.v119 = l.v118;
            l.v120 = (l.v2.wrapping_add(320_i64));
            l.v121 = (l.v2.wrapping_add(584_i64));
            l.v122 = (l.v2.wrapping_add(544_i64));
            l.v123 = (l.v2.wrapping_add(103_i64));
            l.v124 = (l.v2.wrapping_add(175_i64));
            l.v125 = l.v71;
            l.v126 = l.v71;
            l.v127 = 0_i64;
            l.v128 = 0_i64;
            l.v129 = l.v64;
            l.v130 = (l.v129.wrapping_add(576_i64));
            // *(int64_t *)v69 = v128;
            // *v70 = v128 + 1;
            // function_eec79e(v17, v127, v129, *(int64_t *)(v2 + 592), 0);
            return Some(41);
        }
        41 => {
            return Some(if (0_i64 == 2_i64) { 42 } else { 46 });
        }
        42 => {
            // function_1314560(*v72, v127);
            l.v128 = 0_i64;
            l.v9 = l.v80;
            l.v8 = l.v83;
            return Some(if (l.v130 == (l.v68.wrapping_add(l.v64))) { 43 } else { 45 });
        }
        43 => {
            return Some(173);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v129 = l.v130;
            l.v130 = (l.v129.wrapping_add(576_i64));
            // *(int64_t *)v69 = v128;
            // *v70 = v128 + 1;
            // function_eec79e(v17, v127, v129, *(int64_t *)(v2 + 592), 0);
            return Some(41);
        }
        46 => {
            // *v73 = v130;
            l.v131 = l.v17;
            // __asm_rep_movsb_memcpy((char *)(v2 + (int64_t)&g551), v131, 168);
            // *v75 = v69;
            // *v76 = 0x35e860;
            // function_cd549c(v17, &g101, v43, 0);
            l.v132 = 0_i64;
            l.v133 = 0_i64;
            // *v80 = 2;
            // function_a376e0(v81, (int64_t *)v132, v133, 0, 2);
            // function_3f795d(*v125, v132);
            // *v80 = 48;
            l.v134 = 0_i64;
            // function_a6ee70(v43, *v83, *(int64_t *)(v2 + 624));
            l.v135 = 0_i64;
            // *v84 = v135;
            // function_a6ee70(v17, v135, *(int64_t *)(v2 + 672));
            // *(int64_t *)(v134 + 16) = *v86;
            // __asm_movups_92(*(int128_t *)v134, __asm_movups(*v87));
            l.v136 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)(v134 + 24), v136);
            // *v88 = v134;
            // *(int64_t *)(v134 + 40) = *v79;
            // function_dbf187(*v82, v129);
            l.v137 = 0_i64;
            l.v138 = (0_i64 as i128);
            // function_da710d(v138);
            // *v90 = __asm_movsd_93(v138);
            // *v91 = 0;
            l.v139 = 0_i64;
            return Some(if (0_i64 != -1_i64) { 47 } else { 48 });
        }
        47 => {
            l.v139 = 0_i64;
            return Some(48);
        }
        48 => {
            // function_d9de99(__asm_movsd(0x3ff0000000000000));
            l.v140 = 0_i64;
            // function_d0a2b7(v140, *(int64_t *)(v129 + 224), (char (**)[41])&g514);
            return Some(if (0_i64 != 0_i64) { 49 } else { 50 });
        }
        49 => {
            l.v141 = (0_i64 as i128);
            return Some(51);
        }
        50 => {
            l.v141 = (0_i64 as i128);
            return Some(51);
        }
        51 => {
            // function_a53c60((int64_t *)v17, v141);
            // *v94 = v17;
            // *v95 = 0x15ebab2;
            // function_cd549c(v43, &g91, v93, v139);
            // function_3f795d(*v125, *v78);
            // *v96 = *v75;
            // *v97 = *v76;
            // *v98 = *v86;
            l.v142 = 0_i64;
            // function_30da80(v93, *(int64_t *)(v129 + 168), v142, v139);
            // function_30da80(v99, *(int64_t *)(v2 + 1080), *(int64_t *)(v2 + 1088), v139);
            // function_d913db(v77, v100);
            // *v80 = 17;
            // function_cd54fd(v101, &g103, 17, v139);
            // function_d90d4a(v43, v2 + 896);
            // *v80 = 8;
            l.v143 = 0_i64;
            // *(int64_t *)v143 = 0;
            // __asm_rep_movsb_memcpy((char *)(v143 + 8), v131, 176);
            // *(int64_t *)(v143 + 200) = *v102;
            // __asm_movups_92(*(int128_t *)(v143 + 184), __asm_movups(*v103));
            // __asm_movups_92(*(int128_t *)(v143 + 208), __asm_movups(*(int128_t *)v99));
            // *(int64_t *)(v143 + 224) = *(int64_t *)(v2 + 744);
            // __asm_movups_92(*(int128_t *)(v143 + 232), __asm_movups(*v104));
            l.v144 = 0_i64;
            // *(int64_t *)(v143 + 248) = v144;
            l.v145 = (0_i64 as i128);
            l.v146 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)(v143 + 256), v145);
            // __asm_movups_92(*(int128_t *)(v143 + 272), v146);
            // *(int64_t *)(v143 + 288) = 0;
            // *(char *)(v143 + 296) = 1;
            // *v78 = v143;
            // *v125 = 7;
            // *v106 = function_d97936(*(int64_t *)(v2 + 536), *(int64_t *)(v2 + 520), v17);
            // __asm_ucomisd_96(__asm_movsd(*v90), __asm_xorpd(v145, v145));
            l.v147 = 0_i64;
            l.v148 = 0_i64;
            // function_30da80(v107, v147, v148, v144);
            // *v80 = 40;
            l.v149 = 0_i64;
            // *v80 = 6;
            // function_cd54fd(v17, &g320, 6, v144);
            l.v150 = l.v149;
            // *v150 = (int64_t)"grid-columngrid-column-startgrid-column-endgrid-row-startgrid-row-endgrid-areaaspect-ratiobackgroundbackground-size-web...
            l.v151 = (l.v149.wrapping_add(8_i64));
            // *v151 = 11;
            l.v152 = (l.v149.wrapping_add(32_i64));
            // *v152 = *v79;
            // __asm_movups_92(*(int128_t *)(v149 + 16), __asm_movups(*v126));
            // *(int64_t *)(v2 + 384) = -1;
            // *(int64_t *)(v2 + 424) = 0;
            // *(int64_t *)(v2 + 408) = (int64_t)&g321;
            // *(int64_t *)(v2 + 416) = 14;
            // *v80 = 1;
            // *v125 = 1;
            // *v78 = v149;
            // *v79 = 1;
            // *(int64_t *)(v2 + 440) = *v106;
            // *(int64_t *)(v2 + 448) = (int64_t)&g505;
            // *v108 = v147;
            // *(int64_t *)(v2 + 456) = v147;
            // *(int64_t *)(v2 + 464) = v148;
            // *(int64_t *)(v2 + 472) = 0;
            // *v80 = 2;
            // *(int64_t *)(v2 + 360) = 2;
            l.v153 = 0_i64;
            // *(int64_t *)(v2 + 368) = v153;
            // *(int64_t *)(v2 + 376) = 2;
            // *(int16_t *)(v2 + 504) = 0;
            // *(int64_t *)(v2 + 488) = *v97;
            // *(int64_t *)(v2 + 496) = *v98;
            // *v109 = 0;
            // *v110 = 8;
            // *v111 = 0;
            l.v154 = 0_i64;
            l.v155 = (l.v154.wrapping_add(24_i64));
            l.v156 = (l.v154.wrapping_add(l.v153));
            // function_d57c16(v92, *(int64_t *)(v156 + 8), *(int64_t *)(v156 + 16));
            return Some(52);
        }
        52 => {
            return Some(if (l.v155 != 48_i64) { 53 } else { 54 });
        }
        53 => {
            l.v154 = l.v155;
            l.v155 = (l.v154.wrapping_add(24_i64));
            l.v156 = (l.v154.wrapping_add(l.v153));
            // function_d57c16(v92, *(int64_t *)(v156 + 8), *(int64_t *)(v156 + 16));
            return Some(52);
        }
        54 => {
            l.v157 = 0_i64;
            l.v158 = 0_i64;
            l.v159 = 0_i64;
            // *v112 = (char)function_d97c2d(v159, *(int64_t *)(v158 + 72), v157, *v111);
            // *v80 = 27;
            // function_13144b0(v113, v158, &g106, 27);
            // *v80 = 14;
            // function_1314cd0(v43, v113, (int64_t)&g321, 14);
            // *v80 = 72;
            l.v160 = l.v43;
            // __asm_rep_movsb_memcpy(v114, v160, 72);
            l.v161 = 0_i64;
            // function_cf3077(v43, v113, (int64_t *)*v150, *v151, v161, *v152);
            // *v80 = 72;
            // __asm_rep_movsb_memcpy(v114, v160, 72);
            // *v80 = 5;
            // function_d08b3f(v43, v113, (int64_t *)&g386, 5, *v108, v148);
            // *v80 = 72;
            // __asm_rep_movsb_memcpy(v114, v160, 72);
            l.v162 = 0_i64;
            l.v163 = 0_i64;
            l.v164 = 0_i64;
            return Some(if (l.v162 != 0_i64) { 55 } else { 59 });
        }
        55 => {
            // function_1314360(v113, (int64_t)&g505);
            l.v167 = 0_i64;
            l.v168 = 0_i64;
            l.v169 = (0_i64 as u64);
            l.v166 = (l.v169 as i64);
            l.v165 = l.v168;
            return Some(if ((l.v169 as i64) <= l.v168) { 56 } else { 58 });
        }
        56 => {
            panic!("index out of bounds");
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v170 = 0_i64;
            l.v171 = 0_i64;
            // *v80 = 32;
            l.v172 = 0_i64;
            // *v80 = 1;
            // *(int64_t *)v172 = 1;
            // *(int64_t *)(v172 + 8) = 1;
            // *(int64_t *)(v172 + 16) = v162;
            // *(int64_t *)(v172 + 24) = (int64_t)&g386;
            // *(char *)v74 = 0;
            // *v76 = v172;
            // *v86 = (int64_t)&g414;
            // function_cfb9fe(v171 + (int64_t)&g595 + v170, v43);
            l.v163 = 1_i64;
            l.v164 = l.v43;
            return Some(59);
        }
        59 => {
            l.v173 = l.v164;
            l.v174 = l.v163;
            // *v117 = v157;
            return Some(if (0_i64 == 0_i64) { 60 } else { 61 });
        }
        60 => {
            // *v119 = 0;
            // *v120 = 1;
            // *(int64_t *)(v2 + 328) = 0;
            l.v178 = l.v174;
            l.v179 = 0_i64;
            l.v180 = l.v173;
            l.v175 = l.v43;
            return Some(65);
        }
        61 => {
            // *v80 = 24;
            // *v94 = function_cd54bf(2, 8, 24, v174);
            // *v95 = 24;
            // *v102 = 0;
            // function_184b37e(v93, 2);
            l.v181 = 0_i64;
            // *v106 = v181 + 2;
            l.v177 = 0_i64;
            // *(int64_t *)v101 = v177 + *v88;
            // *(int64_t *)v99 = v101;
            // *(int64_t *)(v2 + 736) = 0x16f9d48;
            // function_cd549c(v74, &g90, v99, v174);
            l.v182 = 0_i64;
            // *(int64_t *)(v182 + 16) = *v86;
            // __asm_movups_92(*(int128_t *)v182, __asm_movups(*v87));
            l.v176 = (l.v177.wrapping_add(24_i64));
            return Some(62);
        }
        62 => {
            return Some(if (l.v177 != 24_i64) { 63 } else { 64 });
        }
        63 => {
            l.v177 = l.v176;
            // *(int64_t *)v101 = v177 + *v88;
            // *(int64_t *)v99 = v101;
            // *(int64_t *)(v2 + 736) = 0x16f9d48;
            // function_cd549c(v74, &g90, v99, v174);
            l.v182 = 0_i64;
            // *(int64_t *)(v182 + 16) = *v86;
            // __asm_movups_92(*(int128_t *)v182, __asm_movups(*v87));
            l.v176 = (l.v177.wrapping_add(24_i64));
            return Some(62);
        }
        64 => {
            // *v87 = (int128_t)__asm_movaps_94(__asm_movups(*v103));
            l.v183 = 0_i64;
            // *v86 = v183;
            l.v184 = 0_i64;
            // *v80 = 2;
            // function_184aed9(v118, v184, v183, ", not requestedsupport not compiled indrivers/libraries could not be loadednot explicitly enabledhad ...
            // function_176ed0d(v74);
            l.v178 = 0_i64;
            l.v179 = l.v183;
            l.v180 = l.v184;
            l.v175 = l.v74;
            return Some(65);
        }
        65 => {
            l.v185 = l.v175;
            // *v106 = *(int64_t *)v107;
            // *v88 = *(int64_t *)(v2 + 712);
            // *v121 = *(int64_t *)(v2 + 720);
            // function_13120b0(v113, v180);
            // *(char *)(v2 + 884) = 1;
            l.v186 = 0_i64;
            // function_130e130(v186, (int64_t)*v116, v179, v178);
            // *v122 = v186;
            // *v80 = 17;
            // function_13144b0(v99, v186, &g110, 17);
            // function_13120b0(v99, v186);
            // *(char *)(v2 + 788) = 1;
            l.v187 = (0_i64 as u32);
            l.v188 = 0_i64;
            // function_130e130(v188, (int64_t)v187, (int64_t)&g110, 17);
            // *v123 = -2;
            // function_1315470();
            l.v189 = 0_i64;
            // *v80 = 14;
            l.v190 = (0_i64 as u64);
            l.v191 = 0_i64;
            l.v192 = l.v189;
            return Some(if ((l.v190 as i64) != 1_i64) { 66 } else { 70 });
        }
        66 => {
            l.v193 = (0_i64 as u64);
            l.v194 = 0_i64;
            l.v195 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v193 as i64).wrapping_rem(_d) } }) as u64);
            l.v196 = (0_i64 as u64);
            l.v166 = (l.v196 as i64);
            l.v165 = (l.v195 as i64);
            return Some(if ((l.v196 as i64) <= (l.v195 as i64)) { 67 } else { 69 });
        }
        67 => {
            panic!("index out of bounds");
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v191 = 0_i64;
            l.v197 = 0_i64;
            l.v198 = (l.v197.wrapping_add(1864_i64));
            // function_cf304b(v198, v196);
            // *(int64_t *)(v197 + 1880) = *v86;
            // __asm_movups_92(*(int128_t *)v198, __asm_movups(*v87));
            l.v192 = 0_i64;
            return Some(70);
        }
        70 => {
            l.v199 = l.v192;
            // function_13147d0(v188, v199);
            // function_130e130(v188, v199, v189, v191);
            // function_13130d0(v188);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v190 as i64).wrapping_rem(_d) } }) != 0_i64) { 71 } else { 72 });
        }
        71 => {
            // function_cf304b(v185, v199);
            return Some(72);
        }
        72 => {
            // *(char *)(v2 + 287) = -2;
            // function_1315470();
            l.v200 = 0_i64;
            // *v80 = 14;
            l.v201 = (0_i64 as u64);
            l.v202 = 0_i64;
            l.v203 = l.v200;
            return Some(if ((l.v201 as i64) != 1_i64) { 73 } else { 77 });
        }
        73 => {
            l.v204 = (0_i64 as u64);
            l.v205 = 0_i64;
            l.v206 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v204 as i64).wrapping_rem(_d) } }) as u64);
            l.v207 = (0_i64 as u64);
            l.v166 = (l.v207 as i64);
            l.v165 = (l.v206 as i64);
            return Some(if ((l.v207 as i64) <= (l.v206 as i64)) { 74 } else { 76 });
        }
        74 => {
            panic!("index out of bounds");
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v202 = 0_i64;
            l.v208 = 0_i64;
            l.v209 = (l.v208.wrapping_add(1864_i64));
            // function_cf304b(v209, v207);
            // *(int64_t *)(v208 + 1880) = *v105;
            // __asm_movups_92(*(int128_t *)v209, __asm_movups(*v104));
            l.v203 = 0_i64;
            return Some(77);
        }
        77 => {
            // function_13147d0(v188, v203);
            // function_130e130(v188, v203, v200, v202);
            // *v80 = 24;
            // function_13144b0(v185, v188, &g122, 24);
            // *v80 = 16;
            // function_1315340(v93, v185, (int32_t)(*v112 ^ 1), &g60, 16);
            // function_cf6e4e(v185, v93, &g58, 16, v118);
            // function_1310d10(v185, v93);
            // function_13130d0(v188);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v201 as i64).wrapping_rem(_d) } }) != 0_i64) { 78 } else { 79 });
        }
        78 => {
            // function_cf304b(v101, v93);
            return Some(79);
        }
        79 => {
            // *v123 = -2;
            // function_1315470();
            l.v210 = 0_i64;
            // *v80 = 14;
            l.v211 = (0_i64 as u64);
            l.v212 = 0_i64;
            l.v213 = l.v210;
            return Some(if ((l.v211 as i64) != 1_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xdbd9fd | source=crates/kr-screens/src/store/legacy.rs:241 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dbd9fd_part2(l: &mut LocalsDBD9FD, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v214 = (0_i64 as u64);
            l.v215 = 0_i64;
            l.v216 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v214 as i64).wrapping_rem(_d) } }) as u64);
            l.v217 = (0_i64 as u64);
            l.v166 = (l.v217 as i64);
            l.v165 = (l.v216 as i64);
            return Some(if ((l.v217 as i64) <= (l.v216 as i64)) { 81 } else { 83 });
        }
        81 => {
            panic!("index out of bounds");
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v212 = 0_i64;
            l.v218 = 0_i64;
            l.v219 = (l.v218.wrapping_add(1864_i64));
            // function_cf304b(v219, v217);
            // *(int64_t *)(v218 + 1880) = *v86;
            // __asm_movups_92(*(int128_t *)v219, __asm_movups(*v87));
            l.v213 = 0_i64;
            return Some(84);
        }
        84 => {
            l.v220 = l.v213;
            // function_13147d0(v188, v220);
            // function_130e130(v188, v220, v210, v212);
            // function_13130d0(v188);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v211 as i64).wrapping_rem(_d) } }) != 0_i64) { 85 } else { 86 });
        }
        85 => {
            // function_cf304b(v185, v220);
            return Some(86);
        }
        86 => {
            // *v80 = 23;
            // function_13144b0(v185, v188, &g114, 23);
            // function_13120b0(v185, v188);
            // *(char *)(v2 + 140) = 1;
            l.v221 = (0_i64 as u32);
            l.v222 = 0_i64;
            // function_130e130(v222, (int64_t)v221, (int64_t)&g114, 23);
            l.v223 = 0_i64;
            // function_cf3742(v222, v223, *v121);
            // function_3f795d(*v106, v223);
            // function_13130d0(v222);
            // function_cf3407(v185);
            // *v124 = -2;
            // function_1315470();
            l.v224 = 0_i64;
            l.v225 = (0_i64 as u64);
            l.v226 = 0_i64;
            l.v227 = l.v224;
            return Some(if ((l.v225 as i64) != 1_i64) { 87 } else { 91 });
        }
        87 => {
            l.v228 = (0_i64 as u64);
            l.v229 = 0_i64;
            l.v230 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v228 as i64).wrapping_rem(_d) } }) as u64);
            l.v231 = (0_i64 as u64);
            l.v166 = (l.v231 as i64);
            l.v165 = (l.v230 as i64);
            return Some(if ((l.v231 as i64) <= (l.v230 as i64)) { 88 } else { 90 });
        }
        88 => {
            panic!("index out of bounds");
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v226 = 0_i64;
            l.v232 = 0_i64;
            l.v233 = (l.v232.wrapping_add(1864_i64));
            // function_cf304b(v233, v231);
            // *(int64_t *)(v232 + 1880) = *v102;
            // __asm_movups_92(*(int128_t *)v233, __asm_movups(*v103));
            l.v227 = 0_i64;
            return Some(91);
        }
        91 => {
            // function_13147d0(v188, v227);
            // function_130e130(v188, v227, v224, v226);
            // *v80 = 26;
            // function_13144b0(v185, v188, &g120, 26);
            l.v234 = (0_i64 as i8);
            // *v80 = 1;
            l.v235 = 0_i64;
            // function_cf3450(v185, v235, v234 == 0 ? 0 : (int32_t)*v98);
            // function_13130d0(v188);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v225 as i64).wrapping_rem(_d) } }) != 0_i64) { 92 } else { 93 });
        }
        92 => {
            // function_cf304b(v93, v235);
            return Some(93);
        }
        93 => {
            // *v124 = -2;
            // function_1315470();
            l.v236 = 0_i64;
            l.v237 = (0_i64 as u64);
            l.v238 = 0_i64;
            l.v239 = l.v236;
            return Some(if ((l.v237 as i64) != 1_i64) { 94 } else { 98 });
        }
        94 => {
            l.v240 = (0_i64 as u64);
            l.v241 = 0_i64;
            l.v242 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v240 as i64).wrapping_rem(_d) } }) as u64);
            l.v243 = (0_i64 as u64);
            l.v166 = (l.v243 as i64);
            l.v165 = (l.v242 as i64);
            return Some(if ((l.v243 as i64) <= (l.v242 as i64)) { 95 } else { 97 });
        }
        95 => {
            panic!("index out of bounds");
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v238 = 0_i64;
            l.v244 = 0_i64;
            l.v245 = (l.v244.wrapping_add(1864_i64));
            // function_cf304b(v245, v243);
            // *(int64_t *)(v244 + 1880) = *v102;
            // __asm_movups_92(*(int128_t *)v245, __asm_movups(*v103));
            l.v239 = 0_i64;
            return Some(98);
        }
        98 => {
            l.v246 = 0_i64;
            // function_13147d0(v188, v239);
            // function_130e130(v188, v239, v236, v238);
            l.v247 = 0_i64;
            l.v248 = l.v239;
            return Some(if (l.v246 != 0_i64) { 99 } else { 100 });
        }
        99 => {
            // *v80 = 25;
            // function_13144b0(v185, v188, &g121, 25);
            // function_d9cad6(v185, v246, (int64_t)&g515);
            l.v248 = l.v246;
            return Some(100);
        }
        100 => {
            // function_13130d0(v188);
            l.v249 = 0_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v237 as i64).wrapping_rem(_d) } }) != 0_i64) { 101 } else { 102 });
        }
        101 => {
            // function_cf304b(v93, v248);
            return Some(102);
        }
        102 => {
            // function_13130d0(v188);
            // function_cf3407(v99);
            // function_13130d0(*v122);
            // function_cf3407(v113);
            // function_3f795d(*v119, *v120);
            // function_d2af70(*v109, *v117);
            // function_d9ca63(v71);
            // function_3f795d(*v96, *v97);
            // function_3f795d(*(int64_t *)(v2 + 680), *v108);
            // function_3f795d(*v81, *v84);
            // function_d00944(v100);
            l.v250 = 0_i64;
            l.v251 = l.v71;
            l.v9 = l.v80;
            l.v8 = l.v83;
            return Some(103);
        }
        103 => {
            return Some(if (l.v249 != l.v250) { 104 } else { 167 });
        }
        104 => {
            l.v252 = l.v185;
            l.v253 = l.v250;
            l.v127 = l.v247;
            l.v128 = 0_i64;
            l.v129 = l.v249;
            l.v130 = (l.v129.wrapping_add(576_i64));
            // *(int64_t *)v69 = v128;
            // *v70 = v128 + 1;
            // function_eec79e(v251, v127, v129, *(int64_t *)(v2 + 592), 0);
            return Some(105);
        }
        105 => {
            return Some(if (0_i64 == 2_i64) { 106 } else { 110 });
        }
        106 => {
            // function_1314560(*v72, v127);
            l.v128 = 0_i64;
            l.v9 = l.v80;
            l.v8 = l.v83;
            return Some(if (l.v130 == l.v253) { 107 } else { 109 });
        }
        107 => {
            return Some(173);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v129 = l.v130;
            l.v130 = (l.v129.wrapping_add(576_i64));
            // *(int64_t *)v69 = v128;
            // *v70 = v128 + 1;
            // function_eec79e(v251, v127, v129, *(int64_t *)(v2 + 592), 0);
            return Some(105);
        }
        110 => {
            // *v73 = v130;
            l.v131 = l.v251;
            // __asm_rep_movsb_memcpy((char *)(v2 + (int64_t)&g551), v131, 168);
            // *v75 = v69;
            // *v76 = 0x35e860;
            // function_cd549c(v251, &g101, v252, 0);
            l.v132 = 0_i64;
            l.v133 = 0_i64;
            // *v80 = 2;
            // function_a376e0(v81, (int64_t *)v132, v133, 0, 2);
            // function_3f795d(*v125, v132);
            // *v80 = 48;
            l.v134 = 0_i64;
            // function_a6ee70(v252, *v83, *(int64_t *)(v2 + 624));
            l.v135 = 0_i64;
            // *v84 = v135;
            // function_a6ee70(v251, v135, *(int64_t *)(v2 + 672));
            // *(int64_t *)(v134 + 16) = *v86;
            // __asm_movups_92(*(int128_t *)v134, __asm_movups(*v87));
            l.v136 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)(v134 + 24), v136);
            // *v88 = v134;
            // *(int64_t *)(v134 + 40) = *v79;
            // function_dbf187(*v82, v129);
            l.v137 = 0_i64;
            l.v138 = (0_i64 as i128);
            // function_da710d(v138);
            // *v90 = __asm_movsd_93(v138);
            // *v91 = 0;
            l.v139 = 0_i64;
            return Some(if (0_i64 != -1_i64) { 111 } else { 112 });
        }
        111 => {
            l.v139 = 0_i64;
            return Some(112);
        }
        112 => {
            // function_d9de99(__asm_movsd(0x3ff0000000000000));
            l.v140 = 0_i64;
            // function_d0a2b7(v140, *(int64_t *)(v129 + 224), (char (**)[41])&g514);
            return Some(if (0_i64 != 0_i64) { 113 } else { 114 });
        }
        113 => {
            l.v141 = (0_i64 as i128);
            return Some(115);
        }
        114 => {
            l.v141 = (0_i64 as i128);
            return Some(115);
        }
        115 => {
            // function_a53c60((int64_t *)v251, v141);
            // *v94 = v251;
            // *v95 = 0x15ebab2;
            // function_cd549c(v252, &g91, v93, v139);
            // function_3f795d(*v125, *v78);
            // *v96 = *v75;
            // *v97 = *v76;
            // *v98 = *v86;
            l.v142 = 0_i64;
            // function_30da80(v93, *(int64_t *)(v129 + 168), v142, v139);
            // function_30da80(v99, *(int64_t *)(v2 + 1080), *(int64_t *)(v2 + 1088), v139);
            // function_d913db(v77, v100);
            // *v80 = 17;
            // function_cd54fd(v101, &g103, 17, v139);
            // function_d90d4a(v252, v2 + 896);
            // *v80 = 8;
            l.v143 = 0_i64;
            // *(int64_t *)v143 = 0;
            // __asm_rep_movsb_memcpy((char *)(v143 + 8), v131, 176);
            // *(int64_t *)(v143 + 200) = *v102;
            // __asm_movups_92(*(int128_t *)(v143 + 184), __asm_movups(*v103));
            // __asm_movups_92(*(int128_t *)(v143 + 208), __asm_movups(*(int128_t *)v99));
            // *(int64_t *)(v143 + 224) = *(int64_t *)(v2 + 744);
            // __asm_movups_92(*(int128_t *)(v143 + 232), __asm_movups(*v104));
            l.v144 = 0_i64;
            // *(int64_t *)(v143 + 248) = v144;
            l.v145 = (0_i64 as i128);
            l.v146 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)(v143 + 256), v145);
            // __asm_movups_92(*(int128_t *)(v143 + 272), v146);
            // *(int64_t *)(v143 + 288) = 0;
            // *(char *)(v143 + 296) = 1;
            // *v78 = v143;
            // *v125 = 7;
            l.v254 = 0_i64;
            // *v106 = function_d97936(*(int64_t *)(v2 + 536), v254, v251);
            // __asm_ucomisd_96(__asm_movsd(*v90), __asm_xorpd(v145, v145));
            l.v147 = 0_i64;
            l.v148 = 0_i64;
            // function_30da80(v107, v147, v148, v144);
            // *v80 = 40;
            l.v149 = 0_i64;
            // *v80 = 6;
            // function_cd54fd(v251, &g320, 6, v144);
            l.v150 = l.v149;
            // *v150 = (int64_t)"grid-columngrid-column-startgrid-column-endgrid-row-startgrid-row-endgrid-areaaspect-ratiobackgroundbackground-size-web...
            l.v151 = (l.v149.wrapping_add(8_i64));
            // *v151 = 11;
            l.v152 = (l.v149.wrapping_add(32_i64));
            // *v152 = *v79;
            // __asm_movups_92(*(int128_t *)(v149 + 16), __asm_movups(*v126));
            // *(int64_t *)(v2 + 384) = -1;
            // *(int64_t *)(v2 + 424) = 0;
            // *(int64_t *)(v2 + 408) = (int64_t)&g321;
            // *(int64_t *)(v2 + 416) = 14;
            // *v80 = 1;
            // *v125 = 1;
            // *v78 = v149;
            // *v79 = 1;
            // *(int64_t *)(v2 + 440) = *v106;
            // *(int64_t *)(v2 + 448) = (int64_t)&g505;
            // *v108 = v147;
            // *(int64_t *)(v2 + 456) = v147;
            // *(int64_t *)(v2 + 464) = v148;
            // *(int64_t *)(v2 + 472) = 0;
            // *v80 = 2;
            // *(int64_t *)(v2 + 360) = 2;
            l.v153 = 0_i64;
            // *(int64_t *)(v2 + 368) = v153;
            // *(int64_t *)(v2 + 376) = 2;
            // *(int16_t *)(v2 + 504) = 0;
            // *(int64_t *)(v2 + 488) = *v97;
            // *(int64_t *)(v2 + 496) = *v98;
            // *v109 = 0;
            // *v110 = 8;
            // *v111 = 0;
            l.v154 = 0_i64;
            l.v155 = (l.v154.wrapping_add(24_i64));
            l.v156 = (l.v154.wrapping_add(l.v153));
            // function_d57c16(v92, *(int64_t *)(v156 + 8), *(int64_t *)(v156 + 16));
            return Some(116);
        }
        116 => {
            return Some(if (l.v155 != 48_i64) { 117 } else { 118 });
        }
        117 => {
            l.v154 = l.v155;
            l.v155 = (l.v154.wrapping_add(24_i64));
            l.v156 = (l.v154.wrapping_add(l.v153));
            // function_d57c16(v92, *(int64_t *)(v156 + 8), *(int64_t *)(v156 + 16));
            return Some(116);
        }
        118 => {
            l.v157 = 0_i64;
            l.v158 = 0_i64;
            l.v159 = 0_i64;
            // *v112 = (char)function_d97c2d(v159, *(int64_t *)(v158 + 72), v157, *v111);
            // *v80 = 27;
            // function_13144b0(v113, v158, &g106, 27);
            // *v80 = 14;
            // function_1314cd0(v252, v113, (int64_t)&g321, 14);
            // *v80 = 72;
            l.v160 = l.v252;
            // __asm_rep_movsb_memcpy(v114, v160, 72);
            l.v161 = 0_i64;
            // function_cf3077(v252, v113, (int64_t *)*v150, *v151, v161, *v152);
            // *v80 = 72;
            // __asm_rep_movsb_memcpy(v114, v160, 72);
            // *v80 = 5;
            // function_d08b3f(v252, v113, (int64_t *)&g386, 5, *v108, v148);
            // *v80 = 72;
            // __asm_rep_movsb_memcpy(v114, v160, 72);
            l.v162 = 0_i64;
            l.v163 = 0_i64;
            l.v164 = 0_i64;
            return Some(if (l.v162 != 0_i64) { 119 } else { 123 });
        }
        119 => {
            // function_1314360(v113, (int64_t)&g505);
            l.v167 = 0_i64;
            l.v168 = 0_i64;
            l.v169 = (0_i64 as u64);
            l.v166 = (l.v169 as i64);
            l.v165 = l.v168;
            return Some(if ((l.v169 as i64) <= l.v168) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xdbd9fd | source=crates/kr-screens/src/store/legacy.rs:241 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dbd9fd_part3(l: &mut LocalsDBD9FD, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            panic!("index out of bounds");
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v170 = 0_i64;
            l.v171 = 0_i64;
            // *v80 = 32;
            l.v172 = 0_i64;
            // *v80 = 1;
            // *(int64_t *)v172 = 1;
            // *(int64_t *)(v172 + 8) = 1;
            // *(int64_t *)(v172 + 16) = v162;
            // *(int64_t *)(v172 + 24) = (int64_t)&g386;
            // *(char *)v74 = 0;
            // *v76 = v172;
            // *v86 = (int64_t)&g414;
            // function_cfb9fe(v171 + (int64_t)&g595 + v170, v252);
            l.v163 = 1_i64;
            l.v164 = l.v252;
            return Some(123);
        }
        123 => {
            l.v173 = l.v164;
            l.v174 = l.v163;
            // *v117 = v157;
            return Some(if (0_i64 == 0_i64) { 124 } else { 125 });
        }
        124 => {
            // *v119 = 0;
            // *v120 = 1;
            // *(int64_t *)(v2 + 328) = 0;
            l.v178 = l.v174;
            l.v179 = 0_i64;
            l.v180 = l.v173;
            l.v175 = l.v252;
            return Some(129);
        }
        125 => {
            // *v80 = 24;
            // *v94 = function_cd54bf(2, 8, 24, v174);
            // *v95 = 24;
            // *v102 = 0;
            // function_184b37e(v93, 2);
            l.v181 = 0_i64;
            // *v106 = v181 + 2;
            l.v177 = 0_i64;
            // *(int64_t *)v101 = v177 + *v88;
            // *(int64_t *)v99 = v101;
            // *(int64_t *)(v2 + 736) = 0x16f9d48;
            // function_cd549c(v74, &g90, v99, v174);
            l.v182 = 0_i64;
            // *(int64_t *)(v182 + 16) = *v86;
            // __asm_movups_92(*(int128_t *)v182, __asm_movups(*v87));
            l.v176 = (l.v177.wrapping_add(24_i64));
            return Some(126);
        }
        126 => {
            return Some(if (l.v177 != 24_i64) { 127 } else { 128 });
        }
        127 => {
            l.v177 = l.v176;
            // *(int64_t *)v101 = v177 + *v88;
            // *(int64_t *)v99 = v101;
            // *(int64_t *)(v2 + 736) = 0x16f9d48;
            // function_cd549c(v74, &g90, v99, v174);
            l.v182 = 0_i64;
            // *(int64_t *)(v182 + 16) = *v86;
            // __asm_movups_92(*(int128_t *)v182, __asm_movups(*v87));
            l.v176 = (l.v177.wrapping_add(24_i64));
            return Some(126);
        }
        128 => {
            // *v87 = (int128_t)__asm_movaps_94(__asm_movups(*v103));
            l.v183 = 0_i64;
            // *v86 = v183;
            l.v184 = 0_i64;
            // *v80 = 2;
            // function_184aed9(v118, v184, v183, ", not requestedsupport not compiled indrivers/libraries could not be loadednot explicitly enabledhad ...
            // function_176ed0d(v74);
            l.v178 = 0_i64;
            l.v179 = l.v183;
            l.v180 = l.v184;
            l.v175 = l.v74;
            return Some(129);
        }
        129 => {
            l.v185 = l.v175;
            // *v106 = *(int64_t *)v107;
            // *v88 = *(int64_t *)(v2 + 712);
            // *v121 = *(int64_t *)(v2 + 720);
            // function_13120b0(v113, v180);
            // *(char *)(v2 + 884) = 1;
            l.v186 = 0_i64;
            // function_130e130(v186, (int64_t)*v116, v179, v178);
            // *v122 = v186;
            // *v80 = 17;
            // function_13144b0(v99, v186, &g110, 17);
            // function_13120b0(v99, v186);
            // *(char *)(v2 + 788) = 1;
            l.v187 = (0_i64 as u32);
            l.v188 = 0_i64;
            // function_130e130(v188, (int64_t)v187, (int64_t)&g110, 17);
            // *v123 = -2;
            // function_1315470();
            l.v189 = 0_i64;
            // *v80 = 14;
            l.v190 = (0_i64 as u64);
            l.v191 = 0_i64;
            l.v192 = l.v189;
            return Some(if ((l.v190 as i64) != 1_i64) { 130 } else { 134 });
        }
        130 => {
            l.v193 = (0_i64 as u64);
            l.v194 = 0_i64;
            l.v195 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v193 as i64).wrapping_rem(_d) } }) as u64);
            l.v196 = (0_i64 as u64);
            l.v166 = (l.v196 as i64);
            l.v165 = (l.v195 as i64);
            return Some(if ((l.v196 as i64) <= (l.v195 as i64)) { 131 } else { 133 });
        }
        131 => {
            panic!("index out of bounds");
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v191 = 0_i64;
            l.v197 = 0_i64;
            l.v198 = (l.v197.wrapping_add(1864_i64));
            // function_cf304b(v198, v196);
            // *(int64_t *)(v197 + 1880) = *v86;
            // __asm_movups_92(*(int128_t *)v198, __asm_movups(*v87));
            l.v192 = 0_i64;
            return Some(134);
        }
        134 => {
            l.v199 = l.v192;
            // function_13147d0(v188, v199);
            // function_130e130(v188, v199, v189, v191);
            // function_13130d0(v188);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v190 as i64).wrapping_rem(_d) } }) != 0_i64) { 135 } else { 136 });
        }
        135 => {
            // function_cf304b(v185, v199);
            return Some(136);
        }
        136 => {
            // *(char *)(v2 + 287) = -2;
            // function_1315470();
            l.v200 = 0_i64;
            // *v80 = 14;
            l.v201 = (0_i64 as u64);
            l.v202 = 0_i64;
            l.v203 = l.v200;
            return Some(if ((l.v201 as i64) != 1_i64) { 137 } else { 141 });
        }
        137 => {
            l.v204 = (0_i64 as u64);
            l.v205 = 0_i64;
            l.v206 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v204 as i64).wrapping_rem(_d) } }) as u64);
            l.v207 = (0_i64 as u64);
            l.v166 = (l.v207 as i64);
            l.v165 = (l.v206 as i64);
            return Some(if ((l.v207 as i64) <= (l.v206 as i64)) { 138 } else { 140 });
        }
        138 => {
            panic!("index out of bounds");
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v202 = 0_i64;
            l.v208 = 0_i64;
            l.v209 = (l.v208.wrapping_add(1864_i64));
            // function_cf304b(v209, v207);
            // *(int64_t *)(v208 + 1880) = *v105;
            // __asm_movups_92(*(int128_t *)v209, __asm_movups(*v104));
            l.v203 = 0_i64;
            return Some(141);
        }
        141 => {
            // function_13147d0(v188, v203);
            // function_130e130(v188, v203, v200, v202);
            // *v80 = 24;
            // function_13144b0(v185, v188, &g122, 24);
            // *v80 = 16;
            // function_1315340(v93, v185, (int32_t)(*v112 ^ 1), &g60, 16);
            // function_cf6e4e(v185, v93, &g58, 16, v118);
            // function_1310d10(v185, v93);
            // function_13130d0(v188);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v201 as i64).wrapping_rem(_d) } }) != 0_i64) { 142 } else { 143 });
        }
        142 => {
            // function_cf304b(v101, v93);
            return Some(143);
        }
        143 => {
            // *v123 = -2;
            // function_1315470();
            l.v210 = 0_i64;
            // *v80 = 14;
            l.v211 = (0_i64 as u64);
            l.v212 = 0_i64;
            l.v213 = l.v210;
            return Some(if ((l.v211 as i64) != 1_i64) { 144 } else { 148 });
        }
        144 => {
            l.v214 = (0_i64 as u64);
            l.v215 = 0_i64;
            l.v216 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v214 as i64).wrapping_rem(_d) } }) as u64);
            l.v217 = (0_i64 as u64);
            l.v166 = (l.v217 as i64);
            l.v165 = (l.v216 as i64);
            return Some(if ((l.v217 as i64) <= (l.v216 as i64)) { 145 } else { 147 });
        }
        145 => {
            panic!("index out of bounds");
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v212 = 0_i64;
            l.v218 = 0_i64;
            l.v219 = (l.v218.wrapping_add(1864_i64));
            // function_cf304b(v219, v217);
            // *(int64_t *)(v218 + 1880) = *v86;
            // __asm_movups_92(*(int128_t *)v219, __asm_movups(*v87));
            l.v213 = 0_i64;
            return Some(148);
        }
        148 => {
            l.v220 = l.v213;
            // function_13147d0(v188, v220);
            // function_130e130(v188, v220, v210, v212);
            // function_13130d0(v188);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v211 as i64).wrapping_rem(_d) } }) != 0_i64) { 149 } else { 150 });
        }
        149 => {
            // function_cf304b(v185, v220);
            return Some(150);
        }
        150 => {
            // *v80 = 23;
            // function_13144b0(v185, v188, &g114, 23);
            // function_13120b0(v185, v188);
            // *(char *)(v2 + 140) = 1;
            l.v221 = (0_i64 as u32);
            l.v222 = 0_i64;
            // function_130e130(v222, (int64_t)v221, (int64_t)&g114, 23);
            l.v223 = 0_i64;
            // function_cf3742(v222, v223, *v121);
            // function_3f795d(*v106, v223);
            // function_13130d0(v222);
            // function_cf3407(v185);
            // *v124 = -2;
            // function_1315470();
            l.v224 = 0_i64;
            l.v225 = (0_i64 as u64);
            l.v226 = 0_i64;
            l.v227 = l.v224;
            return Some(if ((l.v225 as i64) != 1_i64) { 151 } else { 155 });
        }
        151 => {
            l.v228 = (0_i64 as u64);
            l.v229 = 0_i64;
            l.v230 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v228 as i64).wrapping_rem(_d) } }) as u64);
            l.v231 = (0_i64 as u64);
            l.v166 = (l.v231 as i64);
            l.v165 = (l.v230 as i64);
            return Some(if ((l.v231 as i64) <= (l.v230 as i64)) { 152 } else { 154 });
        }
        152 => {
            panic!("index out of bounds");
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v226 = 0_i64;
            l.v232 = 0_i64;
            l.v233 = (l.v232.wrapping_add(1864_i64));
            // function_cf304b(v233, v231);
            // *(int64_t *)(v232 + 1880) = *v102;
            // __asm_movups_92(*(int128_t *)v233, __asm_movups(*v103));
            l.v227 = 0_i64;
            return Some(155);
        }
        155 => {
            // function_13147d0(v188, v227);
            // function_130e130(v188, v227, v224, v226);
            // *v80 = 26;
            // function_13144b0(v185, v188, &g120, 26);
            l.v234 = (0_i64 as i8);
            // *v80 = 1;
            l.v235 = 0_i64;
            // function_cf3450(v185, v235, v234 == 0 ? 0 : (int32_t)*v98);
            // function_13130d0(v188);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v225 as i64).wrapping_rem(_d) } }) != 0_i64) { 156 } else { 157 });
        }
        156 => {
            // function_cf304b(v93, v235);
            return Some(157);
        }
        157 => {
            // *v124 = -2;
            // function_1315470();
            l.v236 = 0_i64;
            l.v237 = (0_i64 as u64);
            l.v238 = 0_i64;
            l.v239 = l.v236;
            return Some(if ((l.v237 as i64) != 1_i64) { 158 } else { 162 });
        }
        158 => {
            l.v240 = (0_i64 as u64);
            l.v241 = 0_i64;
            l.v242 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v240 as i64).wrapping_rem(_d) } }) as u64);
            l.v243 = (0_i64 as u64);
            l.v166 = (l.v243 as i64);
            l.v165 = (l.v242 as i64);
            return Some(if ((l.v243 as i64) <= (l.v242 as i64)) { 159 } else { 161 });
        }
        159 => {
            panic!("index out of bounds");
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xdbd9fd | source=crates/kr-screens/src/store/legacy.rs:241 | blocks=160..185
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dbd9fd_part4(l: &mut LocalsDBD9FD, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v238 = 0_i64;
            l.v244 = 0_i64;
            l.v245 = (l.v244.wrapping_add(1864_i64));
            // function_cf304b(v245, v243);
            // *(int64_t *)(v244 + 1880) = *v102;
            // __asm_movups_92(*(int128_t *)v245, __asm_movups(*v103));
            l.v239 = 0_i64;
            return Some(162);
        }
        162 => {
            l.v246 = 0_i64;
            // function_13147d0(v188, v239);
            // function_130e130(v188, v239, v236, v238);
            l.v247 = 0_i64;
            l.v248 = l.v239;
            return Some(if (l.v246 != 0_i64) { 163 } else { 164 });
        }
        163 => {
            // *v80 = 25;
            // function_13144b0(v185, v188, &g121, 25);
            // function_d9cad6(v185, v246, (int64_t)&g515);
            l.v248 = l.v246;
            return Some(164);
        }
        164 => {
            // function_13130d0(v188);
            l.v249 = 0_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v237 as i64).wrapping_rem(_d) } }) != 0_i64) { 165 } else { 166 });
        }
        165 => {
            // function_cf304b(v93, v248);
            return Some(166);
        }
        166 => {
            // function_13130d0(v188);
            // function_cf3407(v99);
            // function_13130d0(*v122);
            // function_cf3407(v113);
            // function_3f795d(*v119, *v120);
            // function_d2af70(*v109, *v117);
            // function_d9ca63(v71);
            // function_3f795d(*v96, *v97);
            // function_3f795d(*(int64_t *)(v2 + 680), *v108);
            // function_3f795d(*v81, *v84);
            // function_d00944(v100);
            l.v250 = 0_i64;
            l.v251 = l.v71;
            l.v9 = l.v80;
            l.v8 = l.v83;
            return Some(103);
        }
        167 => {
            return Some(173);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            // function_3f795d(*(int64_t *)(v2 + 608), *v8);
            // function_d00583(v2 + (int64_t)&g539);
            // function_13130d0(*(int64_t *)(v2 + (int64_t)&g574 + 32));
            // function_cf3407(v2 + (int64_t)&g574);
            // *(char *)(v2 + 359) = -2;
            // function_1315470();
            l.v255 = 0_i64;
            // *v9 = 14;
            l.v256 = (l.v2.wrapping_add(24_i64));
            l.v257 = 0_i64;
            l.v258 = (0_i64 as u64);
            return Some(if ((l.v258 as i64) != 1_i64) { 174 } else { 178 });
        }
        174 => {
            // *v9 = 14;
            l.v262 = (0_i64 as u64);
            l.v263 = 0_i64;
            l.v264 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v262 as i64).wrapping_rem(_d) } }) as u64);
            l.v265 = (0_i64 as u64);
            return Some(if ((l.v265 as i64) <= (l.v264 as i64)) { 175 } else { 177 });
        }
        175 => {
            panic!("index out of bounds");
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v266 = 0_i64;
            l.v267 = 0_i64;
            l.v268 = (l.v267.wrapping_add(1864_i64));
            // function_cf304b(v268, v265);
            // *(int64_t *)(v267 + 1880) = *(int64_t *)(v2 + 352);
            // __asm_movups_92(*(int128_t *)v268, __asm_movups(*(int128_t *)(v2 + 336)));
            l.v261 = l.v266;
            l.v260 = 0_i64;
            l.v259 = 0_i64;
            return Some(179);
        }
        178 => {
            l.v261 = 0_i64;
            l.v260 = l.v255;
            l.v259 = 0_i64;
            return Some(179);
        }
        179 => {
            l.v269 = 0_i64;
            // function_13147d0(v269, v260);
            // function_130e130(v269, v260, v255, v261);
            // function_13130d0(v269);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v258 as i64).wrapping_rem(_d) } }) != 0_i64) { 180 } else { 181 });
        }
        180 => {
            // function_cf304b(v2 + 336, v260);
            return Some(181);
        }
        181 => {
            // function_13130d0(*(int64_t *)(v2 + (int64_t)&g572 + 32));
            // function_cf3407(v2 + (int64_t)&g572);
            l.v270 = 0_i64;
            // function_3f795d(*(int64_t *)(v2 + 632), v270);
            // *v9 = -1;
            // function_cf5237(-1, v270);
            // function_d0032d(*(int64_t *)(v2 + 1264));
            // function_3f795d(*(int64_t *)(v2 + 800), *(int64_t *)(v2 + 808));
            // function_d0032d(*(int64_t *)(v2 + (int64_t)&g567));
            l._ret = 0_i64;
            return None;
        }
        182 => {
            return Some(183);
        }
        183 => {
            // function_1314560(a2, (int64_t)&v3);
            // function_d0032d(*(int64_t *)(v2 + (int64_t)&g567));
            l._ret = 0_i64;
            return None;
        }
        184 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xdbd9fd | size=6026B | source=crates/kr-screens/src/store/legacy.rs:241
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dbd9fd(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = LocalsDBD9FD {
        a1,
        a2,
        a3,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i128,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i64,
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
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: false,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_u32,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_u64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_u64,
        v194: 0_i64,
        v195: 0_u64,
        v196: 0_u64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i32,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_u64,
        v205: 0_i64,
        v206: 0_u64,
        v207: 0_u64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_u64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_u64,
        v217: 0_u64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_u64,
        v220: 0_i64,
        v221: 0_u32,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_u64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_u64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_u64,
        v231: 0_u64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i8,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_u64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_u64,
        v241: 0_i64,
        v242: 0_u64,
        v243: 0_u64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_u64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_u64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_u64,
        v263: 0_i64,
        v264: 0_u64,
        v265: 0_u64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_u64,
        v270: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i128,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_u64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_u64,
        v6: 0_i128,
        v60: 0_u64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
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
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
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
            0 => sub_dbd9fd_part0(&mut l, _pc),
            1 => sub_dbd9fd_part1(&mut l, _pc),
            2 => sub_dbd9fd_part2(&mut l, _pc),
            3 => sub_dbd9fd_part3(&mut l, _pc),
            4 => sub_dbd9fd_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
