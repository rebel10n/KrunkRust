// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/css/sheet.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-hexrays | addr=0x1e1ec0 | size=248B | source=crates/kr-ui/src/css/sheet.rs:?
// attributed_module=kr_ui::css::sheet | attr_crate=kr-ui | attr_source=crates/kr-ui/src/css/sheet.rs:35 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1e1ec0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64, mut a11: f64, mut a12: f64, mut a13: f64) -> i64 {
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v14 = 0_i64;
                _pc = if (v14 == 0_i64) { 1 } else { 9 };
            }
            1 => {
                v15 = 0_i64;
                _pc = if (v15 != 0_i64) { 2 } else { 7 };
            }
            2 => {
                // *v15 = 1;
                // v15[1] = 1;
                v16 = 0_i64;
                _pc = if (0_i64 == 0_i64) { 3 } else { 5 };
            }
            3 => {
                _pc = 22;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                // v18[0] = a1;
                // v18[1] = v15;
                // v18[2] = v16;
                // ((void (__fastcall *)(_QWORD *))sub_12E0130)(v18);
                // sub_1724B0(&unk_2E0FFB3, 29, &stru_323A0C0);
                _pc = 7;
            }
            7 => {
                _pc = 16;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if (0_i64 != 0_i64) { 10 } else { 11 };
            }
            10 => {
                // sub_1726D0(&stru_31F27D8, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13);
                _pc = 11;
            }
            11 => {
                // v14[2] = -1;
                // v14[11] = *(unsigned int *)(a2 + 24);
                v15 = 0_i64;
                _pc = if (v15 == 0_i64) { 12 } else { 17 };
            }
            12 => {
                v15 = 0_i64;
                _pc = if (v15 != 0_i64) { 13 } else { 15 };
            }
            13 => {
                // *v15 = 1;
                // v15[1] = 1;
                v16 = 0_i64;
                _pc = 18;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                panic!("allocation failed");
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                // ++v14[2];
                _pc = if (0_i64 != 0_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 6;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                // *a1 = v15;
                // a1[1] = v16;
                return a1;
            }
            23 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=349 | chunks=9
#[allow(dead_code)]
struct Locals12DD320 {
    a1: i64,
    a2: i64,
    a3: i64,
    mem: Vec<u8>,
    mem2: i64,
    result: i64,
    result2: i64,
    size: i32,
    size2: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: u64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: bool,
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
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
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
    v158: u32,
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
    v169: i64,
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
    v179: i8,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v185: i64,
    v186: i32,
    v187: i64,
    v188: i64,
    v189: u64,
    v19: i64,
    v190: i16,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: bool,
    v199: i64,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v21: i64,
    v215: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i32,
    v224: i64,
    v225: i32,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i32,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i8,
    v24: i64,
    v240: i64,
    v241: i32,
    v242: i32,
    v243: i64,
    v244: i64,
    v245: i8,
    v246: i32,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i128,
    v252: i128,
    v253: i64,
    v254: i64,
    v255: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i32,
    v31: i32,
    v32: i32,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i32,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i32,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i32,
    v65: i64,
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

// split-helper 1/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part0(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = (0_i64 as i128);
            l.result2 = 0_i64;
            l.v3 = 0_i64;
            l.v4 = (l.a2.wrapping_sub(41_i64));
            l.v5 = (l.a2.wrapping_sub(1_i64));
            l.v6 = 0_i64;
            l.v7 = 2_i64;
            l.v8 = -3_i64;
            l.v9 = 0_i64;
            return Some(1);
        }
        1 => {
            return Some(if true { 2 } else { 20 });
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v12 = l.v9;
            l.v10 = l.v8;
            l.v18 = l.v7;
            l.v17 = l.v16;
            l.v26 = l.v6;
            l.v20 = l.v5;
            l.v22 = l.v4;
            l.v32 = ((l.v31 as i64) as i32);
            l.v35 = l.v34;
            l.v29 = l.v3;
            l.v28 = l.result2;
            l.v9 = (l.v12.wrapping_add(1_i64));
            return Some(if (l.v12 != l.a3) { 4 } else { 17 });
        }
        4 => {
            l.v37 = l.v25;
            l.v36 = l.v35;
            l.v24 = l.v37;
            l.v21 = l.v22;
            l.v15 = l.v17;
            l.v19 = l.v18;
            l.v11 = l.v12;
            l.v13 = l.a3;
            return Some(if (l.v12 >= l.a3) { 5 } else { 7 });
        }
        5 => {
            return Some(20);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v38 = 0_i64;
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v35;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v37;
            l.v6 = l.v26;
            l.v14 = l.v17;
            return Some(if (0_i64 != -38_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(42);
        }
        9 => {
            return Some(16);
        }
        10 => {
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v35;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v37;
            l.v6 = l.v26;
            l.v14 = l.v17;
            return Some(if (0_i64 != 12_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(42);
        }
        12 => {
            return Some(15);
        }
        13 => {
            return Some(26);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(19);
        }
        17 => {
            return Some(26);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(1);
        }
        20 => {
            return Some(113);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v87 = l.v77;
            panic!("index out of bounds");
            l.v36 = l.v75;
            l.v24 = l.v87;
            l.v21 = l.v79;
            l.v15 = l.v81;
            l.v19 = l.v82;
            l.v11 = l.v83;
            l.v13 = l.v85;
            return Some(113);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v93 = 0_i64;
            l.v76 = l.v94;
            l.v72 = l.v93;
            l.v80 = l.v95;
            l.v73 = l.v92;
            l.v71 = l.v89;
            l.v74 = l.v90;
            l.v84 = l.v96;
            l.v86 = l.v97;
            return Some(127);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(if (l.v12 < l.v26) { 27 } else { 29 });
        }
        27 => {
            l.v1 = l.v26;
            // function_172550(v26, v12, a3, &g78, v17, v18);
            l.v88 = l.v26;
            l.v94 = l.v35;
            l.v91 = l.a3;
            l.v95 = l.v22;
            l.v92 = l.v12;
            l.v89 = l.v17;
            l.v90 = l.v18;
            l.v96 = l.v12;
            l.v97 = l.a3;
            return Some(24);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v98 = (l.v12.wrapping_sub(l.v26));
            l.v99 = 0_i64;
            l.v1 = 0_i64;
            l.v100 = l.v99;
            l.v101 = 0_i64;
            return Some(if (l.v98 != 0_i64) { 30 } else { 40 });
        }
        30 => {
            l.v102 = l.v100;
            l.v103 = 0_i64;
            l.v101 = l.v103;
            return Some(31);
        }
        31 => {
            return Some(if (0_i64 == -38_i64) { 32 } else { 39 });
        }
        32 => {
            l.v101 = l.v103;
            return Some(if (0_i64 != 10_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(39);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v104 = (l.v103.wrapping_add(1_i64));
            l.v1 = l.v104;
            l.v105 = l.v104;
            l.v100 = (l.v102.wrapping_add(40_i64));
            return Some(if (l.v98 == l.v104) { 36 } else { 38 });
        }
        36 => {
            l.v1 = l.v98;
            l.v101 = l.v98;
            return Some(47);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v102 = l.v100;
            l.v103 = l.v105;
            l.v101 = l.v103;
            return Some(31);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part1(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(47);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.result2 = l.v27;
            l.v34 = l.v33;
            l.v31 = ((l.v30 as i64) as i32);
            l.v25 = l.v23;
            l.v4 = (l.v22.wrapping_add(40_i64));
            l.v5 = (l.v20.wrapping_add(40_i64));
            l.v16 = l.v14;
            l.v7 = (l.v18.wrapping_sub(1_i64));
            l.v8 = (l.v10.wrapping_add(1_i64));
            return Some(if (l.v12 == l.a3) { 43 } else { 45 });
        }
        43 => {
            // *(int64_t *)(a1 + 16) = result2;
            // __asm_movups(*(int128_t *)&v1, __asm_movups_96(0));
            l._ret = l.result2;
            return None;
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(3);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v106 = (l.v101 as u64);
            l.v107 = (l.v98.wrapping_sub((l.v106 as i64)));
            l.v108 = 0_i64;
            l.v109 = ((l.v106 as i64).wrapping_add(l.v26));
            l.v110 = l.v107;
            l.v111 = (l.v10.wrapping_sub((l.v26.wrapping_sub((l.v106 as i64)))));
            l.v112 = l.v22;
            l.v113 = l.v20;
            l.v114 = (l.v109.wrapping_add(l.v18));
            l.v115 = l.v98;
            l.v116 = (l.v115.wrapping_sub((l.v106 as i64)));
            return Some(48);
        }
        48 => {
            return Some(if (0_i64 != 0_i64) { 49 } else { 59 });
        }
        49 => {
            l.v122 = (l.v115.wrapping_sub(1_i64));
            l.v75 = l.v99;
            l.v77 = l.v122;
            l.v78 = l.v98;
            l.v79 = l.v113;
            l.v81 = l.v114;
            l.v82 = l.v113;
            l.v83 = l.v116;
            l.v85 = l.v111;
            return Some(if (l.v122 >= l.v98) { 50 } else { 52 });
        }
        50 => {
            return Some(22);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v123 = l.v110;
            l.v117 = (0_i64 != 0_i64);
            l.v121 = l.v122;
            l.v119 = l.v114;
            l.v120 = l.v113;
            l.v118 = l.v123;
            return Some(if (0_i64 != -38_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(63);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v124 = (l.v113.wrapping_sub(40_i64));
            l.v125 = (l.v114.wrapping_add(1_i64));
            l.v110 = (l.v123.wrapping_sub(1_i64));
            l.v126 = l.v122;
            l.v127 = l.v125;
            l.v128 = l.v124;
            l.v129 = (l.v112.wrapping_sub(40_i64));
            l.v130 = (l.v111.wrapping_sub(1_i64));
            l.v117 = (0_i64 != 0_i64);
            l.v121 = l.v122;
            l.v119 = l.v125;
            l.v120 = l.v124;
            l.v118 = l.v116;
            return Some(if (0_i64 != 10_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(63);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v111 = l.v130;
            l.v112 = l.v129;
            l.v113 = l.v128;
            l.v114 = l.v127;
            l.v115 = l.v126;
            l.v116 = (l.v115.wrapping_sub((l.v106 as i64)));
            return Some(48);
        }
        59 => {
            l.v117 = (0_i64 != 0_i64);
            l.v121 = l.v115;
            l.v119 = l.v114;
            l.v120 = l.v113;
            l.v118 = l.v108;
            l.v88 = (l.v106 as i64);
            l.v94 = l.v99;
            l.v91 = l.v98;
            l.v95 = l.v113;
            l.v92 = l.v115;
            l.v89 = l.v114;
            l.v90 = l.v113;
            l.v96 = l.v108;
            l.v97 = l.v111;
            return Some(if (l.v115 < (l.v106 as i64)) { 60 } else { 62 });
        }
        60 => {
            return Some(24);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v131 = l.v118;
            l.v132 = l.v119;
            l.v88 = (l.v106 as i64);
            l.v94 = l.v99;
            l.v91 = l.v98;
            l.v95 = l.v113;
            l.v92 = l.v115;
            l.v89 = l.v132;
            l.v90 = l.v120;
            l.v96 = l.v131;
            l.v97 = l.v111;
            return Some(if (l.v115 > l.v98) { 64 } else { 66 });
        }
        64 => {
            return Some(24);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v121;
            l.v6 = l.v9;
            l.v14 = l.v132;
            return Some(if (0_i64 != 0_i64) { 67 } else { 89 });
        }
        67 => {
            l.v135 = 0_i64;
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v135;
            l.v6 = l.v9;
            l.v14 = l.v132;
            return Some(if (0_i64 != -38_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(42);
        }
        69 => {
            return Some(88);
        }
        70 => {
            return Some(if (0_i64 != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(42);
        }
        72 => {
            return Some(87);
        }
        73 => {
            // unsigned char v136 = *(char *)(v135 + 31);
            l.v1 = 0_i64;
            return Some(if (0_i64 < 216_i64) { 74 } else { 80 });
        }
        74 => {
            // unsigned char v137 = v136 + 64;
            l.v138 = (l.v135.wrapping_add(8_i64));
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = -8_i64;
            l.v6 = l.v9;
            l.v14 = 0_i64;
            l.v134 = l.v138;
            l.v133 = 0_i64;
            return Some(if (l.v138 == 0_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(42);
        }
        76 => {
            return Some(79);
        }
        77 => {
            return Some(92);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(86);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part2(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v139 = 0_i64;
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v135;
            l.v6 = l.v9;
            l.v14 = l.v139;
            l.v134 = l.v139;
            l.v133 = 0_i64;
            return Some(if (l.v139 != 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(92);
        }
        82 => {
            return Some(85);
        }
        83 => {
            return Some(42);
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
            return Some(88);
        }
        88 => {
            return Some(91);
        }
        89 => {
            return Some(42);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v140 = l.v134;
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v135;
            l.v6 = l.v9;
            l.v14 = l.v140;
            return Some(if (l.v116 >= 2_i64) { 93 } else { 111 });
        }
        93 => {
            l.v142 = l.v133;
            l.v149 = 0_i64;
            l.v150 = 1_i64;
            l.v151 = (l.v149.wrapping_add(119_i64));
            l.v152 = l.v114;
            l.v153 = l.v111;
            l.v154 = (l.v149.wrapping_add(79_i64));
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v135;
            l.v6 = l.v9;
            l.v14 = l.v140;
            return Some(94);
        }
        94 => {
            return Some(if (0_i64 == -38_i64) { 95 } else { 110 });
        }
        95 => {
            l.v144 = l.v153;
            l.v155 = l.v152;
            l.v156 = l.v151;
            l.v157 = l.v150;
            l.v158 = (0_i64 as u32);
            l.v1 = (l.v158 as i64);
            return Some(if ((l.v158 as i64) != 10_i64) { 96 } else { 106 });
        }
        96 => {
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v135;
            l.v6 = l.v9;
            l.v14 = l.v140;
            return Some(if ((l.v158 as i64) != 11_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(42);
        }
        98 => {
            return Some(105);
        }
        99 => {
            l.v147 = (l.v157.wrapping_add(1_i64));
            l.v148 = (l.v116.wrapping_sub(l.v147));
            l.v145 = 0_i64;
            l.v141 = l.v156;
            l.v143 = l.v155;
            l.v146 = 0_i64;
            return Some(if (l.v148 == 0_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(129);
        }
        101 => {
            return Some(104);
        }
        102 => {
            return Some(131);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v150 = (l.v157.wrapping_add(1_i64));
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v135;
            l.v6 = l.v9;
            l.v14 = l.v140;
            // v154 += 40;
            l.v151 = (l.v156.wrapping_add(40_i64));
            l.v152 = (l.v155.wrapping_add(1_i64));
            l.v153 = (l.v144.wrapping_sub(1_i64));
            return Some(if (l.v131 == l.v150) { 107 } else { 109 });
        }
        107 => {
            return Some(110);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v99;
            l.v30 = ((l.v32 as i64) as i32);
            l.v23 = l.v135;
            l.v6 = l.v9;
            l.v14 = l.v140;
            return Some(94);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(42);
        }
        112 => {
            return Some(113);
        }
        113 => {
            panic!("index out of bounds");
            l.v39 = l.v36;
            l.v40 = l.v24;
            l.v41 = l.v21;
            l.v42 = l.v13;
            l.v43 = l.v15;
            l.v44 = l.v19;
            l.v45 = l.v13;
            return Some(115);
        }
        114 => {
            return Some(115);
        }
        115 => {
            panic!("index out of bounds");
            l.v46 = l.v39;
            l.v47 = ((l.v32 as i64) as i32);
            l.v48 = l.v40;
            l.v49 = l.v41;
            l.v50 = l.v43;
            l.v51 = l.v44;
            return Some(117);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v52 = 0_i64;
            l.v53 = l.v46;
            l.v54 = ((l.v47 as i64) as i32);
            l.v55 = l.v48;
            l.v56 = l.v50;
            l.v57 = l.v51;
            return Some(119);
        }
        118 => {
            return Some(119);
        }
        119 => {
            panic!("allocation failed");
            l.v58 = l.v53;
            l.v59 = ((l.v54 as i64) as i32);
            l.v60 = l.v55;
            l.v61 = l.v56;
            l.v62 = l.v57;
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part3(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            // function_1724b0(&g43, 35, &g45);
            l.v63 = l.v58;
            l.v64 = ((l.v59 as i64) as i32);
            l.v65 = l.v60;
            l.v66 = 0_i64;
            l.v67 = l.v61;
            l.v68 = l.v62;
            return Some(123);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v69 = (l.v64 as i64);
            panic!("allocation failed");
            return Some(125);
        }
        124 => {
            return Some(125);
        }
        125 => {
            panic!("index out of bounds");
            l._ret = l.result;
            return None;
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v70 = l.v71;
            // function_172550(v72, v70, v73, &g80, v70, v74);
            l.v75 = l.v76;
            l.v77 = 0_i64;
            l.v78 = l.v73;
            l.v79 = l.v80;
            l.v81 = l.v70;
            l.v82 = l.v74;
            l.v83 = l.v84;
            l.v85 = l.v86;
            return Some(22);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v159 = 0_i64;
            l.v1 = l.v148;
            l.v160 = l.v148;
            l.v161 = l.v113;
            l.v162 = l.v112;
            l.v163 = l.v144;
            return Some(145);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v253 = l.v141;
            l.v254 = l.v145;
            l.v146 = l.v254;
            return Some(if (0_i64 != -38_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(129);
        }
        133 => {
            return Some(144);
        }
        134 => {
            l.v146 = l.v254;
            return Some(if (0_i64 != 10_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(129);
        }
        136 => {
            return Some(143);
        }
        137 => {
            l.v255 = (l.v143.wrapping_add(1_i64));
            l.v145 = (l.v254.wrapping_add(1_i64));
            l.v141 = (l.v253.wrapping_add(40_i64));
            l.v143 = l.v255;
            l.v146 = l.v148;
            return Some(if (l.v255 != 0_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(131);
        }
        139 => {
            return Some(142);
        }
        140 => {
            return Some(129);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v164 = l.v163;
            l.v165 = l.v162;
            l.v166 = l.v161;
            l.v167 = l.v160;
            l.v168 = l.v166;
            l.v169 = l.v164;
            return Some(if (l.v167 > l.v146) { 146 } else { 160 });
        }
        146 => {
            l.v39 = l.v99;
            l.v40 = l.v165;
            l.v41 = l.v166;
            l.v42 = l.v148;
            l.v43 = l.v167;
            l.v44 = l.v18;
            l.v45 = l.v164;
            return Some(if (l.v164 >= l.v148) { 147 } else { 149 });
        }
        147 => {
            return Some(115);
        }
        148 => {
            return Some(159);
        }
        149 => {
            l.v168 = l.v166;
            l.v169 = l.v164;
            return Some(if (0_i64 != -38_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(163);
        }
        151 => {
            return Some(158);
        }
        152 => {
            l.v170 = (l.v164.wrapping_sub(1_i64));
            l.v171 = (l.v166.wrapping_sub(40_i64));
            l.v172 = (l.v167.wrapping_sub(1_i64));
            l.v1 = l.v172;
            l.v160 = l.v172;
            l.v161 = l.v171;
            l.v162 = (l.v165.wrapping_sub(40_i64));
            l.v163 = l.v170;
            l.v168 = l.v171;
            l.v169 = l.v170;
            return Some(if (0_i64 == 10_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(145);
        }
        154 => {
            return Some(157);
        }
        155 => {
            return Some(163);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(162);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part4(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(163);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v173 = (l.v167.wrapping_sub(l.v146));
            l.v76 = l.v173;
            l.v72 = l.v146;
            l.v80 = l.v168;
            l.v73 = l.v148;
            l.v71 = l.v167;
            l.v74 = l.v18;
            l.v84 = l.v12;
            l.v86 = l.v169;
            return Some(if (l.v167 < 0_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(127);
        }
        165 => {
            return Some(196);
        }
        166 => {
            l.v180 = 0_i64;
            return Some(if (l.v173 < 2_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(197);
        }
        168 => {
            return Some(195);
        }
        169 => {
            l.v182 = 0_i64;
            return Some(if (0_i64 != -38_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(197);
        }
        171 => {
            return Some(194);
        }
        172 => {
            l.v181 = 0_i64;
            l.v1 = l.v181;
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = l.v159;
            return Some(if (0_i64 != 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(199);
        }
        174 => {
            return Some(193);
        }
        175 => {
            return Some(if (0_i64 < 216_i64) { 176 } else { 182 });
        }
        176 => {
            l.v175 = l.v183;
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = l.v183;
            // unsigned char v184;
            return Some(if (0_i64 == (0_i64.wrapping_neg())) { 177 } else { 179 });
        }
        177 => {
            return Some(199);
        }
        178 => {
            return Some(181);
        }
        179 => {
            return Some(221);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(192);
        }
        182 => {
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = l.v182;
            return Some(if (0_i64 == 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(199);
        }
        184 => {
            return Some(191);
        }
        185 => {
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = l.v182;
            return Some(if (0_i64 == 9_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(221);
        }
        187 => {
            return Some(190);
        }
        188 => {
            return Some(199);
        }
        189 => {
            return Some(190);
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
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v185 = 0_i64;
            l.v1 = l.v185;
            l.v174 = l.v185;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = l.v159;
            return Some(199);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v186 = (l.v142 as i32);
            l.v187 = l.v173;
            l.v188 = 0_i64;
            l.v189 = (0_i64 as u64);
            l.v190 = ((l.v189 as i64) as i16);
            l.v27 = l.v28;
            l.v3 = l.v29;
            l.v33 = l.v187;
            l.v30 = ((l.v186 as i64) as i32);
            l.v23 = l.v176;
            l.v6 = l.v9;
            l.v14 = l.v167;
            return Some(if ((l.v190 as i64) == -1_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part5(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(42);
        }
        201 => {
            return Some(204);
        }
        202 => {
            l.v193 = l.v177;
            l.v194 = l.v178;
            l.v195 = 0_i64;
            l.v196 = 0_i64;
            l.v191 = (l.v194.wrapping_sub(40_i64));
            l.v192 = l.v196;
            return Some(205);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v197 = l.v192;
            l.v198 = (1_i64 != 0_i64);
            return Some(if (l.v197 == 0_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(215);
        }
        207 => {
            return Some(214);
        }
        208 => {
            l.v199 = (l.v191.wrapping_add(40_i64));
            l.v200 = 0_i64;
            l.v191 = l.v199;
            l.v192 = (l.v197.wrapping_sub(40_i64));
            l.v198 = (0_i64 != 0_i64);
            return Some(if (l.v200 == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(205);
        }
        210 => {
            return Some(213);
        }
        211 => {
            return Some(215);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v201 = 0_i64;
            return Some(if (({ let _d = 65536_i64; if _d == 0 { 0_i64 } else { (l.v189 as i64).wrapping_rem(_d) } }) != 248_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(263);
        }
        217 => {
            return Some(220);
        }
        218 => {
            l.v201 = 0_i64;
            return Some(263);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v202 = l.v175;
            // unsigned char v203 = *(char *)v202;
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = 0_i64;
            return Some(if (0_i64 != 105_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(199);
        }
        223 => {
            return Some(262);
        }
        224 => {
            // unsigned char v207 = *(char *)(v202 + 1);
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = 0_i64;
            return Some(if (0_i64 != 109_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(199);
        }
        226 => {
            return Some(261);
        }
        227 => {
            // unsigned char v208 = *(char *)(v202 + 2);
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = 0_i64;
            return Some(if (0_i64 != 112_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(199);
        }
        229 => {
            return Some(260);
        }
        230 => {
            // unsigned char v209 = *(char *)(v202 + 3);
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = 0_i64;
            return Some(if (0_i64 != 111_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(199);
        }
        232 => {
            return Some(259);
        }
        233 => {
            // unsigned char v210 = *(char *)(v202 + 4);
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = 0_i64;
            return Some(if (0_i64 != 114_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(199);
        }
        235 => {
            return Some(258);
        }
        236 => {
            // unsigned char v211 = *(char *)(v202 + 5);
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = 0_i64;
            return Some(if (0_i64 != 116_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(199);
        }
        238 => {
            return Some(257);
        }
        239 => {
            // unsigned char v212 = *(char *)(v202 + 6);
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = 0_i64;
            return Some(if (0_i64 != 97_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part6(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(199);
        }
        241 => {
            return Some(256);
        }
        242 => {
            // unsigned char v213 = *(char *)(v202 + 7);
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = 0_i64;
            return Some(if (0_i64 != 110_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(199);
        }
        244 => {
            return Some(255);
        }
        245 => {
            // unsigned char v214 = *(char *)(v202 + 8);
            l.v215 = (0_i64.wrapping_add(4294967231_i64));
            // unsigned char v216 = 32 * (char)((char)v215 < 26) | v214;
            l.v217 = 0_i64;
            l.v174 = l.v181;
            l.v178 = l.v180;
            l.v179 = (0_i64 as i8);
            l.v176 = l.v165;
            l.v177 = l.v217;
            return Some(if (0_i64 != 116_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(199);
        }
        247 => {
            return Some(254);
        }
        248 => {
            l.v218 = (l.v173.wrapping_sub(2_i64));
            l.v204 = l.v165;
            l.v205 = l.v218;
            l.v206 = 0_i64;
            return Some(if (l.v218 == 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(317);
        }
        250 => {
            return Some(253);
        }
        251 => {
            return Some(335);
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
            return Some(263);
        }
        263 => {
            return Some(if (l.v187 == 0_i64) { 264 } else { 266 });
        }
        264 => {
            l.v1 = 16_i64;
            l.size2 = 16_i64;
            l.v223 = ((l.v186 as i64) as i32);
            l.v222 = 0_i64;
            l.v219 = 8_i64;
            return Some(273);
        }
        265 => {
            return Some(272);
        }
        266 => {
            l.size = (l.v196 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v224 = (l.mem.len() as i64);
            l.v221 = 0_i64;
            l.v220 = 0_i64;
            l.v63 = l.v187;
            l.v64 = ((l.size as i64) as i32);
            l.v65 = l.v195;
            l.v66 = l.v193;
            l.v67 = l.v167;
            l.v68 = l.v18;
            return Some(if l.mem.is_empty() { 267 } else { 269 });
        }
        267 => {
            return Some(123);
        }
        268 => {
            return Some(271);
        }
        269 => {
            return Some(275);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v225 = ((l.v223 as i64) as i32);
            l.v226 = l.v222;
            l.v227 = l.v219;
            l.mem2 = 0_i64;
            return Some(285);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(if (l.v196 == l.v221) { 276 } else { 278 });
        }
        276 => {
            return Some(295);
        }
        277 => {
            return Some(284);
        }
        278 => {
            l.v249 = (l.v220.wrapping_add(1_i64));
            // function_11739a0(&v233, v221 + v194);
            l.v250 = (l.v221.wrapping_add(l.v224));
            l.v251 = (0_i64 as i128);
            // __asm_movups(*(int128_t *)(v250 + 16), __asm_movups_96(v252));
            // __asm_movups(*(int128_t *)v250, v251);
            // v221 += 40;
            l.v220 = l.v249;
            return Some(if (l.v187 != l.v249) { 279 } else { 281 });
        }
        279 => {
            return Some(275);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part7(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(283);
        }
        281 => {
            return Some(295);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v46 = l.v187;
            l.v47 = ((l.v225 as i64) as i32);
            l.v48 = l.v195;
            l.v49 = l.v226;
            l.v50 = l.v167;
            l.v51 = l.v18;
            return Some(if (l.mem2 == 0_i64) { 286 } else { 288 });
        }
        286 => {
            return Some(117);
        }
        287 => {
            return Some(294);
        }
        288 => {
            l.v228 = l.v227;
            // *(int64_t *)mem2 = 1;
            // *(int64_t *)(mem2 + 8) = 1;
            l.v229 = (l.mem2.wrapping_add(16_i64));
            l.v1 = l.v229;
            l.v230 = l.v228;
            // memcpy: memcpy((int64_t *)v229, v230, (int32_t)v226);
            return Some(if (l.v187 == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(309);
        }
        290 => {
            return Some(293);
        }
        291 => {
            l.v1 = l.v228;
            // free(v230);
            return Some(309);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            l.v58 = l.v187;
            l.v59 = ((l.size as i64) as i32);
            l.v60 = l.v195;
            l.v61 = l.v167;
            l.v62 = l.v18;
            return Some(if (l.v187 < 230584300921369395_i64) { 296 } else { 306 });
        }
        296 => {
            l.v231 = 0_i64;
            l.v232 = 0_i64;
            l.v1 = l.v232;
            l.size2 = l.v232;
            l.v223 = ((l.size as i64) as i32);
            l.v222 = l.v231;
            l.v219 = l.v224;
            return Some(if (l.v232 != 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(273);
        }
        298 => {
            return Some(305);
        }
        299 => {
            l.v233 = 0_i64;
            l.v234 = (0_i64 as i32);
            l.v52 = 0_i64;
            l.v53 = l.v187;
            l.v54 = ((l.size as i64) as i32);
            l.v55 = l.v195;
            l.v56 = l.v167;
            l.v57 = l.v18;
            return Some(if ((l.v234 as i64) != 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(119);
        }
        301 => {
            return Some(304);
        }
        302 => {
            l.v225 = ((l.size as i64) as i32);
            l.v226 = l.v231;
            l.v227 = l.v224;
            l.mem2 = l.v233;
            return Some(285);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(308);
        }
        306 => {
            return Some(121);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(if (l.v29 == (l.v2 as i64)) { 310 } else { 312 });
        }
        310 => {
            l.v1 = 0_i64;
            // function_1dd2b0((int64_t *)&v2, v228, v29, v195);
            return Some(315);
        }
        311 => {
            return Some(314);
        }
        312 => {
            return Some(315);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v235 = 0_i64;
            // *(int64_t *)(v235 + 8) = mem2;
            // *(int64_t *)(v235 + 16) = v187;
            // *(int32_t *)(v235 + 24) = (int32_t)v201;
            // *(int16_t *)(v235 + 28) = v190;
            // *(char *)(v235 + 30) = v179;
            // *(char *)(v235 + 31) = (char)!v198;
            l.v236 = (l.v29.wrapping_add(1_i64));
            l.v27 = l.v236;
            l.v3 = l.v236;
            l.v33 = l.v187;
            l.v30 = ((l.v225 as i64) as i32);
            l.v23 = 8_i64;
            l.v6 = l.v9;
            l.v14 = l.v167;
            return Some(42);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v237 = l.v206;
            return Some(if (l.v237 >= l.v173) { 318 } else { 320 });
        }
        318 => {
            return Some(125);
        }
        319 => {
            return Some(334);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x12dd320 | source=crates/kr-ui/src/css/sheet.rs:204 | blocks=320..349
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12dd320_part8(l: &mut Locals12DD320, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            l.v238 = 0_i64;
            l.v239 = (0_i64 as i8);
            l.v240 = l.v180;
            return Some(if ((l.v239 as i64) != -38_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(197);
        }
        322 => {
            return Some(333);
        }
        323 => {
            l.v241 = (0_i64 as i32);
            l.v240 = l.v180;
            return Some(if ((l.v241 as i64) != 9_i64) { 324 } else { 326 });
        }
        324 => {
            return Some(197);
        }
        325 => {
            return Some(332);
        }
        326 => {
            l.v242 = (0_i64 as i32);
            l.v240 = l.v180;
            return Some(if ((l.v242 as i64) != 33_i64) { 327 } else { 329 });
        }
        327 => {
            return Some(197);
        }
        328 => {
            return Some(331);
        }
        329 => {
            l.v240 = 0_i64;
            return Some(197);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v243 = l.v205;
            l.v244 = l.v204;
            l.v245 = (0_i64 as i8);
            l.v206 = l.v243;
            return Some(if ((l.v245 as i64) != -38_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(317);
        }
        337 => {
            return Some(348);
        }
        338 => {
            l.v246 = (0_i64 as i32);
            l.v206 = l.v243;
            return Some(if ((l.v246 as i64) != 10_i64) { 339 } else { 341 });
        }
        339 => {
            return Some(317);
        }
        340 => {
            return Some(347);
        }
        341 => {
            l.v247 = (l.v244.wrapping_sub(40_i64));
            l.v248 = (l.v243.wrapping_sub(1_i64));
            l.v204 = l.v247;
            l.v205 = l.v248;
            l.v206 = 0_i64;
            return Some(if (l.v248 != 0_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(335);
        }
        343 => {
            return Some(346);
        }
        344 => {
            return Some(317);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x12dd320 | size=2535B | source=crates/kr-ui/src/css/sheet.rs:204
// attributed_module=kr_ui::css::sheet | attr_crate=kr-ui | attr_source=crates/kr-ui/src/css/sheet.rs:203 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12dd320(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = Locals12DD320 {
        a1,
        a2,
        a3,
        mem: Vec::new(),
        mem2: 0_i64,
        result: 0_i64,
        result2: 0_i64,
        size: 0_i32,
        size2: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_u64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: false,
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
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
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
        v158: 0_u32,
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
        v169: 0_i64,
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
        v179: 0_i8,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v185: 0_i64,
        v186: 0_i32,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_u64,
        v19: 0_i64,
        v190: 0_i16,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: false,
        v199: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v21: 0_i64,
        v215: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i32,
        v224: 0_i64,
        v225: 0_i32,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i32,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i8,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i32,
        v242: 0_i32,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i8,
        v246: 0_i32,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i128,
        v252: 0_i128,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i32,
        v31: 0_i32,
        v32: 0_i32,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i32,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i32,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i32,
        v65: 0_i64,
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
            0 => sub_12dd320_part0(&mut l, _pc),
            1 => sub_12dd320_part1(&mut l, _pc),
            2 => sub_12dd320_part2(&mut l, _pc),
            3 => sub_12dd320_part3(&mut l, _pc),
            4 => sub_12dd320_part4(&mut l, _pc),
            5 => sub_12dd320_part5(&mut l, _pc),
            6 => sub_12dd320_part6(&mut l, _pc),
            7 => sub_12dd320_part7(&mut l, _pc),
            8 => sub_12dd320_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0x11a5050 | size=5266B | source=crates/kr-ui/src/css/sheet.rs:413 | panic_locs=4
// attributed_module=kr_ui::css::sheet | attr_crate=kr-ui | attr_source=crates/kr-ui/src/css/sheet.rs:156 | confidence=high
pub fn sub_11a5050() {
    todo!()
}

// split-locals | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=478 | chunks=12
#[allow(dead_code)]
struct Locals12F5E90 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: u64,
    a7: i64,
    a8: i64,
    mem: Vec<u8>,
    result: i64,
    size: i64,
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
    v11: i64,
    v110: i64,
    v111: i32,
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
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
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
    v16: u64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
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
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i128,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i128,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i128,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: u64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i128,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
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
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i128,
    v277: i128,
    v279: i64,
    v28: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: u64,
    v297: i64,
    v298: i64,
    v299: u64,
    v3: i64,
    v30: i64,
    v300: u64,
    v301: u64,
    v302: u64,
    v303: u64,
    v304: i64,
    v305: u64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i128,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i32,
    v40: i64,
    v41: i32,
    v42: i32,
    v43: i32,
    v44: i32,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v56: i8,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i32,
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
    v94: i128,
    v95: i128,
    v96: i128,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part0(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = 0_i64;
            l.v2 = 0_i64;
            l.v3 = 0_i64;
            l.v4 = (0_i64 as i32);
            l.v1 = 0_i64;
            l.v5 = 0_i64;
            l.v6 = 0_i64;
            l.v7 = 0_i64;
            return Some(if ((l.a6 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(257);
        }
        2 => {
            return Some(77);
        }
        3 => {
            l.v54 = (l.v3.wrapping_add(l.a5));
            l.v42 = (0_i64 as i32);
            l.v31 = l.a5;
            l.v28 = 0_i64;
            l.v21 = 0_i64;
            l.v15 = 0_i64;
            l.v17 = (l.a5.wrapping_sub(1_i64));
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 70 });
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v18 = l.v17;
            l.v16 = (l.v15 as u64);
            l.v22 = l.v21;
            l.v29 = l.v28;
            l.v32 = l.v31;
            l.v49 = l.v48;
            l.v43 = ((l.v42 as i64) as i32);
            l.v51 = ((l.v16 as i64).wrapping_add(1_i64));
            // unsigned char v55 = *(char *)(v32 + 39);
            l.v56 = ((0_i64.wrapping_add(38_i64)) as i8);
            return Some(if ((l.v56 as i64) == 0_i64) { 7 } else { 31 });
        }
        7 => {
            l.v41 = ((l.v43 as i64) as i32);
            l.v46 = l.v49;
            l.v24 = l.v29;
            l.v20 = l.v22;
            l.v13 = l.v51;
            return Some(if (0_i64 != 12_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(248);
        }
        9 => {
            return Some(30);
        }
        10 => {
            l.v26 = l.v29;
            l.v40 = (l.v16 as i64);
            l.v9 = l.a5;
            return Some(if ((l.v16 as i64) >= (l.a6 as i64)) { 11 } else { 13 });
        }
        11 => {
            return Some(78);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v26 = l.v29;
            l.v40 = l.v51;
            l.v9 = l.a5;
            return Some(if (l.v51 < l.v29) { 14 } else { 16 });
        }
        14 => {
            return Some(78);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v57 = (0_i64 as u64);
            l.v53 = (l.v43 as i64);
            return Some(if ((l.v57 as i64) > (l.v1.wrapping_sub(l.v53))) { 17 } else { 23 });
        }
        17 => {
            // function_1dc630(&v1, v53, v57, 8, 40);
            l.v45 = l.v22;
            l.v38 = l.v53;
            l.v11 = l.v29;
            return Some(if (l.v51 == l.v29) { 18 } else { 20 });
        }
        18 => {
            return Some(253);
        }
        19 => {
            return Some(22);
        }
        20 => {
            return Some(255);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(29);
        }
        23 => {
            l.v45 = l.v49;
            l.v38 = l.v53;
            l.v11 = l.v29;
            return Some(if (l.v51 == l.v29) { 24 } else { 26 });
        }
        24 => {
            return Some(253);
        }
        25 => {
            return Some(28);
        }
        26 => {
            return Some(255);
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
            return Some(69);
        }
        31 => {
            l.v41 = ((l.v43 as i64) as i32);
            l.v46 = l.v49;
            l.v24 = l.v29;
            l.v20 = l.v22;
            l.v13 = l.v51;
            return Some(if ((l.v56 as i64) == 4_i64) { 32 } else { 67 });
        }
        32 => {
            return Some(if ((l.v16 as i64) > (l.a6 as i64)) { 33 } else { 35 });
        }
        33 => {
            return Some(80);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.v16 as i64) < l.v29) { 36 } else { 38 });
        }
        36 => {
            return Some(80);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v58 = ((l.v16 as i64).wrapping_sub(l.v29));
            l.v59 = 0_i64;
            l.v60 = l.v59;
            l.v61 = 0_i64;
            return Some(if (l.v58 != 0_i64) { 39 } else { 49 });
        }
        39 => {
            l.v62 = 0_i64;
            l.v63 = l.v60;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part1(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(if (0_i64 == -38_i64) { 41 } else { 48 });
        }
        41 => {
            return Some(if (0_i64 != 10_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(48);
        }
        43 => {
            return Some(44);
        }
        44 => {
            // v62++;
            l.v60 = (l.v63.wrapping_add(40_i64));
            l.v61 = l.v58;
            return Some(if (l.v58 == l.v62) { 45 } else { 47 });
        }
        45 => {
            return Some(48);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v63 = l.v60;
            return Some(40);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v64 = l.v61;
            l.v65 = l.v18;
            l.v66 = (l.v58 as u64);
            return Some(50);
        }
        50 => {
            return Some(if ((l.v66 as i64) > l.v64) { 51 } else { 61 });
        }
        51 => {
            l.v67 = ((l.v66 as i64).wrapping_sub(1_i64));
            l.v34 = l.v59;
            l.v37 = l.v58;
            l.v30 = l.v64;
            l.v35 = l.v67;
            l.v23 = l.v22;
            return Some(if (l.v67 >= l.v58) { 52 } else { 54 });
        }
        52 => {
            return Some(82);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v68 = l.v65;
            return Some(if (0_i64 != -38_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(61);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v65 = (l.v68.wrapping_sub(40_i64));
            return Some(if (0_i64 != 10_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(61);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v66 = (l.v67 as u64);
            return Some(50);
        }
        61 => {
            l.v69 = ((l.v66 as i64).wrapping_sub(l.v64));
            l.v36 = l.v58;
            l.v25 = l.v64;
            l.v39 = (l.v66 as i64);
            l.v8 = l.v69;
            return Some(if ((l.v66 as i64) < 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(84);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v70 = l.v49;
            return Some(if (l.v22 == l.v2) { 65 } else { 66 });
        }
        65 => {
            // function_1dd7c0(&v2, v66);
            l.v70 = l.v22;
            return Some(66);
        }
        66 => {
            l.v71 = 0_i64;
            // *(int64_t *)(v71 | 8) = 40 * v64 + v59;
            // *(int64_t *)(v71 | 16) = v69;
            // *(int64_t *)(v71 | 24) = *(int64_t *)v32 + 16;
            // *(int64_t *)(v71 + 32) = *(int64_t *)(v32 + 8);
            l.v72 = 0_i64;
            l.v41 = ((l.v43 as i64) as i32);
            l.v46 = l.v70;
            l.v24 = l.v72;
            l.v20 = (l.v22.wrapping_add(1_i64));
            l.v13 = l.v72;
            return Some(67);
        }
        67 => {
            return Some(248);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(4);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v44 = ((l.v4 as i64) as i32);
            l.v50 = l.v47;
            l.v33 = l.v54;
            l.v27 = l.v5;
            l.v10 = l.a5;
            l.v12 = l.v14;
            l.v19 = l.v52;
            return Some(if (l.v5 > (l.a6 as i64)) { 72 } else { 74 });
        }
        72 => {
            return Some(273);
        }
        73 => {
            return Some(76);
        }
        74 => {
            l.v7 = (l.v4 as i64);
            return Some(257);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            // function_172550(v26, v40, a6, &g114);
            l.v44 = ((l.v43 as i64) as i32);
            l.v50 = l.v49;
            l.v33 = l.v32;
            l.v27 = l.v26;
            l.v10 = l.v9;
            l.v12 = l.v51;
            l.v19 = l.v18;
            return Some(273);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part2(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            // function_172550(v29, v16, a6, &g115);
            l.v36 = (l.a6 as i64);
            l.v25 = l.v29;
            l.v39 = (l.v16 as i64);
            l.v8 = l.a5;
            return Some(84);
        }
        81 => {
            return Some(82);
        }
        82 => {
            panic!("index out of bounds");
            l.v112 = l.v34;
            l.v113 = l.v30;
            return Some(412);
        }
        83 => {
            return Some(84);
        }
        84 => {
            // function_172550(v25, v39, v36, &g155);
            l.v26 = l.v25;
            l.v40 = l.v51;
            l.v9 = l.v8;
            return Some(78);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v215 = (l.v173.wrapping_sub(1_i64));
            l.v172 = (l.v175.wrapping_add(336_i64));
            l.v173 = l.v215;
            l.v174 = l.v170;
            return Some(if (l.v215 == 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(377);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(360);
        }
        90 => {
            return Some(91);
        }
        91 => {
            // *v142 = v216;
            // *v143 = v217;
            l.v219 = 0_i64;
            l.v220 = 0_i64;
            // function_11739a0((int64_t *)&v94, v220);
            // *(int64_t *)(v219 + 32) = *v144;
            l.v221 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v219 + 16), __asm_movups(*v146));
            // __asm_movups_92(*(int128_t *)v219, v221);
            l.v223 = (l.v222.wrapping_sub(1_i64));
            // v219 += 40;
            // v220 += 40;
            l.v224 = l.v223;
            return Some(92);
        }
        92 => {
            return Some(if (l.v223 != 0_i64) { 93 } else { 94 });
        }
        93 => {
            // function_11739a0((int64_t *)&v94, v220);
            // *(int64_t *)(v219 + 32) = *v144;
            l.v221 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v219 + 16), __asm_movups(*v146));
            // __asm_movups_92(*(int128_t *)v219, v221);
            l.v223 = (l.v224.wrapping_sub(1_i64));
            // v219 += 40;
            // v220 += 40;
            l.v224 = l.v223;
            return Some(92);
        }
        94 => {
            l.v225 = l.v100;
            l.v226 = 0_i64;
            l.v227 = 0_i64;
            l.v228 = 0_i64;
            l.v229 = 0_i64;
            l.v230 = (l.v218.wrapping_add(l.v222));
            return Some(96);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v231 = l.v229;
            l.v232 = (l.v228 as u64);
            l.v233 = l.v227;
            l.v234 = l.v226;
            // *v122 = v230;
            l.v235 = l.v225;
            l.v236 = l.v233;
            return Some(if (l.v230 == l.v225) { 97 } else { 98 });
        }
        97 => {
            // function_1df590(v99, v233);
            l.v235 = l.v100;
            l.v236 = 0_i64;
            return Some(98);
        }
        98 => {
            l.v237 = l.v236;
            l.v238 = 0_i64;
            // *(int32_t *)v238 = 10;
            // *(char *)(v238 + 39) = -38;
            l.v239 = (l.v230.wrapping_add(1_i64));
            // *v122 = v239;
            return Some(if ((l.v232 as i64) > (l.v235.wrapping_sub(l.v239))) { 99 } else { 101 });
        }
        99 => {
            // function_1dc630(&v100, v239, v232, 8, 40);
            l.v244 = 0_i64;
            l.v241 = 0_i64;
            return Some(108);
        }
        100 => {
            return Some(107);
        }
        101 => {
            l.v243 = l.v234;
            l.v245 = l.v237;
            l.v240 = l.v231;
            l.v242 = l.v239;
            l.v244 = l.v237;
            l.v241 = l.v239;
            return Some(if ((l.v232 as i64) == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(113);
        }
        103 => {
            return Some(106);
        }
        104 => {
            return Some(108);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            // *v143 = v244;
            l.v246 = 0_i64;
            l.v248 = l.v247;
            // function_11739a0((int64_t *)&v94, v248);
            // *(int64_t *)(v246 + 32) = *v144;
            l.v249 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v246 + 16), __asm_movups(*v146));
            // __asm_movups_92(*(int128_t *)v246, v249);
            l.v250 = -1_i64;
            // v246 += 40;
            l.v251 = l.v250;
            // v248 += 40;
            return Some(109);
        }
        109 => {
            return Some(if (l.v250 != ((l.v232 as i64).wrapping_neg())) { 110 } else { 111 });
        }
        110 => {
            // function_11739a0((int64_t *)&v94, v248);
            // *(int64_t *)(v246 + 32) = *v144;
            l.v249 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v246 + 16), __asm_movups(*v146));
            // __asm_movups_92(*(int128_t *)v246, v249);
            l.v250 = (l.v251.wrapping_sub(1_i64));
            // v246 += 40;
            l.v251 = l.v250;
            // v248 += 40;
            return Some(109);
        }
        111 => {
            l.v243 = 0_i64;
            l.v245 = 0_i64;
            l.v240 = 0_i64;
            l.v242 = (l.v241.wrapping_sub(l.v250));
            return Some(113);
        }
        112 => {
            return Some(113);
        }
        113 => {
            // *v122 = v242;
            return Some(115);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v252 = 0_i64;
            l.v253 = l.v252;
            l.v254 = l.v242;
            l.v255 = l.v243;
            l.v256 = l.v245;
            l.v257 = l.v240;
            l.v258 = l.v242;
            l.v259 = l.v242;
            l.v260 = l.v245;
            l.v261 = l.v242;
            return Some(if (l.v252 == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(220);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(177);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part3(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            // function_1154010(v99, *v120, *v121, v153);
            // function_1154010(v114, *v115, *v119, v153);
            return Some(if (0_i64 != 0_i64) { 121 } else { 122 });
        }
        121 => {
            // free((int64_t *)*v127);
            return Some(122);
        }
        122 => {
            return Some(if (l.v100 != 0_i64) { 123 } else { 124 });
        }
        123 => {
            // free((int64_t *)*v128);
            return Some(124);
        }
        124 => {
            l.v276 = (0_i64 as i128);
            l.v277 = (0_i64 as i128);
            // uint128_t v278 = v276 * v277;
            l.v279 = 0_i64;
            // uint128_t v280 = (int128_t)*v121 * v276;
            return Some(if (0_i64 > -1_i64) { 125 } else { 131 });
        }
        125 => {
            l.v282 = -1_i64;
            l.v281 = -1_i64;
            return Some(if (0_i64 <= -1_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(138);
        }
        127 => {
            return Some(130);
        }
        128 => {
            return Some(144);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(137);
        }
        131 => {
            l.v283 = 0_i64;
            l.v282 = l.v283;
            l.v281 = l.v283;
            return Some(if (0_i64 > -1_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(144);
        }
        133 => {
            return Some(136);
        }
        134 => {
            return Some(138);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v284 = 0_i64;
            // uint128_t v285 = (int128_t)*v119 * v277;
            l.v286 = 0_i64;
            l.v287 = l.v282;
            l.v288 = l.v284;
            l.v289 = l.v282;
            l.v290 = l.v284;
            return Some(if (0_i64 > -1_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(155);
        }
        140 => {
            return Some(143);
        }
        141 => {
            return Some(161);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            // uint128_t v291 = (int128_t)*v119 * v277;
            l.v286 = 0_i64;
            l.v287 = l.v281;
            l.v288 = -1_i64;
            l.v289 = l.v281;
            l.v290 = -1_i64;
            return Some(if (0_i64 <= -1_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(161);
        }
        146 => {
            return Some(149);
        }
        147 => {
            return Some(155);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v292 = 0_i64;
            l.v148 = l.v292;
            l.v149 = l.v155;
            return Some(if (l.v292 == l.v155) { 151 } else { 153 });
        }
        151 => {
            return Some(334);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(315);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v155 = l.v279;
            l.v293 = -1_i64;
            l.v294 = l.v289;
            l.v295 = l.v290;
            return Some(if (l.v289 >= 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(167);
        }
        157 => {
            return Some(160);
        }
        158 => {
            return Some(150);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part4(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v155 = l.v279;
            l.v293 = l.v286;
            l.v294 = l.v287;
            l.v295 = l.v288;
            return Some(if (l.v287 < 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(150);
        }
        163 => {
            return Some(166);
        }
        164 => {
            return Some(167);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v296 = (l.v294 as u64);
            l.v155 = l.v279;
            return Some(if ((l.v296 as i64) <= 0_i64) { 168 } else { 241 });
        }
        168 => {
            l.v297 = 0_i64;
            l.v298 = (l.v297.wrapping_add(96_i64));
            l.v299 = (0_i64 as u64);
            l.v155 = l.v279;
            return Some(if ((l.v299 as i64) >= (l.v296 as i64)) { 169 } else { 240 });
        }
        169 => {
            l.v300 = ((l.v295.wrapping_add(l.v293)) as u64);
            l.v301 = (0_i64 as u64);
            l.v302 = (0_i64 as u64);
            l.v303 = (0_i64 as u64);
            l.v304 = (l.v297.wrapping_add(104_i64));
            l.v305 = (0_i64 as u64);
            l.v155 = l.v279;
            return Some(if ((l.v305 as i64) >= (l.v303 as i64)) { 170 } else { 239 });
        }
        170 => {
            l.v306 = ((l.v305 as i64).wrapping_sub((l.v303 as i64)));
            // *v298 = v299 - v296;
            // *v304 = v306;
            l.v100 = 0_i64;
            // *v128 = 8;
            // *v122 = 0;
            // function_1154010(v114, *v120, *v121, v306);
            // *v131 = *v126;
            l.v307 = 0_i64;
            l.v308 = 0_i64;
            // *v132 = v307;
            l.v309 = 0_i64;
            return Some(if (l.v308 != 0_i64) { 171 } else { 227 });
        }
        171 => {
            // *v133 = 16 * v308 + v307;
            l.v310 = l.v307;
            l.v311 = 0_i64;
            l.v312 = 8_i64;
            l.v313 = 0_i64;
            return Some(172);
        }
        172 => {
            return Some(if true { 173 } else { 226 });
        }
        173 => {
            l.v314 = l.v313;
            l.v315 = l.v312;
            l.v316 = l.v311;
            l.v317 = 0_i64;
            // *v134 = v317;
            // *v135 = v310;
            l.v318 = 0_i64;
            // function_1154010(v114, *v115, *v119, v317);
            // *v136 = *v126;
            l.v319 = 0_i64;
            l.v320 = 0_i64;
            // *v137 = v319;
            l.v259 = l.v316;
            l.v260 = l.v315;
            l.v261 = l.v314;
            return Some(if (l.v320 != 0_i64) { 174 } else { 219 });
        }
        174 => {
            l.v321 = (l.v318.wrapping_neg());
            // *v138 = v318;
            // *v139 = v321;
            // *v140 = 16 * v320 + v319;
            l.v253 = l.v319;
            l.v254 = l.v316;
            l.v255 = l.v321;
            l.v256 = l.v315;
            l.v257 = l.v318;
            l.v258 = l.v314;
            return Some(175);
        }
        175 => {
            return Some(if true { 176 } else { 218 });
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v262 = l.v256;
            l.v214 = l.v255;
            l.v263 = l.v254;
            l.v247 = 0_i64;
            l.v216 = 0_i64;
            l.v264 = l.v257;
            l.v265 = l.v258;
            return Some(if (l.v263 != 0_i64) { 178 } else { 181 });
        }
        178 => {
            l.v266 = l.v262;
            return Some(if (l.v263 == l.v100) { 179 } else { 180 });
        }
        179 => {
            // function_1df590(v99, v262);
            l.v266 = 0_i64;
            return Some(180);
        }
        180 => {
            l.v267 = 0_i64;
            // *(int32_t *)v267 = 13;
            // *(char *)(v267 + 39) = -38;
            l.v265 = (l.v263.wrapping_add(1_i64));
            // *v122 = v265;
            l.v264 = 0_i64;
            return Some(181);
        }
        181 => {
            l.v268 = l.v265;
            l.v222 = l.v264;
            // *v141 = v253 + 16;
            l.v269 = 0_i64;
            // *(int64_t *)(v99 + 32) = v269 + v247;
            l.v270 = l.v247;
            l.v271 = l.v269;
            return Some(if (l.v269 != 0_i64) { 182 } else { 208 });
        }
        182 => {
            l.v272 = l.v270;
            return Some(if (0_i64 == -38_i64) { 183 } else { 193 });
        }
        183 => {
            return Some(if (0_i64 == 9_i64) { 184 } else { 192 });
        }
        184 => {
            return Some(if (0_i64 == 38_i64) { 185 } else { 191 });
        }
        185 => {
            return Some(if (l.v216 != 0_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(434);
        }
        187 => {
            return Some(190);
        }
        188 => {
            return Some(115);
        }
        189 => {
            return Some(190);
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
            l.v273 = (l.v271.wrapping_sub(40_i64));
            l.v270 = (l.v272.wrapping_add(40_i64));
            l.v271 = l.v273;
            return Some(194);
        }
        194 => {
            return Some(if (l.v273 != 0_i64) { 195 } else { 207 });
        }
        195 => {
            l.v272 = l.v270;
            return Some(if (0_i64 == -38_i64) { 196 } else { 206 });
        }
        196 => {
            return Some(if (0_i64 == 9_i64) { 197 } else { 205 });
        }
        197 => {
            return Some(if (0_i64 == 38_i64) { 198 } else { 204 });
        }
        198 => {
            l.v199 = l.v247;
            l.v197 = l.v222;
            l.v195 = l.v268;
            return Some(if (l.v216 != 0_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(434);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part5(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(203);
        }
        201 => {
            return Some(115);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v273 = (l.v271.wrapping_sub(40_i64));
            l.v270 = (l.v272.wrapping_add(40_i64));
            l.v271 = l.v273;
            return Some(194);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v274 = l.v100;
            return Some(if (l.v222 > (l.v274.wrapping_sub(l.v268))) { 209 } else { 211 });
        }
        209 => {
            // function_1dc630(&v100, v268, v222, 8, 40);
            l.v217 = 0_i64;
            l.v218 = 0_i64;
            return Some(91);
        }
        210 => {
            return Some(217);
        }
        211 => {
            l.v275 = 0_i64;
            l.v217 = l.v275;
            l.v218 = l.v268;
            l.v225 = l.v274;
            l.v226 = l.v214;
            l.v227 = l.v275;
            l.v228 = l.v216;
            l.v229 = 0_i64;
            l.v230 = l.v268;
            return Some(if (l.v222 == 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(96);
        }
        213 => {
            return Some(216);
        }
        214 => {
            return Some(91);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(175);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v313 = l.v261;
            l.v312 = l.v260;
            return Some(if (0_i64 != 0_i64) { 221 } else { 222 });
        }
        221 => {
            // free((int64_t *)*v137);
            return Some(222);
        }
        222 => {
            l.v310 = 0_i64;
            l.v311 = l.v259;
            l.v309 = l.v313;
            return Some(if (l.v310 == 0_i64) { 223 } else { 225 });
        }
        223 => {
            return Some(226);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(172);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v322 = l.v309;
            return Some(if (0_i64 != 0_i64) { 228 } else { 229 });
        }
        228 => {
            // free((int64_t *)*v132);
            return Some(229);
        }
        229 => {
            l.v323 = 0_i64;
            // function_1151270(v147, v323, v322);
            return Some(if (0_i64 != -1_i64) { 230 } else { 231 });
        }
        230 => {
            l.v324 = 0_i64;
            l.v325 = 0_i64;
            l.v326 = 0_i64;
            // *(int64_t *)(v99 - 8) = *(int64_t *)(v99 + 152);
            // *(int64_t *)(v99 - 16) = *(int64_t *)(v99 + 248);
            // function_12f5e90(v324, v323, v322, v147, v325, v326, (int64_t)&g262, (int64_t)&g262);
            return Some(231);
        }
        231 => {
            l.v327 = l.v322;
            l.v328 = l.v323;
            return Some(if (l.v322 != 0_i64) { 232 } else { 236 });
        }
        232 => {
            // function_10be3a0(v328);
            l.v329 = (l.v327.wrapping_sub(1_i64));
            l.v327 = l.v329;
            // v328 += 40;
            return Some(233);
        }
        233 => {
            return Some(if (l.v329 != 0_i64) { 234 } else { 235 });
        }
        234 => {
            // function_10be3a0(v328);
            l.v329 = (l.v327.wrapping_sub(1_i64));
            l.v327 = l.v329;
            // v328 += 40;
            return Some(233);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v155 = 0_i64;
            return Some(if (l.v100 != 0_i64) { 237 } else { 238 });
        }
        237 => {
            // free((int64_t *)v323);
            l.v155 = 0_i64;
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

// split-helper 7/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part6(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(150);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v330 = (l.v182.wrapping_sub(1_i64));
            l.v181 = (l.v183.wrapping_add(336_i64));
            l.v182 = l.v330;
            l.v174 = l.v179;
            return Some(if (l.v330 == 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(377);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(395);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v14 = l.v13;
            l.v6 = l.v20;
            l.v5 = l.v24;
            l.v47 = l.v46;
            l.v4 = ((l.v41 as i64) as i32);
            l.v331 = (l.v32.wrapping_add(40_i64));
            l.v52 = (l.v18.wrapping_add(40_i64));
            l.v42 = ((l.v4 as i64) as i32);
            l.v48 = l.v47;
            l.v31 = l.v331;
            l.v28 = l.v5;
            l.v21 = l.v6;
            l.v15 = l.v14;
            l.v17 = l.v52;
            return Some(if (l.v331 == l.v54) { 249 } else { 251 });
        }
        249 => {
            return Some(71);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(6);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v41 = (l.v38 as i32);
            l.v46 = l.v45;
            l.v24 = l.v11;
            l.v20 = l.v22;
            l.v13 = l.v11;
            return Some(248);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v332 = 0_i64;
            l.v333 = 0_i64;
            // function_11739a0((int64_t *)&v94, v332);
            l.v334 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v333 + 16), __asm_movups(v96));
            // __asm_movups_92(*(int128_t *)v333, v334);
            l.v335 = -1_i64;
            // v332 += 40;
            // v333 += 40;
            l.v336 = l.v335;
            l.v45 = l.v22;
            l.v38 = (l.v53.wrapping_sub(l.v335));
            l.v11 = 0_i64;
            return Some(253);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v337 = l.v7;
            l.v338 = l.v6;
            l.v339 = l.v5;
            l.v340 = 0_i64;
            l.v341 = 0_i64;
            l.v73 = ((l.v4 as i64) as i32);
            l.v74 = l.v338;
            l.v75 = l.v340;
            l.v76 = l.v339;
            l.v77 = l.a5;
            l.v78 = l.v337;
            l.v79 = l.v341;
            return Some(if (l.v341 > (l.v1.wrapping_sub(l.v337))) { 258 } else { 260 });
        }
        258 => {
            return Some(267);
        }
        259 => {
            return Some(266);
        }
        260 => {
            l.v81 = l.v338;
            l.v82 = l.v341;
            l.v83 = l.v340;
            l.v84 = l.v338;
            l.v85 = l.a5;
            l.v86 = l.v337;
            l.v87 = l.v341;
            l.v88 = l.v338;
            l.v89 = l.v341;
            l.v90 = l.v338;
            l.v91 = l.v337;
            return Some(if (l.v339 == (l.a6 as i64)) { 261 } else { 263 });
        }
        261 => {
            return Some(280);
        }
        262 => {
            return Some(265);
        }
        263 => {
            return Some(275);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(267);
        }
        267 => {
            // function_1dc630(&v1, v78, v79, 8, 40);
            l.v80 = (l.v73 as i64);
            l.v81 = l.v74;
            l.v82 = 8_i64;
            l.v83 = l.v75;
            l.v84 = 40_i64;
            l.v85 = l.v77;
            l.v86 = l.v80;
            l.v87 = l.v79;
            l.v88 = l.v74;
            l.v89 = 8_i64;
            l.v90 = 40_i64;
            l.v91 = l.v80;
            return Some(if (l.v76 != (l.a6 as i64)) { 268 } else { 270 });
        }
        268 => {
            return Some(275);
        }
        269 => {
            return Some(272);
        }
        270 => {
            return Some(280);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            // function_172550(v27, a6, a6, &g113);
            l.v73 = ((l.v44 as i64) as i32);
            l.v74 = l.v50;
            l.v75 = l.v33;
            l.v76 = l.v27;
            l.v77 = l.v10;
            l.v78 = l.v12;
            l.v79 = l.v19;
            return Some(267);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v92 = 0_i64;
            l.v93 = (l.v85.wrapping_add(l.v83));
            // function_11739a0((int64_t *)&v94, v93);
            l.v95 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v92 + 16), __asm_movups(v96));
            // __asm_movups_92(*(int128_t *)v92, v95);
            l.v97 = -1_i64;
            // v92 += 40;
            // v93 += 40;
            l.v98 = l.v97;
            return Some(276);
        }
        276 => {
            return Some(if (l.v97 != (l.v87.wrapping_neg())) { 277 } else { 278 });
        }
        277 => {
            // function_11739a0((int64_t *)&v94, v93);
            l.v95 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v92 + 16), __asm_movups(v96));
            // __asm_movups_92(*(int128_t *)v92, v95);
            l.v97 = (l.v98.wrapping_sub(1_i64));
            // v92 += 40;
            // v93 += 40;
            l.v98 = l.v97;
            return Some(276);
        }
        278 => {
            l.v88 = l.v81;
            l.v89 = l.v82;
            l.v90 = l.v84;
            l.v91 = (l.v86.wrapping_sub(l.v97));
            return Some(280);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part7(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v99 = 0_i64;
            l.v101 = l.v91;
            l.v102 = l.v88;
            // function_12dd320(&v103, 8, v101);
            return Some(if (l.v106 == 0_i64) { 281 } else { 289 });
        }
        281 => {
            return Some(if (l.a8 < 31_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(311);
        }
        283 => {
            return Some(288);
        }
        284 => {
            return Some(if (l.v103 != 0_i64) { 285 } else { 286 });
        }
        285 => {
            // free((int64_t *)v106);
            return Some(286);
        }
        286 => {
            return Some(382);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(310);
        }
        289 => {
            l.v105 = l.v89;
            // function_12f7060((int64_t *)&v94, a4);
            l.v110 = l.v105;
            return Some(if (l.v106 >= 384307168202282325_i64) { 290 } else { 292 });
        }
        290 => {
            l._ret = 0_i64;
            return None;
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v104 = l.v90;
            l.v107 = 0_i64;
            l.size = (l.v107.wrapping_add(16_i64));
            l.v108 = 0_i64;
            return Some(if (l.v108 == 0_i64) { 293 } else { 303 });
        }
        293 => {
            l.v100 = 0_i64;
            l.v111 = (0_i64 as i32);
            l.v112 = l.v105;
            l.v113 = 0_i64;
            return Some(if ((l.v111 as i64) != 0_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(412);
        }
        295 => {
            return Some(302);
        }
        296 => {
            l.v109 = l.v100;
            l.v112 = l.v105;
            l.v113 = 0_i64;
            return Some(if (l.v109 == 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(412);
        }
        298 => {
            return Some(301);
        }
        299 => {
            return Some(414);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(309);
        }
        303 => {
            l.mem = vec![0u8; (l.size as usize).min(65536)];
            l.v109 = (l.mem.len() as i64);
            l.v112 = l.v105;
            l.v113 = l.v108;
            return Some(if !l.mem.is_empty() { 304 } else { 306 });
        }
        304 => {
            return Some(414);
        }
        305 => {
            return Some(308);
        }
        306 => {
            return Some(412);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(if (l.v102 != 0_i64) { 312 } else { 333 });
        }
        312 => {
            l.v114 = 0_i64;
            l.v115 = (l.v99.wrapping_add(168_i64));
            l.v116 = (l.v99.wrapping_add(320_i64));
            l.v117 = (l.v99.wrapping_add(328_i64));
            l.v118 = (l.v99.wrapping_add(312_i64));
            l.v119 = (l.v99.wrapping_add(208_i64));
            l.v120 = (l.v99.wrapping_add(256_i64));
            l.v121 = (l.v99.wrapping_add(200_i64));
            l.v122 = (l.v99.wrapping_add(16_i64));
            l.v123 = (l.v99.wrapping_add(96_i64));
            l.v124 = l.v123;
            l.v125 = (l.v99.wrapping_add(80_i64));
            l.v126 = l.v125;
            l.v127 = (l.v99.wrapping_add(88_i64));
            l.v128 = (l.v99.wrapping_add(8_i64));
            l.v129 = (l.v99.wrapping_add(24_i64));
            l.v130 = (l.v99.wrapping_add(72_i64));
            l.v131 = (l.v99.wrapping_add(304_i64));
            l.v132 = (l.v99.wrapping_add(296_i64));
            l.v133 = (l.v99.wrapping_add(336_i64));
            l.v134 = (l.v99.wrapping_add(48_i64));
            l.v135 = (l.v99.wrapping_add(360_i64));
            l.v136 = (l.v99.wrapping_add(352_i64));
            l.v137 = (l.v99.wrapping_add(344_i64));
            l.v138 = (l.v99.wrapping_add(64_i64));
            l.v139 = (l.v99.wrapping_add(176_i64));
            l.v140 = (l.v99.wrapping_add(160_i64));
            l.v141 = (l.v99.wrapping_add(184_i64));
            l.v142 = (l.v99.wrapping_add(56_i64));
            l.v143 = (l.v99.wrapping_add(40_i64));
            l.v144 = (l.v99.wrapping_add(112_i64));
            l.v145 = l.v125;
            l.v146 = l.v123;
            l.v147 = (l.v99.wrapping_add(368_i64));
            l.v148 = 8_i64;
            l.v149 = 0_i64;
            return Some(313);
        }
        313 => {
            return Some(if true { 314 } else { 332 });
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v150 = l.v149;
            l.v151 = 0_i64;
            // *v115 = v151;
            return Some(if (l.v151 == 0_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(332);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v152 = 0_i64;
            l.v153 = 0_i64;
            // *v116 = v153;
            // *v117 = v148;
            // *v118 = *(int64_t *)(v148 + 24);
            // *v119 = v152;
            return Some(if (l.v152 == 0_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part8(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(331);
        }
        321 => {
            l.v154 = 0_i64;
            return Some(if (0_i64 != -38_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(120);
        }
        323 => {
            return Some(330);
        }
        324 => {
            l.v155 = l.v150;
            return Some(if (0_i64 == 1_i64) { 325 } else { 327 });
        }
        325 => {
            return Some(150);
        }
        326 => {
            return Some(329);
        }
        327 => {
            return Some(120);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(313);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(if (0_i64 != 0_i64) { 335 } else { 336 });
        }
        335 => {
            // free((int64_t *)*(int64_t *)(v99 + 240));
            return Some(336);
        }
        336 => {
            return Some(if (0_i64 == 0_i64) { 337 } else { 349 });
        }
        337 => {
            l.v156 = 0_i64;
            l.v157 = 0_i64;
            return Some(if (l.v157 != 0_i64) { 338 } else { 346 });
        }
        338 => {
            l.v158 = 0_i64;
            l.v159 = 0_i64;
            // *v158 = v159;
            return Some(if (l.v159 == 0_i64) { 339 } else { 340 });
        }
        339 => {
            // function_10b97c0(v156);
            return Some(340);
        }
        340 => {
            l.v160 = (l.v157.wrapping_sub(1_i64));
            l.v161 = (l.v156.wrapping_add(24_i64));
            l.v162 = l.v160;
            return Some(341);
        }
        341 => {
            return Some(if (l.v160 != 0_i64) { 342 } else { 345 });
        }
        342 => {
            l.v163 = l.v161;
            l.v158 = 0_i64;
            l.v159 = 0_i64;
            // *v158 = v159;
            return Some(if (l.v159 == 0_i64) { 343 } else { 344 });
        }
        343 => {
            // function_10b97c0(v163);
            return Some(344);
        }
        344 => {
            l.v160 = (l.v162.wrapping_sub(1_i64));
            l.v161 = (l.v163.wrapping_add(24_i64));
            l.v162 = l.v160;
            return Some(341);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(if (0_i64 != 0_i64) { 347 } else { 348 });
        }
        347 => {
            // free((int64_t *)v156);
            return Some(348);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v164 = 0_i64;
            l.v165 = 0_i64;
            l.v166 = l.v164;
            return Some(if (l.v165 != 0_i64) { 350 } else { 354 });
        }
        350 => {
            // function_10be3a0(v166);
            l.v167 = (l.v165.wrapping_sub(1_i64));
            // v166 += 40;
            l.v168 = l.v167;
            return Some(351);
        }
        351 => {
            return Some(if (l.v167 != 0_i64) { 352 } else { 353 });
        }
        352 => {
            // function_10be3a0(v166);
            l.v167 = (l.v168.wrapping_sub(1_i64));
            // v166 += 40;
            l.v168 = l.v167;
            return Some(351);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(if (0_i64 != 0_i64) { 355 } else { 356 });
        }
        355 => {
            // free((int64_t *)v164);
            return Some(356);
        }
        356 => {
            l.v169 = 0_i64;
            l.v170 = 0_i64;
            l.v171 = 0_i64;
            l.v172 = l.v170;
            l.v173 = l.v171;
            l.v174 = l.v170;
            return Some(if (l.v171 != 0_i64) { 357 } else { 375 });
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(if true { 359 } else { 374 });
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part9(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            l.v175 = l.v172;
            // function_10bc420(v175 + 32);
            return Some(if (0_i64 >= 3_i64) { 361 } else { 367 });
        }
        361 => {
            // free((int64_t *)*(int64_t *)(v175 + 304));
            return Some(if (0_i64 < 7_i64) { 362 } else { 364 });
        }
        362 => {
            return Some(86);
        }
        363 => {
            return Some(366);
        }
        364 => {
            // free((int64_t *)*(int64_t *)(v175 + 8));
            return Some(86);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(373);
        }
        367 => {
            return Some(if (0_i64 < 7_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(86);
        }
        369 => {
            return Some(372);
        }
        370 => {
            // free((int64_t *)*(int64_t *)(v175 + 8));
            return Some(86);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(358);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(377);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.result = 0_i64;
            return Some(if (0_i64 == 0_i64) { 378 } else { 380 });
        }
        378 => {
            l._ret = l.result;
            return None;
        }
        379 => {
            return Some(380);
        }
        380 => {
            // free((int64_t *)v174);
            l._ret = 0_i64;
            return None;
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(if (l.v2 != 0_i64) { 383 } else { 384 });
        }
        383 => {
            // free((int64_t *)8);
            return Some(384);
        }
        384 => {
            l.v176 = 8_i64;
            l.v177 = l.v101;
            return Some(if (l.v101 != 0_i64) { 385 } else { 389 });
        }
        385 => {
            // function_10be3a0(v176);
            l.v178 = (l.v177.wrapping_sub(1_i64));
            // v176 += 40;
            l.v177 = l.v178;
            return Some(386);
        }
        386 => {
            return Some(if (l.v178 != 0_i64) { 387 } else { 388 });
        }
        387 => {
            // function_10be3a0(v176);
            l.v178 = (l.v177.wrapping_sub(1_i64));
            // v176 += 40;
            l.v177 = l.v178;
            return Some(386);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(if (l.v1 != 0_i64) { 390 } else { 391 });
        }
        390 => {
            // free((int64_t *)8);
            return Some(391);
        }
        391 => {
            l.v179 = 0_i64;
            l.v180 = 0_i64;
            l.v181 = l.v179;
            l.v182 = l.v180;
            l.v174 = l.v179;
            return Some(if (l.v180 != 0_i64) { 392 } else { 410 });
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(if true { 394 } else { 409 });
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.v183 = l.v181;
            // function_10bc420(v183 + 32);
            return Some(if (0_i64 >= 3_i64) { 396 } else { 402 });
        }
        396 => {
            // free((int64_t *)*(int64_t *)(v183 + 304));
            return Some(if (0_i64 < 7_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(243);
        }
        398 => {
            return Some(401);
        }
        399 => {
            // free((int64_t *)*(int64_t *)(v183 + 8));
            return Some(243);
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part10(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(408);
        }
        402 => {
            return Some(if (0_i64 < 7_i64) { 403 } else { 405 });
        }
        403 => {
            return Some(243);
        }
        404 => {
            return Some(407);
        }
        405 => {
            // free((int64_t *)*(int64_t *)(v183 + 8));
            return Some(243);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(393);
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(377);
        }
        411 => {
            return Some(412);
        }
        412 => {
            panic!("allocation failed");
            l._ret = 0_i64;
            return None;
        }
        413 => {
            return Some(414);
        }
        414 => {
            l.v184 = l.v109;
            // *(int64_t *)v184 = 1;
            // *(int64_t *)(v184 + 8) = 1;
            l.v185 = (l.v184.wrapping_add(16_i64));
            l.v186 = l.v106;
            // memcpy: memcpy((int64_t *)v185, v186, (int32_t)v107);
            l.v187 = l.v185;
            return Some(if (l.v103 != 0_i64) { 415 } else { 416 });
        }
        415 => {
            // free(v186);
            return Some(416);
        }
        416 => {
            l.v188 = 0_i64;
            return Some(if (l.v188 == 0_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(426);
        }
        418 => {
            return Some(425);
        }
        419 => {
            l.v189 = l.v188;
            l.v190 = 0_i64;
            // *v189 = v190;
            l.v34 = l.v105;
            l.v37 = l.v107;
            l.v30 = l.v108;
            l.v35 = l.v187;
            l.v23 = l.v104;
            return Some(if (l.v190 == 0_i64) { 420 } else { 422 });
        }
        420 => {
            return Some(82);
        }
        421 => {
            return Some(424);
        }
        422 => {
            return Some(426);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v100 = 0_i64;
            l.v191 = (l.a1.wrapping_add(16_i64));
            l.v192 = 0_i64;
            return Some(if (l.v192 == l.a1) { 427 } else { 428 });
        }
        427 => {
            // function_1e1080(a1, v106);
            return Some(428);
        }
        428 => {
            l.v193 = 0_i64;
            // *(int64_t *)(v193 + 16) = (int64_t)v96;
            // __asm_movups_92(*(int128_t *)v193, __asm_movaps_93((int128_t)v100));
            // *(int64_t *)(v193 + 24) = v184;
            // *(int64_t *)(v193 + 40) = 0;
            // *(int64_t *)(v193 + 56) = v188;
            // *v191 = v192 + 1;
            return Some(if (l.a8 < 31_i64) { 429 } else { 431 });
        }
        429 => {
            return Some(311);
        }
        430 => {
            return Some(433);
        }
        431 => {
            return Some(382);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v194 = l.v195;
            l.v196 = l.v197;
            l.v198 = l.v199;
            return Some(if (0_i64 != -38_i64) { 435 } else { 437 });
        }
        435 => {
            return Some(456);
        }
        436 => {
            return Some(455);
        }
        437 => {
            return Some(if (0_i64 != 9_i64) { 438 } else { 440 });
        }
        438 => {
            return Some(456);
        }
        439 => {
            return Some(454);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=440..478
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12f5e90_part11(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(if (0_i64 != 38_i64) { 441 } else { 443 });
        }
        441 => {
            return Some(456);
        }
        442 => {
            return Some(453);
        }
        443 => {
            return Some(if (l.v196 > (l.v100.wrapping_sub(l.v194))) { 444 } else { 446 });
        }
        444 => {
            // function_1dc630(&v100, v194, v196, 8, 40);
            l.v203 = 0_i64;
            l.v204 = 0_i64;
            l.v205 = l.v203;
            l.v201 = l.v204;
            return Some(470);
        }
        445 => {
            return Some(452);
        }
        446 => {
            l.v200 = 0_i64;
            l.v202 = l.v194;
            l.v201 = l.v194;
            return Some(if (l.v196 == 0_i64) { 447 } else { 449 });
        }
        447 => {
            return Some(464);
        }
        448 => {
            return Some(451);
        }
        449 => {
            return Some(470);
        }
        450 => {
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(456);
        }
        456 => {
            // function_11739a0((int64_t *)&v94, v198);
            return Some(if (l.v194 == l.v100) { 457 } else { 459 });
        }
        457 => {
            // function_1df590(v99, v198);
            return Some(462);
        }
        458 => {
            return Some(461);
        }
        459 => {
            return Some(462);
        }
        460 => {
            return Some(461);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v206 = 0_i64;
            // *(int64_t *)(v206 + 32) = *v144;
            l.v207 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v206 + 16), __asm_movups(*v146));
            // __asm_movups_92(*(int128_t *)v206, v207);
            l.v200 = l.v196;
            l.v202 = (l.v194.wrapping_add(1_i64));
            return Some(464);
        }
        463 => {
            return Some(464);
        }
        464 => {
            // *v122 = v202;
            l.v208 = (l.v198.wrapping_add(40_i64));
            l.v199 = l.v208;
            l.v197 = l.v200;
            l.v195 = l.v202;
            return Some(if (l.v208 == 0_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(115);
        }
        466 => {
            return Some(469);
        }
        467 => {
            return Some(434);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            l.v210 = 0_i64;
            // *v142 = v201;
            // *v143 = v210;
            return Some(472);
        }
        471 => {
            return Some(472);
        }
        472 => {
            l.v211 = 0_i64;
            // function_11739a0((int64_t *)&v94, *v134);
            // *(int64_t *)(v211 + 32) = *v144;
            l.v212 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v211 + 16), __asm_movups(*v146));
            // __asm_movups_92(*(int128_t *)v211, v212);
            l.v213 = -1_i64;
            return Some(if (l.v214 != l.v213) { 473 } else { 475 });
        }
        473 => {
            return Some(472);
        }
        474 => {
            return Some(477);
        }
        475 => {
            l.v200 = 0_i64;
            l.v202 = 0_i64;
            return Some(464);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x12f5e90 | size=4556B | source=crates/kr-ui/src/css/sheet.rs:442
// attributed_module=kr_ui::css::sheet | attr_crate=kr-ui | attr_source=crates/kr-ui/src/css/sheet.rs:438 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12f5e90(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: u64, a7: i64, a8: i64) -> i64 {
    let mut l = Locals12F5E90 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        mem: Vec::new(),
        result: 0_i64,
        size: 0_i64,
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
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i32,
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
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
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
        v16: 0_u64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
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
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i128,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i128,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i128,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_u64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i128,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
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
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i128,
        v277: 0_i128,
        v279: 0_i64,
        v28: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_u64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_u64,
        v301: 0_u64,
        v302: 0_u64,
        v303: 0_u64,
        v304: 0_i64,
        v305: 0_u64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i128,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i32,
        v40: 0_i64,
        v41: 0_i32,
        v42: 0_i32,
        v43: 0_i32,
        v44: 0_i32,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v56: 0_i8,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i32,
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
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i128,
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
            0 => sub_12f5e90_part0(&mut l, _pc),
            1 => sub_12f5e90_part1(&mut l, _pc),
            2 => sub_12f5e90_part2(&mut l, _pc),
            3 => sub_12f5e90_part3(&mut l, _pc),
            4 => sub_12f5e90_part4(&mut l, _pc),
            5 => sub_12f5e90_part5(&mut l, _pc),
            6 => sub_12f5e90_part6(&mut l, _pc),
            7 => sub_12f5e90_part7(&mut l, _pc),
            8 => sub_12f5e90_part8(&mut l, _pc),
            9 => sub_12f5e90_part9(&mut l, _pc),
            10 => sub_12f5e90_part10(&mut l, _pc),
            11 => sub_12f5e90_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
