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

// split-locals | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=294 | chunks=8
#[allow(dead_code)]
struct Locals12F5E90 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: i64,
    a6: u64,
    a7: i64,
    a8: u32,
    ptr: i64,
    v10: i64,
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
    v11: i64,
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
    v130: u64,
    v131: u64,
    v132: u64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: u64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: u64,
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
    v155: i128,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: u64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: u64,
    v167: u64,
    v168: u64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v177: u64,
    v178: i64,
    v179: i64,
    v18: u8,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v19: bool,
    v20: i8,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: u64,
    v26: u64,
    v27: u64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i128,
    v34: i64,
    v35: u64,
    v36: u64,
    v37: bool,
    v38: u64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: i64,
    v47: u64,
    v48: u64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i128,
    v55: u128,
    v56: i64,
    v57: u64,
    v58: i64,
    v59: i64,
    v60: f64,
    v61: f64,
    v62: f64,
    v63: i64,
    v64: i64,
    v65: u64,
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
    v79: u64,
    v8: i64,
    v80: f64,
    v81: f64,
    v82: f64,
    v83: f64,
    v84: u64,
    v85: u64,
    v86: i64,
    v87: u64,
    v88: u64,
    v89: u64,
    v9: u64,
    v90: i64,
    v91: i128,
    v92: f64,
    v93: f64,
    v94: f64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/8 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5e90_part0(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1dd7c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v8 = l.a5;
            l.v160 = l.a4;
            l.v167 = ((l.a3 as i64) as u64);
            l.v174 = l.a2;
            l.v153 = l.a1;
            l.v161 = (l.a8 as i64);
            l.v173 = l.a7;
            l.v157 = 0_i64;
            l.v158 = 0_i64;
            l.v159 = (0_i64 as u64);
            l.v169 = 0_i64;
            l.v170 = 0_i64;
            l.v171 = 0_i64;
            l.v9 = (-3689348814741910323_i64 as u64);
            l.v150 = (l.a6 as i64);
            l.v164 = (40_i64.wrapping_mul((l.a6 as i64)));
            return Some(if ((l.a6 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v46 = 0_i64;
            l.v47 = (0_i64 as u64);
            l.v14 = 0_i64;
            l.v13 = 0_i64;
            return Some(59);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v10 = (l.a5.wrapping_add((40_i64.wrapping_mul((l.a6 as i64)))));
            l.v11 = (l.a5.wrapping_sub(1_i64));
            l.v165 = 0_i64;
            l.v12 = 40_i64;
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            l.v15 = l.v8;
            l.v16 = 0_i64;
            l.v152 = l.v8;
            l.v162 = l.v10;
            return Some(4);
        }
        4 => {
            l.v17 = 0_i64;
            l.v18 = ((l.v15.wrapping_add(39_i64)) as u8);
            l.v19 = ((if ((l.v18 as i64) < 218_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v20 = (((l.v18 as i64).wrapping_add(38_i64)) as i8);
            return Some(if ((l.v19 as i64) != 0_i64) { 5 } else { 6 });
        }
        5 => {
            l.v20 = (1_i64 as i8);
            return Some(6);
        }
        6 => {
            return Some(if ((l.v20 as i64) != 0_i64) { 7 } else { 35 });
        }
        7 => {
            return Some(if ((l.v20 as i64) == 4_i64) { 8 } else { 34 });
        }
        8 => {
            return Some(if ((l.v17 > (l.a6 as i64)) || ({ let _ = ({ l.v21 = ((l.v17.wrapping_sub(l.v14)) as u64); (l.v21 as i64) }); (l.v17 < l.v14) })) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(10);
        }
        10 => {
            l.v22 = (l.v8.wrapping_add((40_i64.wrapping_mul(l.v14))));
            return Some(if (l.v17 == l.v14) { 11 } else { 12 });
        }
        11 => {
            l.v25 = (0_i64 as u64);
            return Some(19);
        }
        12 => {
            l.v23 = (l.v17.wrapping_sub(l.v14));
            l.v24 = (l.v8.wrapping_add((40_i64.wrapping_mul(l.v14))));
            l.v25 = (0_i64 as u64);
            return Some(13);
        }
        13 => {
            return Some(if (((l.v24.wrapping_add(39_i64)) == -38_i64) && (l.v24 == 10_i64)) { 14 } else { 18 });
        }
        14 => {
            l.v25 = (l.v25 as i64).wrapping_add(1_i64) as u64;
            l.v24 = (l.v24 as i64).wrapping_add(40_i64);
            return Some(if (l.v23 == (l.v25 as i64)) { 15 } else { 17 });
        }
        15 => {
            l.v25 = ((l.v21 as i64) as u64);
            return Some(18);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(13);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v34 = l.v11;
            l.v35 = ((l.v21 as i64) as u64);
            return Some(20);
        }
        20 => {
            l.v36 = ((l.v35 as i64) as u64);
            return Some(if ((l.v35 as i64) <= (l.v25 as i64)) { 21 } else { 23 });
        }
        21 => {
            return Some(29);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v35 = (l.v35 as i64).wrapping_sub(1_i64) as u64;
            return Some(if (((l.v36 as i64).wrapping_sub(1_i64)) >= (l.v21 as i64)) { 24 } else { 25 });
        }
        24 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(25);
        }
        25 => {
            return Some(if (l.v34 != -38_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(29);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v37 = ((if ((l.v34.wrapping_sub(39_i64)) == 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v34 = (l.v34 as i64).wrapping_sub(40_i64);
            return Some(if ((l.v37 as i64) != 0_i64) { 20 } else { 29 });
        }
        29 => {
            l.v38 = (((l.v36 as i64).wrapping_sub((l.v25 as i64))) as u64);
            return Some(if (((l.v36 as i64) < (l.v25 as i64)) || ((l.v36 as i64) > (l.v21 as i64))) { 30 } else { 31 });
        }
        30 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(31);
        }
        31 => {
            l.v149 = l.v16;
            l.v148 = l.v12;
            l.v39 = l.v15;
            l.v40 = (l.v15.wrapping_add(1_i64));
            return Some(if (l.v13 == l.v169) { 32 } else { 33 });
        }
        32 => {
            l.v147 = l.v13;
            l.v151 = l.v22;
            let _ = sub_1dd7c0(&[0_i64]);
            l.v22 = l.v151;
            l.v10 = l.v162;
            l.v9 = (-3689348814741910323_i64 as u64);
            l.a6 = (l.v150 as u64);
            l.v13 = l.v147;
            l.v165 = l.v170;
            return Some(33);
        }
        33 => {
            l.v41 = (l.v22.wrapping_add((40_i64.wrapping_mul((l.v25 as i64)))));
            l.v42 = (4_i64.wrapping_mul(l.v13));
            l.v43 = l.v165;
            let _ = ((l.v165.wrapping_add(l.v42)), l.v41);
            let _ = ((l.v43.wrapping_add((l.v42.wrapping_add(1_i64)))), (l.v38 as i64));
            let _ = ((l.v43.wrapping_add((l.v42.wrapping_add(2_i64)))), (l.v39.wrapping_add(16_i64)));
            let _ = ((l.v43.wrapping_add((l.v42.wrapping_add(3_i64)))), l.v40);
            l.v171 = 0_i64;
            l.v16 = l.v149;
            l.v14 = l.v149;
            l.v8 = l.v152;
            l.v12 = l.v148;
            return Some(34);
        }
        34 => {
            return Some(55);
        }
        35 => {
            return Some(if (l.v15 == 12_i64) { 36 } else { 54 });
        }
        36 => {
            return Some(if (l.v17 >= (l.a6 as i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(41);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(if (l.v16 < l.v14) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5e90_part1(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11739a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12dd320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f7060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dc630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v17 = l.v16;
            return Some(41);
        }
        41 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(42);
        }
        42 => {
            l.v26 = (((l.v9 as i64).wrapping_mul(((5_i64.wrapping_mul((l.v16.wrapping_sub(l.v14)))) & 2305843009213693951_i64))) as u64);
            l.v27 = ((l.v159 as i64) as u64);
            return Some(if ((l.v26 as i64) > (l.v157.wrapping_sub((l.v159 as i64)))) { 43 } else { 47 });
        }
        43 => {
            l.v148 = l.v12;
            l.v147 = l.v13;
            l.v44 = l.v16;
            l.v45 = ((l.v9 as i64) as u64);
            let _ = sub_1dc630(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v10 = l.v162;
            l.v9 = ((l.v45 as i64) as u64);
            l.v16 = l.v44;
            l.a6 = (l.v150 as u64);
            l.v13 = l.v147;
            l.v12 = l.v148;
            l.v27 = ((l.v159 as i64) as u64);
            return Some(if (l.v16 != l.v14) { 44 } else { 46 });
        }
        44 => {
            return Some(49);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(53);
        }
        47 => {
            return Some(if (l.v16 != l.v14) { 48 } else { 52 });
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v149 = l.v16;
            l.v147 = l.v13;
            l.v28 = (40_i64.wrapping_mul(l.v14));
            l.v29 = (l.v8.wrapping_add((40_i64.wrapping_mul(l.v14))));
            l.v151 = (l.v27 as i64);
            l.v30 = (l.v158.wrapping_add((40_i64.wrapping_mul((l.v27 as i64)))));
            l.v148 = l.v12;
            l.v31 = (((((l.v9 as i64).wrapping_mul((l.v12.wrapping_sub(l.v28)))).wrapping_shr((64_i64 as u32))).wrapping_shr((5_i64 as u32))).wrapping_neg());
            l.v32 = 0_i64;
            return Some(50);
        }
        50 => {
            let _ = sub_11739a0(&[0_i64, 0_i64]);
            let _ = ((l.v30.wrapping_add(4_i64)), l.v156);
            l.v33 = (l.v154 as i128);
            let _ = ((l.v30.wrapping_add(1_i64)), (l.v155 as i64));
            let _ = (l.v30, (l.v33 as i64));
            l.v32 = (l.v32 as i64).wrapping_sub(1_i64) as i64;
            l.v30 = (l.v30 as i64).wrapping_add(40_i64);
            l.v29 = (l.v29 as i64).wrapping_add(40_i64);
            return Some(if (l.v31 != l.v32) { 50 } else { 51 });
        }
        51 => {
            l.v27 = ((l.v151.wrapping_add((l.v32.wrapping_neg()))) as u64);
            l.v13 = l.v147;
            l.v8 = l.v152;
            l.a6 = (l.v150 as u64);
            l.v9 = (-3689348814741910323_i64 as u64);
            l.v10 = l.v162;
            l.v12 = l.v148;
            l.v16 = l.v149;
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v159 = ((l.v27 as i64) as u64);
            l.v14 = l.v16;
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v15 = (l.v15 as i64).wrapping_add(40_i64);
            l.v11 = (l.v11 as i64).wrapping_add(40_i64);
            l.v12 = (l.v12 as i64).wrapping_add(40_i64);
            return Some(if (l.v15 != l.v10) { 4 } else { 56 });
        }
        56 => {
            return Some(if (l.v14 > (l.a6 as i64)) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(58);
        }
        58 => {
            l.v46 = l.v157;
            l.v47 = ((l.v159 as i64) as u64);
            return Some(59);
        }
        59 => {
            l.v147 = l.v13;
            l.v48 = (((l.v9 as i64).wrapping_mul(((l.v164.wrapping_sub((40_i64.wrapping_mul(l.v14)))).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v48 as i64) > (l.v46.wrapping_sub((l.v47 as i64)))) { 60 } else { 64 });
        }
        60 => {
            let _ = sub_1dc630(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v47 = ((l.v159 as i64) as u64);
            l.v49 = l.v158;
            l.v148 = l.v158;
            return Some(if (l.v14 != l.v150) { 61 } else { 63 });
        }
        61 => {
            return Some(66);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(70);
        }
        64 => {
            l.v49 = l.v158;
            l.v148 = l.v158;
            return Some(if (l.v14 != (l.a6 as i64)) { 65 } else { 69 });
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v50 = (l.v8.wrapping_add((40_i64.wrapping_mul(l.v14))));
            l.v51 = (l.v49.wrapping_add((40_i64.wrapping_mul((l.v47 as i64)))));
            l.v52 = ((l.v48 as i64).wrapping_neg());
            l.v53 = 0_i64;
            return Some(67);
        }
        67 => {
            let _ = sub_11739a0(&[0_i64, 0_i64]);
            let _ = ((l.v51.wrapping_add(4_i64)), l.v156);
            l.v54 = (l.v154 as i128);
            let _ = ((l.v51.wrapping_add(1_i64)), (l.v155 as i64));
            let _ = (l.v51, (l.v54 as i64));
            l.v53 = (l.v53 as i64).wrapping_sub(1_i64) as i64;
            l.v51 = (l.v51 as i64).wrapping_add(40_i64);
            l.v50 = (l.v50 as i64).wrapping_add(40_i64);
            return Some(if (l.v52 != l.v53) { 67 } else { 68 });
        }
        68 => {
            l.v47 = ((l.v47 as i64).wrapping_sub(l.v53) as u64);
            l.v49 = l.v148;
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v159 = ((l.v47 as i64) as u64);
            let _ = sub_12dd320(&[0_i64, 0_i64, 0_i64]);
            l.v166 = ((l.v177 as i64) as u64);
            return Some(if ((l.v177 as i64) == 0_i64) { 71 } else { 78 });
        }
        71 => {
            l.v161 = (l.v161.wrapping_add(1_i64));
            return Some(if (l.v161 > 31_i64) { 72 } else { 76 });
        }
        72 => {
            return Some(if (l.v175 != 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = free(&[l.ptr]);
            return Some(74);
        }
        74 => {
            return Some(269);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(99);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = sub_12f7060(&[0_i64, 0_i64]);
            return Some(if ((l.v166 as i64) > 384307168202282324_i64) { 79 } else { 80 });
        }
        79 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5e90_part2(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1154010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e1080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v63 = l.v175;
            l.v64 = l.ptr;
            l.v65 = ((24_i64.wrapping_mul((l.v166 as i64))) as u64);
            l.v66 = ((24_i64.wrapping_mul((l.v166 as i64))).wrapping_add(16_i64));
            l.v67 = (l.v66 & 9223372036854775800_i64);
            return Some(if ((l.v66 & 9223372036854775800_i64) != 0_i64) { 81 } else { 85 });
        }
        81 => {
            l.v68 = malloc(&[(0_i64 & 9223372036854775800_i64)]);
            return Some(if (l.v68 == 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(87);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(89);
        }
        85 => {
            let _ = ((l.v145.wrapping_add(0_i64)), 0_i64);
            return Some(if ((posix_memalign(&[0_i64, 0_i64, 0_i64]) != 0_i64) || ({ let _ = ({ l.v68 = (l.v145.wrapping_add(0_i64)); (l.v68 as i64) }); ((l.v145.wrapping_add(0_i64)) == 0_i64) })) { 86 } else { 88 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = (l.v68, 1_i64);
            let _ = ((l.v68.wrapping_add(1_i64)), 1_i64);
            let _ = memcpy(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            return Some(if (l.v63 != 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = free(&[0_i64]);
            return Some(91);
        }
        91 => {
            l.v69 = l.v173;
            return Some(if (l.v173 != 0_i64) { 92 } else { 95 });
        }
        92 => {
            l.v37 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v37 as i64) != 0_i64) { 93 } else { 94 });
        }
        93 => {
            let _ = BUG(&[]);
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v146 = (l.v155 as i64);
            let _ = (l.v145, l.v154);
            l.v70 = l.v153;
            l.v71 = (l.v153.wrapping_add(2_i64));
            return Some(if (l.v71 == l.v153) { 96 } else { 97 });
        }
        96 => {
            let _ = sub_1e1080(&[0_i64, 0_i64]);
            l.v70 = l.v153;
            return Some(97);
        }
        97 => {
            let _ = ((l.v55 as i64), (l.v70.wrapping_add(1_i64)));
            l.v56 = (l.v71.wrapping_shl((6_i64 as u32)));
            let _ = (((l.v55 as i64).wrapping_add((l.v56.wrapping_add(16_i64)))), l.v146);
            l.v59 = (l.v145.wrapping_add(0_i64));
            let _ = (((l.v55 as i64).wrapping_add(l.v56)), l.v145);
            let _ = (((l.v55 as i64).wrapping_add((l.v56.wrapping_add(24_i64)))), l.v68);
            let _ = (((l.v55 as i64).wrapping_add(1_i64)), (l.v166 as i64));
            let _ = (((l.v55 as i64).wrapping_add((l.v56.wrapping_add(32_i64)))), (l.v166 as i64));
            let _ = (((l.v55 as i64).wrapping_add((l.v56.wrapping_add(40_i64)))), 0_i64);
            let _ = (((l.v55 as i64).wrapping_add((l.v56.wrapping_add(56_i64)))), l.v69);
            let _ = ((l.v70.wrapping_add(2_i64)), (l.v71.wrapping_add(1_i64)));
            l.v161 = (l.v161.wrapping_add(1_i64));
            l.v49 = l.v148;
            return Some(if (l.v161 <= 31_i64) { 98 } else { 268 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v178 = l.v169;
            l.v172 = l.v170;
            return Some(if (l.v147 != 0_i64) { 100 } else { 231 });
        }
        100 => {
            l.v76 = l.v172;
            l.v77 = (l.v172.wrapping_add((32_i64.wrapping_mul(l.v147))));
            l.v78 = l.v154;
            l.v147 = l.v77;
            return Some(101);
        }
        101 => {
            l.v56 = l.v76;
            l.v163 = l.v56;
            return Some(if (l.v56 == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(230);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = (((l.v55 as i64).wrapping_add(1_i64)), (l.v76.wrapping_add(1_i64)));
            l.v56 = (l.v76.wrapping_add(2_i64));
            l.v182 = l.v56;
            l.v183 = l.v76;
            l.v181 = (l.v76.wrapping_add(3_i64));
            l.v168 = (((l.v55 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((((l.v55 as i64).wrapping_add(1_i64)) != 0_i64) && (((l.v163.wrapping_add(39_i64)) == 218_i64) && (l.v163 == 1_i64))) { 105 } else { 107 });
        }
        105 => {
            return Some(229);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = sub_1154010(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v79 = (l.v146 as u64);
            let _ = sub_1154010(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v84 = ((l.v155 as i64) as u64);
            return Some(if ((l.v154.wrapping_add(0_i64)) != 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(109);
        }
        109 => {
            return Some(if ((l.v145.wrapping_add(0_i64)) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(111);
        }
        111 => {
            return Some(if (is_mul_ok(&[(l.v84 as i64), (l.v79 as i64)]) != 0_i64) { 112 } else { 116 });
        }
        112 => {
            l.v56 = ((l.v84 as i64).wrapping_mul((l.v79 as i64)));
            l.v77 = l.v147;
            l.v85 = (((l.v167 as i64).wrapping_mul((l.v84 as i64))) as u64);
            return Some(if (is_mul_ok(&[(l.v167 as i64), (l.v84 as i64)]) != 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(118);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(124);
        }
        116 => {
            l.v56 = -1_i64;
            l.v77 = l.v147;
            l.v85 = (((l.v167 as i64).wrapping_mul((l.v84 as i64))) as u64);
            return Some(if (is_mul_ok(&[(l.v167 as i64), (l.v84 as i64)]) != 0_i64) { 117 } else { 123 });
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v57 = ((l.v85 as i64) as u64);
            l.v55 = (((l.v168 as i64).wrapping_mul((l.v79 as i64))) as u128);
            return Some(if (is_mul_ok(&[(l.v168 as i64), (l.v79 as i64)]) != 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(126);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5e90_part3(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1154010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1df590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(132);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v57 = (-1_i64 as u64);
            l.v55 = (((l.v168 as i64).wrapping_mul((l.v79 as i64))) as u128);
            return Some(if (is_mul_ok(&[(l.v168 as i64), (l.v79 as i64)]) != 0_i64) { 125 } else { 131 });
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if (l.v56 < 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(229);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(136);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = ((l.v55 as i64), -1_i64);
            return Some(if (l.v56 < 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(229);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            let _ = (((l.v55 as i64).wrapping_add(1_i64)), (2_i64.wrapping_mul(l.v56)));
            l.v19 = ((if ((l.v55 as i64) as u64).overflowing_add((l.v57 as i64) as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v86 = ((l.v55 as i64).wrapping_add((l.v57 as i64)));
            return Some(if ((l.v19 as i64) != 0_i64) { 137 } else { 138 });
        }
        137 => {
            l.v86 = -1_i64;
            return Some(138);
        }
        138 => {
            l.v19 = ((if (((l.v55 as i64).wrapping_add(1_i64)) as u64).overflowing_add(l.v86 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v57 = ((((l.v55 as i64).wrapping_add(1_i64)).wrapping_add(l.v86)) as u64);
            return Some(if ((l.v19 as i64) != 0_i64) { 139 } else { 140 });
        }
        139 => {
            l.v57 = (-1_i64 as u64);
            return Some(140);
        }
        140 => {
            return Some(if (l.v56 <= 1024_i64) { 141 } else { 228 });
        }
        141 => {
            l.v87 = ((l.v153.wrapping_add(12_i64)) as u64);
            l.v19 = ((if ((l.v87 as i64) < l.v56) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v88 = (((l.v87 as i64).wrapping_sub(l.v56)) as u64);
            return Some(if (!((l.v19 as i64) != 0_i64)) { 142 } else { 227 });
        }
        142 => {
            l.v89 = ((l.v153.wrapping_add(13_i64)) as u64);
            l.v19 = ((if ((l.v89 as i64) < (l.v57 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v56 = ((l.v89 as i64).wrapping_sub((l.v57 as i64)));
            return Some(if (!((l.v19 as i64) != 0_i64)) { 143 } else { 226 });
        }
        143 => {
            l.v90 = l.v153;
            let _ = ((l.v153.wrapping_add(12_i64)), (l.v88 as i64));
            let _ = ((l.v90.wrapping_add(13_i64)), l.v56);
            let _ = ((l.v145.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v145.wrapping_add(1_i64)), 0_i64);
            l.v146 = 0_i64;
            let _ = sub_1154010(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v180 = (l.v154.wrapping_add(0_i64));
            l.v95 = (l.v154.wrapping_add(1_i64));
            l.v179 = (l.v154.wrapping_add(1_i64));
            return Some(if ((l.v155 as i64) != 0_i64) { 144 } else { 214 });
        }
        144 => {
            l.v96 = 8_i64;
            l.v97 = 0_i64;
            l.v98 = 0_i64;
            l.v184 = ((l.v154.wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul((l.v155 as i64)))));
            return Some(145);
        }
        145 => {
            return Some(if true { 146 } else { 156 });
        }
        146 => {
            l.v150 = l.v95;
            l.v187 = l.v95;
            l.v99 = (l.v95.wrapping_add(1_i64));
            let _ = sub_1154010(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v186 = (l.v154.wrapping_add(0_i64));
            l.v100 = (l.v154.wrapping_add(1_i64));
            l.v185 = (l.v154.wrapping_add(1_i64));
            return Some(if ((l.v155 as i64) != 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(156);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v102 = l.v96;
            return Some(150);
        }
        150 => {
            l.v96 = l.v102;
            return Some(if (l.v186 != 0_i64) { 151 } else { 152 });
        }
        151 => {
            let _ = free(&[0_i64]);
            return Some(152);
        }
        152 => {
            l.v95 = (l.v187.wrapping_add(2_i64));
            return Some(if ((l.v187.wrapping_add(2_i64)) == l.v184) { 153 } else { 155 });
        }
        153 => {
            return Some(215);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(145);
        }
        156 => {
            l.v101 = (l.v99.wrapping_neg());
            l.v152 = l.v99;
            l.v164 = (l.v99.wrapping_neg());
            l.v102 = l.v96;
            l.v162 = ((l.v154.wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul((l.v155 as i64)))));
            return Some(157);
        }
        157 => {
            l.v103 = l.v100;
            l.v104 = ((l.v100.wrapping_add(1_i64)) as u64);
            return Some(if (l.v98 != 0_i64) { 158 } else { 161 });
        }
        158 => {
            l.v105 = l.v101;
            l.v106 = l.v100;
            return Some(if (l.v98 == (l.v145.wrapping_add(0_i64))) { 159 } else { 160 });
        }
        159 => {
            l.v129 = (l.v100.wrapping_add(1_i64));
            let _ = sub_1df590(&[0_i64]);
            l.v104 = (l.v129 as u64);
            l.v102 = (l.v145.wrapping_add(1_i64));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5e90_part4(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_11739a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dc630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1df590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v107 = (5_i64.wrapping_mul(l.v98));
            let _ = ((l.v102.wrapping_add((8_i64.wrapping_mul(l.v107)))), 13_i64);
            let _ = ((l.v102.wrapping_add(((8_i64.wrapping_mul(l.v107)).wrapping_add(39_i64)))), -38_i64);
            l.v146 = 0_i64;
            l.v97 = l.v98;
            l.v100 = l.v106;
            l.v101 = l.v105;
            l.v99 = l.v152;
            return Some(162);
        }
        161 => {
            l.v98 = 0_i64;
            return Some(162);
        }
        162 => {
            l.v165 = (l.v100.wrapping_add(2_i64));
            l.v108 = (40_i64.wrapping_mul((l.v104 as i64)));
            l.v148 = (l.v103.wrapping_add((40_i64.wrapping_mul((l.v104 as i64)))));
            l.v109 = l.v103;
            return Some(163);
        }
        163 => {
            return Some(if (l.v108 != 0_i64) { 164 } else { 194 });
        }
        164 => {
            l.v110 = l.v109;
            l.v109 = (l.v109 as i64).wrapping_add(40_i64);
            l.v108 = (l.v108 as i64).wrapping_sub(40_i64);
            return Some(if (((l.v110.wrapping_add(39_i64)) == -38_i64) && ((l.v110 == 9_i64) && ((l.v110.wrapping_add(1_i64)) == 38_i64))) { 165 } else { 193 });
        }
        165 => {
            return Some(if ((l.v104 as i64) == 0_i64) { 166 } else { 172 });
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v100 = l.v165;
            return Some(if (l.v165 == l.v162) { 168 } else { 170 });
        }
        168 => {
            return Some(150);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(157);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(if (2_i64 != 0_i64) { 174 } else { 192 });
        }
        174 => {
            return Some(if (((l.v103.wrapping_add(39_i64)) == -38_i64) && ((l.v103 == 9_i64) && ((l.v103.wrapping_add(1_i64)) == 38_i64))) { 175 } else { 184 });
        }
        175 => {
            return Some(if (l.v99 > ((l.v145.wrapping_add(0_i64)).wrapping_sub(l.v97))) { 176 } else { 178 });
        }
        176 => {
            let _ = sub_1dc630(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v102 = (l.v145.wrapping_add(1_i64));
            l.v97 = l.v146;
            return Some(180);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v102 = (l.v145.wrapping_add(1_i64));
            return Some(if (l.v99 != 0_i64) { 179 } else { 183 });
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v151 = l.v97;
            l.v149 = l.v102;
            l.v112 = (l.v102.wrapping_add((40_i64.wrapping_mul(l.v97))));
            l.v113 = l.v78;
            l.v114 = l.v150;
            l.v115 = l.v101;
            l.v116 = 0_i64;
            return Some(181);
        }
        181 => {
            let _ = sub_11739a0(&[0_i64, 0_i64]);
            let _ = ((l.v112.wrapping_add(4_i64)), l.v156);
            l.v91 = (l.v154 as i128);
            l.v92 = ((l.v155 as i64) as f64);
            let _ = ((l.v112.wrapping_add(1_i64)), (l.v155 as i64));
            let _ = (l.v112, (l.v91 as i64));
            l.v116 = (l.v116 as i64).wrapping_sub(1_i64) as i64;
            l.v112 = (l.v112 as i64).wrapping_add(40_i64);
            l.v114 = (l.v114 as i64).wrapping_add(40_i64);
            return Some(if (l.v115 != l.v116) { 181 } else { 182 });
        }
        182 => {
            l.v117 = (l.v151.wrapping_add((l.v116.wrapping_neg())));
            l.v78 = l.v113;
            l.v99 = l.v152;
            l.v101 = l.v115;
            l.v97 = l.v117;
            l.v102 = l.v149;
            return Some(183);
        }
        183 => {
            return Some(187);
        }
        184 => {
            let _ = sub_11739a0(&[0_i64, 0_i64]);
            return Some(if (l.v97 == (l.v145.wrapping_add(0_i64))) { 185 } else { 186 });
        }
        185 => {
            let _ = sub_1df590(&[0_i64]);
            return Some(186);
        }
        186 => {
            l.v102 = (l.v145.wrapping_add(1_i64));
            l.v111 = (5_i64.wrapping_mul(l.v97));
            let _ = (((l.v145.wrapping_add(1_i64)).wrapping_add((l.v111.wrapping_add(4_i64)))), l.v156);
            l.v91 = (l.v154 as i128);
            l.v92 = ((l.v155 as i64) as f64);
            let _ = ((l.v102.wrapping_add(((8_i64.wrapping_mul(l.v111)).wrapping_add(16_i64)))), (l.v155 as i64));
            let _ = ((l.v102.wrapping_add((8_i64.wrapping_mul(l.v111)))), (l.v91 as i64));
            l.v97 = (l.v97 as i64).wrapping_add(1_i64) as i64;
            return Some(187);
        }
        187 => {
            l.v146 = l.v97;
            l.v103 = (l.v103 as i64).wrapping_add(40_i64);
            l.v98 = l.v97;
            return Some(if (l.v103 == l.v148) { 188 } else { 190 });
        }
        188 => {
            return Some(167);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(173);
        }
        191 => {
            return Some(173);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(163);
        }
        194 => {
            l.v118 = (l.v145.wrapping_add(0_i64));
            return Some(if (l.v99 > ((l.v145.wrapping_add(0_i64)).wrapping_sub(l.v97))) { 195 } else { 197 });
        }
        195 => {
            l.v131 = ((l.v104 as i64) as u64);
            let _ = sub_1dc630(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v104 = ((l.v131 as i64) as u64);
            l.v102 = (l.v145.wrapping_add(1_i64));
            l.v97 = l.v146;
            return Some(199);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v102 = (l.v145.wrapping_add(1_i64));
            return Some(if (l.v99 != 0_i64) { 198 } else { 202 });
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v151 = (l.v104 as i64);
            l.v149 = l.v102;
            l.v119 = (l.v102.wrapping_add((40_i64.wrapping_mul(l.v97))));
            l.v97 = (l.v97 as i64).wrapping_add(l.v99);
            l.v120 = l.v150;
            l.v121 = l.v99;
            l.v122 = l.v78;
            l.v123 = l.v121;
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5e90_part5(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10b97c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10be3a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1151270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11739a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f5e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dc630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1df590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_11739a0(&[0_i64, 0_i64]);
            let _ = ((l.v119.wrapping_add(4_i64)), l.v156);
            l.v91 = (l.v154 as i128);
            l.v92 = ((l.v155 as i64) as f64);
            let _ = ((l.v119.wrapping_add(1_i64)), (l.v155 as i64));
            let _ = (l.v119, (l.v91 as i64));
            l.v119 = (l.v119 as i64).wrapping_add(40_i64);
            l.v120 = (l.v120 as i64).wrapping_add(40_i64);
            l.v123 = (l.v123 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v123 != 0_i64) { 200 } else { 201 });
        }
        201 => {
            l.v118 = (l.v145.wrapping_add(0_i64));
            l.v78 = l.v122;
            l.v99 = l.v152;
            l.v101 = l.v164;
            l.v102 = l.v149;
            l.v104 = (l.v151 as u64);
            return Some(202);
        }
        202 => {
            l.v146 = l.v97;
            return Some(if (l.v97 == l.v118) { 203 } else { 204 });
        }
        203 => {
            l.v130 = ((l.v104 as i64) as u64);
            let _ = sub_1df590(&[0_i64]);
            l.v104 = ((l.v130 as i64) as u64);
            l.v118 = (l.v145.wrapping_add(0_i64));
            l.v102 = (l.v145.wrapping_add(1_i64));
            return Some(204);
        }
        204 => {
            l.v124 = (5_i64.wrapping_mul(l.v97));
            let _ = ((l.v102.wrapping_add((8_i64.wrapping_mul(l.v124)))), 10_i64);
            let _ = ((l.v102.wrapping_add(((8_i64.wrapping_mul(l.v124)).wrapping_add(39_i64)))), -38_i64);
            l.v146 = 0_i64;
            return Some(if ((l.v104 as i64) <= (l.v118.wrapping_sub(l.v97))) { 205 } else { 212 });
        }
        205 => {
            return Some(if ((l.v104 as i64) != 0_i64) { 206 } else { 210 });
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v149 = l.v102;
            l.v125 = (l.v102.wrapping_add((40_i64.wrapping_mul(l.v97))));
            l.v126 = ((l.v104 as i64).wrapping_neg());
            l.v127 = 0_i64;
            return Some(208);
        }
        208 => {
            l.v128 = l.v126;
            let _ = sub_11739a0(&[0_i64, 0_i64]);
            l.v126 = l.v128;
            let _ = ((l.v125.wrapping_add(4_i64)), l.v156);
            l.v91 = (l.v154 as i128);
            l.v92 = ((l.v155 as i64) as f64);
            let _ = ((l.v125.wrapping_add(1_i64)), (l.v155 as i64));
            let _ = (l.v125, (l.v91 as i64));
            l.v127 = (l.v127 as i64).wrapping_sub(1_i64) as i64;
            l.v125 = (l.v125 as i64).wrapping_add(40_i64);
            l.v103 = (l.v103 as i64).wrapping_add(40_i64);
            return Some(if (l.v128 != l.v127) { 208 } else { 209 });
        }
        209 => {
            l.v97 = (l.v97 as i64).wrapping_sub(l.v127);
            l.v101 = l.v164;
            l.v102 = l.v149;
            l.v99 = l.v152;
            return Some(210);
        }
        210 => {
            l.v146 = l.v97;
            l.v98 = l.v97;
            return Some(167);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v132 = ((l.v104 as i64) as u64);
            let _ = sub_1dc630(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v104 = ((l.v132 as i64) as u64);
            l.v102 = (l.v145.wrapping_add(1_i64));
            l.v97 = l.v146;
            return Some(207);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v97 = 0_i64;
            return Some(215);
        }
        215 => {
            return Some(if (l.v180 != 0_i64) { 216 } else { 217 });
        }
        216 => {
            let _ = free(&[0_i64]);
            return Some(217);
        }
        217 => {
            l.v133 = l.v78;
            l.v134 = (l.v145.wrapping_add(0_i64));
            l.v135 = (l.v145.wrapping_add(1_i64));
            let _ = sub_1151270(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if ((l.v188.wrapping_add(0_i64)) != -1_i64) { 218 } else { 219 });
        }
        218 => {
            let _ = sub_12f5e90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(219);
        }
        219 => {
            return Some(if (l.v97 != 0_i64) { 220 } else { 223 });
        }
        220 => {
            l.v136 = l.v135;
            return Some(221);
        }
        221 => {
            let _ = sub_10be3a0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v55 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v136 = (l.v136 as i64).wrapping_add(40_i64);
            l.v97 = (l.v97 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v97 != 0_i64) { 221 } else { 222 });
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v77 = l.v147;
            l.v78 = l.v133;
            return Some(if (l.v134 != 0_i64) { 224 } else { 225 });
        }
        224 => {
            let _ = free(&[0_i64]);
            l.v77 = l.v147;
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v76 = (l.v183.wrapping_add(4_i64));
            return Some(if ((l.v183.wrapping_add(4_i64)) != l.v77) { 101 } else { 230 });
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(if (l.v178 != 0_i64) { 232 } else { 233 });
        }
        232 => {
            let _ = free(&[0_i64]);
            return Some(233);
        }
        233 => {
            return Some(if ((l.v166 as i64) == 0_i64) { 234 } else { 243 });
        }
        234 => {
            l.v137 = l.ptr;
            l.v138 = ((l.v177 as i64) as u64);
            return Some(if ((l.v177 as i64) != 0_i64) { 235 } else { 240 });
        }
        235 => {
            l.v139 = l.ptr;
            return Some(236);
        }
        236 => {
            l.v37 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v37 as i64) != 0_i64) { 237 } else { 238 });
        }
        237 => {
            let _ = sub_10b97c0(&[0_i64]);
            return Some(238);
        }
        238 => {
            l.v139 = (l.v139 as i64).wrapping_add(3_i64);
            l.v138 = (l.v138 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v138 as i64) != 0_i64) { 236 } else { 239 });
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5e90_part6(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10bc420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10be3a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (l.v175 != 0_i64) { 241 } else { 242 });
        }
        241 => {
            let _ = free(&[0_i64]);
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v140 = l.v158;
            l.v141 = ((l.v159 as i64) as u64);
            return Some(if ((l.v159 as i64) != 0_i64) { 244 } else { 247 });
        }
        244 => {
            l.v142 = l.v158;
            return Some(245);
        }
        245 => {
            let _ = sub_10be3a0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v55 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v142 = (l.v142 as i64).wrapping_add(40_i64);
            l.v141 = (l.v141 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v141 as i64) != 0_i64) { 245 } else { 246 });
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(if (l.v157 != 0_i64) { 248 } else { 249 });
        }
        248 => {
            let _ = free(&[0_i64]);
            return Some(249);
        }
        249 => {
            l.v73 = (l.v160.wrapping_add(1_i64));
            l.v143 = (l.v160.wrapping_add(2_i64));
            return Some(if (l.v143 == 0_i64) { 250 } else { 252 });
        }
        250 => {
            return Some(291);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v144 = (l.v160.wrapping_add(1_i64));
            return Some(253);
        }
        253 => {
            return Some(if true { 254 } else { 267 });
        }
        254 => {
            let _ = sub_10bc420(&[(0_i64.wrapping_add(32_i64))]);
            return Some(if ((l.v144.wrapping_add(320_i64)) >= 3_i64) { 255 } else { 259 });
        }
        255 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v144.wrapping_add(304_i64))]); 0_i64 })]);
            return Some(if (l.v144 >= 7_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(257);
        }
        257 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v144.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(258);
        }
        258 => {
            return Some(263);
        }
        259 => {
            return Some(if (l.v144 >= 7_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(257);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v144 = (l.v144 as i64).wrapping_add(336_i64);
            return Some(if (((l.v143.wrapping_neg()).wrapping_neg()) == 0_i64) { 264 } else { 266 });
        }
        264 => {
            return Some(291);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(253);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(if (l.v169 != 0_i64) { 270 } else { 271 });
        }
        270 => {
            let _ = free(&[0_i64]);
            return Some(271);
        }
        271 => {
            return Some(if ((l.v47 as i64) != 0_i64) { 272 } else { 275 });
        }
        272 => {
            l.v72 = l.v49;
            return Some(273);
        }
        273 => {
            let _ = sub_10be3a0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v55 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v72 = (l.v72 as i64).wrapping_add(40_i64);
            l.v47 = (l.v47 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v47 as i64) != 0_i64) { 273 } else { 274 });
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(if (l.v157 != 0_i64) { 276 } else { 277 });
        }
        276 => {
            let _ = free(&[0_i64]);
            return Some(277);
        }
        277 => {
            l.v73 = (l.v160.wrapping_add(1_i64));
            l.v74 = (l.v160.wrapping_add(2_i64));
            return Some(if (l.v74 != 0_i64) { 278 } else { 290 });
        }
        278 => {
            l.v75 = (l.v160.wrapping_add(1_i64));
            return Some(279);
        }
        279 => {
            let _ = sub_10bc420(&[(0_i64.wrapping_add(32_i64))]);
            return Some(if ((l.v75.wrapping_add(320_i64)) >= 3_i64) { 280 } else { 284 });
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x12f5e90 | source=crates/kr-ui/src/css/sheet.rs:442 | blocks=280..294
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12f5e90_part7(l: &mut Locals12F5E90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v75.wrapping_add(304_i64))]); 0_i64 })]);
            return Some(if (l.v75 >= 7_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(282);
        }
        282 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v75.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(283);
        }
        283 => {
            return Some(288);
        }
        284 => {
            return Some(if (l.v75 >= 7_i64) { 285 } else { 287 });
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
            l.v75 = (l.v75 as i64).wrapping_add(336_i64);
            l.v74 = (l.v74 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v74 != 0_i64) { 279 } else { 289 });
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(if (l.v160 != 0_i64) { 292 } else { 293 });
        }
        292 => {
            let _ = free(&[0_i64]);
            return Some(293);
        }
        293 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x12f5e90 | size=4556B | source=crates/kr-ui/src/css/sheet.rs:442
// attributed_module=kr_ui::css::sheet | attr_crate=kr-ui | attr_source=crates/kr-ui/src/css/sheet.rs:438 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_12f5e90(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: i64, mut a6: u64, mut a7: i64, mut a8: u32) {
    let mut l = Locals12F5E90 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        ptr: 0_i64,
        v10: 0_i64,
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
        v11: 0_i64,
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
        v130: 0_u64,
        v131: 0_u64,
        v132: 0_u64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_u64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_u64,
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
        v155: 0_i128,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_u64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_u64,
        v167: 0_u64,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v177: 0_u64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_u8,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v19: false,
        v20: 0_i8,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_u64,
        v37: false,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_u64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i128,
        v55: 0_u128,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0.0_f64,
        v61: 0.0_f64,
        v62: 0.0_f64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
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
        v79: 0_u64,
        v8: 0_i64,
        v80: 0.0_f64,
        v81: 0.0_f64,
        v82: 0.0_f64,
        v83: 0.0_f64,
        v84: 0_u64,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_u64,
        v89: 0_u64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0.0_f64,
        v93: 0.0_f64,
        v94: 0.0_f64,
        v95: 0_i64,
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
            0 => sub_12f5e90_part0(&mut l, _pc),
            1 => sub_12f5e90_part1(&mut l, _pc),
            2 => sub_12f5e90_part2(&mut l, _pc),
            3 => sub_12f5e90_part3(&mut l, _pc),
            4 => sub_12f5e90_part4(&mut l, _pc),
            5 => sub_12f5e90_part5(&mut l, _pc),
            6 => sub_12f5e90_part6(&mut l, _pc),
            7 => sub_12f5e90_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
