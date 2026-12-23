// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/html.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=402 | chunks=11
#[allow(dead_code)]
struct Locals117E4F0 {
    a1: i64,
    a2: i64,
    a4: i64,
    data: i64,
    dest_mem: i64,
    dest_mem2: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    result: i64,
    size: i32,
    size2: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: u64,
    v102: i64,
    v103: u32,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: i64,
    v110: u32,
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
    v122: u64,
    v123: i32,
    v124: i8,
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
    v137: u64,
    v138: i64,
    v139: u32,
    v14: i64,
    v140: u32,
    v141: u32,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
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
    v169: u32,
    v17: i64,
    v171: i64,
    v172: i64,
    v173: u32,
    v174: u32,
    v175: i64,
    v176: i64,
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
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: u64,
    v221: i32,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i32,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: u64,
    v233: i64,
    v234: u64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i32,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: u64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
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
    v261: u64,
    v262: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v269: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i32,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i32,
    v39: i64,
    v4: i64,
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
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i32,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i32,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i64,
    v68: i32,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: u64,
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
    v90: i8,
    v91: i64,
    v92: u64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part0(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = l.v1;
            return Some(if (l.size2 < 16_i64) { 1 } else { 13 });
        }
        1 => {
            l.v18 = 0_i64;
            l.v6 = 1_i64;
            return Some(if (l.size2 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(294);
        }
        3 => {
            return Some(12);
        }
        4 => {
            l.v5 = l.v1;
            l.v11 = l.a4;
            l.v14 = l.size2;
            l.v17 = l.a2;
            return Some(5);
        }
        5 => {
            return Some(if (0_i64 != 38_i64) { 6 } else { 10 });
        }
        6 => {
            l.v19 = (l.v18.wrapping_add(1_i64));
            l.v18 = l.v19;
            l.v4 = l.v1;
            l.v10 = l.a4;
            l.v13 = l.size2;
            l.v16 = l.a2;
            return Some(if (l.v19 == l.size2) { 7 } else { 9 });
        }
        7 => {
            return Some(30);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v5 = l.v1;
            l.v11 = l.a4;
            l.v14 = l.size2;
            l.v17 = l.a2;
            return Some(5);
        }
        10 => {
            return Some(296);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(29);
        }
        13 => {
            l.v20 = 0_i64;
            l.v21 = 0_i64;
            return Some(if (l.v20 != 0_i64) { 14 } else { 26 });
        }
        14 => {
            l.v5 = l.v1;
            l.v11 = l.v21;
            l.v14 = l.size2;
            l.v17 = l.a2;
            return Some(15);
        }
        15 => {
            return Some(if (0_i64 != 38_i64) { 16 } else { 24 });
        }
        16 => {
            l.v22 = (l.v21.wrapping_add(1_i64));
            l.v21 = l.v22;
            return Some(if (l.v20 == l.v22) { 17 } else { 23 });
        }
        17 => {
            l.v23 = (l.size2.wrapping_sub(16_i64));
            l.v7 = l.v20;
            l.v9 = l.v23;
            l.v3 = l.v1;
            l.v8 = l.v20;
            l.v12 = l.size2;
            l.v15 = l.a2;
            return Some(if (l.v20 > l.v23) { 18 } else { 20 });
        }
        18 => {
            return Some(376);
        }
        19 => {
            return Some(22);
        }
        20 => {
            return Some(302);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v5 = l.v1;
            l.v11 = l.v21;
            l.v14 = l.size2;
            l.v17 = l.a2;
            return Some(15);
        }
        24 => {
            return Some(296);
        }
        25 => {
            return Some(28);
        }
        26 => {
            l.v7 = 0_i64;
            l.v9 = (l.size2.wrapping_sub(16_i64));
            return Some(302);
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
            l.v24 = l.v4;
            l.v25 = l.v10;
            l.v26 = l.v13;
            l.v27 = l.v16;
            l.v29 = l.v28;
            l.v31 = l.v30;
            return Some(if (l.size2 < 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(374);
        }
        32 => {
            return Some(51);
        }
        33 => {
            return Some(if (l.size2 == 0_i64) { 34 } else { 44 });
        }
        34 => {
            l.v36 = 0_i64;
            l.v38 = (0_i64 as i32);
            l.v35 = l.v10;
            l.v34 = l.v30;
            return Some(if ((l.v38 as i64) != 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(388);
        }
        36 => {
            return Some(43);
        }
        37 => {
            l.v37 = l.v36;
            l.v32 = (0_i64 as i32);
            l.v35 = l.v10;
            l.v34 = l.v30;
            l.v33 = 0_i64;
            return Some(if (l.v37 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(388);
        }
        39 => {
            return Some(42);
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part1(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(400);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(50);
        }
        44 => {
            l.size = (l.size2 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v39 = (l.mem.len() as i64);
            l.v32 = ((l.size as i64) as i32);
            l.v37 = l.v39;
            l.v35 = l.v10;
            l.v34 = l.v30;
            l.v33 = l.v39;
            return Some(if !l.mem.is_empty() { 45 } else { 47 });
        }
        45 => {
            return Some(400);
        }
        46 => {
            return Some(49);
        }
        47 => {
            return Some(388);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v41 = 0_i64;
            l.v43 = l.v42;
            return Some(if (l.v36 == l.v41) { 53 } else { 54 });
        }
        53 => {
            // function_1dc630(&v36, v41, 1, 1, 1, v44);
            l.v43 = 1_i64;
            return Some(54);
        }
        54 => {
            // *(char *)(v41 + v45) = 38;
            l.v47 = l.v46;
            l.v48 = l.v44;
            l.v50 = l.v49;
            l.v51 = l.v45;
            l.v53 = l.v52;
            return Some(if (0_i64 < -64_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(396);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v55 = ((l.v41.wrapping_add(1_i64)) as i32);
            l.v57 = l.v56;
            l.v58 = l.v43;
            l.v59 = l.v44;
            l.v60 = (l.v52.wrapping_sub(1_i64));
            return Some(156);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v219 = l.v136;
            l.v220 = (l.v135 as u64);
            l.v221 = ((l.v220 as i64) as i32);
            l.v42 = l.v219;
            return Some(if (0_i64 < 2048_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(52);
        }
        61 => {
            return Some(89);
        }
        62 => {
            l.v227 = (0_i64 as i32);
            l.v228 = ({ let _d = 33554432_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } });
            return Some(if (l.v228 != 0_i64) { 63 } else { 70 });
        }
        63 => {
            l.v232 = (0_i64 as u64);
            l.v233 = 0_i64;
            l.v234 = (0_i64 as u64);
            return Some(if ((l.v232 as i64) >= 8796093022208_i64) { 64 } else { 68 });
        }
        64 => {
            l.v235 = 0_i64;
            return Some(if ((l.v232 as i64) >= 281474976710656_i64) { 65 } else { 66 });
        }
        65 => {
            l.v227 = (0_i64 as i32);
            l.v230 = l.v233;
            l.v231 = l.v235;
            l.v229 = 4_i64;
            return Some(67);
        }
        66 => {
            l.v227 = (0_i64 as i32);
            l.v230 = l.v233;
            l.v231 = l.v235;
            l.v229 = 3_i64;
            return Some(67);
        }
        67 => {
            return Some(69);
        }
        68 => {
            l.v236 = (({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v234 as i64).wrapping_rem(_d) } }) | 192_i64);
            l.v227 = (0_i64 as i32);
            l.v230 = l.v233;
            l.v231 = 0_i64;
            l.v229 = 2_i64;
            return Some(69);
        }
        69 => {
            return Some(71);
        }
        70 => {
            l.v227 = (0_i64 as i32);
            l.v230 = 0_i64;
            l.v231 = l.v228;
            l.v229 = 1_i64;
            return Some(71);
        }
        71 => {
            l.v237 = l.v229;
            l.v238 = 0_i64;
            l.v206 = l.v46;
            l.v207 = l.v44;
            l.v208 = l.v49;
            l.v209 = l.v237;
            l.v210 = l.v52;
            return Some(if (l.v238 == 0_i64) { 72 } else { 74 });
        }
        72 => {
            return Some(394);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v2 = l.v238;
            l.v239 = l.v238;
            l.v240 = (l.v237 as i32);
            // memcpy: memcpy(v239, (int64_t *)&v227, v240);
            l.v241 = 0_i64;
            l.v242 = l.v219;
            return Some(if (l.v237 > (l.v36.wrapping_sub(l.v241))) { 75 } else { 76 });
        }
        75 => {
            // function_1dc630(&v36, v241, v237, 1, 1, v44);
            l.v242 = 1_i64;
            return Some(76);
        }
        76 => {
            // memcpy: memcpy((int64_t *)(v241 + v45), v239, v240);
            l.v243 = (l.v46.wrapping_add(2_i64));
            return Some(if (l.v243 != 0_i64) { 77 } else { 87 });
        }
        77 => {
            return Some(if (l.v52 > l.v243) { 78 } else { 82 });
        }
        78 => {
            l.v211 = l.v243;
            l.v212 = l.v44;
            l.v213 = l.v49;
            l.v214 = l.v45;
            l.v215 = l.v52;
            return Some(if (0_i64 <= 191_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(395);
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part2(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(86);
        }
        82 => {
            l.v211 = l.v243;
            l.v212 = l.v44;
            l.v213 = l.v49;
            l.v214 = l.v45;
            l.v215 = l.v52;
            return Some(if (l.v52 != l.v243) { 83 } else { 85 });
        }
        83 => {
            return Some(395);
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
            // free(v239);
            l.v226 = (l.v237.wrapping_add(l.v241));
            l.v224 = l.v242;
            l.v225 = l.v44;
            l.v222 = (l.v243.wrapping_add(l.v49));
            l.v223 = (l.v52.wrapping_sub(l.v243));
            return Some(144);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v89 = l.v72;
            l.v94 = l.v70;
            l.v92 = ((l.v78.wrapping_add(l.v73)) as u64);
            l.v244 = (((l.v92 as i64).wrapping_add(1_i64)) as u64);
            l.v52 = ((l.v66 as i64).wrapping_sub((l.v92 as i64)));
            return Some(if (0_i64 == 0_i64) { 91 } else { 95 });
        }
        91 => {
            l.v76 = l.v89;
            return Some(if ((l.v244 as i64) > (l.v66 as i64)) { 92 } else { 94 });
        }
        92 => {
            return Some(363);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(99);
        }
        95 => {
            l.v49 = ((l.v92 as i64).wrapping_add(l.v67));
            l.v90 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(349);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v69 = (l.v244 as i64);
            l.v70 = l.v94;
            l.v71 = l.v89;
            return Some(319);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v245 = (l.v75.wrapping_add(8_i64));
            l.v246 = l.v85;
            l.v247 = 0_i64;
            l.v248 = 0_i64;
            l.v87 = l.v246;
            l.v88 = l.v245;
            return Some(102);
        }
        102 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 103 } else { 107 });
        }
        103 => {
            l.v249 = (l.v246.wrapping_add(16_i64));
            l.v2 = l.v249;
            l.v246 = l.v249;
            l.v87 = l.v249;
            l.v88 = l.v245;
            return Some(if (l.v249 > l.v86) { 104 } else { 106 });
        }
        104 => {
            return Some(107);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v247 = 0_i64;
            l.v248 = 0_i64;
            l.v87 = l.v246;
            l.v88 = l.v245;
            return Some(102);
        }
        107 => {
            return Some(109);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v76 = l.v88;
            return Some(if ((l.v74 as i64) == l.v87) { 110 } else { 112 });
        }
        110 => {
            return Some(363);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v250 = 0_i64;
            return Some(113);
        }
        113 => {
            return Some(if (0_i64 != 38_i64) { 114 } else { 118 });
        }
        114 => {
            l.v251 = (l.v250.wrapping_add(1_i64));
            l.v250 = l.v251;
            return Some(if (((l.v74 as i64).wrapping_sub(l.v87)) == l.v251) { 115 } else { 117 });
        }
        115 => {
            return Some(363);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(113);
        }
        118 => {
            return Some(90);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part3(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            // memcpy: memcpy((int64_t *)(v91 + v45), (int64_t *)v67, (int32_t)v92);
            l.v95 = ((l.v92 as i64).wrapping_add(l.v91));
            l.v96 = l.v93;
            return Some(122);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v252 = l.v96;
            l.v40 = l.v95;
            l.v114 = l.v252;
            l.v115 = l.v89;
            return Some(if (l.v52 < 2_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(135);
        }
        124 => {
            return Some(134);
        }
        125 => {
            l.v56 = (l.v49.wrapping_add(1_i64));
            l.v54 = l.v56;
            l.v124 = (0_i64 as i8);
            return Some(if ((l.v124 as i64) < -64_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(390);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v253 = (l.v124 as i64);
            l.v2 = l.v56;
            l.v151 = l.v56;
            l.v152 = 0_i64;
            l.v153 = l.v253;
            l.v154 = l.v89;
            l.v155 = l.v56;
            l.v156 = 0_i64;
            l.v157 = l.v253;
            l.v158 = l.v252;
            l.v159 = l.v89;
            return Some(if ((l.v124 as i64) >= 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(146);
        }
        130 => {
            return Some(133);
        }
        131 => {
            return Some(148);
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
            l.v254 = l.v115;
            l.v255 = 0_i64;
            l.v256 = l.v114;
            return Some(if (l.v36 == l.v255) { 136 } else { 137 });
        }
        136 => {
            // function_1dc630(&v36, v255, 1, 1, 1, v254);
            l.v256 = 1_i64;
            return Some(137);
        }
        137 => {
            // *(char *)(v255 + v45) = 38;
            l.v257 = (l.v49.wrapping_add(1_i64));
            return Some(if (l.v52 >= 2_i64) { 138 } else { 142 });
        }
        138 => {
            l.v199 = l.v255;
            l.v200 = 0_i64;
            l.v201 = l.v254;
            l.v202 = l.v49;
            l.v203 = l.v45;
            l.v204 = l.v52;
            return Some(if (0_i64 < -64_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(393);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v226 = (l.v255.wrapping_add(1_i64));
            l.v224 = l.v256;
            l.v225 = l.v254;
            l.v222 = l.v257;
            l.v223 = (l.v52.wrapping_sub(1_i64));
            return Some(144);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v55 = (l.v226 as i32);
            l.v57 = l.v222;
            l.v58 = l.v224;
            l.v59 = l.v225;
            l.v60 = l.v223;
            return Some(156);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v108 = l.v155;
            l.v107 = (l.v155.wrapping_add(1_i64));
            l.v102 = l.v157;
            l.v100 = l.v156;
            l.v99 = l.v158;
            l.v97 = l.v159;
            return Some(158);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v258 = (l.v153 as u64);
            l.v259 = l.v152;
            l.v260 = l.v151;
            l.v261 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.v258 as i64).wrapping_rem(_d) } }) as u64);
            l.v262 = 0_i64;
            // unsigned char v263 = (char)v258;
            l.v264 = (l.v260.wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 149 } else { 150 });
        }
        149 => {
            l.v108 = l.v260;
            l.v107 = l.v264;
            l.v102 = 0_i64;
            l.v100 = l.v259;
            l.v99 = l.v262;
            l.v97 = l.v154;
            return Some(154);
        }
        150 => {
            l.v265 = 0_i64;
            l.v266 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 151 } else { 152 });
        }
        151 => {
            l.v267 = 0_i64;
            l.v108 = l.v260;
            l.v107 = (l.v260.wrapping_add(3_i64));
            l.v102 = l.v267;
            l.v100 = l.v259;
            l.v99 = l.v265;
            l.v97 = l.v267;
            return Some(153);
        }
        152 => {
            // unsigned char v268 = *(char *)(v260 + 3);
            l.v269 = 0_i64;
            l.v108 = l.v260;
            l.v107 = (l.v260.wrapping_add(4_i64));
            l.v102 = 0_i64;
            l.v100 = l.v259;
            l.v99 = l.v265;
            l.v97 = l.v269;
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(158);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v61 = ((l.v55 as i64) as i32);
            l.v62 = l.v57;
            l.v63 = l.v58;
            l.v64 = l.v59;
            l.v65 = l.v60;
            return Some(316);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v44 = l.v97;
            l.v98 = l.v99;
            l.v46 = l.v100;
            l.v101 = (l.v102 as u64);
            l.v103 = ((l.v101 as i64) as u32);
            return Some(match (l.v103 as i64) {
                _ => 198, /* unrecovered default arm at 0x117e4f0 */
            });
        }
        159 => {
            return Some(199);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part4(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(199);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(if ((l.v103 as i64) < 14_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(199);
        }
        165 => {
            return Some(196);
        }
        166 => {
            l.v105 = l.v107;
            l.v104 = l.v108;
            return Some(if ((l.v103 as i64) >= 133_i64) { 167 } else { 189 });
        }
        167 => {
            l.v109 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) as u64);
            l.v110 = ((l.v109 as i64) as u32);
            return Some(if ((l.v110 as i64) > 31_i64) { 168 } else { 178 });
        }
        168 => {
            return Some(if ((l.v110 as i64) == 32_i64) { 169 } else { 171 });
        }
        169 => {
            // unsigned char v111 = *(char *)(v101 % 256 + (int64_t)&g73);
            l.v106 = 0_i64;
            return Some(288);
        }
        170 => {
            return Some(177);
        }
        171 => {
            return Some(if ((l.v109 as i64) != 48_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(257);
        }
        173 => {
            return Some(176);
        }
        174 => {
            l.v106 = 0_i64;
            return Some(288);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(188);
        }
        178 => {
            return Some(if ((l.v110 as i64) == 0_i64) { 179 } else { 181 });
        }
        179 => {
            // unsigned char v112 = *(char *)(v101 % 256 + (int64_t)&g73);
            l.v106 = 0_i64;
            return Some(288);
        }
        180 => {
            return Some(187);
        }
        181 => {
            return Some(if ((l.v110 as i64) != 22_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(257);
        }
        183 => {
            return Some(186);
        }
        184 => {
            l.v106 = 0_i64;
            return Some(288);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(195);
        }
        189 => {
            return Some(if ((l.v103 as i64) != 38_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(257);
        }
        191 => {
            return Some(194);
        }
        192 => {
            return Some(199);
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
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v113 = (l.v46.wrapping_add(1_i64));
            l.v114 = l.v98;
            l.v115 = l.v44;
            return Some(if (l.v113 >= l.v52) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part5(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(135);
        }
        201 => {
            return Some(256);
        }
        202 => {
            l.v114 = l.v98;
            l.v115 = l.v44;
            return Some(if (0_i64 != 59_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(135);
        }
        204 => {
            return Some(255);
        }
        205 => {
            l.v121 = l.v113;
            l.v120 = l.v46;
            l.v119 = l.v44;
            l.v116 = l.v49;
            l.v117 = l.v45;
            l.v118 = l.v52;
            return Some(if (l.v46 >= l.v52) { 206 } else { 208 });
        }
        206 => {
            return Some(389);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v122 = ((l.v46.wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v122 as i64) < 5_i64) { 209 } else { 211 });
        }
        209 => {
            l.v123 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v42 = l.v98;
            return Some(if (l.v46 >= 2_i64) { 212 } else { 252 });
        }
        212 => {
            l.data = l.v56;
            return Some(if (0_i64 == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(267);
        }
        214 => {
            return Some(251);
        }
        215 => {
            return Some(if (0_i64 == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(267);
        }
        217 => {
            return Some(250);
        }
        218 => {
            l.v42 = l.v98;
            return Some(if ((l.v124 as i64) != 35_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(52);
        }
        220 => {
            return Some(249);
        }
        221 => {
            l.v125 = (l.v46.wrapping_sub(1_i64));
            l.v42 = l.v98;
            return Some(if (l.v125 == 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(52);
        }
        223 => {
            return Some(248);
        }
        224 => {
            l.v126 = (l.v49.wrapping_add(2_i64));
            l.v127 = 0_i64;
            l.v128 = (l.v125.wrapping_sub(l.v127));
            l.v129 = (l.v126.wrapping_add(l.v127));
            l.v130 = 0_i64;
            l.v131 = l.v128;
            l.v132 = l.v129;
            return Some(if (l.v128 >= 9_i64) { 225 } else { 239 });
        }
        225 => {
            l.v133 = l.v131;
            l.v134 = 0_i64;
            l.v135 = l.v134;
            l.v136 = l.v98;
            return Some(226);
        }
        226 => {
            return Some(if (l.v133 != 0_i64) { 227 } else { 237 });
        }
        227 => {
            l.v137 = (0_i64 as u64);
            l.v42 = l.v98;
            return Some(if (({ let _d = 64424509441_i64; if _d == 0 { 0_i64 } else { (l.v137 as i64).wrapping_rem(_d) } }) != 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(52);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v138 = l.v132;
            l.v139 = (0_i64 as u32);
            l.v42 = l.v98;
            return Some(if ((l.v139 as i64) >= 10_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(52);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v140 = ((l.v137 as i64) as u32);
            l.v141 = (((l.v139 as i64).wrapping_add((l.v140 as i64))) as u32);
            l.v42 = l.v98;
            l.v142 = (l.v141 as i64);
            l.v131 = (l.v133.wrapping_sub(1_i64));
            l.v132 = (l.v138.wrapping_add(1_i64));
            return Some(if ((l.v141 as i64) < (l.v140 as i64)) { 234 } else { 236 });
        }
        234 => {
            return Some(52);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v133 = l.v131;
            l.v134 = l.v142;
            l.v135 = l.v134;
            l.v136 = l.v98;
            return Some(226);
        }
        237 => {
            return Some(59);
        }
        238 => {
            return Some(247);
        }
        239 => {
            l.v143 = 0_i64;
            l.v144 = 0_i64;
            l.v2 = 0_i64;
            l.v42 = l.v98;
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part6(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(if (l.v144 < 10_i64) { 241 } else { 245 });
        }
        241 => {
            l.v145 = 0_i64;
            l.v146 = (l.v143.wrapping_add(1_i64));
            l.v130 = l.v145;
            l.v147 = l.v146;
            l.v135 = l.v145;
            l.v136 = l.v98;
            return Some(if (l.v128 == l.v146) { 242 } else { 244 });
        }
        242 => {
            return Some(59);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v143 = l.v147;
            l.v144 = 0_i64;
            l.v2 = 0_i64;
            l.v42 = l.v98;
            return Some(240);
        }
        245 => {
            return Some(52);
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
            return Some(254);
        }
        252 => {
            return Some(52);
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
            l.v114 = l.v98;
            l.v115 = l.v44;
            return Some(if (l.v105 == ((l.v66 as i64).wrapping_add(l.v67))) { 258 } else { 260 });
        }
        258 => {
            return Some(135);
        }
        259 => {
            return Some(266);
        }
        260 => {
            l.v148 = ((l.v46.wrapping_sub(l.v104)).wrapping_add(l.v105));
            // unsigned char v149 = *(char *)v105;
            l.v150 = 0_i64;
            l.v151 = l.v105;
            l.v152 = l.v148;
            l.v153 = l.v150;
            l.v154 = l.v44;
            l.v155 = l.v105;
            l.v156 = l.v148;
            l.v157 = l.v150;
            l.v158 = l.v98;
            l.v159 = l.v44;
            return Some(if (0_i64 >= 0_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(146);
        }
        262 => {
            return Some(265);
        }
        263 => {
            return Some(148);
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
            l.v160 = (l.v49.wrapping_add(3_i64));
            l.v161 = 0_i64;
            l.v162 = ((l.v122 as i64).wrapping_sub(l.v161));
            l.v163 = (l.v160.wrapping_add(l.v161));
            l.v164 = 0_i64;
            l.v165 = l.v163;
            l.v166 = l.v162;
            return Some(if (l.v162 >= 9_i64) { 268 } else { 279 });
        }
        268 => {
            l.v167 = l.v166;
            l.v168 = 0_i64;
            l.v135 = l.v168;
            l.v136 = l.v98;
            return Some(269);
        }
        269 => {
            return Some(if (l.v167 != 0_i64) { 270 } else { 277 });
        }
        270 => {
            l.v169 = (l.v168 as u32);
            l.v42 = l.v98;
            return Some(if ((l.v169 as i64) >= 268435456_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(52);
        }
        272 => {
            return Some(273);
        }
        273 => {
            // unsigned char v170 = *(char *)v165;
            l.v171 = 0_i64;
            l.v172 = 0_i64;
            l.v173 = (l.v172 as u32);
            l.v174 = (0_i64 as u32);
            l.v42 = l.v98;
            l.v175 = (l.v174 as i64);
            // v165++;
            l.v166 = (l.v167.wrapping_sub(1_i64));
            return Some(if (0_i64 >= 16_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(52);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v167 = l.v166;
            l.v168 = l.v175;
            l.v135 = l.v168;
            l.v136 = l.v98;
            return Some(269);
        }
        277 => {
            return Some(59);
        }
        278 => {
            return Some(287);
        }
        279 => {
            l.v176 = 0_i64;
            // unsigned char v177 = *(char *)(v176 + v163);
            l.v178 = 0_i64;
            l.v179 = 0_i64;
            l.v180 = (0_i64.wrapping_add(4294967248_i64));
            l.v42 = l.v179;
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part7(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(if (l.v180 < 16_i64) { 281 } else { 285 });
        }
        281 => {
            l.v181 = 0_i64;
            l.v182 = (l.v176.wrapping_add(1_i64));
            l.v164 = l.v181;
            l.v183 = l.v182;
            l.v135 = l.v181;
            l.v136 = l.v179;
            return Some(if (l.v162 == l.v182) { 282 } else { 284 });
        }
        282 => {
            return Some(59);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v176 = l.v183;
            // v177 = *(char *)(v176 + v163);
            l.v178 = 0_i64;
            l.v179 = 0_i64;
            l.v180 = (0_i64.wrapping_add(4294967248_i64));
            l.v42 = l.v179;
            return Some(280);
        }
        285 => {
            return Some(52);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v106.wrapping_rem(_d) } }) != 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(199);
        }
        290 => {
            return Some(293);
        }
        291 => {
            return Some(257);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            // *a1 = size2;
            // *(int64_t *)(v1 + 8) = v6;
            // *(int64_t *)(v1 + 16) = size2;
            l._ret = l.dest_mem;
            return None;
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v24 = l.v5;
            l.v25 = l.v11;
            l.v26 = l.v14;
            l.v27 = l.v17;
            l.v29 = l.v184;
            l.v31 = l.v185;
            l.v186 = l.v11;
            l.v187 = l.v184;
            l.v188 = l.v185;
            return Some(if (l.size2 >= 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(310);
        }
        298 => {
            return Some(301);
        }
        299 => {
            return Some(374);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v2 = 72340172838076672_i64;
            l.v189 = l.v7;
            l.v190 = (l.v189.wrapping_add(l.a2));
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            l.v193 = ((72340172838076672_i64.wrapping_sub(l.v192)) | l.v192);
            l.v3 = 72340172838076672_i64;
            l.v8 = l.v189;
            l.v12 = -9187201950435737472_i64;
            l.v15 = 2748926567846913574_i64;
            l.v194 = l.v192;
            l.v195 = l.v193;
            return Some(303);
        }
        303 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 304 } else { 308 });
        }
        304 => {
            l.v196 = (l.v189.wrapping_add(16_i64));
            l.v189 = l.v196;
            l.v3 = 72340172838076672_i64;
            l.v8 = l.v196;
            l.v12 = -9187201950435737472_i64;
            l.v15 = 2748926567846913574_i64;
            l.v194 = l.v192;
            l.v195 = l.v193;
            return Some(if (l.v196 > l.v9) { 305 } else { 307 });
        }
        305 => {
            return Some(308);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v190 = (l.v189.wrapping_add(l.a2));
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            l.v193 = ((72340172838076672_i64.wrapping_sub(l.v192)) | l.v192);
            l.v3 = 72340172838076672_i64;
            l.v8 = l.v189;
            l.v12 = -9187201950435737472_i64;
            l.v15 = 2748926567846913574_i64;
            l.v194 = l.v192;
            l.v195 = l.v193;
            return Some(303);
        }
        308 => {
            return Some(376);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.mem2 = vec![0u8; (l.size2 as usize).min(65536)];
            l.v35 = l.v186;
            l.v34 = l.v188;
            return Some(if l.mem2.is_empty() { 311 } else { 313 });
        }
        311 => {
            return Some(388);
        }
        312 => {
            return Some(373);
        }
        313 => {
            l.v45 = (l.mem2.len() as i64);
            l.v36 = l.size2;
            l.v61 = (0_i64 as i32);
            l.v62 = l.a2;
            l.v63 = l.v187;
            l.v64 = l.v188;
            l.v65 = l.size2;
            return Some(314);
        }
        314 => {
            return Some(if true { 315 } else { 362 });
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v66 = (l.v65 as u64);
            l.v67 = l.v62;
            l.v68 = ((l.v61 as i64) as i32);
            l.v69 = 0_i64;
            l.v70 = l.v63;
            l.v71 = l.v64;
            return Some(317);
        }
        317 => {
            return Some(if true { 318 } else { 348 });
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v72 = l.v71;
            l.v73 = l.v69;
            l.v74 = (((l.v66 as i64).wrapping_sub(l.v73)) as u64);
            l.v75 = (l.v73.wrapping_add(l.v67));
            return Some(if ((l.v74 as i64) < 16_i64) { 320 } else { 331 });
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part8(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            l.v76 = l.v72;
            return Some(if ((l.v66 as i64) == l.v73) { 321 } else { 323 });
        }
        321 => {
            return Some(363);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v77 = 0_i64;
            l.v78 = l.v77;
            return Some(324);
        }
        324 => {
            return Some(if (0_i64 != 38_i64) { 325 } else { 329 });
        }
        325 => {
            l.v79 = (l.v77.wrapping_add(1_i64));
            l.v76 = l.v72;
            return Some(if ((l.v74 as i64) == l.v79) { 326 } else { 328 });
        }
        326 => {
            return Some(363);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v77 = l.v79;
            l.v78 = l.v77;
            return Some(324);
        }
        329 => {
            return Some(90);
        }
        330 => {
            return Some(347);
        }
        331 => {
            l.v80 = 0_i64;
            l.v2 = l.v80;
            return Some(if (l.v80 != 0_i64) { 332 } else { 344 });
        }
        332 => {
            l.v81 = 0_i64;
            l.v78 = l.v81;
            return Some(333);
        }
        333 => {
            return Some(if (0_i64 != 38_i64) { 334 } else { 342 });
        }
        334 => {
            l.v82 = (l.v81.wrapping_add(1_i64));
            l.v83 = l.v82;
            return Some(if (l.v80 == l.v82) { 335 } else { 341 });
        }
        335 => {
            l.v84 = ((l.v74 as i64).wrapping_sub(16_i64));
            l.v85 = l.v80;
            l.v86 = l.v84;
            l.v87 = l.v80;
            l.v88 = l.v72;
            return Some(if (l.v80 > l.v84) { 336 } else { 338 });
        }
        336 => {
            return Some(109);
        }
        337 => {
            return Some(340);
        }
        338 => {
            return Some(101);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v81 = l.v83;
            l.v78 = l.v81;
            return Some(333);
        }
        342 => {
            return Some(90);
        }
        343 => {
            return Some(346);
        }
        344 => {
            l.v2 = 0_i64;
            l.v85 = 0_i64;
            l.v86 = ((l.v74 as i64).wrapping_sub(16_i64));
            return Some(101);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(317);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v76 = l.v89;
            return Some(if ((l.v90 as i64) != 38_i64) { 350 } else { 352 });
        }
        350 => {
            return Some(362);
        }
        351 => {
            return Some(352);
        }
        352 => {
            l.v91 = (l.v68 as i64);
            return Some(if ((l.v92 as i64) > (l.v36.wrapping_sub(l.v91))) { 353 } else { 355 });
        }
        353 => {
            // function_1dc630(&v36, v91, v92, 1, 1, v89);
            l.v93 = 1_i64;
            return Some(120);
        }
        354 => {
            return Some(361);
        }
        355 => {
            l.v93 = l.v94;
            l.v95 = l.v91;
            l.v96 = l.v94;
            return Some(if ((l.v92 as i64) == 0_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(122);
        }
        357 => {
            return Some(360);
        }
        358 => {
            return Some(120);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part9(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(314);
        }
        362 => {
            return Some(363);
        }
        363 => {
            l.v217 = (l.v68 as i64);
            l.v218 = (l.v36.wrapping_sub(l.v217));
            return Some(if ((l.v66 as i64) > l.v218) { 364 } else { 366 });
        }
        364 => {
            // function_1dc630(&v36, v217, v66, 1, 1, v76);
            l.dest_mem2 = 0_i64;
            l.result = l.dest_mem2;
            return Some(398);
        }
        365 => {
            return Some(372);
        }
        366 => {
            l.result = l.v218;
            return Some(if ((l.v66 as i64) == 0_i64) { 367 } else { 369 });
        }
        367 => {
            return Some(398);
        }
        368 => {
            return Some(371);
        }
        369 => {
            l.dest_mem2 = 0_i64;
            l.result = l.dest_mem2;
            return Some(398);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            panic!("capacity overflow");
            l.v186 = l.v25;
            l.v187 = l.v29;
            l.v188 = l.v31;
            return Some(310);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v197 = (l.size2.wrapping_sub(l.v8));
            l.v4 = l.v3;
            l.v10 = 0_i64;
            l.v13 = l.v12;
            l.v16 = l.v15;
            l.v28 = l.v194;
            l.v30 = l.v195;
            return Some(if (l.v197 == 0_i64) { 377 } else { 379 });
        }
        377 => {
            return Some(30);
        }
        378 => {
            return Some(387);
        }
        379 => {
            l.v198 = 0_i64;
            l.v5 = l.v3;
            l.v11 = l.v197;
            l.v14 = l.v198;
            l.v17 = l.v15;
            l.v184 = l.v194;
            l.v185 = l.v195;
            return Some(380);
        }
        380 => {
            return Some(if (0_i64 != 38_i64) { 381 } else { 385 });
        }
        381 => {
            // v198++;
            l.v4 = l.v3;
            l.v10 = l.v197;
            l.v13 = l.v198;
            l.v16 = l.v15;
            l.v28 = l.v194;
            l.v30 = l.v195;
            return Some(if (l.v197 == l.v198) { 382 } else { 384 });
        }
        382 => {
            return Some(30);
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v5 = l.v3;
            l.v11 = l.v197;
            l.v14 = l.v198;
            l.v17 = l.v15;
            l.v184 = l.v194;
            l.v185 = l.v195;
            return Some(380);
        }
        385 => {
            return Some(296);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            panic!("allocation failed");
            l.v121 = l.v35;
            l.v120 = l.v1;
            l.v119 = l.v34;
            l.v118 = l.v33;
            return Some(389);
        }
        389 => {
            // function_1726a0(v116, v118, 1, v121, (char (**)[26])&g119, v119);
            return Some(390);
        }
        390 => {
            l.v199 = l.v120;
            l.v200 = 0_i64;
            l.v201 = l.v119;
            l.v202 = l.v116;
            l.v203 = l.v117;
            l.v204 = l.v118;
            return Some(391);
        }
        391 => {
            return Some(if true { 392 } else { 397 });
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v205 = l.v204;
            // function_1726a0(v202, v205, 1, v205, (char (**)[26])v200, v201);
            l.v206 = l.v199;
            l.v207 = l.v201;
            l.v208 = l.v202;
            l.v209 = l.v203;
            l.v210 = l.v205;
            return Some(394);
        }
        394 => {
            panic!("allocation failed");
            l.v211 = l.v206;
            l.v212 = l.v207;
            l.v213 = l.v208;
            l.v214 = l.v209;
            l.v215 = l.v210;
            return Some(395);
        }
        395 => {
            l.v216 = l.v215;
            // function_1726a0(v213, v216, v211, v216, (char (**)[26])&g120, v212);
            l.v47 = l.v211;
            l.v48 = l.v212;
            l.v50 = l.v213;
            l.v51 = l.v214;
            l.v53 = l.v216;
            return Some(396);
        }
        396 => {
            l.v199 = l.v47;
            l.v200 = 0_i64;
            l.v201 = l.v48;
            l.v202 = l.v50;
            l.v203 = l.v51;
            l.v204 = l.v53;
            return Some(391);
        }
        397 => {
            return Some(398);
        }
        398 => {
            // *(int64_t *)(v1 + 16) = v66 + v217;
            // __asm_movups(*(int128_t *)&v2, __asm_movups_97((int128_t)v36));
            l._ret = l.result;
            return None;
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0x117e4f0 | source=crates/kr-ui/src/html.rs:129 | blocks=400..402
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117e4f0_part10(l: &mut Locals117E4F0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            l.dest_mem = 0_i64;
            l.v6 = l.v37;
            return Some(294);
        }
        401 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x117e4f0 | size=8978B | source=crates/kr-ui/src/html.rs:129
// attributed_module=kr_ui::html | attr_crate=kr-ui | attr_source=crates/kr-ui/src/html.rs:126 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_117e4f0(a1: i64, a2: i64, size2: i64, a4: i64) -> i64 {
    let mut l = Locals117E4F0 {
        a1,
        a2,
        a4,
        data: 0_i64,
        dest_mem: 0_i64,
        dest_mem2: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        result: 0_i64,
        size: 0_i32,
        size2,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_u32,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_u32,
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
        v122: 0_u64,
        v123: 0_i32,
        v124: 0_i8,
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
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_u32,
        v14: 0_i64,
        v140: 0_u32,
        v141: 0_u32,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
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
        v169: 0_u32,
        v17: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u32,
        v174: 0_u32,
        v175: 0_i64,
        v176: 0_i64,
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
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_u64,
        v221: 0_i32,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i32,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_u64,
        v233: 0_i64,
        v234: 0_u64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i32,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_u64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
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
        v261: 0_u64,
        v262: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i32,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i32,
        v39: 0_i64,
        v4: 0_i64,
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
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i32,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i32,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_u64,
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
        v90: 0_i8,
        v91: 0_i64,
        v92: 0_u64,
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
            0 => sub_117e4f0_part0(&mut l, _pc),
            1 => sub_117e4f0_part1(&mut l, _pc),
            2 => sub_117e4f0_part2(&mut l, _pc),
            3 => sub_117e4f0_part3(&mut l, _pc),
            4 => sub_117e4f0_part4(&mut l, _pc),
            5 => sub_117e4f0_part5(&mut l, _pc),
            6 => sub_117e4f0_part6(&mut l, _pc),
            7 => sub_117e4f0_part7(&mut l, _pc),
            8 => sub_117e4f0_part8(&mut l, _pc),
            9 => sub_117e4f0_part9(&mut l, _pc),
            10 => sub_117e4f0_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=919 | chunks=23
#[allow(dead_code)]
struct Locals117C030 {
    a1: i64,
    a2: i64,
    a5: i64,
    a6: i64,
    a7: i64,
    data: i64,
    data10: i64,
    data2: i64,
    data3: i64,
    data4: i64,
    data5: i64,
    data6: i64,
    data7: i64,
    data8: i64,
    data9: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    n: i64,
    n2: i32,
    n3: i32,
    result: i64,
    result2: i64,
    size: i64,
    size2: i64,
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
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i64,
    v129: i32,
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
    v141: u64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i8,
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
    v198: i128,
    v199: i64,
    v2: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i128,
    v204: i128,
    v205: i128,
    v206: i128,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i128,
    v22: i64,
    v220: i128,
    v221: i128,
    v222: i128,
    v223: i128,
    v224: i128,
    v225: i128,
    v226: i128,
    v227: i64,
    v228: i64,
    v229: i128,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i32,
    v233: i64,
    v234: i128,
    v235: i64,
    v236: i64,
    v238: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i8,
    v243: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i128,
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
    v265: i128,
    v266: i128,
    v267: i64,
    v268: i128,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: u64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i128,
    v28: i64,
    v280: i128,
    v281: i128,
    v282: i64,
    v283: i64,
    v284: u64,
    v285: i64,
    v286: i8,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: i128,
    v292: i128,
    v293: i128,
    v294: i128,
    v295: i128,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i128,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i128,
    v307: i128,
    v308: i128,
    v309: i128,
    v31: i64,
    v310: i128,
    v311: i128,
    v312: i128,
    v313: i128,
    v314: i128,
    v315: i128,
    v316: i128,
    v317: i128,
    v318: i128,
    v319: i128,
    v32: i64,
    v320: i128,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i128,
    v327: i8,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i128,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i128,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v362: i64,
    v363: u64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: i64,
    v376: i64,
    v377: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i128,
    v396: i128,
    v397: i128,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i32,
    v406: i32,
    v407: i64,
    v408: i64,
    v409: u64,
    v41: i64,
    v410: i32,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i128,
    v419: i64,
    v42: i64,
    v420: u64,
    v421: i64,
    v422: i64,
    v423: u64,
    v424: i64,
    v425: i8,
    v426: i64,
    v427: u64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: u64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i64,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i64,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: u64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: u64,
    v477: i64,
    v478: i8,
    v479: u64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: u64,
    v50: i64,
    v500: u64,
    v501: i32,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i128,
    v51: i64,
    v510: i128,
    v511: i128,
    v512: i64,
    v513: i128,
    v514: i128,
    v515: i128,
    v516: i64,
    v517: i64,
    v518: i128,
    v519: i128,
    v52: i64,
    v520: i128,
    v521: i128,
    v522: i128,
    v523: i128,
    v524: i128,
    v525: i128,
    v526: i64,
    v527: i64,
    v528: i64,
    v53: i64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: i64,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i8,
    v555: i8,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i8,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i8,
    v565: i8,
    v566: i64,
    v567: i8,
    v568: bool,
    v569: i64,
    v57: i64,
    v570: i64,
    v571: i64,
    v572: i64,
    v573: i64,
    v574: i64,
    v576: i64,
    v577: i64,
    v578: i64,
    v579: i64,
    v58: i64,
    v580: i64,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: i64,
    v586: i64,
    v587: i64,
    v588: i64,
    v589: i64,
    v59: i64,
    v590: i64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: i64,
    v596: i64,
    v597: i64,
    v598: i64,
    v599: i128,
    v6: i64,
    v60: i64,
    v600: i128,
    v601: i128,
    v602: i64,
    v603: i64,
    v604: i64,
    v605: i64,
    v606: i64,
    v607: i64,
    v608: i64,
    v609: i64,
    v61: i64,
    v610: i64,
    v611: i64,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: i64,
    v617: i64,
    v618: i64,
    v619: i64,
    v62: i64,
    v620: i64,
    v621: i64,
    v622: i64,
    v623: i64,
    v624: i64,
    v625: i64,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: i64,
    v63: i64,
    v630: i64,
    v631: i64,
    v632: i64,
    v633: i64,
    v634: i64,
    v635: i64,
    v636: i32,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: i64,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i128,
    v645: i64,
    v646: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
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
    v90: i128,
    v91: i64,
    v92: i64,
    v93: i128,
    v94: i64,
    v95: i64,
    v96: i8,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part0(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = l.v1;
            l.v3 = (0_i64 as i128);
            l.v4 = (l.a2.wrapping_add(32_i64));
            l.v5 = (0_i64 as u64);
            l.v6 = (l.a2.wrapping_add(40_i64));
            l.v7 = (0_i64 as u64);
            l.v8 = 0_i64;
            return Some(if ((l.v7 as i64) >= (l.v5 as i64)) { 1 } else { 3 });
        }
        1 => {
            return Some(135);
        }
        2 => {
            return Some(132);
        }
        3 => {
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v110 = (l.a2.wrapping_add(48_i64));
            l.v111 = 0_i64;
            l.v112 = (l.a2.wrapping_add(16_i64));
            l.v113 = (l.a2.wrapping_add(8_i64));
            l.v114 = 0_i64;
            l.v99 = 0_i64;
            l.v77 = l.data;
            l.v11 = (l.v5 as i64);
            l.v21 = (l.v7 as i64);
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 131 });
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v92 = l.v91;
            l.v95 = l.v94;
            l.v89 = l.v88;
            l.v128 = (l.v95.wrapping_sub(4_i64));
            l.v129 = (l.v128 as i32);
            l.v98 = l.v99;
            l.v103 = l.v105;
            l.v123 = ((l.v124 as i64) as i128);
            l.v76 = l.v77;
            l.v50 = l.v51;
            l.v35 = l.v37;
            l.v10 = l.v11;
            l.v20 = l.v21;
            l.v26 = l.v27;
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 108 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v36 = l.v35;
            l.v104 = l.v103;
            l.v100 = l.v98;
            l.v125 = ((l.v123 as i64) as i128);
            l.v78 = l.v76;
            l.v52 = l.v50;
            l.v12 = l.v10;
            l.v22 = l.v20;
            l.v28 = l.v26;
            return Some(10);
        }
        10 => {
            return Some(if true { 11 } else { 69 });
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v13 = l.v12;
            l.v115 = 0_i64;
            l.v101 = l.v100;
            l.v126 = ((l.v125 as i64) as i128);
            l.v79 = l.v78;
            l.v55 = l.v52;
            l.v23 = l.v22;
            l.v31 = l.v28;
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 37 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v130 = l.v31;
            l.v24 = l.v23;
            l.v131 = l.v79;
            l.v127 = ((l.v126 as i64) as i128);
            l.v102 = l.v101;
            l.data10 = (l.v24.wrapping_add(l.v115));
            return Some(if (l.v24 != 0_i64) { 16 } else { 20 });
        }
        16 => {
            l.v108 = l.v104;
            l.v62 = l.v115;
            l.v54 = l.v55;
            l.v44 = l.v36;
            l.v16 = l.v13;
            return Some(if (0_i64 < -64_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(133);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v116 = (l.v13.wrapping_sub(l.v24));
            return Some(if (l.v116 >= 4_i64) { 21 } else { 26 });
        }
        21 => {
            return Some(if (0_i64 == 757932348_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(37);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(149);
        }
        25 => {
            return Some(36);
        }
        26 => {
            return Some(if (l.v116 == 3_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(149);
        }
        28 => {
            return Some(35);
        }
        29 => {
            l.v81 = l.v131;
            return Some(if (l.v116 >= 2_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(162);
        }
        31 => {
            return Some(34);
        }
        32 => {
            return Some(175);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(13);
        }
        37 => {
            // function_351dc0((int64_t *)&v90, data10, v116, (int64_t)&g66, 3, v36);
            l.v2 = l.v111;
            // function_5f7e90((int64_t *)&v96, (int64_t *)&v90);
            l.v132 = l.v102;
            l.v133 = l.v116;
            l.v134 = l.v116;
            l.v135 = l.v13;
            return Some(if ((l.v96 as i64) != 0_i64) { 38 } else { 64 });
        }
        38 => {
            l.v136 = l.v102;
            l.v137 = l.v116;
            l.v138 = l.v116;
            return Some(if (0_i64 != 0_i64) { 39 } else { 63 });
        }
        39 => {
            l.v107 = l.v104;
            l.v61 = l.v95;
            l.v43 = l.v36;
            l.v15 = l.v13;
            return Some(if (l.v95 < 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part1(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(137);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if (l.v116 != 4_i64) { 43 } else { 52 });
        }
        43 => {
            l.v107 = l.v104;
            l.v61 = l.v95;
            l.v43 = l.v36;
            l.v15 = l.v13;
            return Some(if (0_i64 < -64_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(137);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if (l.v95 != l.v116) { 47 } else { 51 });
        }
        47 => {
            return Some(if (0_i64 < -64_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(137);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v109 = l.v104;
            l.v70 = 0_i64;
            l.v80 = l.v116;
            l.v58 = l.v95;
            l.v53 = l.v116;
            l.v86 = l.v121;
            l.v39 = l.v36;
            l.v18 = l.v128;
            l.v25 = l.v24;
            return Some(if (l.v128 < 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(145);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v139 = 1_i64;
            return Some(if (l.v128 != 0_i64) { 56 } else { 60 });
        }
        56 => {
            l.v139 = 0_i64;
            l.v63 = l.v95;
            l.v56 = l.v116;
            l.v45 = l.v36;
            l.v17 = l.v128;
            l.v30 = l.v130;
            return Some(if (l.v139 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(147);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v2 = l.v139;
            // memcpy: memcpy((int64_t *)v139, (int64_t *)(data10 + 4), v129);
            return Some(60);
        }
        60 => {
            l.v138 = l.v139;
            return Some(if (l.v102 == (l.v3 as i64)) { 61 } else { 62 });
        }
        61 => {
            l.v2 = l.v122;
            // function_1df1c0((int64_t *)&v3);
            return Some(62);
        }
        62 => {
            l.v140 = 0_i64;
            // *(int64_t *)(v140 + 8) = -0x7ffffffffffffffd;
            // *(int64_t *)(v140 + 16) = v128;
            // *(int64_t *)(v140 + 24) = v138;
            // *(int64_t *)(v140 + 32) = v128;
            l.v136 = (l.v102.wrapping_add(1_i64));
            l.v137 = -9223372036854775805_i64;
            return Some(63);
        }
        63 => {
            l.v134 = l.v138;
            l.v132 = l.v136;
            l.v133 = l.v137;
            l.v135 = (l.v24.wrapping_add((3_i64.wrapping_add(l.v95))));
            return Some(64);
        }
        64 => {
            // *v6 = v135;
            l.v141 = (0_i64 as u64);
            l.v97 = l.v132;
            l.v75 = l.v133;
            l.v49 = l.v134;
            l.v9 = (l.v141 as i64);
            l.v19 = l.v135;
            l.v8 = l.v132;
            return Some(if (l.v135 >= (l.v141 as i64)) { 65 } else { 67 });
        }
        65 => {
            return Some(135);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(252);
        }
        68 => {
            return Some(10);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v117 = (l.data10.wrapping_add(8_i64));
            l.v68 = 0_i64;
            l.v57 = l.v115;
            l.v38 = l.v36;
            return Some(71);
        }
        71 => {
            return Some(if true { 72 } else { 102 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v142 = l.v38;
            l.v143 = l.v57;
            l.v69 = l.v68;
            l.v118 = (l.v116.wrapping_sub(l.v69));
            l.v2 = l.v118;
            l.v119 = (l.v69.wrapping_add(l.data10));
            return Some(if (l.v118 < 16_i64) { 74 } else { 85 });
        }
        74 => {
            l.v144 = 0_i64;
            l.v72 = l.v116;
            l.v83 = l.v119;
            l.v66 = l.v143;
            l.v47 = l.v142;
            return Some(if (l.v116 == l.v69) { 75 } else { 77 });
        }
        75 => {
            return Some(102);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v145 = l.v144;
            l.v146 = (0_i64 as i8);
            l.v65 = l.v143;
            l.v34 = l.v145;
            l.v46 = l.v142;
            return Some(78);
        }
        78 => {
            return Some(if ((l.v146 as i64) != 62_i64) { 79 } else { 83 });
        }
        79 => {
            l.v147 = (l.v145.wrapping_add(1_i64));
            l.v144 = l.v147;
            l.v72 = l.v69;
            l.v83 = l.v119;
            l.v66 = l.v143;
            l.v47 = l.v142;
            return Some(if (l.v118 == l.v147) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part2(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(103);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v145 = l.v144;
            l.v146 = (0_i64 as i8);
            l.v65 = l.v143;
            l.v34 = l.v145;
            l.v46 = l.v142;
            return Some(78);
        }
        83 => {
            return Some(219);
        }
        84 => {
            return Some(101);
        }
        85 => {
            l.v148 = 0_i64;
            return Some(if (l.v148 != 0_i64) { 86 } else { 98 });
        }
        86 => {
            l.v149 = 0_i64;
            l.v65 = l.v143;
            l.v34 = l.v149;
            l.v46 = l.v142;
            return Some(87);
        }
        87 => {
            return Some(if (0_i64 != 62_i64) { 88 } else { 96 });
        }
        88 => {
            l.v150 = (l.v149.wrapping_add(1_i64));
            l.v151 = l.v150;
            return Some(if (l.v148 == l.v150) { 89 } else { 95 });
        }
        89 => {
            l.v152 = (l.v118.wrapping_sub(16_i64));
            l.v85 = l.v148;
            l.v33 = l.v152;
            l.v64 = l.v143;
            l.v87 = l.v148;
            l.v40 = l.v142;
            return Some(if (l.v148 > l.v152) { 90 } else { 92 });
        }
        90 => {
            return Some(241);
        }
        91 => {
            return Some(94);
        }
        92 => {
            return Some(233);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v149 = l.v151;
            l.v65 = l.v143;
            l.v34 = l.v149;
            l.v46 = l.v142;
            return Some(87);
        }
        96 => {
            return Some(219);
        }
        97 => {
            return Some(100);
        }
        98 => {
            l.v85 = 0_i64;
            l.v33 = (l.v118.wrapping_sub(16_i64));
            return Some(233);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(71);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v153 = (l.v116.wrapping_sub(1_i64));
            l.v73 = l.v72;
            l.v84 = l.v83;
            l.v67 = l.v66;
            l.v48 = l.v47;
            l.v32 = l.v153;
            l.v59 = l.v66;
            l.v41 = l.v47;
            l.v29 = l.v153;
            return Some(if (l.v153 < 2_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(204);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(477);
        }
        107 => {
            return Some(7);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v82 = l.v81;
            l.v120 = (l.v24.wrapping_add(1_i64));
            // *v6 = v120;
            l.v154 = l.v120;
            l.v155 = l.v120;
            return Some(if (l.v120 < l.v13) { 110 } else { 126 });
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(if true { 112 } else { 125 });
        }
        112 => {
            l.v156 = l.v154;
            // unsigned char v157 = *(char *)(v156 + v115);
            return Some(if (0_i64 < 63_i64) { 113 } else { 117 });
        }
        113 => {
            l.v2 = 4611826760210724352_i64;
            l.v155 = l.v156;
            return Some(if (0_i64 != 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(125);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v158 = (l.v156.wrapping_add(1_i64));
            // *v6 = v158;
            l.v154 = l.v158;
            return Some(if (l.v13 == l.v158) { 118 } else { 124 });
        }
        118 => {
            l.v74 = l.v13;
            l.v106 = l.v104;
            l.v71 = l.v13;
            l.v60 = l.v115;
            l.v42 = l.v120;
            l.v14 = l.v13;
            return Some(if (l.v13 > l.v24) { 119 } else { 121 });
        }
        119 => {
            return Some(594);
        }
        _ => None,
    }
}

// split-helper 4/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part3(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            return Some(254);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(111);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v74 = l.v155;
            l.v106 = l.v104;
            l.v71 = l.v155;
            l.v60 = l.v115;
            l.v42 = l.v120;
            l.v14 = l.v13;
            return Some(if (l.v24 >= l.v155) { 127 } else { 129 });
        }
        127 => {
            return Some(254);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(594);
        }
        130 => {
            return Some(4);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v159 = l.v16;
            // function_1726a0(v62, v159, v24, v159, (char (**)[26])&g83, v44);
            l.v160 = l.v108;
            l.v161 = l.v62;
            l.v162 = l.v54;
            l.v163 = l.v44;
            l.v164 = l.v159;
            l.v165 = l.v24;
            l.v166 = 0_i64;
            return Some(139);
        }
        134 => {
            return Some(135);
        }
        135 => {
            // *(int64_t *)(v1 + 16) = v8;
            // *a1 = (int64_t)v3;
            // *(int64_t *)(v1 + 8) = 8;
            l._ret = 8_i64;
            return None;
        }
        136 => {
            return Some(137);
        }
        137 => {
            // function_1726a0(data10, v116, 4, v61, (char (**)[26])&g116, v43);
            l.v108 = l.v107;
            l.v62 = l.v61;
            l.v54 = l.v116;
            l.v44 = l.v43;
            l.v16 = l.v15;
            return Some(133);
        }
        138 => {
            return Some(139);
        }
        139 => {
            // function_1726a0(v161, v164, v165, v162, (char (**)[26])v166, v163);
            l.v167 = l.v160;
            l.v168 = l.v164;
            l.v169 = l.v165;
            return Some(140);
        }
        140 => {
            // *v6 = v167 + 1 + v169;
            l.v170 = l.v168;
            l.v171 = l.n;
            return Some(141);
        }
        141 => {
            // *(int64_t *)(v1 + 16) = v102;
            // __asm_movups(*(int128_t *)&v2, __asm_movups_97(0));
            l.result = l.v102;
            return Some(if (l.v171 != 0_i64) { 142 } else { 143 });
        }
        142 => {
            // free((int64_t *)v170);
            l.result = 0_i64;
            return Some(143);
        }
        143 => {
            l._ret = l.result;
            return None;
        }
        144 => {
            return Some(145);
        }
        145 => {
            panic!("capacity overflow");
            l.v160 = l.v109;
            l.v161 = l.v58;
            l.v162 = l.v53;
            l.v163 = l.v39;
            l.v164 = l.v18;
            l.v165 = l.v25;
            l.v166 = 0_i64;
            return Some(139);
        }
        146 => {
            return Some(147);
        }
        147 => {
            panic!("allocation failed");
            l.v172 = l.v63;
            l.v173 = l.v56;
            l.v174 = l.v45;
            l.v175 = l.v17;
            l.v176 = l.v30;
            return Some(272);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v2 = 0_i64;
            l.v636 = (0_i64 as i32);
            l.v81 = 3_i64;
            return Some(if ((l.v636 as i64) == 0_i64) { 150 } else { 160 });
        }
        150 => {
            l.v446 = l.v102;
            l.v447 = 3_i64;
            return Some(if (0_i64 == 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(823);
        }
        152 => {
            return Some(159);
        }
        153 => {
            return Some(if (l.v102 == (l.v3 as i64)) { 154 } else { 156 });
        }
        154 => {
            l.v2 = l.v122;
            // function_1df1c0((int64_t *)&v3);
            return Some(829);
        }
        155 => {
            return Some(158);
        }
        156 => {
            return Some(829);
        }
        157 => {
            return Some(158);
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

// split-helper 5/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part4(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(162);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(if (0_i64 == 0_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(70);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v336 = l.data10;
            return Some(if (0_i64 == 60_i64) { 166 } else { 173 });
        }
        166 => {
            l.v286 = (0_i64 as i8);
            return Some(if (0_i64 < 91_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(109);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(if ((l.v286 as i64) == 33_i64) { 170 } else { 172 });
        }
        170 => {
            l.v465 = (l.data10.wrapping_add(8_i64));
            l.v452 = 0_i64;
            l.v450 = l.v36;
            return Some(831);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(175);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v637 = (l.v24.wrapping_add(1_i64));
            l.v638 = 0_i64;
            l.v639 = l.v637;
            l.v640 = l.v638;
            return Some(176);
        }
        176 => {
            return Some(if (l.v638 != l.v639) { 177 } else { 181 });
        }
        177 => {
            l.v641 = (l.v639.wrapping_add(1_i64));
            l.v640 = l.v639;
            return Some(if (0_i64 == 60_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(181);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v639 = l.v641;
            l.v640 = l.v638;
            return Some(176);
        }
        181 => {
            l.v642 = l.v640;
            // *v6 = v642;
            l.v160 = l.v104;
            l.v161 = l.v115;
            l.v162 = l.v642;
            l.v163 = l.v36;
            l.v164 = l.v13;
            l.v165 = l.v24;
            l.v166 = 0_i64;
            return Some(if ((l.v642.wrapping_sub(1_i64)) >= l.v13) { 182 } else { 184 });
        }
        182 => {
            return Some(139);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v160 = l.v104;
            l.v161 = l.v115;
            l.v162 = l.v642;
            l.v163 = l.v36;
            l.v164 = l.v13;
            l.v165 = l.v24;
            l.v166 = 0_i64;
            return Some(if (l.v642 < l.v24) { 185 } else { 187 });
        }
        185 => {
            return Some(139);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(if (l.v24 != 0_i64) { 188 } else { 192 });
        }
        188 => {
            l.v160 = l.v104;
            l.v161 = l.v115;
            l.v162 = l.v642;
            l.v163 = l.v36;
            l.v164 = l.v13;
            l.v165 = l.v24;
            l.v166 = 0_i64;
            return Some(if (0_i64 < -64_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(139);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(if (l.v642 != l.v13) { 193 } else { 197 });
        }
        193 => {
            l.v160 = l.v104;
            l.v161 = l.v115;
            l.v162 = l.v642;
            l.v163 = l.v36;
            l.v164 = l.v13;
            l.v165 = l.v24;
            l.v166 = 0_i64;
            return Some(if (0_i64 < -64_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(139);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v2 = l.v121;
            // function_117e4f0((int64_t *)&v90, data10, v642 - v24, a2);
            return Some(if (l.v102 == (l.v3 as i64)) { 198 } else { 199 });
        }
        198 => {
            l.v2 = l.v122;
            // function_1df1c0((int64_t *)&v3);
            return Some(199);
        }
        199 => {
            l.v643 = 0_i64;
            // *(int64_t *)(v643 + 8) = -0x8000000000000000;
            l.v644 = (0_i64 as i128);
            // *(int128_t *)(v643 + 16) = (int128_t)__asm_movdqu_95(v644);
            // *(int64_t *)(v643 + 32) = v89;
            l.v645 = (l.v102.wrapping_add(1_i64));
            l.v101 = l.v645;
            l.v126 = ((l.v644 as i64) as i128);
            l.v79 = 0_i64;
            l.v55 = l.v642;
            l.v23 = l.v642;
            l.v31 = l.v642;
            l.v8 = l.v645;
            return Some(if (l.v642 >= l.v13) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part5(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(135);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(15);
        }
        203 => {
            return Some(204);
        }
        204 => {
            // function_1726a0(data10, v116, 2, v29, (char (**)[26])&g115, v41);
            l.v106 = l.v117;
            l.v71 = l.v29;
            l.v60 = l.v59;
            l.v42 = l.v41;
            l.v14 = l.v116;
            return Some(254);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v646 = (0_i64.wrapping_sub(1_i64));
            l.v73 = l.v426;
            l.v84 = l.v424;
            l.v67 = l.v422;
            l.v48 = l.v421;
            l.v32 = l.v646;
            l.v59 = l.v422;
            l.v41 = l.v421;
            l.v29 = l.v646;
            return Some(if (l.v646 >= 2_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(477);
        }
        208 => {
            return Some(211);
        }
        209 => {
            return Some(204);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            panic!("allocation failed");
            l.v584 = l.v207;
            l.v585 = l.v208;
            l.v586 = l.v209;
            l.v587 = l.v210;
            l.v588 = l.v212;
            return Some(274);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v420 = (0_i64 as u64);
            l.v99 = l.v249;
            l.v88 = l.v250;
            l.v105 = l.v251;
            l.v94 = l.v252;
            l.v91 = l.v253;
            l.v124 = ((l.v254 as i64) as i128);
            l.v77 = l.v255;
            l.v51 = l.v256;
            l.v37 = l.v257;
            l.v11 = (l.v420 as i64);
            l.v21 = l.v258;
            l.v27 = l.a2;
            l.v8 = l.v249;
            return Some(if (l.v258 >= (l.v420 as i64)) { 215 } else { 217 });
        }
        215 => {
            return Some(135);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(6);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v421 = l.v46;
            l.v422 = l.v65;
            l.v423 = ((l.v34.wrapping_add(l.v69)) as u64);
            l.v424 = ((l.v423 as i64).wrapping_add(1_i64));
            return Some(if ((l.v423 as i64) >= l.v116) { 220 } else { 224 });
        }
        220 => {
            l.v72 = l.v424;
            l.v83 = l.v424;
            l.v66 = l.v422;
            l.v47 = l.v421;
            return Some(if (l.v424 > l.v116) { 221 } else { 223 });
        }
        221 => {
            return Some(103);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(231);
        }
        224 => {
            l.v425 = (0_i64 as i8);
            l.v426 = l.v69;
            return Some(if (l.v424 > l.v116) { 225 } else { 227 });
        }
        225 => {
            return Some(206);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v426 = l.v424;
            return Some(if ((l.v425 as i64) == 62_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(206);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            l.v68 = l.v424;
            l.v57 = l.v422;
            l.v38 = l.v421;
            return Some(73);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v427 = (l.v33 as u64);
            l.v428 = (l.v69.wrapping_add(l.v117));
            l.v429 = l.v85;
            l.v430 = 0_i64;
            l.v431 = 0_i64;
            l.v432 = 0_i64;
            l.v64 = l.v432;
            l.v87 = l.v429;
            l.v40 = l.v428;
            return Some(234);
        }
        234 => {
            return Some(if (l.v432 == -9187201950435737472_i64) { 235 } else { 239 });
        }
        235 => {
            l.v433 = (l.v429.wrapping_add(16_i64));
            l.v434 = l.v433;
            l.v64 = l.v432;
            l.v87 = l.v433;
            l.v40 = l.v428;
            return Some(if (l.v433 > (l.v427 as i64)) { 236 } else { 238 });
        }
        236 => {
            return Some(239);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v429 = l.v434;
            l.v430 = 0_i64;
            l.v431 = 0_i64;
            l.v432 = 0_i64;
            l.v64 = l.v432;
            l.v87 = l.v429;
            l.v40 = l.v428;
            return Some(234);
        }
        239 => {
            return Some(241);
        }
        _ => None,
    }
}

// split-helper 7/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part6(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v435 = l.v40;
            l.v436 = l.v87;
            l.v437 = l.v64;
            l.v72 = l.v69;
            l.v83 = l.v119;
            l.v66 = l.v437;
            l.v47 = l.v435;
            return Some(if (l.v118 == l.v436) { 242 } else { 244 });
        }
        242 => {
            return Some(103);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v438 = (l.v436.wrapping_add(l.v119));
            l.v439 = (l.v118.wrapping_sub(l.v436));
            l.v2 = l.v439;
            l.v440 = 0_i64;
            return Some(245);
        }
        245 => {
            return Some(if (0_i64 != 62_i64) { 246 } else { 250 });
        }
        246 => {
            l.v441 = (l.v440.wrapping_add(1_i64));
            l.v442 = l.v441;
            l.v72 = l.v69;
            l.v83 = l.v438;
            l.v66 = l.v437;
            l.v47 = l.v435;
            return Some(if (l.v439 == l.v441) { 247 } else { 249 });
        }
        247 => {
            return Some(103);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v440 = l.v442;
            return Some(245);
        }
        250 => {
            l.v65 = l.v437;
            l.v34 = (l.v440.wrapping_add(l.v436));
            l.v46 = l.v435;
            return Some(219);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v100 = l.v97;
            l.v125 = ((l.v127 as i64) as i128);
            l.v78 = l.v75;
            l.v52 = l.v49;
            l.v12 = l.v9;
            l.v22 = l.v19;
            l.v28 = l.a2;
            return Some(12);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v443 = l.v42;
            // function_1726a0(v60, v14, v443, v71, (char (**)[26])&g113, v443);
            l.v107 = l.v106;
            l.v61 = l.v60;
            l.v43 = l.v443;
            l.v15 = l.v14;
            return Some(137);
        }
        255 => {
            return Some(256);
        }
        256 => {
            panic!("allocation failed");
            l.v63 = l.v296;
            l.v56 = l.v297;
            l.v45 = l.v298;
            l.v17 = l.v299;
            l.v30 = l.v300;
            return Some(147);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v179 = l.v177;
            l.v180 = 0_i64;
            l.v181 = l.v180;
            l.v182 = l.v172;
            l.v183 = l.v173;
            l.v184 = l.v178;
            l.v185 = l.v179;
            l.v186 = l.v176;
            return Some(276);
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v2 = l.data6;
            l.v342 = l.v367;
            l.v343 = (l.v96 as i64);
            l.v344 = l.v368;
            l.v345 = l.v369;
            return Some(744);
        }
        261 => {
            return Some(262);
        }
        262 => {
            // *v6 = 1 + v372;
            l.v367 = l.v355;
            l.v368 = l.v353;
            l.v369 = 0_i64;
            return Some(260);
        }
        263 => {
            return Some(264);
        }
        264 => {
            // function_1726a0(v115, v13, v372, v385, (char (**)[26])&g109, v353);
            l.v207 = l.v115;
            l.v208 = l.v359;
            l.v209 = l.v353;
            l.v210 = l.v13;
            l.v211 = l.v358;
            l.v212 = l.v352;
            return Some(212);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v621 = l.v13;
            l.v620 = 0_i64;
            l.v618 = 1_i64;
            l.v616 = 0_i64;
            l.v625 = l.v563;
            l.v609 = l.v13;
            l.v611 = 0_i64;
            l.v612 = 1_i64;
            l.v613 = 0_i64;
            l.v614 = l.v563;
            l.v606 = l.v13;
            l.v608 = l.v503;
            return Some(if (l.v355 == 0_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(421);
        }
        268 => {
            return Some(271);
        }
        269 => {
            return Some(425);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v177 = l.v175;
            l.v178 = l.v174;
            // function_1726a0(v172, v177, v178, v177, (char (**)[26])&g83, v178);
            return Some(258);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v635 = l.v586;
            // function_1726a0(v584, v587, v583, v635, (char (**)[26])&g110, v635);
            l.v296 = l.v584;
            l.v297 = l.v585;
            l.v298 = l.v635;
            l.v299 = l.v587;
            l.v300 = l.v588;
            return Some(256);
        }
        275 => {
            return Some(276);
        }
        276 => {
            // function_1726a0(v182, v185, v181, v186, (char (**)[26])&g111, v184);
            l.v187 = l.v182;
            l.v188 = l.v183;
            l.v189 = l.v184;
            l.v190 = l.v185;
            return Some(475);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v500 = ((l.size2.wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v500 as i64) < 5_i64) { 279 } else { 281 });
        }
        279 => {
            l.v501 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        _ => None,
    }
}

// split-helper 8/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part7(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(811);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v502 = l.v383;
            l.v503 = l.v382;
            l.v109 = l.v355;
            l.v70 = l.v502;
            l.v80 = l.v372;
            l.v58 = l.v115;
            l.v53 = l.v359;
            l.v86 = l.v354;
            l.v39 = l.v353;
            l.v18 = l.v13;
            l.v25 = l.v357;
            return Some(if (l.v503 < 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(145);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(if (l.v503 != 0_i64) { 287 } else { 315 });
        }
        287 => {
            l.v2 = l.v503;
            l.v493 = 0_i64;
            l.v296 = l.v115;
            l.v297 = l.v359;
            l.v298 = l.v353;
            l.v299 = l.v13;
            l.v300 = l.v503;
            return Some(if (l.v493 == 0_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(256);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v504 = l.v384;
            l.v509 = (0_i64 as i128);
            l.v510 = (0_i64 as i128);
            l.v511 = (0_i64 as i128);
            l.v513 = (0_i64 as i128);
            l.v514 = (0_i64 as i128);
            l.v515 = (0_i64 as i128);
            l.v505 = 0_i64;
            return Some(if (l.v503 < 8_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(318);
        }
        292 => {
            return Some(314);
        }
        293 => {
            l.v2 = l.v346;
            l.v505 = 0_i64;
            return Some(if ((l.v360.wrapping_sub(l.v493)) < -31_i64) { 294 } else { 311 });
        }
        294 => {
            l.v512 = (l.v504.wrapping_add(l.v359));
            l.v506 = 0_i64;
            return Some(if (l.v503 >= 32_i64) { 295 } else { 308 });
        }
        295 => {
            l.v516 = (l.v358.wrapping_add(l.v353));
            l.v517 = (l.v516.wrapping_add(l.v346));
            l.v2 = 0_i64;
            l.v518 = (0_i64 as i128);
            l.v519 = (0_i64 as i128);
            l.v520 = (0_i64 as i128);
            l.v521 = (0_i64 as i128);
            l.v522 = (0_i64 as i128);
            l.v523 = (0_i64 as i128);
            l.v524 = (0_i64 as i128);
            l.v525 = (0_i64 as i128);
            // *(int128_t *)(v2 + v493) = (int128_t)__asm_movdqu_95(v524);
            // *(int128_t *)(v493 + 16 + v2) = (int128_t)__asm_movdqu_95(v525);
            l.v526 = (l.v2.wrapping_add(32_i64));
            l.v2 = l.v526;
            return Some(296);
        }
        296 => {
            return Some(if (0_i64 != l.v526) { 297 } else { 298 });
        }
        297 => {
            l.v518 = (0_i64 as i128);
            l.v519 = (0_i64 as i128);
            l.v520 = (0_i64 as i128);
            l.v521 = (0_i64 as i128);
            l.v522 = (0_i64 as i128);
            l.v523 = (0_i64 as i128);
            l.v524 = (0_i64 as i128);
            l.v525 = (0_i64 as i128);
            // *(int128_t *)(v2 + v493) = (int128_t)__asm_movdqu_95(v524);
            // *(int128_t *)(v493 + 16 + v2) = (int128_t)__asm_movdqu_95(v525);
            l.v526 = (l.v2.wrapping_add(32_i64));
            l.v2 = l.v526;
            return Some(296);
        }
        298 => {
            l.v527 = 0_i64;
            l.v507 = l.v359;
            l.v508 = l.v517;
            return Some(if (l.v503 == l.v527) { 299 } else { 301 });
        }
        299 => {
            return Some(328);
        }
        300 => {
            return Some(307);
        }
        301 => {
            l.v505 = l.v527;
            l.v506 = l.v527;
            return Some(if (0_i64 == 0_i64) { 302 } else { 304 });
        }
        302 => {
            return Some(318);
        }
        303 => {
            return Some(306);
        }
        304 => {
            return Some(412);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(310);
        }
        308 => {
            return Some(412);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(313);
        }
        311 => {
            return Some(318);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(317);
        }
        315 => {
            l.v528 = (l.v372.wrapping_add(1_i64));
            // *v6 = v528;
            l.v494 = l.v355;
            l.v495 = l.v354;
            l.v496 = l.v528;
            l.v498 = l.v503;
            return Some(323);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            // unsigned char v529 = *(char *)(v505 + v357);
            // unsigned char v530 = 32 * (char)((char)((int64_t)v529 + 0xffffffbf) < 26) | v529;
            // *(char *)(v505 + v493) = v530;
            l.v531 = (l.v505.wrapping_add(1_i64));
            l.v532 = l.v531;
            return Some(319);
        }
        319 => {
            return Some(if ((l.v504.wrapping_add(l.v359)) != l.v531) { 320 } else { 321 });
        }
        _ => None,
    }
}

// split-helper 9/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part8(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            // v529 = *(char *)(v532 + v357);
            // v530 = 32 * (char)((char)((int64_t)v529 + 0xffffffbf) < 26) | v529;
            // *(char *)(v532 + v493) = v530;
            l.v531 = (l.v532.wrapping_add(1_i64));
            l.v532 = l.v531;
            return Some(319);
        }
        321 => {
            l.v507 = l.v533;
            l.v508 = 0_i64;
            return Some(328);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v348 = l.v494;
            l.v349 = l.v495;
            l.v350 = l.v496;
            l.v351 = l.v498;
            l.v367 = l.v494;
            l.v368 = l.v496;
            l.v369 = 0_i64;
            return Some(if (l.v496 >= l.v13) { 324 } else { 326 });
        }
        324 => {
            return Some(260);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(690);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(if (l.v504 >= l.v13) { 329 } else { 331 });
        }
        329 => {
            return Some(266);
        }
        330 => {
            return Some(411);
        }
        331 => {
            l.v552 = l.v507;
            l.v2 = l.v504;
            l.v553 = (l.v504.wrapping_add(l.v115));
            l.v554 = (0_i64 as i8);
            l.v555 = ((l.v554 as i64) as i8);
            l.v556 = l.v504;
            l.v557 = l.v504;
            l.v558 = 0_i64;
            l.v559 = ((l.v554 as i64) as i8);
            l.v560 = l.v508;
            return Some(if ((l.v554 as i64) < 33_i64) { 332 } else { 342 });
        }
        332 => {
            l.v561 = 0_i64;
            return Some(333);
        }
        333 => {
            return Some(if (0_i64 != 0_i64) { 334 } else { 341 });
        }
        334 => {
            l.v562 = (l.v556.wrapping_add(1_i64));
            l.v2 = l.v562;
            // *v6 = v562;
            l.v563 = 4294981120_i64;
            return Some(if (l.v13 == l.v562) { 335 } else { 337 });
        }
        335 => {
            return Some(266);
        }
        336 => {
            return Some(337);
        }
        337 => {
            // v561++;
            l.v564 = (0_i64 as i8);
            l.v555 = ((l.v564 as i64) as i8);
            l.v556 = l.v2;
            l.v557 = l.v2;
            l.v558 = l.v561;
            l.v559 = ((l.v564 as i64) as i8);
            l.v560 = 4294981120_i64;
            return Some(if ((l.v564 as i64) >= 33_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(341);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(333);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v565 = ((l.v559 as i64) as i8);
            l.v566 = l.v557;
            l.v567 = (((l.v565 as i64).wrapping_add(64_i64)) as i8);
            l.v568 = (0_i64 != 0_i64);
            l.v172 = l.v115;
            l.v173 = l.v552;
            l.v174 = l.v566;
            l.v175 = l.v13;
            l.v176 = l.v503;
            return Some(if (0_i64 != 0_i64) { 343 } else { 345 });
        }
        343 => {
            return Some(272);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v551 = 0_i64;
            l.v549 = 1_i64;
            l.v550 = 0_i64;
            l.v548 = 0_i64;
            l.v539 = l.v566;
            l.v535 = l.v503;
            return Some(if ((l.v565 as i64) != 61_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(448);
        }
        347 => {
            return Some(410);
        }
        348 => {
            l.v569 = l.v558;
            l.v570 = (l.v566.wrapping_add(1_i64));
            l.v571 = l.v570;
            l.v572 = l.v569;
            return Some(if (l.v570 >= l.v13) { 349 } else { 351 });
        }
        349 => {
            // *v6 = v570;
            l.v541 = l.v570;
            l.v544 = l.v569;
            l.v547 = 0_i64;
            l.v538 = l.v570;
            return Some(454);
        }
        350 => {
            return Some(409);
        }
        351 => {
            l.v573 = l.v572;
            l.v574 = l.v571;
            // unsigned char v575 = *(char *)(v574 + v115);
            return Some(352);
        }
        352 => {
            return Some(if (0_i64 < 33_i64) { 353 } else { 360 });
        }
        353 => {
            return Some(if (0_i64 == 0_i64) { 354 } else { 356 });
        }
        354 => {
            return Some(360);
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v576 = (l.v574.wrapping_add(1_i64));
            l.v577 = (l.v573.wrapping_add(1_i64));
            l.v571 = l.v576;
            l.v572 = l.v577;
            return Some(if (l.v13 == l.v576) { 357 } else { 359 });
        }
        357 => {
            // *v6 = v13;
            l.v542 = l.v577;
            l.v545 = 0_i64;
            l.v536 = l.v13;
            return Some(473);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v573 = l.v572;
            l.v574 = l.v571;
            // v575 = *(char *)(v574 + v115);
            return Some(352);
        }
        _ => None,
    }
}

// split-helper 10/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part9(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            // *v6 = v574;
            return Some(if (0_i64 == 0_i64) { 361 } else { 383 });
        }
        361 => {
            l.v578 = l.v574;
            l.v541 = l.v574;
            l.v544 = l.v573;
            l.v547 = 0_i64;
            l.v538 = l.v574;
            return Some(if (l.v13 > l.v574) { 362 } else { 381 });
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(if true { 364 } else { 377 });
        }
        364 => {
            l.v579 = l.v578;
            // unsigned char v581 = *(char *)(v579 + v115);
            return Some(if (0_i64 < 63_i64) { 365 } else { 369 });
        }
        365 => {
            l.v580 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 366 } else { 368 });
        }
        366 => {
            return Some(377);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(369);
        }
        369 => {
            l.v582 = (l.v579.wrapping_add(1_i64));
            // *v6 = v582;
            l.v578 = l.v582;
            return Some(if (l.v13 == l.v582) { 370 } else { 376 });
        }
        370 => {
            l.v537 = l.v13;
            l.v546 = (l.v13.wrapping_sub(l.v574));
            l.v543 = l.a2;
            l.v540 = l.v574;
            l.v583 = l.v574;
            l.v584 = l.v115;
            l.v585 = l.v493;
            l.v586 = l.v13;
            l.v587 = l.v13;
            l.v588 = l.v503;
            return Some(if (l.v13 >= l.v574) { 371 } else { 373 });
        }
        371 => {
            return Some(459);
        }
        372 => {
            return Some(375);
        }
        373 => {
            return Some(274);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(363);
        }
        377 => {
            l.v541 = l.v574;
            l.v544 = l.v580;
            l.v547 = (l.v579.wrapping_sub(l.v574));
            l.v538 = l.v579;
            l.v583 = l.v574;
            l.v584 = l.v115;
            l.v585 = l.v493;
            l.v586 = l.v579;
            l.v587 = l.v13;
            l.v588 = l.v503;
            return Some(if (l.v579 < l.v574) { 378 } else { 380 });
        }
        378 => {
            return Some(274);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(454);
        }
        382 => {
            return Some(408);
        }
        383 => {
            l.v589 = (l.v574.wrapping_add(1_i64));
            l.v590 = l.v589;
            return Some(if (l.v589 < l.v13) { 384 } else { 391 });
        }
        384 => {
            l.v591 = (l.v347.wrapping_sub(l.v504));
            l.v592 = (l.v553.wrapping_add(2_i64));
            l.v2 = l.v592;
            l.v593 = l.v589;
            l.v594 = l.v573;
            l.v590 = l.v593;
            return Some(385);
        }
        385 => {
            return Some(if (0_i64 != 0_i64) { 386 } else { 390 });
        }
        386 => {
            // v594++;
            return Some(if (l.v591 == l.v594) { 387 } else { 389 });
        }
        387 => {
            return Some(390);
        }
        388 => {
            return Some(389);
        }
        389 => {
            // v593++;
            l.v590 = l.v593;
            return Some(385);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v595 = l.v590;
            // *v6 = v595;
            l.v181 = l.v589;
            l.v182 = l.v115;
            l.v183 = l.v493;
            l.v184 = l.v570;
            l.v185 = l.v13;
            l.v186 = l.v595;
            return Some(if (l.v595 < 0_i64) { 392 } else { 394 });
        }
        392 => {
            return Some(276);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(if (l.v589 != l.v13) { 395 } else { 406 });
        }
        395 => {
            return Some(if (l.v589 != 0_i64) { 396 } else { 400 });
        }
        396 => {
            l.v181 = l.v589;
            l.v182 = l.v115;
            l.v183 = l.v493;
            l.v184 = l.v570;
            l.v185 = l.v13;
            l.v186 = l.v595;
            return Some(if (0_i64 < -64_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(276);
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

// split-helper 11/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part10(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(if (l.v595 != l.v13) { 401 } else { 405 });
        }
        401 => {
            l.v181 = l.v589;
            l.v182 = l.v115;
            l.v183 = l.v493;
            l.v184 = l.v570;
            l.v185 = l.v13;
            l.v186 = l.v595;
            return Some(if (0_i64 < -64_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(276);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v596 = (l.v589.wrapping_add(l.v115));
            l.v2 = l.v121;
            // function_117e4f0((int64_t *)&v90, v596, v595 - v589, a2);
            l.v597 = (l.v595.wrapping_add(1_i64));
            // *v6 = v597;
            l.v551 = (l.v90 as i64);
            l.v550 = l.v89;
            l.v548 = l.v596;
            l.v539 = l.v597;
            l.v535 = l.v595;
            return Some(448);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v598 = (l.v506.wrapping_add(l.v493));
            l.v2 = 0_i64;
            l.v599 = (0_i64 as i128);
            l.v600 = (0_i64 as i128);
            l.v601 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v2 + v598), v601);
            l.v602 = (l.v2.wrapping_add(8_i64));
            l.v2 = l.v602;
            l.v603 = l.v602;
            return Some(413);
        }
        413 => {
            return Some(if (0_i64 != l.v602) { 414 } else { 415 });
        }
        414 => {
            l.v599 = (0_i64 as i128);
            l.v600 = (0_i64 as i128);
            l.v601 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v2 + v598), v601);
            l.v602 = (l.v2.wrapping_add(8_i64));
            l.v2 = l.v602;
            l.v603 = l.v602;
            return Some(413);
        }
        415 => {
            l.v604 = 0_i64;
            l.v505 = l.v604;
            l.v507 = l.v359;
            l.v508 = l.v598;
            return Some(if (l.v503 == l.v604) { 416 } else { 418 });
        }
        416 => {
            return Some(328);
        }
        417 => {
            return Some(420);
        }
        418 => {
            return Some(318);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(421);
        }
        421 => {
            l.v605 = l.v606;
            l.v607 = l.v608;
            return Some(if (l.v355 == (l.v96 as i64)) { 422 } else { 423 });
        }
        422 => {
            l.v2 = l.v111;
            // function_178a98d((int64_t *)&v96);
            l.v605 = l.v609;
            l.v607 = l.v493;
            return Some(423);
        }
        423 => {
            l.v610 = 0_i64;
            // *(int64_t *)v610 = v503;
            // *(int64_t *)(v610 + 8) = v493;
            // *(int64_t *)(v610 + 16) = v503;
            // *(int64_t *)(v610 + 24) = v611;
            // *(int64_t *)(v610 + 32) = v612;
            // *(int64_t *)(v610 + 40) = v613;
            l.v494 = (l.v355.wrapping_add(1_i64));
            l.v495 = l.v614;
            l.v496 = l.v605;
            l.v498 = l.v607;
            return Some(323);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v615 = l.v616;
            l.v617 = l.v618;
            l.v619 = l.v620;
            l.v497 = l.v621;
            l.v499 = 0_i64;
            l.data9 = l.v493;
            l.n3 = (l.v503 as i32);
            l.v622 = 0_i64;
            l.v623 = (l.v622 | 8_i64);
            l.v624 = l.v625;
            l.v626 = l.v497;
            return Some(if (0_i64 == l.v503) { 426 } else { 434 });
        }
        426 => {
            l.data8 = 0_i64;
            l.v2 = l.data8;
            l.v624 = l.v493;
            l.v626 = l.v497;
            return Some(if (0_i64 == 0_i64) { 427 } else { 433 });
        }
        427 => {
            return Some(if (l.v619 == 0_i64) { 428 } else { 430 });
        }
        428 => {
            return Some(917);
        }
        429 => {
            return Some(432);
        }
        430 => {
            // free((int64_t *)v617);
            return Some(917);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v627 = (l.v622.wrapping_add(48_i64));
            l.v628 = l.v624;
            l.v629 = l.v626;
            l.v609 = l.v497;
            l.v611 = l.v619;
            l.v612 = l.v617;
            l.v613 = l.v615;
            l.v614 = l.v624;
            l.v606 = l.v626;
            l.v608 = l.v499;
            return Some(435);
        }
        435 => {
            return Some(if (l.v499 != l.v627) { 436 } else { 446 });
        }
        436 => {
            l.v622 = l.v627;
            l.v623 = (l.v622 | 8_i64);
            l.v624 = l.v628;
            l.v626 = l.v629;
            return Some(if (0_i64 == l.v503) { 437 } else { 445 });
        }
        437 => {
            l.data8 = 0_i64;
            l.v2 = l.data8;
            l.v624 = l.v493;
            l.v626 = l.v497;
            return Some(if (0_i64 == 0_i64) { 438 } else { 444 });
        }
        438 => {
            return Some(if (l.v619 == 0_i64) { 439 } else { 441 });
        }
        439 => {
            return Some(917);
        }
        _ => None,
    }
}

// split-helper 12/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part11(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(443);
        }
        441 => {
            // free((int64_t *)v617);
            return Some(917);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v627 = (l.v622.wrapping_add(48_i64));
            l.v628 = l.v624;
            l.v629 = l.v626;
            l.v609 = l.v497;
            l.v611 = l.v619;
            l.v612 = l.v617;
            l.v613 = l.v615;
            l.v614 = l.v624;
            l.v606 = l.v626;
            l.v608 = l.v499;
            return Some(435);
        }
        446 => {
            return Some(421);
        }
        447 => {
            return Some(448);
        }
        448 => {
            l.v621 = l.v539;
            l.v620 = l.v551;
            l.v618 = l.v549;
            l.v616 = l.v550;
            l.v625 = l.v548;
            l.v609 = l.v539;
            l.v611 = l.v551;
            l.v612 = l.v549;
            l.v613 = l.v550;
            l.v614 = l.v548;
            l.v606 = l.v539;
            l.v608 = l.v535;
            return Some(if (l.v355 != 0_i64) { 449 } else { 451 });
        }
        449 => {
            return Some(425);
        }
        450 => {
            return Some(453);
        }
        451 => {
            return Some(421);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return Some(454);
        }
        454 => {
            l.v537 = l.v538;
            l.v546 = l.v547;
            l.v543 = l.v544;
            l.v540 = l.v541;
            l.v583 = l.v541;
            l.v584 = l.v115;
            l.v585 = l.v493;
            l.v586 = l.v538;
            l.v587 = l.v13;
            l.v588 = l.v503;
            return Some(if (l.v538 > l.v13) { 455 } else { 457 });
        }
        455 => {
            return Some(274);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(459);
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v542 = l.v543;
            l.v545 = l.v546;
            l.v536 = l.v537;
            return Some(if (l.v540 != l.v13) { 460 } else { 471 });
        }
        460 => {
            return Some(if (l.v631 != 0_i64) { 461 } else { 465 });
        }
        461 => {
            l.v583 = l.v631;
            l.v584 = l.v115;
            l.v585 = l.v493;
            l.v586 = l.v630;
            l.v587 = l.v13;
            l.v588 = l.v503;
            return Some(if (0_i64 < -64_i64) { 462 } else { 464 });
        }
        462 => {
            return Some(274);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v542 = l.v632;
            l.v545 = l.v633;
            l.v536 = l.v13;
            return Some(if (l.v630 != l.v13) { 466 } else { 470 });
        }
        466 => {
            l.v542 = l.v632;
            l.v545 = l.v633;
            l.v536 = l.v630;
            l.v583 = l.v631;
            l.v584 = l.v115;
            l.v585 = l.v493;
            l.v586 = l.v630;
            l.v587 = l.v13;
            l.v588 = l.v503;
            return Some(if (0_i64 < -64_i64) { 467 } else { 469 });
        }
        467 => {
            return Some(274);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(473);
        }
        472 => {
            return Some(473);
        }
        473 => {
            l.v634 = (l.v13.wrapping_add(l.v115));
            l.v2 = l.v121;
            // function_117e4f0((int64_t *)&v90, v634, v545, v542);
            l.v551 = (l.v90 as i64);
            l.v550 = l.v89;
            l.v548 = l.v634;
            l.v539 = l.v536;
            l.v535 = l.v503;
            return Some(448);
        }
        474 => {
            return Some(475);
        }
        475 => {
            l.v191 = l.v188;
            panic!("allocation failed");
            l.result2 = 0_i64;
            l._ret = l.result2;
            return None;
        }
        476 => {
            return Some(477);
        }
        477 => {
            l.v192 = l.v32;
            l.v193 = l.v48;
            l.v194 = l.v67;
            l.v59 = l.v194;
            l.v41 = l.v193;
            l.v29 = l.v192;
            return Some(if (l.v192 > l.v116) { 478 } else { 480 });
        }
        478 => {
            return Some(204);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part12(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            l.size = l.v84;
            l.v195 = (l.data10.wrapping_add(2_i64));
            return Some(if (l.v116 != 2_i64) { 481 } else { 490 });
        }
        481 => {
            l.v59 = l.v194;
            l.v41 = l.v193;
            l.v29 = l.v192;
            return Some(if (0_i64 < -64_i64) { 482 } else { 484 });
        }
        482 => {
            return Some(204);
        }
        483 => {
            return Some(484);
        }
        484 => {
            return Some(if (l.v192 != l.v116) { 485 } else { 489 });
        }
        485 => {
            l.v59 = l.v194;
            l.v41 = l.v193;
            l.v29 = l.v192;
            return Some(if (0_i64 < -64_i64) { 486 } else { 488 });
        }
        486 => {
            return Some(204);
        }
        487 => {
            return Some(488);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v196 = (l.v192.wrapping_sub(2_i64));
            l.v2 = l.v195;
            l.v197 = 0_i64;
            l.v109 = l.v117;
            l.v70 = l.v73;
            l.v80 = l.size;
            l.v58 = l.v194;
            l.v53 = l.v116;
            l.v86 = l.v196;
            l.v39 = l.v193;
            l.v18 = l.v116;
            l.v25 = l.v24;
            return Some(if (l.size < 0_i64) { 491 } else { 493 });
        }
        491 => {
            return Some(145);
        }
        492 => {
            return Some(493);
        }
        493 => {
            l.v198 = ((l.v127 as i64) as i128);
            l.v199 = 1_i64;
            return Some(if (l.size == 0_i64) { 494 } else { 496 });
        }
        494 => {
            return Some(521);
        }
        495 => {
            return Some(520);
        }
        496 => {
            l.v2 = l.size;
            l.mem = vec![0u8; (l.size as usize).min(65536)];
            l.v207 = l.v197;
            l.v208 = l.v116;
            l.v209 = l.v193;
            l.v210 = l.v116;
            l.v211 = l.size;
            l.v212 = l.v192;
            return Some(if l.mem.is_empty() { 497 } else { 499 });
        }
        497 => {
            return Some(212);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v202 = (l.mem.len() as i64);
            l.v203 = (0_i64 as i128);
            l.v204 = (0_i64 as i128);
            l.v205 = (0_i64 as i128);
            l.v213 = (0_i64 as i128);
            l.v214 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            l.v206 = ((l.v127 as i64) as i128);
            l.v201 = 0_i64;
            return Some(if (l.size >= 0_i64) { 500 } else { 517 });
        }
        500 => {
            l.v200 = 0_i64;
            return Some(if (l.size >= 32_i64) { 501 } else { 514 });
        }
        501 => {
            l.v216 = 0_i64;
            l.v217 = 0_i64;
            l.v218 = (l.v217.wrapping_add(l.v197));
            l.v219 = (0_i64 as i128);
            l.v220 = (0_i64 as i128);
            l.v221 = (0_i64 as i128);
            l.v222 = (0_i64 as i128);
            l.v223 = (0_i64 as i128);
            l.v224 = (0_i64 as i128);
            l.v225 = (0_i64 as i128);
            l.v226 = (0_i64 as i128);
            l.v227 = 0_i64;
            l.v228 = (l.v217.wrapping_add(l.v202));
            // *(int128_t *)v228 = (int128_t)v227;
            // *(int128_t *)(v228 + 16) = (int128_t)__asm_movdqu_95(v226);
            // v217 += 32;
            return Some(502);
        }
        502 => {
            return Some(if (l.v216 != l.v217) { 503 } else { 504 });
        }
        503 => {
            l.v218 = (l.v217.wrapping_add(l.v197));
            l.v219 = (0_i64 as i128);
            l.v220 = (0_i64 as i128);
            l.v221 = (0_i64 as i128);
            l.v222 = (0_i64 as i128);
            l.v223 = (0_i64 as i128);
            l.v224 = (0_i64 as i128);
            l.v225 = (0_i64 as i128);
            l.v226 = (0_i64 as i128);
            l.v227 = 0_i64;
            l.v228 = (l.v217.wrapping_add(l.v202));
            // *(int128_t *)v228 = (int128_t)v227;
            // *(int128_t *)(v228 + 16) = (int128_t)__asm_movdqu_95(v226);
            // v217 += 32;
            return Some(502);
        }
        504 => {
            l.v198 = ((l.v219 as i64) as i128);
            l.v199 = l.v202;
            return Some(if (l.size == l.v216) { 505 } else { 507 });
        }
        505 => {
            return Some(521);
        }
        506 => {
            return Some(513);
        }
        507 => {
            l.v200 = l.v216;
            l.v206 = ((l.v219 as i64) as i128);
            l.v201 = l.v216;
            return Some(if (0_i64 == 0_i64) { 508 } else { 510 });
        }
        508 => {
            return Some(534);
        }
        509 => {
            return Some(512);
        }
        510 => {
            return Some(578);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(516);
        }
        514 => {
            return Some(578);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(519);
        }
        517 => {
            return Some(534);
        }
        518 => {
            return Some(519);
        }
        519 => {
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part13(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            l.data2 = l.v199;
            l.v229 = ((l.v198 as i64) as i128);
            return Some(if (l.data == 0_i64) { 522 } else { 528 });
        }
        522 => {
            l.v231 = l.n;
            l.v230 = l.v116;
            return Some(if (l.data == 0_i64) { 523 } else { 525 });
        }
        523 => {
            return Some(543);
        }
        524 => {
            return Some(527);
        }
        525 => {
            return Some(561);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(533);
        }
        528 => {
            l.v2 = l.data;
            l.v232 = (0_i64 as i32);
            l.v167 = l.v192;
            l.v168 = l.data2;
            l.v169 = l.v24;
            return Some(if ((l.v232 as i64) == 0_i64) { 529 } else { 531 });
        }
        529 => {
            return Some(140);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(561);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(534);
        }
        534 => {
            l.v233 = l.v201;
            l.v234 = ((l.v206 as i64) as i128);
            l.v235 = (l.v233 | 1_i64);
            l.v236 = l.v233;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.size.wrapping_rem(_d) } }) != 0_i64) { 535 } else { 536 });
        }
        535 => {
            // unsigned char v237 = *(char *)(v233 + v197);
            l.v238 = (0_i64.wrapping_add(4294967231_i64));
            // unsigned char v239 = 32 * (char)((char)v238 < 26) | v237;
            l.v2 = 0_i64;
            // *(char *)(v233 + v202) = v239;
            l.v236 = l.v235;
            return Some(536);
        }
        536 => {
            l.v240 = l.v236;
            l.v198 = ((l.v234 as i64) as i128);
            l.v199 = l.v202;
            return Some(if (l.size != l.v235) { 537 } else { 541 });
        }
        537 => {
            l.v241 = (l.v240.wrapping_add(l.v197));
            l.v242 = (0_i64 as i8);
            l.v243 = (l.v240.wrapping_add(l.v202));
            // *(char *)v243 = 32 * (char)(v242 < 91) | v242;
            // unsigned char v244 = *(char *)(v241 + 1);
            l.v2 = 0_i64;
            // *(char *)(v243 + 1) = 32 * (char)(v244 < 91) | v244;
            l.v245 = (l.v240.wrapping_add(2_i64));
            l.v240 = l.v245;
            l.v198 = ((l.v234 as i64) as i128);
            l.v199 = l.v202;
            return Some(538);
        }
        538 => {
            return Some(if (l.size != l.v245) { 539 } else { 540 });
        }
        539 => {
            l.v241 = (l.v240.wrapping_add(l.v197));
            l.v242 = (0_i64 as i8);
            l.v243 = (l.v240.wrapping_add(l.v202));
            // *(char *)v243 = 32 * (char)(v242 < 91) | v242;
            // v244 = *(char *)(v241 + 1);
            l.v2 = 0_i64;
            // *(char *)(v243 + 1) = 32 * (char)(v244 < 91) | v244;
            l.v245 = (l.v240.wrapping_add(2_i64));
            l.v240 = l.v245;
            l.v198 = ((l.v234 as i64) as i128);
            l.v199 = l.v202;
            return Some(538);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(521);
        }
        542 => {
            return Some(543);
        }
        543 => {
            l.v246 = l.v230;
            l.v247 = l.v231;
            l.v248 = (l.v24.wrapping_add((1_i64.wrapping_add(l.v192))));
            // *v6 = v248;
            l.v249 = l.v102;
            l.v250 = l.v89;
            l.v251 = l.v192;
            l.v252 = l.v95;
            l.v253 = l.v92;
            l.v254 = ((l.v229 as i64) as i128);
            l.v255 = l.v247;
            l.v256 = l.v246;
            l.v257 = l.v193;
            l.v258 = l.v248;
            return Some(if (l.size == 0_i64) { 544 } else { 546 });
        }
        544 => {
            return Some(214);
        }
        545 => {
            return Some(546);
        }
        546 => {
            return Some(if (l.size != 2_i64) { 547 } else { 549 });
        }
        547 => {
            return Some(587);
        }
        548 => {
            return Some(560);
        }
        549 => {
            return Some(if (0_i64 == 0_i64) { 550 } else { 557 });
        }
        550 => {
            l.v266 = ((l.v3 as i64) as i128);
            return Some(if (l.v102 == (l.v266 as i64)) { 551 } else { 552 });
        }
        551 => {
            l.v2 = l.v122;
            // function_1df1c0((int64_t *)&v3);
            return Some(552);
        }
        552 => {
            l.v267 = 0_i64;
            // *(int64_t *)(v267 + 8) = 2;
            // *(int64_t *)(v267 + 16) = data2;
            // *(int64_t *)(v267 + 24) = 2;
            // *(int64_t *)(v267 + 32) = 0;
            // *(int64_t *)(v267 + 40) = 8;
            l.v268 = (0_i64 as i128);
            l.v269 = 0_i64;
            // *(int128_t *)(v267 + 48) = (int128_t)v269;
            // *(int64_t *)(v267 + 64) = 8;
            // *(int64_t *)(v267 + 72) = 0;
            l.v270 = (l.v102.wrapping_add(1_i64));
            l.v271 = (0_i64 as u64);
            l.v264 = l.v192;
            l.v265 = ((l.v268 as i64) as i128);
            l.v263 = l.v247;
            l.v262 = l.v246;
            l.v261 = l.v193;
            l.v259 = (l.v271 as i64);
            l.v260 = l.v248;
            l.v8 = l.v270;
            return Some(if (l.v248 >= (l.v271 as i64)) { 553 } else { 555 });
        }
        553 => {
            return Some(135);
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(592);
        }
        556 => {
            return Some(559);
        }
        557 => {
            return Some(587);
        }
        558 => {
            return Some(559);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part14(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v272 = 0_i64;
            l.v231 = l.n;
            l.v230 = l.v116;
            return Some(if (l.v272 != 0_i64) { 562 } else { 576 });
        }
        562 => {
            l.v273 = 0_i64;
            l.data4 = l.data2;
            l.n2 = (l.size as i32);
            l.v274 = 0_i64;
            l.v275 = 0_i64;
            l.v276 = l.n;
            return Some(if (0_i64 == l.size) { 563 } else { 567 });
        }
        563 => {
            l.data3 = 0_i64;
            l.v2 = l.data3;
            l.v276 = l.size;
            l.v170 = l.data2;
            l.v171 = l.size;
            return Some(if (0_i64 == 0_i64) { 564 } else { 566 });
        }
        564 => {
            return Some(141);
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(567);
        }
        567 => {
            l.v277 = l.v276;
            // v274 += 24;
            l.v231 = l.v277;
            l.v230 = l.v273;
            return Some(568);
        }
        568 => {
            return Some(if (l.v273 != l.v274) { 569 } else { 575 });
        }
        569 => {
            l.v275 = 0_i64;
            l.v276 = l.v277;
            return Some(if (0_i64 == l.size) { 570 } else { 574 });
        }
        570 => {
            l.data3 = 0_i64;
            l.v2 = l.data3;
            l.v276 = l.size;
            l.v170 = l.data2;
            l.v171 = l.size;
            return Some(if (0_i64 == 0_i64) { 571 } else { 573 });
        }
        571 => {
            return Some(141);
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(574);
        }
        574 => {
            l.v277 = l.v276;
            // v274 += 24;
            l.v231 = l.v277;
            l.v230 = l.v273;
            return Some(568);
        }
        575 => {
            return Some(576);
        }
        576 => {
            return Some(543);
        }
        577 => {
            return Some(578);
        }
        578 => {
            l.v278 = 0_i64;
            l.v279 = (0_i64 as i128);
            l.v280 = (0_i64 as i128);
            l.v281 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v200 + v202), v281);
            l.v282 = (l.v200.wrapping_add(8_i64));
            l.v283 = l.v282;
            return Some(579);
        }
        579 => {
            return Some(if (l.v278 != l.v282) { 580 } else { 581 });
        }
        580 => {
            l.v279 = (0_i64 as i128);
            l.v280 = (0_i64 as i128);
            l.v281 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v283 + v202), v281);
            l.v282 = (l.v283.wrapping_add(8_i64));
            l.v283 = l.v282;
            return Some(579);
        }
        581 => {
            l.v206 = ((l.v279 as i64) as i128);
            l.v201 = l.v278;
            l.v198 = ((l.v279 as i64) as i128);
            l.v199 = l.v202;
            return Some(if (l.size == l.v278) { 582 } else { 584 });
        }
        582 => {
            return Some(521);
        }
        583 => {
            return Some(586);
        }
        584 => {
            return Some(534);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(587);
        }
        587 => {
            l.v2 = l.data2;
            // free((int64_t *)data2);
            l.v284 = (0_i64 as u64);
            l.v264 = l.v192;
            l.v265 = ((l.v229 as i64) as i128);
            l.v263 = l.v247;
            l.v262 = l.v246;
            l.v261 = l.v193;
            l.v259 = (l.v284 as i64);
            l.v260 = l.v248;
            l.v8 = l.v102;
            return Some(if (l.v248 >= (l.v284 as i64)) { 588 } else { 590 });
        }
        588 => {
            return Some(135);
        }
        589 => {
            return Some(590);
        }
        590 => {
            return Some(592);
        }
        591 => {
            return Some(592);
        }
        592 => {
            l.v98 = l.v102;
            l.v103 = l.v264;
            l.v123 = ((l.v265 as i64) as i128);
            l.v76 = l.v263;
            l.v50 = l.v262;
            l.v35 = l.v261;
            l.v10 = l.v259;
            l.v20 = l.v260;
            l.v26 = l.a2;
            return Some(9);
        }
        593 => {
            return Some(594);
        }
        594 => {
            l.v285 = l.v74;
            l.v106 = l.v104;
            l.v71 = l.v285;
            l.v60 = l.v115;
            l.v42 = l.v120;
            l.v14 = l.v13;
            return Some(if ((l.v286 as i64) < (0_i64.wrapping_neg())) { 595 } else { 597 });
        }
        595 => {
            return Some(254);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(if (l.v13 != l.v285) { 598 } else { 602 });
        }
        598 => {
            l.v106 = l.v104;
            l.v71 = l.v285;
            l.v60 = l.v115;
            l.v42 = l.v120;
            l.v14 = l.v13;
            return Some(if (0_i64 < -64_i64) { 599 } else { 601 });
        }
        599 => {
            return Some(254);
        }
        _ => None,
    }
}

// split-helper 16/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part15(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.v287 = (l.v120.wrapping_add(l.v115));
            l.size2 = (l.v285.wrapping_sub(l.v120));
            l.v109 = l.v104;
            l.v70 = l.v285;
            l.v80 = l.v82;
            l.v58 = l.v115;
            l.v53 = l.v287;
            l.v86 = l.size2;
            l.v39 = l.v120;
            l.v18 = l.v13;
            l.v25 = l.v24;
            return Some(if (l.size2 < 0_i64) { 603 } else { 605 });
        }
        603 => {
            return Some(145);
        }
        604 => {
            return Some(605);
        }
        605 => {
            return Some(if (l.size2 != 0_i64) { 606 } else { 634 });
        }
        606 => {
            l.mem2 = vec![0u8; (l.size2 as usize).min(65536)];
            l.v296 = l.v115;
            l.v297 = l.v287;
            l.v298 = l.v120;
            l.v299 = l.v13;
            l.v300 = l.size2;
            return Some(if l.mem2.is_empty() { 607 } else { 609 });
        }
        607 => {
            return Some(256);
        }
        608 => {
            return Some(609);
        }
        609 => {
            l.v2 = (l.mem2.len() as i64);
            l.v292 = (0_i64 as i128);
            l.v293 = (0_i64 as i128);
            l.v294 = (0_i64 as i128);
            // __asm_movdqa(g23);
            // __asm_movdqa(g24);
            // __asm_movdqa(g25);
            l.v295 = ((l.v127 as i64) as i128);
            l.v289 = 0_i64;
            return Some(if (l.size2 >= 8_i64) { 610 } else { 631 });
        }
        610 => {
            l.v295 = ((l.v127 as i64) as i128);
            l.v289 = 0_i64;
            return Some(if ((l.data10.wrapping_add((32_i64.wrapping_sub(l.v2)))) >= 31_i64) { 611 } else { 628 });
        }
        611 => {
            return Some(if (l.size2 >= 32_i64) { 612 } else { 625 });
        }
        612 => {
            l.v301 = 0_i64;
            l.v302 = (l.data10.wrapping_add(17_i64));
            l.v303 = 0_i64;
            l.v304 = l.v303;
            l.v306 = (0_i64 as i128);
            l.v307 = (0_i64 as i128);
            l.v308 = (0_i64 as i128);
            l.v309 = (0_i64 as i128);
            l.v311 = (0_i64 as i128);
            l.v312 = (0_i64 as i128);
            l.v314 = (0_i64 as i128);
            l.v316 = (0_i64 as i128);
            l.v317 = (0_i64 as i128);
            l.v318 = (0_i64 as i128);
            l.v319 = (0_i64 as i128);
            l.v320 = (0_i64 as i128);
            l.v321 = 0_i64;
            l.v322 = l.v2;
            // *(int128_t *)(v322 + v304) = (int128_t)v321;
            l.v323 = 0_i64;
            l.v324 = l.v2;
            // *(int128_t *)(v324 + (v304 | 16)) = (int128_t)v323;
            l.v325 = (l.v304.wrapping_add(32_i64));
            l.v303 = l.v325;
            return Some(613);
        }
        613 => {
            return Some(if (l.v301 != l.v325) { 614 } else { 615 });
        }
        614 => {
            l.v304 = l.v303;
            l.v306 = (0_i64 as i128);
            l.v307 = (0_i64 as i128);
            l.v308 = (0_i64 as i128);
            l.v309 = (0_i64 as i128);
            l.v311 = (0_i64 as i128);
            l.v312 = (0_i64 as i128);
            l.v314 = (0_i64 as i128);
            l.v316 = (0_i64 as i128);
            l.v317 = (0_i64 as i128);
            l.v318 = (0_i64 as i128);
            l.v319 = (0_i64 as i128);
            l.v320 = (0_i64 as i128);
            l.v321 = 0_i64;
            l.v322 = l.v2;
            // *(int128_t *)(v322 + v304) = (int128_t)v321;
            l.v323 = 0_i64;
            l.v324 = l.v2;
            // *(int128_t *)(v324 + (v304 | 16)) = (int128_t)v323;
            l.v325 = (l.v304.wrapping_add(32_i64));
            l.v303 = l.v325;
            return Some(613);
        }
        615 => {
            return Some(if (l.size2 == l.v301) { 616 } else { 618 });
        }
        616 => {
            return Some(773);
        }
        617 => {
            return Some(624);
        }
        618 => {
            l.v295 = ((l.v307 as i64) as i128);
            l.v289 = l.v301;
            return Some(if (0_i64 == 0_i64) { 619 } else { 621 });
        }
        619 => {
            return Some(637);
        }
        620 => {
            return Some(623);
        }
        621 => {
            return Some(762);
        }
        622 => {
            return Some(623);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return Some(627);
        }
        625 => {
            return Some(762);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(630);
        }
        628 => {
            return Some(637);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(633);
        }
        631 => {
            return Some(637);
        }
        632 => {
            return Some(633);
        }
        633 => {
            return Some(636);
        }
        634 => {
            l.v2 = 1_i64;
            l.v291 = (l.size2 as i128);
            l.v290 = 1_i64;
            l.v288 = l.v120;
            return Some(684);
        }
        635 => {
            return Some(636);
        }
        636 => {
            return Some(637);
        }
        637 => {
            l.v326 = ((l.v295 as i64) as i128);
            l.v327 = (0_i64 as i8);
            // *(char *)(v2 + v289) = 32 * (char)(v327 < 91) | v327;
            l.v328 = (l.v289.wrapping_add(1_i64));
            l.v329 = l.v328;
            return Some(638);
        }
        638 => {
            return Some(if (l.size2 != l.v328) { 639 } else { 640 });
        }
        639 => {
            l.v327 = (0_i64 as i8);
            // *(char *)(v2 + v329) = 32 * (char)(v327 < 91) | v327;
            l.v328 = (l.v329.wrapping_add(1_i64));
            l.v329 = l.v328;
            return Some(638);
        }
        _ => None,
    }
}

// split-helper 17/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part16(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            l.v330 = (l.size2 as i128);
            l.v331 = l.v2;
            l.v291 = ((l.v330 as i64) as i128);
            l.v290 = l.v331;
            l.v288 = l.v285;
            return Some(if (l.size2 != 3_i64) { 641 } else { 643 });
        }
        641 => {
            return Some(684);
        }
        642 => {
            return Some(683);
        }
        643 => {
            l.data5 = l.v331;
            return Some(if (0_i64 != 0_i64) { 644 } else { 646 });
        }
        644 => {
            return Some(771);
        }
        645 => {
            return Some(682);
        }
        646 => {
            return Some(if (0_i64 != 0_i64) { 647 } else { 649 });
        }
        647 => {
            return Some(771);
        }
        648 => {
            return Some(681);
        }
        649 => {
            l.v332 = (l.v13.wrapping_sub(l.v285));
            l.v333 = (l.v285.wrapping_add(l.v115));
            return Some(if (l.v332 != 0_i64) { 650 } else { 654 });
        }
        650 => {
            l.v172 = l.v115;
            l.v173 = l.v331;
            l.v174 = l.v285;
            l.v175 = l.v13;
            l.v176 = l.a2;
            return Some(if (0_i64 <= 191_i64) { 651 } else { 653 });
        }
        651 => {
            return Some(272);
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(654);
        }
        654 => {
            // function_351dc0((int64_t *)&v90, v333, v332, (int64_t)&g61, 6, v285);
            l.v2 = l.v111;
            // function_5f7e90((int64_t *)&v96, (int64_t *)&v90);
            l.v334 = (0_i64.wrapping_add((6_i64.wrapping_add(l.v285))));
            l.v160 = l.size2;
            l.v161 = l.v115;
            l.v162 = l.v334;
            l.v163 = l.v285;
            l.v164 = l.v13;
            l.v165 = l.v24;
            l.v166 = 0_i64;
            return Some(if (l.v334 < 0_i64) { 655 } else { 657 });
        }
        655 => {
            return Some(139);
        }
        656 => {
            return Some(657);
        }
        657 => {
            l.v335 = l.v13;
            return Some(if (l.v13 != l.v24) { 658 } else { 669 });
        }
        658 => {
            return Some(if (l.v24 != 0_i64) { 659 } else { 663 });
        }
        659 => {
            l.v160 = l.size2;
            l.v161 = l.v115;
            l.v162 = l.v334;
            l.v163 = l.v285;
            l.v164 = l.v13;
            l.v165 = l.v24;
            l.v166 = 0_i64;
            return Some(if (0_i64 < -64_i64) { 660 } else { 662 });
        }
        660 => {
            return Some(139);
        }
        661 => {
            return Some(662);
        }
        662 => {
            return Some(663);
        }
        663 => {
            l.v335 = l.v24;
            return Some(if (l.v334 != l.v13) { 664 } else { 668 });
        }
        664 => {
            l.v335 = l.v24;
            l.v160 = l.size2;
            l.v161 = l.v115;
            l.v162 = l.v334;
            l.v163 = l.v285;
            l.v164 = l.v13;
            l.v165 = l.v24;
            l.v166 = 0_i64;
            return Some(if (0_i64 < -64_i64) { 665 } else { 667 });
        }
        665 => {
            return Some(139);
        }
        666 => {
            return Some(667);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(669);
        }
        669 => {
            l.v337 = (l.v334.wrapping_sub(l.v24));
            l.v109 = l.size2;
            l.v70 = 0_i64;
            l.v80 = l.v332;
            l.v58 = l.v337;
            l.v53 = l.v334;
            l.v86 = l.v121;
            l.v39 = l.v285;
            l.v18 = l.v13;
            l.v25 = l.v335;
            return Some(if (l.v337 < 0_i64) { 670 } else { 672 });
        }
        670 => {
            return Some(145);
        }
        671 => {
            return Some(672);
        }
        672 => {
            l.v338 = 1_i64;
            return Some(if (l.v337 != 0_i64) { 673 } else { 677 });
        }
        673 => {
            l.v338 = 0_i64;
            l.v187 = l.v337;
            l.v188 = l.v334;
            l.v189 = l.v285;
            l.v190 = l.v13;
            return Some(if (l.v338 == 0_i64) { 674 } else { 676 });
        }
        674 => {
            return Some(475);
        }
        675 => {
            return Some(676);
        }
        676 => {
            l.v2 = l.v338;
            // memcpy: memcpy((int64_t *)v338, (int64_t *)data10, (int32_t)v337);
            return Some(677);
        }
        677 => {
            return Some(if (l.v102 == (l.v3 as i64)) { 678 } else { 679 });
        }
        678 => {
            l.v2 = l.v122;
            // function_1df1c0((int64_t *)&v3);
            return Some(679);
        }
        679 => {
            l.v339 = 0_i64;
            // *(int64_t *)(v339 + 8) = -0x7ffffffffffffffe;
            // *(int64_t *)(v339 + 16) = v337;
            // *(int64_t *)(v339 + 24) = v338;
            // *(int64_t *)(v339 + 32) = v337;
            // *v6 = v334;
            l.v2 = l.v331;
            // free(data5);
            l.v249 = (l.v102.wrapping_add(1_i64));
            l.v250 = l.v89;
            l.v251 = l.size2;
            l.v252 = l.v95;
            l.v253 = l.v92;
            l.v254 = ((l.v326 as i64) as i128);
            l.v255 = -9223372036854775806_i64;
            l.v256 = l.v334;
            l.v257 = l.v285;
            l.v258 = l.v334;
            return Some(214);
        }
        _ => None,
    }
}

// split-helper 18/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part17(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            return Some(682);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(684);
        }
        684 => {
            l.v340 = l.v288;
            l.data6 = l.v290;
            l.v341 = ((l.v291 as i64) as i128);
            l.v96 = (0_i64 as i8);
            l.v342 = 0_i64;
            l.v343 = 0_i64;
            l.v344 = l.v340;
            l.v345 = 0_i64;
            return Some(if (l.v340 >= l.v13) { 685 } else { 687 });
        }
        685 => {
            return Some(744);
        }
        686 => {
            return Some(743);
        }
        687 => {
            l.v346 = (l.v115.wrapping_add(16_i64));
            l.v347 = (l.v13.wrapping_sub(2_i64));
            l.v348 = 0_i64;
            l.v349 = l.size2;
            l.v350 = l.v340;
            l.v351 = l.a2;
            return Some(688);
        }
        688 => {
            return Some(if true { 689 } else { 741 });
        }
        689 => {
            return Some(690);
        }
        690 => {
            l.v352 = l.v351;
            l.v353 = l.v350;
            l.v354 = l.v349;
            l.v355 = l.v348;
            l.v356 = (l.v353.wrapping_add(l.v115));
            l.v357 = l.v356;
            l.v358 = 0_i64;
            l.v359 = (l.v353.wrapping_neg());
            l.v360 = (l.v358.wrapping_add(l.v356));
            // unsigned char v361 = *(char *)v360;
            l.v362 = 0_i64;
            return Some(691);
        }
        691 => {
            return Some(if (0_i64 < 33_i64) { 692 } else { 699 });
        }
        692 => {
            return Some(if (0_i64 == 0_i64) { 693 } else { 695 });
        }
        693 => {
            return Some(703);
        }
        694 => {
            return Some(695);
        }
        695 => {
            l.v363 = ((l.v358.wrapping_add((l.v353.wrapping_add(1_i64)))) as u64);
            // *v6 = v363;
            l.v364 = (l.v359.wrapping_sub(1_i64));
            l.v365 = (l.v358.wrapping_add(1_i64));
            l.v366 = (l.v357.wrapping_add(1_i64));
            l.v367 = l.v355;
            l.v368 = l.v353;
            l.v369 = 0_i64;
            return Some(if ((l.v363 as i64) >= l.v13) { 696 } else { 698 });
        }
        696 => {
            return Some(260);
        }
        697 => {
            return Some(698);
        }
        698 => {
            l.v357 = l.v366;
            l.v358 = l.v365;
            l.v359 = l.v364;
            l.v360 = (l.v358.wrapping_add(l.v356));
            // v361 = *(char *)v360;
            l.v362 = 0_i64;
            return Some(691);
        }
        699 => {
            l.v370 = (l.v358.wrapping_add(l.v353));
            l.v371 = l.v370;
            return Some(if (0_i64 == 0_i64) { 700 } else { 702 });
        }
        700 => {
            return Some(258);
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(703);
        }
        703 => {
            l.v372 = l.v371;
            l.v373 = (l.v13.wrapping_sub(l.v372));
            return Some(if (l.v373 >= 2_i64) { 704 } else { 708 });
        }
        704 => {
            return Some(if (0_i64 == 0_i64) { 705 } else { 707 });
        }
        705 => {
            return Some(262);
        }
        706 => {
            return Some(707);
        }
        707 => {
            return Some(708);
        }
        708 => {
            return Some(if (0_i64 == 62_i64) { 709 } else { 711 });
        }
        709 => {
            return Some(262);
        }
        710 => {
            return Some(711);
        }
        711 => {
            l.v374 = l.v362;
            l.v375 = l.v372;
            l.v376 = l.v362;
            l.v377 = l.v372;
            return Some(if (l.v13 > l.v372) { 712 } else { 731 });
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(if true { 714 } else { 727 });
        }
        714 => {
            // unsigned char v378 = *(char *)(v375 + v115);
            l.v379 = l.v374;
            return Some(if (0_i64 < 63_i64) { 715 } else { 719 });
        }
        715 => {
            l.v379 = 6917669769424418304_i64;
            return Some(if (0_i64 != 0_i64) { 716 } else { 718 });
        }
        716 => {
            return Some(727);
        }
        717 => {
            return Some(718);
        }
        718 => {
            return Some(719);
        }
        719 => {
            l.v380 = l.v379;
            l.v381 = (l.v375.wrapping_add(1_i64));
            // *v6 = v381;
            l.v374 = l.v380;
            l.v375 = l.v381;
            return Some(if (l.v13 == l.v381) { 720 } else { 726 });
        }
        _ => None,
    }
}

// split-helper 19/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part18(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            l.v382 = l.v373;
            l.v383 = l.v380;
            l.v384 = l.v13;
            l.v385 = l.v13;
            return Some(if (l.v13 >= l.v372) { 721 } else { 723 });
        }
        721 => {
            return Some(283);
        }
        722 => {
            return Some(725);
        }
        723 => {
            return Some(264);
        }
        724 => {
            return Some(725);
        }
        725 => {
            return Some(726);
        }
        726 => {
            return Some(713);
        }
        727 => {
            l.v376 = 6917669769424418304_i64;
            l.v377 = l.v386;
            l.v385 = l.v386;
            return Some(if (l.v386 < l.v372) { 728 } else { 730 });
        }
        728 => {
            return Some(264);
        }
        729 => {
            return Some(730);
        }
        730 => {
            return Some(731);
        }
        731 => {
            l.v387 = l.v377;
            l.v385 = l.v387;
            return Some(if (l.v387 > l.v13) { 732 } else { 734 });
        }
        732 => {
            return Some(264);
        }
        733 => {
            return Some(734);
        }
        734 => {
            l.v388 = l.v376;
            l.v382 = l.v373;
            l.v383 = l.v388;
            l.v384 = l.v13;
            return Some(if (l.v387 != l.v13) { 735 } else { 739 });
        }
        735 => {
            l.v385 = l.v387;
            return Some(if (0_i64 < -64_i64) { 736 } else { 738 });
        }
        736 => {
            return Some(264);
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v382 = (l.v387.wrapping_sub(l.v372));
            l.v383 = l.v388;
            l.v384 = l.v387;
            return Some(739);
        }
        739 => {
            return Some(283);
        }
        740 => {
            return Some(688);
        }
        741 => {
            return Some(260);
        }
        742 => {
            return Some(743);
        }
        743 => {
            return Some(744);
        }
        744 => {
            l.v389 = l.v345;
            l.v390 = l.v344;
            l.v391 = l.v343;
            l.v392 = l.v342;
            return Some(if (l.size2 == 3_i64) { 745 } else { 751 });
        }
        745 => {
            return Some(if (0_i64 != 0_i64) { 746 } else { 748 });
        }
        746 => {
            return Some(775);
        }
        747 => {
            return Some(750);
        }
        748 => {
            return Some(802);
        }
        749 => {
            return Some(750);
        }
        750 => {
            return Some(761);
        }
        751 => {
            return Some(if (l.size2 != 4_i64) { 752 } else { 754 });
        }
        752 => {
            return Some(775);
        }
        753 => {
            return Some(760);
        }
        754 => {
            return Some(if (0_i64 == 1752457581_i64) { 755 } else { 757 });
        }
        755 => {
            return Some(802);
        }
        756 => {
            return Some(759);
        }
        757 => {
            return Some(775);
        }
        758 => {
            return Some(759);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part19(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            return Some(762);
        }
        762 => {
            l.v393 = 0_i64;
            l.v394 = 0_i64;
            l.v395 = (0_i64 as i128);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v2 + v394), v397);
            l.v398 = (l.v394.wrapping_add(8_i64));
            l.v394 = l.v398;
            return Some(763);
        }
        763 => {
            return Some(if (l.v393 != l.v398) { 764 } else { 765 });
        }
        764 => {
            l.v395 = (0_i64 as i128);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v2 + v394), v397);
            l.v398 = (l.v394.wrapping_add(8_i64));
            l.v394 = l.v398;
            return Some(763);
        }
        765 => {
            l.v295 = ((l.v395 as i64) as i128);
            l.v289 = l.v393;
            return Some(if (l.size2 != l.v393) { 766 } else { 768 });
        }
        766 => {
            return Some(637);
        }
        767 => {
            return Some(770);
        }
        768 => {
            return Some(773);
        }
        769 => {
            return Some(770);
        }
        770 => {
            return Some(771);
        }
        771 => {
            l.v2 = l.v331;
            l.v291 = ((l.v330 as i64) as i128);
            l.v290 = l.v331;
            l.v288 = l.v285;
            return Some(684);
        }
        772 => {
            return Some(773);
        }
        773 => {
            l.v291 = (l.size2 as i128);
            l.v290 = l.v2;
            l.v288 = l.v285;
            return Some(684);
        }
        774 => {
            return Some(775);
        }
        775 => {
            return Some(if (0_i64 == 0_i64) { 776 } else { 778 });
        }
        776 => {
            return Some(278);
        }
        777 => {
            return Some(801);
        }
        778 => {
            return Some(779);
        }
        779 => {
            return Some(if true { 780 } else { 795 });
        }
        780 => {
            l.v401 = l.v400;
            l.v403 = (l.v401.wrapping_add(l.v402));
            l.data7 = 0_i64;
            l.v2 = l.data7;
            l.v404 = 0_i64;
            return Some(if (l.v404 == 4_i64) { 781 } else { 785 });
        }
        781 => {
            l.v405 = (0_i64 as i32);
            return Some(if ((l.v405 as i64) == 1752457581_i64) { 782 } else { 784 });
        }
        782 => {
            return Some(795);
        }
        783 => {
            return Some(784);
        }
        784 => {
            return Some(791);
        }
        785 => {
            return Some(if (l.v404 == 3_i64) { 786 } else { 790 });
        }
        786 => {
            l.v406 = (0_i64 as i32);
            return Some(if ((l.v406 as i64) == 0_i64) { 787 } else { 789 });
        }
        787 => {
            return Some(795);
        }
        788 => {
            return Some(789);
        }
        789 => {
            return Some(790);
        }
        790 => {
            return Some(791);
        }
        791 => {
            l.v407 = (l.v401.wrapping_add(24_i64));
            l.v400 = l.v407;
            return Some(if (l.v408 == l.v407) { 792 } else { 794 });
        }
        792 => {
            return Some(278);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(779);
        }
        795 => {
            return Some(if (l.v389 != 0_i64) { 796 } else { 798 });
        }
        796 => {
            l.v93 = (0_i64 as i128);
            l.v399 = 0_i64;
            return Some(819);
        }
        797 => {
            return Some(800);
        }
        798 => {
            return Some(278);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part20(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            return Some(802);
        }
        802 => {
            return Some(if (l.v389 != 0_i64) { 803 } else { 805 });
        }
        803 => {
            l.v93 = (0_i64 as i128);
            l.v399 = 0_i64;
            return Some(819);
        }
        804 => {
            return Some(810);
        }
        805 => {
            l.v409 = ((l.size2.wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v409 as i64) < 4_i64) { 806 } else { 808 });
        }
        806 => {
            l.v410 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        807 => {
            return Some(808);
        }
        808 => {
            return Some(811);
        }
        809 => {
            return Some(810);
        }
        810 => {
            return Some(811);
        }
        811 => {
            // function_30da80((int64_t *)&v90, data6, size2);
            l.v411 = 0_i64;
            return Some(if (l.v411 == l.data6) { 812 } else { 813 });
        }
        812 => {
            // function_224400((int64_t *)a2);
            return Some(813);
        }
        813 => {
            l.v412 = 0_i64;
            // *(int64_t *)(v412 + 16) = v89;
            // *(int128_t *)v412 = (int128_t)__asm_movdqu_95(__asm_movdqu(0));
            // *v112 = v411 + 1;
            l.v2 = l.v114;
            // function_117c030((int64_t *)&v93, a2, data6, size2, (int64_t)&g291, (int64_t)&g291, (int64_t)&g291);
            l.v413 = 0_i64;
            l.v399 = l.v92;
            return Some(if (l.v413 != 0_i64) { 814 } else { 817 });
        }
        814 => {
            l.v414 = (l.v413.wrapping_sub(1_i64));
            // *v112 = v414;
            l.v415 = 0_i64;
            l.v399 = l.v92;
            return Some(if (0_i64 < -1_i64) { 815 } else { 816 });
        }
        815 => {
            l.v416 = 0_i64;
            l.v2 = l.v416;
            // free((int64_t *)v416);
            l.v399 = l.v92;
            return Some(816);
        }
        816 => {
            return Some(817);
        }
        817 => {
            return Some(819);
        }
        818 => {
            return Some(819);
        }
        819 => {
            l.v90 = (0_i64 as i128);
            return Some(if (l.v102 == (l.v3 as i64)) { 820 } else { 821 });
        }
        820 => {
            l.v2 = l.v122;
            // function_1df1c0((int64_t *)&v3);
            return Some(821);
        }
        821 => {
            l.v417 = 0_i64;
            // *(int64_t *)(v417 + 24) = size2;
            // __asm_movups(*(int128_t *)(v417 + 8), __asm_movaps(0));
            // *(int64_t *)(v417 + 32) = v391;
            // *(int64_t *)(v417 + 40) = 8;
            // *(int64_t *)(v417 + 48) = v392;
            l.v418 = (0_i64 as i128);
            // *(int128_t *)(v417 + 56) = (int128_t)__asm_movdqu_95(v418);
            // *(int64_t *)(v417 + 72) = v399;
            l.v419 = 0_i64;
            l.v249 = (l.v102.wrapping_add(1_i64));
            l.v250 = l.size2;
            l.v251 = l.v392;
            l.v252 = 8_i64;
            l.v253 = l.v399;
            l.v254 = ((l.v418 as i64) as i128);
            l.v255 = l.v399;
            l.v256 = l.v419;
            l.v257 = l.v390;
            l.v258 = l.v419;
            return Some(214);
        }
        822 => {
            return Some(823);
        }
        823 => {
            l.v444 = (l.v24.wrapping_add(3_i64));
            // *v6 = v444;
            l.v445 = (0_i64 as u64);
            l.v97 = l.v446;
            l.v75 = l.v447;
            l.v49 = l.v116;
            l.v9 = (l.v445 as i64);
            l.v19 = l.v444;
            l.v8 = l.v446;
            return Some(if (l.v444 < (l.v445 as i64)) { 824 } else { 826 });
        }
        824 => {
            return Some(252);
        }
        825 => {
            return Some(828);
        }
        826 => {
            return Some(135);
        }
        827 => {
            return Some(828);
        }
        828 => {
            return Some(829);
        }
        829 => {
            l.v448 = 0_i64;
            // *(int64_t *)(v448 + 8) = -0x7ffffffffffffffd;
            // *(int64_t *)(v448 + 16) = 0;
            // *(int64_t *)(v448 + 24) = 1;
            // *(int64_t *)(v448 + 32) = 0;
            l.v446 = (l.v102.wrapping_add(1_i64));
            l.v447 = -9223372036854775805_i64;
            return Some(823);
        }
        830 => {
            return Some(831);
        }
        831 => {
            l.v449 = l.v450;
            l.v451 = l.v452;
            l.v453 = (l.v116.wrapping_sub(l.v451));
            l.v2 = l.v453;
            l.v454 = (l.v451.wrapping_add(l.data10));
            return Some(if (l.v453 < 16_i64) { 832 } else { 838 });
        }
        832 => {
            l.v455 = 0_i64;
            l.v460 = l.v454;
            l.v459 = l.v116;
            l.v458 = l.v449;
            return Some(if (l.v116 == l.v451) { 833 } else { 835 });
        }
        833 => {
            return Some(845);
        }
        834 => {
            return Some(837);
        }
        835 => {
            return Some(851);
        }
        836 => {
            return Some(837);
        }
        837 => {
            return Some(844);
        }
        838 => {
            l.v462 = 0_i64;
            l.v457 = 0_i64;
            return Some(if (l.v462 != 0_i64) { 839 } else { 841 });
        }
        839 => {
            return Some(861);
        }
        _ => None,
    }
}

// split-helper 22/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part21(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            return Some(843);
        }
        841 => {
            l.v461 = 0_i64;
            l.v456 = (l.v453.wrapping_sub(16_i64));
            return Some(889);
        }
        842 => {
            return Some(843);
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(845);
        }
        845 => {
            l.v463 = (l.v459.wrapping_add(l.v24));
            // *v6 = v463;
            l.v464 = (0_i64 as u64);
            l.v264 = l.v465;
            l.v265 = ((l.v127 as i64) as i128);
            l.v263 = l.v460;
            l.v262 = l.v459;
            l.v261 = l.v458;
            l.v259 = (l.v464 as i64);
            l.v260 = l.v463;
            l.v8 = l.v102;
            return Some(if (l.v463 < (l.v464 as i64)) { 846 } else { 848 });
        }
        846 => {
            return Some(592);
        }
        847 => {
            return Some(850);
        }
        848 => {
            return Some(135);
        }
        849 => {
            return Some(850);
        }
        850 => {
            return Some(851);
        }
        851 => {
            l.v466 = l.v455;
            l.v467 = l.v466;
            l.v468 = l.v449;
            return Some(if (0_i64 == 62_i64) { 852 } else { 854 });
        }
        852 => {
            return Some(875);
        }
        853 => {
            return Some(860);
        }
        854 => {
            l.v469 = (l.v466.wrapping_add(1_i64));
            l.v455 = l.v469;
            l.v460 = l.v454;
            l.v459 = l.v116;
            l.v458 = l.v449;
            return Some(if (l.v453 != l.v469) { 855 } else { 857 });
        }
        855 => {
            return Some(851);
        }
        856 => {
            return Some(859);
        }
        857 => {
            return Some(845);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(860);
        }
        860 => {
            return Some(861);
        }
        861 => {
            l.v470 = l.v457;
            l.v467 = l.v470;
            l.v468 = l.v449;
            return Some(if (0_i64 == 62_i64) { 862 } else { 864 });
        }
        862 => {
            return Some(875);
        }
        863 => {
            return Some(874);
        }
        864 => {
            l.v473 = (l.v470.wrapping_add(1_i64));
            l.v457 = l.v473;
            return Some(if (l.v462 != l.v473) { 865 } else { 867 });
        }
        865 => {
            return Some(861);
        }
        866 => {
            return Some(873);
        }
        867 => {
            l.v474 = (l.v453.wrapping_sub(16_i64));
            l.v461 = l.v462;
            l.v456 = l.v474;
            l.v472 = l.v462;
            l.v471 = l.v449;
            return Some(if (l.v462 > l.v474) { 868 } else { 870 });
        }
        868 => {
            return Some(901);
        }
        869 => {
            return Some(872);
        }
        870 => {
            return Some(889);
        }
        871 => {
            return Some(872);
        }
        872 => {
            return Some(873);
        }
        873 => {
            return Some(874);
        }
        874 => {
            return Some(875);
        }
        875 => {
            l.v475 = l.v468;
            l.v476 = ((l.v467.wrapping_add(l.v451)) as u64);
            l.v477 = ((l.v476 as i64).wrapping_add(1_i64));
            return Some(if ((l.v476 as i64) >= l.v116) { 876 } else { 882 });
        }
        876 => {
            l.v460 = l.v477;
            l.v459 = l.v116;
            l.v458 = l.v475;
            return Some(if (l.v477 > l.v116) { 877 } else { 879 });
        }
        877 => {
            return Some(845);
        }
        878 => {
            return Some(881);
        }
        879 => {
            l.v452 = l.v477;
            l.v450 = l.v475;
            return Some(831);
        }
        _ => None,
    }
}

// split-helper 23/23 | addr=0x117c030 | source=crates/kr-ui/src/html.rs:332 | blocks=880..919
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117c030_part22(l: &mut Locals117C030, pc: usize) -> Option<usize> {
    match pc {
        880 => {
            return Some(881);
        }
        881 => {
            return Some(888);
        }
        882 => {
            l.v478 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 883 } else { 885 });
        }
        883 => {
            l.v452 = l.v477;
            l.v450 = l.v475;
            return Some(831);
        }
        884 => {
            return Some(887);
        }
        885 => {
            l.v460 = l.v477;
            l.v459 = 0_i64;
            l.v458 = l.v475;
            return Some(845);
        }
        886 => {
            return Some(887);
        }
        887 => {
            return Some(888);
        }
        888 => {
            return Some(889);
        }
        889 => {
            l.v479 = (l.v456 as u64);
            l.v480 = (l.v451.wrapping_add(l.v465));
            l.v481 = l.v461;
            return Some(891);
        }
        890 => {
            return Some(891);
        }
        891 => {
            l.v482 = l.v481;
            l.v483 = 0_i64;
            l.v484 = 0_i64;
            l.v472 = l.v482;
            l.v471 = l.v480;
            return Some(if (0_i64 != -9187201950435737472_i64) { 892 } else { 894 });
        }
        892 => {
            return Some(901);
        }
        893 => {
            return Some(900);
        }
        894 => {
            l.v485 = (l.v482.wrapping_add(16_i64));
            l.v481 = l.v485;
            l.v472 = l.v485;
            l.v471 = l.v480;
            return Some(if (l.v485 > (l.v479 as i64)) { 895 } else { 897 });
        }
        895 => {
            return Some(901);
        }
        896 => {
            return Some(899);
        }
        897 => {
            return Some(891);
        }
        898 => {
            return Some(899);
        }
        899 => {
            return Some(900);
        }
        900 => {
            return Some(901);
        }
        901 => {
            l.v486 = l.v471;
            l.v487 = l.v472;
            l.v460 = l.v454;
            l.v459 = l.v116;
            l.v458 = l.v486;
            return Some(if (l.v453 == l.v487) { 902 } else { 904 });
        }
        902 => {
            return Some(845);
        }
        903 => {
            return Some(906);
        }
        904 => {
            l.v489 = (l.v487.wrapping_add(l.v454));
            l.v490 = (l.v453.wrapping_sub(l.v487));
            l.v2 = l.v490;
            l.v488 = 0_i64;
            return Some(907);
        }
        905 => {
            return Some(906);
        }
        906 => {
            return Some(907);
        }
        907 => {
            l.v491 = l.v488;
            return Some(if (0_i64 == 62_i64) { 908 } else { 910 });
        }
        908 => {
            l.v467 = (l.v491.wrapping_add(l.v487));
            l.v468 = l.v486;
            return Some(875);
        }
        909 => {
            return Some(916);
        }
        910 => {
            l.v492 = (l.v491.wrapping_add(1_i64));
            l.v488 = l.v492;
            l.v460 = l.v489;
            l.v459 = l.v116;
            l.v458 = l.v486;
            return Some(if (l.v490 != l.v492) { 911 } else { 913 });
        }
        911 => {
            return Some(907);
        }
        912 => {
            return Some(915);
        }
        913 => {
            return Some(845);
        }
        914 => {
            return Some(915);
        }
        915 => {
            return Some(916);
        }
        916 => {
            return Some(917);
        }
        917 => {
            l.v2 = l.v493;
            // free(data9);
            l.v494 = l.v355;
            l.v495 = l.v493;
            l.v496 = l.v497;
            l.v498 = l.v499;
            return Some(323);
        }
        918 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x117c030 | size=7293B | source=crates/kr-ui/src/html.rs:332
// attributed_module=kr_ui::html | attr_crate=kr-ui | attr_source=crates/kr-ui/src/html.rs:175 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_117c030(a1: i64, a2: i64, data: i64, n: i64, a5: i64, a6: i64, a7: i64) -> i64 {
    let mut l = Locals117C030 {
        a1,
        a2,
        a5,
        a6,
        a7,
        data,
        data10: 0_i64,
        data2: 0_i64,
        data3: 0_i64,
        data4: 0_i64,
        data5: 0_i64,
        data6: 0_i64,
        data7: 0_i64,
        data8: 0_i64,
        data9: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        n,
        n2: 0_i32,
        n3: 0_i32,
        result: 0_i64,
        result2: 0_i64,
        size: 0_i64,
        size2: 0_i64,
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
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i32,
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
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i8,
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
        v198: 0_i128,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0_i128,
        v206: 0_i128,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_i128,
        v224: 0_i128,
        v225: 0_i128,
        v226: 0_i128,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i128,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i32,
        v233: 0_i64,
        v234: 0_i128,
        v235: 0_i64,
        v236: 0_i64,
        v238: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i8,
        v243: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i128,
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
        v265: 0_i128,
        v266: 0_i128,
        v267: 0_i64,
        v268: 0_i128,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_u64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i128,
        v281: 0_i128,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_u64,
        v285: 0_i64,
        v286: 0_i8,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i128,
        v292: 0_i128,
        v293: 0_i128,
        v294: 0_i128,
        v295: 0_i128,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i128,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i128,
        v307: 0_i128,
        v308: 0_i128,
        v309: 0_i128,
        v31: 0_i64,
        v310: 0_i128,
        v311: 0_i128,
        v312: 0_i128,
        v313: 0_i128,
        v314: 0_i128,
        v315: 0_i128,
        v316: 0_i128,
        v317: 0_i128,
        v318: 0_i128,
        v319: 0_i128,
        v32: 0_i64,
        v320: 0_i128,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i128,
        v327: 0_i8,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i128,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i128,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v362: 0_i64,
        v363: 0_u64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i128,
        v396: 0_i128,
        v397: 0_i128,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i32,
        v406: 0_i32,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_u64,
        v41: 0_i64,
        v410: 0_i32,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i128,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_u64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_u64,
        v424: 0_i64,
        v425: 0_i8,
        v426: 0_i64,
        v427: 0_u64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_u64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_u64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_u64,
        v477: 0_i64,
        v478: 0_i8,
        v479: 0_u64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v500: 0_u64,
        v501: 0_i32,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i128,
        v51: 0_i64,
        v510: 0_i128,
        v511: 0_i128,
        v512: 0_i64,
        v513: 0_i128,
        v514: 0_i128,
        v515: 0_i128,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i128,
        v519: 0_i128,
        v52: 0_i64,
        v520: 0_i128,
        v521: 0_i128,
        v522: 0_i128,
        v523: 0_i128,
        v524: 0_i128,
        v525: 0_i128,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v53: 0_i64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i8,
        v555: 0_i8,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i8,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i8,
        v565: 0_i8,
        v566: 0_i64,
        v567: 0_i8,
        v568: false,
        v569: 0_i64,
        v57: 0_i64,
        v570: 0_i64,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i64,
        v574: 0_i64,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0_i64,
        v598: 0_i64,
        v599: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i128,
        v601: 0_i128,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i64,
        v609: 0_i64,
        v61: 0_i64,
        v610: 0_i64,
        v611: 0_i64,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i64,
        v62: 0_i64,
        v620: 0_i64,
        v621: 0_i64,
        v622: 0_i64,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i64,
        v63: 0_i64,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_i64,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i32,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i64,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i128,
        v645: 0_i64,
        v646: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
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
        v90: 0_i128,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i8,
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
            0 => sub_117c030_part0(&mut l, _pc),
            1 => sub_117c030_part1(&mut l, _pc),
            2 => sub_117c030_part2(&mut l, _pc),
            3 => sub_117c030_part3(&mut l, _pc),
            4 => sub_117c030_part4(&mut l, _pc),
            5 => sub_117c030_part5(&mut l, _pc),
            6 => sub_117c030_part6(&mut l, _pc),
            7 => sub_117c030_part7(&mut l, _pc),
            8 => sub_117c030_part8(&mut l, _pc),
            9 => sub_117c030_part9(&mut l, _pc),
            10 => sub_117c030_part10(&mut l, _pc),
            11 => sub_117c030_part11(&mut l, _pc),
            12 => sub_117c030_part12(&mut l, _pc),
            13 => sub_117c030_part13(&mut l, _pc),
            14 => sub_117c030_part14(&mut l, _pc),
            15 => sub_117c030_part15(&mut l, _pc),
            16 => sub_117c030_part16(&mut l, _pc),
            17 => sub_117c030_part17(&mut l, _pc),
            18 => sub_117c030_part18(&mut l, _pc),
            19 => sub_117c030_part19(&mut l, _pc),
            20 => sub_117c030_part20(&mut l, _pc),
            21 => sub_117c030_part21(&mut l, _pc),
            22 => sub_117c030_part22(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-neighbor | addr=0x117dcb0 | size=602B | source=crates/kr-ui/src/html.rs:? | panic_locs=0
pub fn sub_117dcb0() {
    todo!()
}

// evidence=native-neighbor | addr=0x117df10 | size=1498B | source=crates/kr-ui/src/html.rs:? | panic_locs=0
pub fn sub_117df10() {
    todo!()
}
