// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/domapi.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=352 | chunks=9
#[allow(dead_code)]
struct Locals1171540 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i64,
    a8: i64,
    a9: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    result: i64,
    result2: i64,
    size: i32,
    size2: i64,
    size3: i64,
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
    v109: i128,
    v11: i64,
    v110: i128,
    v111: i128,
    v112: i128,
    v113: i64,
    v114: i64,
    v115: u64,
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
    v128: u16,
    v129: u32,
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
    v140: i128,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i128,
    v145: i128,
    v146: i128,
    v147: i128,
    v148: i128,
    v149: i128,
    v15: i64,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i128,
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
    v164: u64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: u64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: u64,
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
    v187: u64,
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
    v210: u32,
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
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: u64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: u64,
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
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: u64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: u64,
    v273: i64,
    v274: i64,
    v275: i64,
    v29: i64,
    v3: i128,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v4: i8,
    v40: i64,
    v41: u64,
    v42: u64,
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
    v52: i128,
    v53: i64,
    v54: i64,
    v55: i8,
    v56: i64,
    v57: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v63: i64,
    v64: i64,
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

// split-helper 1/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part0(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = l.v1;
            l.v3 = (0_i64 as i128);
            l.v4 = (1_i64 as i8);
            l.v5 = 4_i64;
            l.v6 = 0_i64;
            l.v7 = l.a5;
            l.v8 = 0_i64;
            return Some(if (l.a3 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(88);
        }
        2 => {
            return Some(18);
        }
        3 => {
            // unsigned char v28 = (char)a2;
            l.v29 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.a2 as i64).wrapping_rem(_d) } });
            return Some(if (0_i64 < 0_i64) { 4 } else { 11 });
        }
        4 => {
            l.v33 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.a2 as i64).wrapping_rem(_d) } }) as u64);
            l.v34 = 0_i64;
            l.v35 = ((l.a2 as i64).wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 5 } else { 6 });
        }
        5 => {
            l.v32 = l.v34;
            l.v31 = 0_i64;
            l.v30 = l.v35;
            return Some(10);
        }
        6 => {
            l.v36 = 0_i64;
            l.v37 = 0_i64;
            l.v38 = ((l.a2 as i64).wrapping_add(3_i64));
            return Some(if (0_i64 < 240_i64) { 7 } else { 8 });
        }
        7 => {
            l.v32 = l.v36;
            l.v31 = 0_i64;
            l.v30 = l.v38;
            return Some(9);
        }
        8 => {
            // unsigned char v39 = *(char *)v38;
            l.v32 = l.v36;
            l.v31 = 0_i64;
            l.v30 = ((l.a2 as i64).wrapping_add(4_i64));
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(12);
        }
        11 => {
            l.v32 = l.a3;
            l.v31 = l.v29;
            l.v30 = ((l.a2 as i64).wrapping_add(1_i64));
            return Some(12);
        }
        12 => {
            l.v40 = (l.a3.wrapping_add((l.a2 as i64)));
            l.v41 = ((l.v40.wrapping_sub(l.v30)) as u64);
            l.v42 = (0_i64 as u64);
            l.v43 = 0_i64;
            l.v44 = 0_i64;
            l.v27 = l.v32;
            l.v24 = l.v40;
            l.v22 = l.v31;
            l.v18 = l.a5;
            l.v20 = l.a6;
            l.v12 = l.v44;
            l.v14 = l.v43;
            l.v16 = l.v30;
            return Some(if (0_i64 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(156);
        }
        14 => {
            return Some(17);
        }
        15 => {
            l.v9 = (l.a2 as i64);
            l.v10 = l.v2;
            l.v25 = 0_i64;
            l.v26 = l.v32;
            l.v23 = l.v40;
            l.v21 = l.v31;
            l.v17 = l.a5;
            l.v19 = l.a6;
            l.v11 = l.v44;
            l.v13 = l.v43;
            l.v15 = l.v30;
            return Some(191);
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
            return Some(if (l.v45 != 0_i64) { 20 } else { 21 });
        }
        20 => {
            // free((int64_t *)v46);
            return Some(21);
        }
        21 => {
            l.v2 = l.v47;
            l.v49 = l.v48;
            l.result = l.v50;
            return Some(193);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v159 = l.v160;
            l.v158 = l.v161;
            l.v164 = ((l.v162.wrapping_add(l.v163)) as u64);
            l.v165 = ((l.v164 as i64).wrapping_add(1_i64));
            return Some(if ((l.v164 as i64) < (l.v168 as i64)) { 24 } else { 64 });
        }
        24 => {
            return Some(if (0_i64 == 58_i64) { 25 } else { 63 });
        }
        25 => {
            l.size2 = l.v167;
            l.v169 = ((l.v168 as i64).wrapping_sub(l.v165));
            l.v170 = (l.v165.wrapping_add(l.v46));
            l.v59 = 0_i64;
            l.v102 = 0_i64;
            return Some(if (l.size2 == 1_i64) { 26 } else { 32 });
        }
        26 => {
            l.v166 = 1_i64;
            return Some(if (0_i64 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(159);
        }
        28 => {
            return Some(31);
        }
        29 => {
            l.v2 = l.v102;
            l.v57 = 0_i64;
            l.v68 = 1_i64;
            return Some(204);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(62);
        }
        32 => {
            l.v2 = l.v46;
            l.v50 = 0_i64;
            return Some(if (l.size2 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(19);
        }
        34 => {
            return Some(61);
        }
        35 => {
            return Some(if (0_i64 == 0_i64) { 36 } else { 42 });
        }
        36 => {
            l.size = (l.size2 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v166 = l.size2;
            return Some(if l.mem.is_empty() { 37 } else { 39 });
        }
        37 => {
            return Some(159);
        }
        38 => {
            return Some(41);
        }
        39 => {
            // memcpy: memcpy(mem, (int64_t *)v59, size);
            l.v2 = l.v102;
            l.v65 = l.v163;
            l.v66 = l.size2;
            l.v67 = l.size2;
            l.v69 = (l.mem.len() as i64);
            return Some(212);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part1(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(60);
        }
        42 => {
            l.v9 = l.v169;
            l.v10 = l.v46;
            l.v25 = l.v163;
            l.v26 = l.size2;
            l.v23 = l.v59;
            l.v21 = 72340172838076672_i64;
            l.v17 = l.v158;
            l.v19 = l.v159;
            l.v11 = l.v170;
            l.v13 = 32_i64;
            l.v15 = 4195730024608447034_i64;
            return Some(if (l.size2 < 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(191);
        }
        44 => {
            return Some(59);
        }
        45 => {
            l.mem2 = vec![0u8; (l.size2 as usize).min(65536)];
            l.v166 = l.size2;
            return Some(if l.mem2.is_empty() { 46 } else { 48 });
        }
        46 => {
            return Some(159);
        }
        47 => {
            return Some(58);
        }
        48 => {
            l.v63 = (l.mem2.len() as i64);
            l.v103 = 0_i64;
            return Some(if (l.size2 >= 8_i64) { 49 } else { 55 });
        }
        49 => {
            l.v108 = 0_i64;
            return Some(if (l.size2 >= 32_i64) { 50 } else { 52 });
        }
        50 => {
            l.v157 = 0_i64;
            l.v139 = 0_i64;
            return Some(274);
        }
        51 => {
            return Some(54);
        }
        52 => {
            return Some(266);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(57);
        }
        55 => {
            return Some(254);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v171 = l.v165;
            l.v172 = l.v158;
            l.v173 = l.v159;
            l.v50 = 0_i64;
            return Some(if ((l.v168 as i64) < l.v165) { 65 } else { 67 });
        }
        65 => {
            return Some(19);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(123);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v187 = (l.v184 as u64);
            l.v188 = l.v185;
            l.v189 = (l.v188.wrapping_add(l.v176));
            l.v190 = 0_i64;
            l.v191 = 0_i64;
            l.v186 = l.v188;
            return Some(70);
        }
        70 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 71 } else { 75 });
        }
        71 => {
            l.v192 = (l.v188.wrapping_add(16_i64));
            l.v193 = l.v192;
            l.v186 = l.v192;
            return Some(if (l.v192 > (l.v187 as i64)) { 72 } else { 74 });
        }
        72 => {
            return Some(75);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v188 = l.v193;
            l.v189 = (l.v188.wrapping_add(l.v176));
            l.v190 = 0_i64;
            l.v191 = 0_i64;
            l.v186 = l.v188;
            return Some(70);
        }
        75 => {
            return Some(77);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v50 = 0_i64;
            return Some(if ((l.v175 as i64) == l.v186) { 78 } else { 80 });
        }
        78 => {
            return Some(19);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part2(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v194 = (l.v186.wrapping_add(l.v176));
            l.v195 = ((l.v168 as i64).wrapping_sub((l.v186.wrapping_sub(l.v163))));
            l.v196 = 0_i64;
            return Some(81);
        }
        81 => {
            return Some(if (0_i64 != 58_i64) { 82 } else { 86 });
        }
        82 => {
            l.v197 = (l.v196.wrapping_add(1_i64));
            l.v50 = 0_i64;
            return Some(if (l.v195 == l.v197) { 83 } else { 85 });
        }
        83 => {
            return Some(19);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v196 = l.v197;
            return Some(81);
        }
        86 => {
            l.v162 = (l.v196.wrapping_add(l.v186));
            l.v167 = l.v194;
            l.v161 = l.v186;
            l.v160 = l.v195;
            return Some(23);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v198 = l.v8;
            l.v199 = l.v7;
            l.v200 = l.v6;
            l.v54 = l.v5;
            l.v55 = ((l.v4 as i64) as i8);
            l.v201 = 0_i64;
            l.v52 = (0_i64 as i128);
            return Some(if (l.v198 != 0_i64) { 89 } else { 110 });
        }
        89 => {
            l.v2 = 1_i64;
            l.v206 = l.v200;
            l.v207 = l.v54;
            l.v208 = 0_i64;
            l.v209 = l.v199;
            l.result2 = l.v54;
            l.v210 = (0_i64 as u32);
            return Some(90);
        }
        90 => {
            return Some(if ((l.v210 as i64) >= 60_i64) { 91 } else { 108 });
        }
        91 => {
            l.v211 = l.v209;
            l.v212 = l.v208;
            l.v213 = l.v206;
            return Some(if ((l.v210 as i64) < 128_i64) { 92 } else { 95 });
        }
        92 => {
            l.v218 = l.result2;
            l.v219 = l.v213;
            l.v220 = l.v211;
            return Some(if (l.v212 == (l.v52 as i64)) { 93 } else { 94 });
        }
        93 => {
            // function_1dc630((int64_t *)&v52, v212, 1, 1, 1, 0);
            l.v218 = l.v54;
            l.v219 = 1_i64;
            l.v220 = 1_i64;
            return Some(94);
        }
        94 => {
            l.v2 = 1_i64;
            // *(char *)(v212 + 1) = (char)v210;
            l.v215 = l.v218;
            l.v217 = l.v219;
            l.v216 = 1_i64;
            l.v214 = l.v220;
            return Some(104);
        }
        95 => {
            l.v221 = 0_i64;
            l.v222 = 0_i64;
            l.v223 = l.result2;
            l.v224 = l.v213;
            l.v225 = l.v211;
            return Some(if (l.v222 > ((l.v52 as i64).wrapping_sub(l.v212))) { 96 } else { 97 });
        }
        96 => {
            // function_1dc630((int64_t *)&v52, v212, v222, 1, 1, 0);
            l.v223 = l.v54;
            l.v224 = l.v222;
            l.v225 = 1_i64;
            return Some(97);
        }
        97 => {
            l.v226 = ((l.v210 as i64) as u64);
            l.v227 = l.v225;
            l.v228 = l.v223;
            l.v2 = 1_i64;
            l.v229 = 0_i64;
            l.v230 = (0_i64 as u64);
            return Some(if ((l.v210 as i64) >= 0_i64) { 98 } else { 102 });
        }
        98 => {
            l.v231 = (({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v230 as i64).wrapping_rem(_d) } }) | 128_i64);
            l.v232 = (0_i64 as u64);
            return Some(if ((l.v210 as i64) > 0_i64) { 99 } else { 100 });
        }
        99 => {
            l.v233 = (({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v232 as i64).wrapping_rem(_d) } }) | 128_i64);
            l.v234 = (l.v212.wrapping_add(1_i64));
            // *(char *)v234 = (char)(v210 / 0x40000) | -16;
            // *(char *)(v2 + v234) = (char)v233;
            // *(char *)(v212 + 2 + v2) = (char)v231;
            // *(char *)(v212 + 3 + v2) = (char)v229;
            l.v215 = l.v228;
            l.v217 = 0_i64;
            l.v216 = l.v221;
            l.v214 = l.v227;
            return Some(101);
        }
        100 => {
            l.v235 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { (l.v232 as i64).wrapping_rem(_d) } }) | 224_i64);
            l.v236 = (l.v212.wrapping_add(1_i64));
            // *(char *)v236 = (char)v235;
            // *(char *)(v2 + v236) = (char)v231;
            // *(char *)(v212 + 2 + v2) = (char)v229;
            l.v215 = l.v228;
            l.v217 = 0_i64;
            l.v216 = l.v221;
            l.v214 = l.v227;
            return Some(101);
        }
        101 => {
            return Some(103);
        }
        102 => {
            l.v237 = (l.v212.wrapping_add(1_i64));
            // *(char *)v237 = (char)v230 | -64;
            // *(char *)(v2 + v237) = (char)v229;
            l.v215 = l.v228;
            l.v217 = l.v224;
            l.v216 = 2_i64;
            l.v214 = l.v227;
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            // v207 += 4;
            l.v238 = l.v214;
            l.v239 = l.v217;
            l.v240 = (l.v216.wrapping_add(l.v212));
            l.v241 = l.v215;
            l.v206 = l.v239;
            l.v208 = l.v240;
            l.v209 = l.v238;
            return Some(if (l.v207 == (l.v198.wrapping_add(l.v54))) { 105 } else { 107 });
        }
        105 => {
            l.v202 = l.v2;
            l.v205 = l.v240;
            l.v204 = l.v239;
            l.v203 = l.v238;
            return Some(112);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.result2 = l.v241;
            l.v210 = (0_i64 as u32);
            return Some(90);
        }
        108 => {
            l._ret = l.result2;
            return None;
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v2 = 1_i64;
            l.v202 = 1_i64;
            l.v205 = 0_i64;
            l.v204 = l.v200;
            l.v203 = l.v199;
            return Some(112);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v51 = l.v204;
            l.v47 = l.v202;
            // function_a05910(v47, v205);
            l.v242 = l.v201;
            return Some(if (l.v51 == 0_i64) { 113 } else { 115 });
        }
        113 => {
            l.v2 = l.v47;
            l.v49 = l.v242;
            l.result = 0_i64;
            return Some(193);
        }
        114 => {
            return Some(155);
        }
        115 => {
            l.v2 = l.v47;
            l.v243 = l.v242;
            return Some(if (l.v242 == 0_i64) { 116 } else { 117 });
        }
        116 => {
            // function_224400(&v201);
            l.v2 = l.v47;
            l.v243 = l.v201;
            return Some(117);
        }
        117 => {
            l.v48 = l.v243;
            // *(int64_t *)24 = v205;
            // *(int128_t *)8 = (int128_t)__asm_movdqu_95(__asm_movdqu(0));
            l.v45 = 0_i64;
            l.v49 = l.v48;
            l.result = 0_i64;
            return Some(if (l.v45 == -1_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(193);
        }
        119 => {
            return Some(154);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part3(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v46 = 0_i64;
            l.v2 = l.v46;
            l.v168 = (0_i64 as u64);
            l.v171 = 0_i64;
            l.v172 = l.v203;
            l.v173 = 0_i64;
            return Some(121);
        }
        121 => {
            return Some(if true { 122 } else { 152 });
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v174 = l.v173;
            l.v163 = l.v171;
            l.v175 = (((l.v168 as i64).wrapping_sub(l.v163)) as u64);
            l.v176 = (l.v163.wrapping_add(l.v46));
            return Some(if ((l.v175 as i64) < 16_i64) { 124 } else { 135 });
        }
        124 => {
            l.v50 = 0_i64;
            return Some(if ((l.v168 as i64) == l.v163) { 125 } else { 127 });
        }
        125 => {
            return Some(152);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v177 = 0_i64;
            l.v162 = l.v177;
            l.v167 = l.v176;
            l.v161 = l.v172;
            l.v160 = l.v174;
            return Some(128);
        }
        128 => {
            return Some(if (0_i64 != 58_i64) { 129 } else { 133 });
        }
        129 => {
            l.v178 = (l.v177.wrapping_add(1_i64));
            l.v50 = 0_i64;
            return Some(if ((l.v175 as i64) == l.v178) { 130 } else { 132 });
        }
        130 => {
            return Some(19);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v177 = l.v178;
            l.v162 = l.v177;
            l.v167 = l.v176;
            l.v161 = l.v172;
            l.v160 = l.v174;
            return Some(128);
        }
        133 => {
            return Some(23);
        }
        134 => {
            return Some(151);
        }
        135 => {
            l.v179 = 0_i64;
            return Some(if (l.v179 != 0_i64) { 136 } else { 148 });
        }
        136 => {
            l.v180 = 0_i64;
            l.v162 = l.v180;
            l.v167 = l.v176;
            l.v161 = l.v179;
            l.v160 = l.v174;
            return Some(137);
        }
        137 => {
            return Some(if (0_i64 != 58_i64) { 138 } else { 146 });
        }
        138 => {
            l.v181 = (l.v180.wrapping_add(1_i64));
            l.v182 = l.v181;
            return Some(if (l.v179 == l.v181) { 139 } else { 145 });
        }
        139 => {
            l.v183 = ((l.v175 as i64).wrapping_sub(16_i64));
            l.v184 = l.v183;
            l.v185 = l.v179;
            l.v186 = l.v179;
            return Some(if (l.v179 > l.v183) { 140 } else { 142 });
        }
        140 => {
            return Some(77);
        }
        141 => {
            return Some(144);
        }
        142 => {
            return Some(69);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v180 = l.v182;
            l.v162 = l.v180;
            l.v167 = l.v176;
            l.v161 = l.v179;
            l.v160 = l.v174;
            return Some(137);
        }
        146 => {
            return Some(23);
        }
        147 => {
            return Some(150);
        }
        148 => {
            l.v184 = ((l.v175 as i64).wrapping_sub(16_i64));
            l.v185 = 0_i64;
            return Some(69);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(121);
        }
        152 => {
            return Some(19);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.size3 = l.v12;
            l.v244 = l.v20;
            l.v245 = l.v24;
            l.v246 = 4_i64;
            l.v247 = 0_i64;
            return Some(if (l.size3 != 0_i64) { 157 } else { 162 });
        }
        157 => {
            l.mem3 = vec![0u8; (l.size3 as usize).min(65536)];
            return Some(if l.mem3.is_empty() { 158 } else { 161 });
        }
        158 => {
            panic!("allocation failed");
            l.v166 = 4_i64;
            return Some(159);
        }
        159 => {
            panic!("allocation failed");
            // function_1720b0(&g125);
            l._ret = 0_i64;
            return None;
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part4(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v246 = (l.mem3.len() as i64);
            l.v247 = (l.v14.wrapping_add(1_i64));
            return Some(162);
        }
        162 => {
            l.v248 = l.v246;
            // *(int32_t *)v248 = (int32_t)v22;
            l.v249 = l.v247;
            l.v250 = l.v248;
            l.v251 = l.v27;
            l.v252 = l.v18;
            l.v253 = l.v16;
            l.v4 = (0_i64 as i8);
            l.v5 = l.v248;
            l.v6 = l.v27;
            l.v7 = l.v18;
            l.v8 = 4_i64;
            return Some(if (l.v16 != l.v245) { 163 } else { 189 });
        }
        163 => {
            l.v254 = l.v253;
            l.v255 = 1_i64;
            // unsigned char v256 = *(char *)v254;
            l.v257 = 0_i64;
            // unsigned char v267;
            return Some(if (0_i64 >= 0_i64) { 164 } else { 165 });
        }
        164 => {
            l.v260 = l.v251;
            l.v259 = l.v257;
            l.v258 = (l.v254.wrapping_add(1_i64));
            return Some(172);
        }
        165 => {
            l.v261 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v257.wrapping_rem(_d) } }) as u64);
            l.v262 = 0_i64;
            l.v263 = (l.v254.wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 166 } else { 167 });
        }
        166 => {
            l.v260 = l.v262;
            l.v259 = 0_i64;
            l.v258 = l.v263;
            return Some(171);
        }
        167 => {
            l.v264 = 0_i64;
            l.v265 = 0_i64;
            l.v266 = (l.v254.wrapping_add(3_i64));
            return Some(if (0_i64 < 240_i64) { 168 } else { 169 });
        }
        168 => {
            l.v260 = l.v264;
            l.v259 = 0_i64;
            l.v258 = l.v266;
            return Some(170);
        }
        169 => {
            // v267 = *(char *)v266;
            l.v260 = l.v264;
            l.v259 = 0_i64;
            l.v258 = (l.v254.wrapping_add(4_i64));
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v268 = l.v258;
            l.v269 = l.v250;
            l.v270 = l.v260;
            l.v271 = l.v252;
            return Some(if (l.v255 == l.v249) { 173 } else { 174 });
        }
        173 => {
            l.v272 = ((l.v245.wrapping_sub(l.v268)) as u64);
            l.v270 = 0_i64;
            // function_1dc630(&v249, v255, v270, 4, 4, v244);
            l.v269 = l.v248;
            l.v271 = 4_i64;
            return Some(174);
        }
        174 => {
            l.v273 = l.v271;
            l.v274 = l.v270;
            // *(int32_t *)(v269 + 4 * v255) = (int32_t)v259;
            l.v275 = (l.v255.wrapping_add(1_i64));
            l.v250 = l.v269;
            return Some(175);
        }
        175 => {
            return Some(if (l.v245 != l.v268) { 176 } else { 188 });
        }
        176 => {
            l.v254 = l.v268;
            l.v255 = l.v275;
            // v256 = *(char *)v254;
            l.v257 = 0_i64;
            return Some(if (0_i64 >= 0_i64) { 177 } else { 178 });
        }
        177 => {
            l.v260 = l.v274;
            l.v259 = l.v257;
            l.v258 = (l.v254.wrapping_add(1_i64));
            return Some(185);
        }
        178 => {
            l.v261 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v257.wrapping_rem(_d) } }) as u64);
            l.v262 = 0_i64;
            l.v263 = (l.v254.wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 179 } else { 180 });
        }
        179 => {
            l.v260 = l.v262;
            l.v259 = 0_i64;
            l.v258 = l.v263;
            return Some(184);
        }
        180 => {
            l.v264 = 0_i64;
            l.v265 = 0_i64;
            l.v266 = (l.v254.wrapping_add(3_i64));
            return Some(if (0_i64 < 240_i64) { 181 } else { 182 });
        }
        181 => {
            l.v260 = l.v264;
            l.v259 = 0_i64;
            l.v258 = l.v266;
            return Some(183);
        }
        182 => {
            // v267 = *(char *)v266;
            l.v260 = l.v264;
            l.v259 = 0_i64;
            l.v258 = (l.v254.wrapping_add(4_i64));
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v268 = l.v258;
            l.v269 = l.v250;
            l.v270 = l.v260;
            l.v271 = l.v273;
            return Some(if (l.v255 == l.v249) { 186 } else { 187 });
        }
        186 => {
            l.v272 = ((l.v245.wrapping_sub(l.v268)) as u64);
            l.v270 = 0_i64;
            // function_1dc630(&v249, v255, v270, 4, 4, v244);
            l.v269 = l.v248;
            l.v271 = 4_i64;
            return Some(187);
        }
        187 => {
            l.v273 = l.v271;
            l.v274 = l.v270;
            // *(int32_t *)(v269 + 4 * v255) = (int32_t)v259;
            l.v275 = (l.v255.wrapping_add(1_i64));
            l.v250 = l.v269;
            return Some(175);
        }
        188 => {
            l.v4 = (0_i64 as i8);
            l.v5 = l.v248;
            l.v6 = l.v274;
            l.v7 = l.v273;
            l.v8 = 0_i64;
            return Some(189);
        }
        189 => {
            return Some(88);
        }
        190 => {
            return Some(191);
        }
        191 => {
            panic!("capacity overflow");
            l.v27 = l.v26;
            l.v24 = l.v23;
            l.v22 = l.v21;
            l.v18 = l.v17;
            l.v20 = l.v19;
            l.v12 = l.v11;
            l.v14 = l.v13;
            l.v16 = l.v15;
            return Some(156);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(if (l.v49 != 0_i64) { 194 } else { 195 });
        }
        194 => {
            // free((int64_t *)8);
            l.v2 = l.v47;
            return Some(195);
        }
        195 => {
            // *(int64_t *)(v1 + 16) = result;
            // __asm_movups(*(int128_t *)&v2, __asm_movups_97(0));
            return Some(if (l.v51 == 0_i64) { 196 } else { 199 });
        }
        196 => {
            return Some(if ((l.v52 as i64) != 0_i64) { 197 } else { 198 });
        }
        197 => {
            l.v53 = l.v2;
            // free((int64_t *)v53);
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v2 = l.v54;
            return Some(if ((l.v55 as i64) == 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part5(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            // free((int64_t *)v54);
            l._ret = 0_i64;
            return None;
        }
        201 => {
            return Some(202);
        }
        202 => {
            l._ret = l.result;
            return None;
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v56 = l.v57;
            return Some(206);
        }
        205 => {
            return Some(206);
        }
        206 => {
            // unsigned char v58 = *(char *)(v56 + v59);
            l.v60 = 0_i64;
            l.v61 = (l.v60.wrapping_add(4294967231_i64));
            // unsigned char v62 = 32 * (char)((char)v61 < 26) | v58;
            // *(char *)(v56 + v63) = v62;
            l.v64 = (l.v56.wrapping_add(1_i64));
            l.v56 = l.v64;
            return Some(if (l.size2 != l.v64) { 207 } else { 209 });
        }
        207 => {
            return Some(206);
        }
        208 => {
            return Some(211);
        }
        209 => {
            l.v65 = l.v60;
            l.v66 = 0_i64;
            l.v67 = l.v68;
            l.v69 = l.v63;
            return Some(212);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(if (l.size2 >= 25_i64) { 213 } else { 215 });
        }
        213 => {
            l.v91 = l.v2;
            l.v90 = l.v67;
            l.v83 = l.v65;
            l.v87 = l.v66;
            l.v82 = l.v69;
            l.v77 = l.v67;
            l.v80 = l.v69;
            return Some(256);
        }
        214 => {
            return Some(253);
        }
        215 => {
            l.v93 = 0_i64;
            return Some(if (l.size2 < 16_i64) { 216 } else { 246 });
        }
        216 => {
            return Some(if (l.size2 < 8_i64) { 217 } else { 231 });
        }
        217 => {
            return Some(if (l.size2 < 4_i64) { 218 } else { 228 });
        }
        218 => {
            return Some(if (l.size2 != 1_i64) { 219 } else { 221 });
        }
        219 => {
            l.v94 = 0_i64;
            l.v73 = 0_i64;
            l.v92 = 0_i64;
            return Some(340);
        }
        220 => {
            return Some(227);
        }
        221 => {
            l.v95 = 0_i64;
            l.v88 = 0_i64;
            l.v75 = l.v67;
            l.v78 = l.v69;
            l.v71 = l.v93;
            l.v72 = l.v95;
            l.v89 = 0_i64;
            l.v85 = l.v65;
            l.v86 = l.v66;
            l.v76 = l.v67;
            l.v79 = l.v69;
            l.v70 = l.v93;
            l.v74 = l.v95;
            return Some(if (l.v67 < 25_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(298);
        }
        223 => {
            return Some(226);
        }
        224 => {
            return Some(328);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(230);
        }
        228 => {
            l.v96 = 0_i64;
            l.v94 = l.v96;
            l.v73 = 0_i64;
            l.v92 = 0_i64;
            return Some(340);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(245);
        }
        231 => {
            l.v97 = 0_i64;
            return Some(if (l.size2 != 8_i64) { 232 } else { 238 });
        }
        232 => {
            l.v98 = 0_i64;
            l.v99 = (l.v98.wrapping_neg());
            l.v100 = 0_i64;
            l.v88 = l.v100;
            l.v75 = l.v67;
            l.v78 = l.v69;
            l.v71 = l.v93;
            l.v72 = l.v97;
            l.v89 = l.v100;
            l.v85 = 0_i64;
            l.v86 = l.v66;
            l.v76 = l.v67;
            l.v79 = l.v69;
            l.v70 = l.v93;
            l.v74 = l.v97;
            return Some(if (l.v67 < 25_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(298);
        }
        234 => {
            return Some(237);
        }
        235 => {
            return Some(328);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(244);
        }
        238 => {
            l.v88 = 0_i64;
            l.v75 = l.v67;
            l.v78 = l.v69;
            l.v71 = l.v93;
            l.v72 = l.v97;
            l.v89 = 0_i64;
            l.v85 = l.v65;
            l.v86 = l.v66;
            l.v76 = l.v67;
            l.v79 = l.v69;
            l.v70 = l.v93;
            l.v74 = l.v97;
            return Some(if (l.v67 < 25_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(298);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part6(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(243);
        }
        241 => {
            return Some(328);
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
            return Some(252);
        }
        246 => {
            l.v81 = 0_i64;
            l.v84 = l.v65;
            return Some(if (l.size2 != 16_i64) { 247 } else { 249 });
        }
        247 => {
            l.v101 = 0_i64;
            l.v81 = 0_i64;
            l.v84 = 0_i64;
            return Some(268);
        }
        248 => {
            return Some(251);
        }
        249 => {
            return Some(268);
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
            l.v2 = l.v102;
            l.v57 = l.v103;
            l.v68 = 0_i64;
            return Some(204);
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v104 = 0_i64;
            return Some(if (l.v104 == 0_i64) { 257 } else { 259 });
        }
        257 => {
            return None;
        }
        258 => {
            return Some(265);
        }
        259 => {
            l.v105 = 0_i64;
            l.v2 = l.v91;
            l.v88 = l.size2;
            l.v75 = l.v105;
            l.v78 = l.v82;
            l.v71 = l.v87;
            l.v72 = l.v104;
            l.v89 = l.size2;
            l.v85 = l.v83;
            l.v86 = l.v87;
            l.v76 = l.v105;
            l.v79 = l.v82;
            l.v70 = l.v87;
            l.v74 = l.v104;
            return Some(if (l.v90 < 25_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(298);
        }
        261 => {
            return Some(264);
        }
        262 => {
            return Some(328);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v106 = 0_i64;
            l.v107 = l.v108;
            return Some(288);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v135 = 0_i64;
            l.v136 = 0_i64;
            l.v137 = 0_i64;
            l.v88 = l.v136;
            l.v75 = l.v67;
            l.v78 = l.v69;
            l.v71 = l.v137;
            l.v72 = l.v135;
            l.v89 = l.v136;
            l.v85 = l.v84;
            l.v86 = 0_i64;
            l.v76 = l.v67;
            l.v79 = l.v69;
            l.v70 = l.v137;
            l.v74 = l.v135;
            return Some(if (l.v67 >= 25_i64) { 269 } else { 271 });
        }
        269 => {
            return Some(328);
        }
        270 => {
            return Some(273);
        }
        271 => {
            return Some(298);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v138 = (l.v139.wrapping_add(l.v59));
            l.v140 = (0_i64 as i128);
            l.v141 = (0_i64 as i128);
            l.v142 = (0_i64 as i128);
            l.v143 = (0_i64 as i128);
            l.v144 = (0_i64 as i128);
            l.v145 = (0_i64 as i128);
            l.v146 = (0_i64 as i128);
            l.v147 = (0_i64 as i128);
            l.v148 = (0_i64 as i128);
            l.v149 = (0_i64 as i128);
            l.v150 = (0_i64 as i128);
            l.v151 = (0_i64 as i128);
            l.v152 = (0_i64 as i128);
            l.v153 = (0_i64 as i128);
            l.v154 = 0_i64;
            l.v155 = (l.v139.wrapping_add(l.v63));
            // *(int128_t *)v155 = (int128_t)v154;
            // *(int128_t *)(v155 + 16) = (int128_t)__asm_movdqu_95(v153);
            l.v156 = (l.v139.wrapping_add(32_i64));
            l.v139 = l.v156;
            return Some(if (l.v157 != l.v156) { 275 } else { 277 });
        }
        275 => {
            return Some(274);
        }
        276 => {
            return Some(287);
        }
        277 => {
            l.v91 = l.v102;
            l.v90 = l.size2;
            l.v83 = l.v156;
            l.v87 = l.v59;
            l.v82 = l.v63;
            l.v77 = l.v158;
            l.v80 = l.v159;
            return Some(if (l.size2 == l.v157) { 278 } else { 280 });
        }
        278 => {
            return Some(256);
        }
        279 => {
            return Some(286);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part7(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v103 = l.v157;
            l.v108 = l.v157;
            return Some(if (0_i64 == 0_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(254);
        }
        282 => {
            return Some(285);
        }
        283 => {
            return Some(266);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            l.v111 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v107 + v63), v112);
            l.v113 = (l.v107.wrapping_add(8_i64));
            l.v107 = l.v113;
            return Some(if (l.v106 != l.v113) { 289 } else { 291 });
        }
        289 => {
            return Some(288);
        }
        290 => {
            return Some(297);
        }
        291 => {
            l.v114 = 0_i64;
            l.v2 = l.v102;
            l.v57 = l.v106;
            l.v68 = l.v114;
            l.v65 = l.v113;
            l.v66 = l.v59;
            l.v67 = l.v114;
            l.v69 = l.v63;
            return Some(if (l.size2 != l.v106) { 292 } else { 294 });
        }
        292 => {
            return Some(204);
        }
        293 => {
            return Some(296);
        }
        294 => {
            return Some(212);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v115 = (l.v75 as u64);
            l.v116 = 0_i64;
            return Some(if ((l.v115 as i64) < 16_i64) { 299 } else { 321 });
        }
        299 => {
            return Some(if ((l.v115 as i64) < 8_i64) { 300 } else { 314 });
        }
        300 => {
            return Some(if ((l.v115 as i64) < 4_i64) { 301 } else { 311 });
        }
        301 => {
            return Some(if ((l.v115 as i64) < 2_i64) { 302 } else { 308 });
        }
        302 => {
            l.v124 = l.v88;
            l.v123 = 0_i64;
            l.v120 = 0_i64;
            l.v121 = l.v78;
            l.v117 = l.v71;
            l.v118 = l.v72;
            l.v119 = l.v116;
            return Some(if ((l.v115 as i64) != 1_i64) { 303 } else { 305 });
        }
        303 => {
            return Some(334);
        }
        304 => {
            return Some(307);
        }
        305 => {
            l.v124 = l.v88;
            l.v123 = 0_i64;
            l.v120 = 0_i64;
            l.v121 = l.v78;
            l.v117 = l.v71;
            l.v118 = l.v72;
            l.v119 = l.v116;
            return Some(334);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(310);
        }
        308 => {
            l.v128 = (0_i64 as u16);
            l.v122 = 0_i64;
            l.v125 = 0_i64;
            return Some(350);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(313);
        }
        311 => {
            l.v129 = (0_i64 as u32);
            l.v122 = 0_i64;
            l.v125 = 0_i64;
            return Some(350);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(320);
        }
        314 => {
            l.v130 = l.v2;
            l.v131 = 0_i64;
            l.v124 = l.v88;
            l.v123 = l.v131;
            l.v120 = 0_i64;
            l.v121 = l.v78;
            l.v117 = l.v71;
            l.v118 = l.v72;
            l.v119 = l.v116;
            return Some(if ((l.v115 as i64) == 8_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(334);
        }
        316 => {
            return Some(319);
        }
        317 => {
            l.v124 = l.v88;
            l.v123 = l.v131;
            l.v120 = 0_i64;
            l.v121 = l.v78;
            l.v117 = l.v71;
            l.v118 = l.v72;
            l.v119 = l.v116;
            return Some(334);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x1171540 | source=crates/kr-ui/src/domapi.rs:91 | blocks=320..352
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1171540_part8(l: &mut Locals1171540, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(327);
        }
        321 => {
            l.v127 = l.v2;
            l.v126 = 0_i64;
            return Some(if ((l.v115 as i64) != 16_i64) { 322 } else { 324 });
        }
        322 => {
            l.v126 = 0_i64;
            return Some(346);
        }
        323 => {
            return Some(326);
        }
        324 => {
            return Some(346);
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
            l.v132 = l.v76;
            l.v133 = 0_i64;
            l.v124 = l.v89;
            l.v123 = l.v133;
            l.v120 = l.v132;
            l.v121 = l.v79;
            l.v117 = l.v70;
            l.v118 = l.v74;
            l.v119 = l.v86;
            return Some(if (l.v133 == 0_i64) { 329 } else { 331 });
        }
        329 => {
            return None;
        }
        330 => {
            return Some(333);
        }
        331 => {
            return Some(334);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(if ((l.v3 as i64) == 0_i64) { 335 } else { 337 });
        }
        335 => {
            // function_1e3eb0((int64_t *)&v3);
            return Some(348);
        }
        336 => {
            return Some(339);
        }
        337 => {
            return Some(348);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v134 = (l.v92 | l.v73);
            l.v88 = 0_i64;
            l.v75 = l.v67;
            l.v78 = l.v69;
            l.v71 = l.v93;
            l.v72 = l.v134;
            l.v89 = 0_i64;
            l.v85 = 0_i64;
            l.v86 = l.v66;
            l.v76 = l.v67;
            l.v79 = l.v69;
            l.v70 = l.v93;
            l.v74 = l.v134;
            return Some(if (l.v67 < 25_i64) { 341 } else { 343 });
        }
        341 => {
            return Some(298);
        }
        342 => {
            return Some(345);
        }
        343 => {
            return Some(328);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v124 = l.v88;
            l.v123 = 0_i64;
            l.v120 = 0_i64;
            l.v121 = l.v78;
            l.v117 = l.v71;
            l.v118 = l.v72;
            l.v119 = 0_i64;
            return Some(334);
        }
        347 => {
            return Some(348);
        }
        348 => {
            // *(int64_t *)8 = v118;
            // *(int64_t *)16 = v124;
            // *(int64_t *)24 = v117;
            // *(int64_t *)32 = v123;
            // *(int64_t *)40 = v120;
            // *(int64_t *)48 = v119;
            // free((int64_t *)v121);
            l.v2 = l.v46;
            l.v50 = 1_i64;
            return Some(19);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v124 = l.v88;
            l.v123 = (l.v125 | l.v122);
            l.v120 = 0_i64;
            l.v121 = l.v78;
            l.v117 = l.v71;
            l.v118 = l.v72;
            l.v119 = l.v116;
            return Some(334);
        }
        351 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1171540 | size=4115B | source=crates/kr-ui/src/domapi.rs:91
// attributed_module=kr_ui::domapi | attr_crate=kr-ui | attr_source=crates/kr-ui/src/domapi.rs:91 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1171540(a1: i64, a2: u64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64, a8: i64, a9: i64) -> i64 {
    let mut l = Locals1171540 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        result: 0_i64,
        result2: 0_i64,
        size: 0_i32,
        size2: 0_i64,
        size3: 0_i64,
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
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_u64,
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
        v128: 0_u16,
        v129: 0_u32,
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
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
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
        v164: 0_u64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_u64,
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
        v187: 0_u64,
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
        v210: 0_u32,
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
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_u64,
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
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_u64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_u64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v29: 0_i64,
        v3: 0_i128,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v4: 0_i8,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_u64,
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
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i8,
        v56: 0_i64,
        v57: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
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
            0 => sub_1171540_part0(&mut l, _pc),
            1 => sub_1171540_part1(&mut l, _pc),
            2 => sub_1171540_part2(&mut l, _pc),
            3 => sub_1171540_part3(&mut l, _pc),
            4 => sub_1171540_part4(&mut l, _pc),
            5 => sub_1171540_part5(&mut l, _pc),
            6 => sub_1171540_part6(&mut l, _pc),
            7 => sub_1171540_part7(&mut l, _pc),
            8 => sub_1171540_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x116dcd0 | size=2663B | source=crates/kr-ui/src/domapi.rs:324
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_116dcd0(a1: i64, a2: u64, a3: i64, size: i64, data3: i64, n: u64) -> i64 {
    let mut data: i64 = 0_i64;
    let mut data2: i64 = 0_i64;
    let mut mem: Vec<u8> = Vec::new();
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v103: i64 = 0_i64;
    let mut v104: i64 = 0_i64;
    let mut v105: i64 = 0_i64;
    let mut v106: i64 = 0_i64;
    let mut v107: i64 = 0_i64;
    let mut v108: i64 = 0_i64;
    let mut v109: i32 = 0_i32;
    let mut v11: i64 = 0_i64;
    let mut v110: i64 = 0_i64;
    let mut v111: i64 = 0_i64;
    let mut v112: i64 = 0_i64;
    let mut v113: i64 = 0_i64;
    let mut v114: i64 = 0_i64;
    let mut v115: i64 = 0_i64;
    let mut v116: i64 = 0_i64;
    let mut v117: i64 = 0_i64;
    let mut v118: i8 = 0_i8;
    let mut v119: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v120: i64 = 0_i64;
    let mut v121: i64 = 0_i64;
    let mut v122: i64 = 0_i64;
    let mut v123: i64 = 0_i64;
    let mut v124: i64 = 0_i64;
    let mut v125: i64 = 0_i64;
    let mut v126: i64 = 0_i64;
    let mut v127: i64 = 0_i64;
    let mut v128: u32 = 0_u32;
    let mut v129: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v131: i64 = 0_i64;
    let mut v132: i64 = 0_i64;
    let mut v133: i64 = 0_i64;
    let mut v134: i64 = 0_i64;
    let mut v135: i64 = 0_i64;
    let mut v136: i32 = 0_i32;
    let mut v137: i64 = 0_i64;
    let mut v138: i64 = 0_i64;
    let mut v139: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v140: i64 = 0_i64;
    let mut v141: u64 = 0_u64;
    let mut v142: u64 = 0_u64;
    let mut v143: i64 = 0_i64;
    let mut v144: i64 = 0_i64;
    let mut v145: i32 = 0_i32;
    let mut v146: i64 = 0_i64;
    let mut v147: i32 = 0_i32;
    let mut v148: i64 = 0_i64;
    let mut v149: i64 = 0_i64;
    let mut v15: i32 = 0_i32;
    let mut v16: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v18: i64 = 0_i64;
    let mut v19: u64 = 0_u64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i32 = 0_i32;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i8 = 0_i8;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i128 = 0_i128;
    let mut v73: i128 = 0_i128;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i64 = 0_i64;
    let mut v83: i64 = 0_i64;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i64 = 0_i64;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab116de60,
        Lab116de70,
        Lab116dee3,
        Lab116de3e,
        Lab116deee,
        Lab116de5b,
        Lab116e713,
        Lab116e72b,
        Lab116e284,
        Lab116e410,
        Lab116e2d0,
        Lab116e278,
        Lab116e46b,
        Lab116e6c3,
        Lab116e483,
        Lab116e6e8,
        Lab116e3a3,
        Lab116e4c2,
        Lab116e6ae,
        Lab116e0ac,
        Lab116e079,
        Lab116e3e8,
        Lab116e219,
        Lab116e3f2,
        Lab116e3e3,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                if (size < 0_i64) {
                    panic!("capacity overflow");
                }
                v1 = 0_i64;
                v2 = a3;
                v3 = 1_i64;
                v4 = (a2 as i64);
                v5 = a1;
                if (size == 0_i64) {
                    { _block = CfgBlock::Lab116de60; continue; }
                } else {
                    mem = vec![0u8; (size as usize).min(65536)];
                    if mem.is_empty() {
                        panic!("allocation failed");
                        v9 = size;
                        v10 = 1_i64;
                        { _block = CfgBlock::Lab116de3e; continue; }
                    } else {
                        v6 = a3;
                        v9 = 0_i64;
                        v7 = (mem.len() as i64);
                        v10 = size;
                        if (size >= 8_i64) {
                            v8 = 0_i64;
                        } else {
                            { _block = CfgBlock::Lab116de3e; continue; }
                        }
                    }
                }
                _block = CfgBlock::Lab116de60;
                continue;
            }
            CfgBlock::Lab116de60 => {
                v11 = 0_i64;
                v12 = v3;
                v13 = v1;
                if (0_i64 != 0_i64) {
                    // function_1dd903(v5, v4, v2, v13, data3);
                    if (size != 2_i64) {
                        { _block = CfgBlock::Lab116de70; continue; }
                    } else {
                        { _block = CfgBlock::Lab116dee3; continue; }
                    }
                } else {
                    if (size == 2_i64) {
                        { _block = CfgBlock::Lab116dee3; continue; }
                    } else {
                        { _block = CfgBlock::Lab116de70; continue; }
                    }
                }
                _block = CfgBlock::Lab116de70;
                continue;
            }
            CfgBlock::Lab116de70 => {
                v14 = v2;
                if (size == 5_i64) {
                    data = v12;
                    if (0_i64 == 0_i64) {
                        // function_116e740(a1, v11, data3, n);
                        // free((int64_t *)v12);
                        return 0_i64;
                    }
                    v15 = (0_i64 as i32);
                    v14 = 5_i64;
                    if ((v15 as i64) == 0_i64) {
                        // function_116f380(a1, v11, data3, n);
                        // free((int64_t *)v12);
                        return 0_i64;
                    }
                }
                { _block = CfgBlock::Lab116deee; continue; }
                _block = CfgBlock::Lab116dee3;
                continue;
            }
            CfgBlock::Lab116dee3 => {
                v14 = v2;
                if (0_i64 == 0_i64) {
                    v140 = 0_i64;
                    v141 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_rem(_d) } }) as u64);
                    v142 = (0_i64 as u64);
                    v20 = (v142 as i64);
                    v21 = (v141 as i64);
                    if ((v142 as i64) > (v141 as i64)) {
                        v143 = 0_i64;
                        v144 = 0_i64;
                        v145 = (0_i64 as i32);
                        v146 = (v144.wrapping_add(1760_i64));
                        v147 = (v140 as i32);
                        v148 = 0_i64;
                        if (0_i64 != 0_i64) {
                            v148 = 1_i64;
                            if ((v145 as i64) == (v147 as i64)) {
                                // free((int64_t *)v12);
                                return 0_i64;
                            }
                        }
                        // *(int32_t *)v146 = 1;
                        // *(int32_t *)(v144 + 1764) = v147;
                        v149 = 0_i64;
                        // function_11505f0(v149, v148, v145, 1, v140 & 0xffffffff);
                        // function_114d430(v149, v11, 34, 1);
                        // function_114d830(a1, v11);
                        // free((int64_t *)v12);
                        return 0_i64;
                    }
                    { _block = CfgBlock::Lab116e713; continue; }
                } else {
                    { _block = CfgBlock::Lab116deee; continue; }
                }
                _block = CfgBlock::Lab116de3e;
                continue;
            }
            CfgBlock::Lab116de3e => {
                // unsigned char v150 = *(char *)(v9 + v6);
                v64 = 0_i64;
                v65 = (v64.wrapping_add(4294967231_i64));
                // unsigned char v66 = 32 * (char)((char)v65 < 26) | v150;
                // *(char *)(v7 + v9) = v66;
                v63 = v10;
                { _block = CfgBlock::Lab116de5b; continue; }
                _block = CfgBlock::Lab116deee;
                continue;
            }
            CfgBlock::Lab116deee => {
                v16 = 0_i64;
                v17 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_rem(_d) } }) as u64);
                v18 = 0_i64;
                v19 = (0_i64 as u64);
                v20 = (v19 as i64);
                v21 = (v17 as i64);
                // unsigned char v48;
                if ((v19 as i64) > (v17 as i64)) {
                    v35 = 0_i64;
                    v36 = 0_i64;
                    v37 = 0_i64;
                    v38 = 0_i64;
                    v39 = 0_i64;
                    v40 = v39;
                    v41 = 0_i64;
                    v42 = 0_i64;
                    v49 = v41;
                    v50 = v38;
                    if (v41 >= 3_i64) {
                        v50 = 0_i64;
                        v49 = 0_i64;
                    }
                    v43 = 0_i64;
                    v44 = (v16 as i32);
                    v51 = 0_i64;
                    v28 = (v50.wrapping_sub(32_i64));
                    while (v51 != 0_i64) {
                        v52 = (v28.wrapping_add(32_i64));
                        v53 = (v51.wrapping_sub(32_i64));
                        v51 = v53;
                        if (0_i64 == (v44 as i64)) {
                            v46 = (v28.wrapping_add(63_i64));
                            v47 = (0_i64 as i8);
                            // v48 = v47 + 64;
                            if ((v47 as i64) < 216_i64) {
                                v54 = (v28.wrapping_add(40_i64));
                                v22 = v54;
                                data2 = v54;
                                v32 = v53;
                                v30 = v38;
                                v23 = v54;
                                if (0_i64 != (n as i64)) {
                                    { _block = CfgBlock::Lab116e0ac; continue; }
                                } else {
                                    { _block = CfgBlock::Lab116e079; continue; }
                                }
                            } else {
                                v55 = (v28.wrapping_add(40_i64));
                                v32 = v53;
                                v30 = v38;
                                v23 = v55;
                                if (0_i64 == (n as i64)) {
                                    data2 = 0_i64;
                                    v22 = v55;
                                    { _block = CfgBlock::Lab116e079; continue; }
                                } else {
                                    { _block = CfgBlock::Lab116e0ac; continue; }
                                }
                            }
                        }
                        v28 = v52;
                    }
                    if ((n as i64) >= 25_i64) {
                        v56 = 0_i64;
                        if (v56 == 0_i64) {
                            // function_1720b0(&g87);
                            return 0_i64;
                        }
                        v33 = (n as i64);
                        v27 = 0_i64;
                        v29 = v56;
                        v31 = 0_i64;
                        v24 = 0_i64;
                        v26 = v56;
                        { _block = CfgBlock::Lab116e284; continue; }
                    } else {
                        v45 = 0_i64;
                        if ((n as i64) < 16_i64) {
                            if ((n as i64) < 8_i64) {
                                if ((n as i64) < 4_i64) {
                                    if ((n as i64) < 2_i64) {
                                        v33 = 0_i64;
                                        v27 = v41;
                                        v29 = 0_i64;
                                        v31 = 0_i64;
                                        v24 = v45;
                                        v26 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } });
                                        { _block = CfgBlock::Lab116e284; continue; }
                                    } else {
                                        v25 = 0_i64;
                                        v34 = ({ let _d = 65536_i64; if _d == 0 { 0_i64 } else { v39.wrapping_rem(_d) } });
                                        { _block = CfgBlock::Lab116e278; continue; }
                                    }
                                } else {
                                    v25 = 0_i64;
                                    v34 = 0_i64;
                                    { _block = CfgBlock::Lab116e278; continue; }
                                }
                            } else {
                                v33 = 0_i64;
                                v27 = v41;
                                v29 = data3;
                                v31 = 0_i64;
                                v24 = v45;
                                v26 = v39;
                                if ((n as i64) != 8_i64) {
                                    v57 = 0_i64;
                                    v58 = (v57.wrapping_neg());
                                    v59 = 0_i64;
                                    v33 = v59;
                                    v27 = v41;
                                    v29 = 0_i64;
                                    v31 = v59;
                                    v24 = v45;
                                    v26 = v39;
                                }
                                { _block = CfgBlock::Lab116e284; continue; }
                            }
                        } else {
                            v60 = 0_i64;
                            if ((n as i64) != 16_i64) {
                                v60 = 0_i64;
                            }
                            v33 = 0_i64;
                            v27 = v41;
                            v29 = 0_i64;
                            v31 = v60;
                            v24 = 0_i64;
                            v26 = data3;
                            { _block = CfgBlock::Lab116e284; continue; }
                        }
                    }
                } else {
                    { _block = CfgBlock::Lab116e713; continue; }
                }
                _block = CfgBlock::Lab116de5b;
                continue;
            }
            CfgBlock::Lab116de5b => {
                v61 = v7;
                v62 = (v9.wrapping_add(1_i64));
                v9 = v62;
                v7 = v61;
                v10 = v63;
                v1 = v62;
                v2 = v64;
                v3 = v61;
                v4 = 0_i64;
                v5 = v63;
                if (v62 != size) {
                    { _block = CfgBlock::Lab116de3e; continue; }
                } else {
                    { _block = CfgBlock::Lab116de60; continue; }
                }
                v67 = v8;
                v68 = 0_i64;
                v69 = (0_i64 as i128);
                v70 = (0_i64 as i128);
                v71 = (0_i64 as i128);
                v72 = (0_i64 as i128);
                v73 = (0_i64 as i128);
                v74 = v67;
                v75 = v74;
                v76 = 0_i64;
                v77 = (0_i64 as i128);
                v78 = (0_i64 as i128);
                v79 = (0_i64 as i128);
                v80 = (0_i64 as i128);
                v81 = (0_i64 as i128);
                v83 = 0_i64;
                // __asm_movq(v83, v81);
                v84 = (v75.wrapping_add(8_i64));
                v74 = v84;
                v63 = size;
                while (v68 != v84) {
                    v75 = v74;
                    v76 = 0_i64;
                    v77 = (0_i64 as i128);
                    v78 = (0_i64 as i128);
                    v79 = (0_i64 as i128);
                    v80 = (0_i64 as i128);
                    v81 = (0_i64 as i128);
                    v83 = 0_i64;
                    // __asm_movq(v83, v81);
                    v84 = (v75.wrapping_add(8_i64));
                    v74 = v84;
                    v63 = size;
                }
                { _block = CfgBlock::Lab116de5b; continue; }
                _block = CfgBlock::Lab116e713;
                continue;
            }
            CfgBlock::Lab116e713 => {
                panic!("index out of bounds");
                // function_1720b0(&g87);
                _block = CfgBlock::Lab116e72b;
                continue;
            }
            CfgBlock::Lab116e72b => {
                return 0_i64;
                _block = CfgBlock::Lab116e284;
                continue;
            }
            CfgBlock::Lab116e284 => {
                if (v27 < 3_i64) {
                    v93 = v40;
                    v94 = v27;
                    v95 = v39;
                    v96 = v38;
                    if (v27 == 2_i64) {
                        // function_1df0a0(v38, v19, v31, v29, v39, v36, v33);
                        v96 = 0_i64;
                        v93 = v42;
                        v94 = 0_i64;
                        v95 = v42;
                    }
                    v97 = v93;
                    v98 = 0_i64;
                    // *(int32_t *)v98 = v44;
                    // *(int64_t *)(v98 + 8) = v26;
                    // *(int64_t *)(v98 + 16) = v33;
                    // *(int64_t *)(v98 + 24) = v24;
                    // *v97 = *v97 + 1;
                    v99 = 0_i64;
                    v87 = v39;
                    v89 = v95;
                    v91 = v33;
                    v90 = v96;
                    v85 = v99;
                    v88 = v95;
                    v92 = v33;
                    v86 = v99;
                    if (0_i64 == (v44 as i64)) {
                        { _block = CfgBlock::Lab116e410; continue; }
                    } else {
                        { _block = CfgBlock::Lab116e2d0; continue; }
                    }
                } else {
                    v100 = v42;
                    v101 = 0_i64;
                    v102 = v101;
                    if (v101 == v27) {
                        // function_1df0a0(v38, v19, v31, v27, v39, v36, v33);
                        v102 = 0_i64;
                    }
                    v103 = 0_i64;
                    v104 = 0_i64;
                    // *(int32_t *)v104 = v44;
                    // *(int64_t *)(v104 + 8) = v26;
                    // *(int64_t *)(v104 + 16) = v33;
                    // *(int64_t *)(v104 + 24) = v24;
                    v105 = (v102.wrapping_add(1_i64));
                    // *v100 = v105;
                    v106 = 0_i64;
                    v87 = v39;
                    v89 = v105;
                    v91 = v103;
                    v90 = v33;
                    v85 = v106;
                    v88 = v105;
                    v92 = v103;
                    v86 = v106;
                    if (0_i64 == (v44 as i64)) {
                        { _block = CfgBlock::Lab116e410; continue; }
                    } else {
                        { _block = CfgBlock::Lab116e2d0; continue; }
                    }
                }
                _block = CfgBlock::Lab116e410;
                continue;
            }
            CfgBlock::Lab116e410 => {
                if (0_i64 == 0_i64) {
                    v109 = (0_i64 as i32);
                    if ((v109 as i64) == 0_i64) {
                        { _block = CfgBlock::Lab116e46b; continue; }
                    } else {
                        v108 = v88;
                        v107 = v86;
                        if (0_i64 != (v109 as i64)) {
                            { _block = CfgBlock::Lab116e6c3; continue; }
                        } else {
                            { _block = CfgBlock::Lab116e46b; continue; }
                        }
                    }
                } else {
                    // function_116fce0(v36, v19, v86, data3, n);
                    v108 = data3;
                    v107 = v86;
                    { _block = CfgBlock::Lab116e6c3; continue; }
                }
                _block = CfgBlock::Lab116e2d0;
                continue;
            }
            CfgBlock::Lab116e2d0 => {
                v110 = v85;
                v111 = v89;
                if (0_i64 != (v44 as i64)) {
                    if (0_i64 != (v44 as i64)) {
                        v112 = v91;
                        if (0_i64 != (v44 as i64)) {
                            { _block = CfgBlock::Lab116e3a3; continue; }
                        } else {
                            if (0_i64 != 0_i64) {
                                // function_1dd903(v90, v19, v112, v111, v87);
                                if (0_i64 == 0_i64) {
                                    { _block = CfgBlock::Lab116e3a3; continue; }
                                } else {
                                    { _block = CfgBlock::Lab116e6ae; continue; }
                                }
                            } else {
                                if (0_i64 != 0_i64) {
                                    { _block = CfgBlock::Lab116e6ae; continue; }
                                } else {
                                    { _block = CfgBlock::Lab116e3a3; continue; }
                                }
                            }
                        }
                    } else {
                        v113 = 0_i64;
                        v108 = v111;
                        v107 = v110;
                        if (0_i64 == 0_i64) {
                            // *v113 = 1;
                            // function_114d430(a1 + (int64_t)"M\v", v110, 34, v111);
                            // function_114d830(a1, v110);
                            v108 = v111;
                            v107 = v110;
                        }
                        { _block = CfgBlock::Lab116e6c3; continue; }
                    }
                } else {
                    // function_116f7a0(a1, v110, 1, v111);
                    v108 = v111;
                    v107 = v110;
                    { _block = CfgBlock::Lab116e6c3; continue; }
                }
                _block = CfgBlock::Lab116e278;
                continue;
            }
            CfgBlock::Lab116e278 => {
                v33 = 0_i64;
                v27 = v41;
                v29 = v34;
                v31 = data3;
                v24 = v45;
                v26 = (v34 | v25);
                { _block = CfgBlock::Lab116e284; continue; }
                _block = CfgBlock::Lab116e46b;
                continue;
            }
            CfgBlock::Lab116e46b => {
                v114 = 0_i64;
                if (v114 == 0_i64) {
                    { _block = CfgBlock::Lab116e483; continue; }
                } else {
                    v108 = v88;
                    v107 = v86;
                    if (0_i64 != 0_i64) {
                        { _block = CfgBlock::Lab116e6c3; continue; }
                    } else {
                        { _block = CfgBlock::Lab116e483; continue; }
                    }
                }
                _block = CfgBlock::Lab116e6c3;
                continue;
            }
            CfgBlock::Lab116e6c3 => {
                v115 = 0_i64;
                // function_114d430(a1 + (int64_t)"M\v", v115, 38, v108);
                result = 0_i64;
                { _block = CfgBlock::Lab116e6e8; continue; }
                _block = CfgBlock::Lab116e483;
                continue;
            }
            CfgBlock::Lab116e483 => {
                // function_116fe80(a1, v86, data3, n);
                v108 = (n as i64);
                v107 = v86;
                { _block = CfgBlock::Lab116e6c3; continue; }
                _block = CfgBlock::Lab116e6e8;
                continue;
            }
            CfgBlock::Lab116e6e8 => {
                if (size == 0_i64) {
                    return result;
                }
                // free((int64_t *)v12);
                return 0_i64;
                _block = CfgBlock::Lab116e3a3;
                continue;
            }
            CfgBlock::Lab116e3a3 => {
                if (0_i64 != (v44 as i64)) {
                    if (0_i64 == 0_i64) {
                        { _block = CfgBlock::Lab116e4c2; continue; }
                    } else {
                        v108 = v111;
                        v107 = v110;
                        if (0_i64 != (v44 as i64)) {
                            { _block = CfgBlock::Lab116e6c3; continue; }
                        } else {
                            { _block = CfgBlock::Lab116e4c2; continue; }
                        }
                    }
                } else {
                    // function_116f8a0(a1, v110, v112, v111);
                    v108 = v111;
                    v107 = v110;
                    { _block = CfgBlock::Lab116e6c3; continue; }
                }
                _block = CfgBlock::Lab116e4c2;
                continue;
            }
            CfgBlock::Lab116e4c2 => {
                // function_116f990(*v35, *v18, v110);
                v108 = v111;
                v107 = v110;
                { _block = CfgBlock::Lab116e6c3; continue; }
                _block = CfgBlock::Lab116e6ae;
                continue;
            }
            CfgBlock::Lab116e6ae => {
                // function_115b710(a1, v110, data3, n);
                v108 = (n as i64);
                v107 = v110;
                { _block = CfgBlock::Lab116e6c3; continue; }
                _block = CfgBlock::Lab116e0ac;
                continue;
            }
            CfgBlock::Lab116e0ac => {
                v116 = (v47 as i64);
                v117 = 0_i64;
                if ((n as i64) >= 25_i64) {
                    v129 = 0_i64;
                    if (v129 == 0_i64) {
                        { _block = CfgBlock::Lab116e72b; continue; }
                    } else {
                        // unsigned char v130 = *v46;
                        v121 = 0_i64;
                        v118 = (0_i64 as i8);
                        v122 = v129;
                        v123 = v117;
                        v126 = (n as i64);
                        v124 = data3;
                        v119 = (v28.wrapping_add(40_i64));
                        v120 = v32;
                        { _block = CfgBlock::Lab116e3e8; continue; }
                    }
                } else {
                    v127 = 0_i64;
                    if ((n as i64) < 16_i64) {
                        if ((n as i64) < 8_i64) {
                            if ((n as i64) < 4_i64) {
                                if ((n as i64) < 2_i64) {
                                    v131 = 0_i64;
                                    v121 = v116;
                                    v118 = ((v47 as i64) as i8);
                                    v122 = v131;
                                    v123 = v117;
                                    v126 = 0_i64;
                                    v124 = v132;
                                    v119 = v133;
                                    v120 = v127;
                                    { _block = CfgBlock::Lab116e3e8; continue; }
                                } else {
                                    { _block = CfgBlock::Lab116e3e3; continue; }
                                }
                            } else {
                                v128 = (0_i64 as u32);
                                { _block = CfgBlock::Lab116e3e3; continue; }
                            }
                        } else {
                            v121 = v116;
                            v118 = ((v47 as i64) as i8);
                            v122 = v116;
                            v123 = data3;
                            v126 = 0_i64;
                            v124 = v30;
                            v119 = v23;
                            v120 = v127;
                            if ((n as i64) == 8_i64) {
                                { _block = CfgBlock::Lab116e3e8; continue; }
                            } else {
                                v134 = 0_i64;
                                v135 = (v134.wrapping_neg());
                                v121 = v116;
                                v118 = ((v47 as i64) as i8);
                                v122 = v116;
                                v123 = 0_i64;
                                v126 = 0_i64;
                                v124 = v30;
                                v119 = v23;
                                v120 = v127;
                                { _block = CfgBlock::Lab116e3e8; continue; }
                            }
                        }
                    } else {
                        v125 = 0_i64;
                        if ((n as i64) != 16_i64) {
                            v125 = 0_i64;
                            { _block = CfgBlock::Lab116e219; continue; }
                        } else {
                            { _block = CfgBlock::Lab116e219; continue; }
                        }
                    }
                }
                _block = CfgBlock::Lab116e079;
                continue;
            }
            CfgBlock::Lab116e079 => {
                v136 = (0_i64 as i32);
                v32 = (n as i64);
                v30 = data2;
                v23 = v22;
                result = 0_i64;
                if ((v136 as i64) == 0_i64) {
                    { _block = CfgBlock::Lab116e6e8; continue; }
                } else {
                    { _block = CfgBlock::Lab116e0ac; continue; }
                }
                _block = CfgBlock::Lab116e3e8;
                continue;
            }
            CfgBlock::Lab116e3e8 => {
                v137 = v124;
                if ((v118 as i64) == -40_i64) {
                    v138 = 0_i64;
                    // free((int64_t *)v138);
                    v137 = v138;
                    { _block = CfgBlock::Lab116e3f2; continue; }
                } else {
                    { _block = CfgBlock::Lab116e3f2; continue; }
                }
                _block = CfgBlock::Lab116e219;
                continue;
            }
            CfgBlock::Lab116e219 => {
                v121 = v116;
                v118 = ((v47 as i64) as i8);
                v122 = v116;
                v123 = 0_i64;
                v126 = 0_i64;
                v124 = v125;
                v119 = v23;
                v120 = 0_i64;
                { _block = CfgBlock::Lab116e3e8; continue; }
                _block = CfgBlock::Lab116e3f2;
                continue;
            }
            CfgBlock::Lab116e3f2 => {
                // *(int64_t *)(v28 + 40) = v122;
                // *(int64_t *)(v28 + 48) = v126;
                // *(int64_t *)(v28 + 56) = v120;
                v139 = 0_i64;
                v87 = v121;
                v89 = v123;
                v91 = v126;
                v90 = v137;
                v85 = v139;
                v88 = v123;
                v92 = v126;
                v86 = v139;
                if (0_i64 != (v44 as i64)) {
                    { _block = CfgBlock::Lab116e2d0; continue; }
                } else {
                    { _block = CfgBlock::Lab116e410; continue; }
                }
                _block = CfgBlock::Lab116e3e3;
                continue;
            }
            CfgBlock::Lab116e3e3 => {
                v121 = v116;
                v118 = ((v47 as i64) as i8);
                v122 = 0_i64;
                v123 = v116;
                v126 = 0_i64;
                v124 = v30;
                v119 = v23;
                v120 = v127;
                { _block = CfgBlock::Lab116e3e8; continue; }
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x1172560 | size=2779B | source=crates/kr-ui/src/domapi.rs:324
// attributed_module=kr_ui::domapi | attr_crate=kr-ui | attr_source=crates/kr-ui/src/domapi.rs:831 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1172560(a1: i64, a2: u32, a3: i64, a4: u64, a5: i64, a6: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut mem2: i64 = 0_i64;
    let mut size: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: u32 = 0_u32;
    let mut v18: i64 = 0_i64;
    let mut v19: u64 = 0_u64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: u64 = 0_u64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i128 = 0_i128;
    let mut v68: i128 = 0_i128;
    let mut v69: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i64 = 0_i64;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i64 = 0_i64;
    let mut v82: i64 = 0_i64;
    let mut v83: i64 = 0_i64;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i64 = 0_i64;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab1172de8,
        Lab1172fd4,
        Lab11727d3,
        Lab1172ffe,
        Lab1172fe5,
        Lab11727dc,
        Lab1172ff2,
        Lab1172bac,
        Lab1172c60,
        Lab1172ddd,
        Lab1172ab0,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = 0_i64;
                // *v1 = *v1 + 1;
                v2 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_rem(_d) } });
                v3 = 0_i64;
                v4 = (0_i64 as u64);
                if ((v4 as i64) > v2) {
                    v9 = 0_i64;
                    v7 = 0_i64;
                    v8 = 0_i64;
                    v10 = 0_i64;
                    if (v10 == 0_i64) {
                        { _block = CfgBlock::Lab11727d3; continue; }
                    } else {
                        size = 0_i64;
                        mem = vec![0u8; (size as usize).min(65536)];
                        v6 = (a4 as i64);
                        v5 = size;
                        if mem.is_empty() {
                            { _block = CfgBlock::Lab1172ffe; continue; }
                        } else {
                            loop {
                            }
                        }
                    }
                } else {
                    panic!("index out of bounds");
                    { _block = CfgBlock::Lab1172fd4; continue; }
                }
                if ((v11 as i64) >= 384307168202282325_i64) {
                }
                if (v12 != 0_i64) {
                    { _block = CfgBlock::Lab11727d3; continue; }
                }
                _block = CfgBlock::Lab1172de8;
                continue;
            }
            CfgBlock::Lab1172de8 => {
                v14 = (0_i64 as u64);
                if ((v14 as i64) > -72057594037927937_i64) {
                    v16 = (a2 as i64);
                    // function_114d430(a1 + (int64_t)"M\v", v16, (int64_t)v17, v15);
                    return 0_i64;
                }
                v19 = (0_i64 as u64);
                if ((v19 as i64) < 3_i64) {
                    v26 = v18;
                    v27 = (v19 as i64);
                    v28 = v25;
                    v29 = v21;
                    if ((v19 as i64) == 2_i64) {
                        // function_1df0a0(v25, v7, v24, v15, v20, v21, 0);
                        v28 = 0_i64;
                        v26 = v15;
                        v27 = 0_i64;
                        v29 = 0_i64;
                    }
                    v30 = v26;
                    v31 = 0_i64;
                    // *(int32_t *)v31 = (int32_t)v29;
                    // *(int64_t *)(v31 + 8) = v23;
                    // *(int64_t *)(v31 + 16) = v20;
                    // *(int64_t *)(v31 + 24) = v14;
                    // *v30 = *v30 + 1;
                    v22 = v23;
                } else {
                    v32 = v15;
                    v33 = 0_i64;
                    v34 = v33;
                    v35 = v21;
                    if (v33 == (v19 as i64)) {
                        // function_1df0a0(v25, v7, v24, v19, v20, v21, 0);
                        v34 = 0_i64;
                        v35 = 0_i64;
                    }
                    v36 = 0_i64;
                    // *(int32_t *)v36 = (int32_t)v35;
                    // *(int64_t *)(v36 + 8) = v23;
                    // *(int64_t *)(v36 + 16) = v20;
                    // *(int64_t *)(v36 + 24) = v14;
                    v37 = (v34.wrapping_add(1_i64));
                    // *v32 = v37;
                    v22 = v37;
                }
                v16 = (a2 as i64);
                // function_114d430(a1 + (int64_t)"M\v", v16, (int64_t)v17, v22);
                return 0_i64;
                _block = CfgBlock::Lab1172fd4;
                continue;
            }
            CfgBlock::Lab1172fd4 => {
                v38 = (a4 as i64);
                v40 = 0_i64;
                v41 = v2;
                v43 = v42;
                { _block = CfgBlock::Lab1172fe5; continue; }
                _block = CfgBlock::Lab11727d3;
                continue;
            }
            CfgBlock::Lab11727d3 => {
                mem2 = 0_i64;
                { _block = CfgBlock::Lab11727dc; continue; }
                _block = CfgBlock::Lab1172ffe;
                continue;
            }
            CfgBlock::Lab1172ffe => {
                panic!("allocation failed");
                // function_1724b0(&g71, (int64_t *)35, (char (**)[76])&g77, (int64_t *)v6);
                // function_1720b0(&g95);
                return 0_i64;
                _block = CfgBlock::Lab1172fe5;
                continue;
            }
            CfgBlock::Lab1172fe5 => {
                panic!("allocation failed");
                v44 = v38;
                v45 = v40;
                v46 = 8_i64;
                v47 = v41;
                v48 = v43;
                { _block = CfgBlock::Lab1172ff2; continue; }
                _block = CfgBlock::Lab11727dc;
                continue;
            }
            CfgBlock::Lab11727dc => {
                v80 = 0_i64;
                v51 = 8_i64;
                v42 = v51;
                v39 = v80;
                if (mem2 == 0_i64) {
                    { _block = CfgBlock::Lab1172fd4; continue; }
                } else {
                    v17 = (0_i64 as u32);
                    // *(int64_t *)mem2 = 1;
                    // *(int64_t *)(mem2 + 8) = 1;
                    v81 = (mem2.wrapping_add(16_i64));
                    v82 = v51;
                    // memcpy: memcpy((int64_t *)v81, v82, (int32_t)v80);
                    v83 = v81;
                    v84 = 0_i64;
                    v85 = 0_i64;
                    // *v84 = v85;
                    v86 = (v8.wrapping_add(1888_i64));
                    if (v85 != 0_i64) {
                        v87 = (v8.wrapping_add(1896_i64));
                        v89 = v51;
                        v88 = v83;
                    } else {
                        v90 = 0_i64;
                        v91 = (v8.wrapping_add(1896_i64));
                        v92 = 0_i64;
                        // function_10be340(v90, v92);
                        v87 = v91;
                        v89 = v92;
                        v88 = v90;
                    }
                    // *v86 = mem2;
                    // *v87 = 0;
                    if (0_i64 != 0_i64) {
                        return 0_i64;
                    }
                    if (0_i64 != 0_i64) {
                        // function_1dd903(v88, v89, v80, 0, v2);
                    }
                    v62 = 0_i64;
                    v23 = v8;
                    v50 = 0_i64;
                    v20 = v2;
                    v13 = -72057594037927936_i64;
                    if (a3 == 0_i64) {
                        { _block = CfgBlock::Lab1172bac; continue; }
                    } else {
                        if ((a4 as i64) >= 25_i64) {
                            v93 = 0_i64;
                            v23 = v93;
                            v50 = 0_i64;
                            v20 = (a4 as i64);
                            v13 = a3;
                            if (v93 == 0_i64) {
                                // function_1720b0(&g95);
                                return 0_i64;
                            }
                            { _block = CfgBlock::Lab1172bac; continue; }
                        } else {
                            if ((a4 as i64) < 16_i64) {
                                if ((a4 as i64) < 8_i64) {
                                    if ((a4 as i64) < 4_i64) {
                                        if ((a4 as i64) < 2_i64) {
                                            v23 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } });
                                            v50 = 0_i64;
                                            v20 = 0_i64;
                                            v13 = -4611686018427387904_i64;
                                            { _block = CfgBlock::Lab1172bac; continue; }
                                        } else {
                                            v79 = 0_i64;
                                            v78 = 0_i64;
                                            v77 = ({ let _d = 65536_i64; if _d == 0 { 0_i64 } else { a3.wrapping_rem(_d) } });
                                            { _block = CfgBlock::Lab1172ab0; continue; }
                                        }
                                    } else {
                                        v94 = 0_i64;
                                        v79 = v94;
                                        v78 = 0_i64;
                                        v77 = 0_i64;
                                        { _block = CfgBlock::Lab1172ab0; continue; }
                                    }
                                } else {
                                    v23 = a3;
                                    v50 = 0_i64;
                                    v20 = 0_i64;
                                    v13 = -4611686018427387904_i64;
                                    if ((a4 as i64) != 8_i64) {
                                        v95 = 0_i64;
                                        v96 = (v95.wrapping_neg());
                                        v23 = a3;
                                        v50 = 0_i64;
                                        v20 = 0_i64;
                                        v13 = -4611686018427387904_i64;
                                    }
                                    { _block = CfgBlock::Lab1172bac; continue; }
                                }
                            } else {
                                v97 = 0_i64;
                                if ((a4 as i64) != 16_i64) {
                                    v97 = 0_i64;
                                }
                                v23 = a3;
                                v50 = 0_i64;
                                v20 = 0_i64;
                                v13 = 0_i64;
                                { _block = CfgBlock::Lab1172bac; continue; }
                            }
                        }
                    }
                }
                _block = CfgBlock::Lab1172ff2;
                continue;
            }
            CfgBlock::Lab1172ff2 => {
                panic!("index out of bounds");
                v6 = v44;
                v5 = v48;
                { _block = CfgBlock::Lab1172ffe; continue; }
                _block = CfgBlock::Lab1172bac;
                continue;
            }
            CfgBlock::Lab1172bac => {
                v49 = (0_i64 as u64);
                v44 = v50;
                v45 = (v49 as i64);
                v46 = v2;
                v47 = v20;
                v48 = v51;
                if ((v49 as i64) > v2) {
                    v24 = 0_i64;
                    v60 = (v24.wrapping_add(v7));
                    v57 = 0_i64;
                    v18 = v57;
                    v61 = 0_i64;
                    v15 = 0_i64;
                    v58 = v61;
                    if (v61 >= 3_i64) {
                        v58 = 0_i64;
                    }
                    v25 = 0_i64;
                    v21 = v62;
                    if (v58 == 0_i64) {
                        { _block = CfgBlock::Lab1172de8; continue; }
                    } else {
                        v59 = v25;
                        if (v61 >= 3_i64) {
                            v59 = 0_i64;
                        }
                        v52 = v59;
                        v55 = 0_i64;
                        while (0_i64 != 0_i64) {
                            v63 = (v55.wrapping_add(1_i64));
                            v21 = v62;
                            if (v58 == v63) {
                                { _block = CfgBlock::Lab1172de8; continue; }
                            }
                            // v52 += 32;
                            v55 = v63;
                        }
                        if (0_i64 == -40_i64) {
                            // free((int64_t *)*(int64_t *)(v52 + 8));
                            v56 = v55;
                            v54 = v62;
                            v53 = v61;
                            if ((v55.wrapping_add(1_i64)) < v58) {
                                { _block = CfgBlock::Lab1172c60; continue; }
                            } else {
                                { _block = CfgBlock::Lab1172ddd; continue; }
                            }
                        } else {
                            v56 = v55;
                            v54 = v62;
                            v53 = v61;
                            if ((v55.wrapping_add(1_i64)) >= v58) {
                                { _block = CfgBlock::Lab1172ddd; continue; }
                            } else {
                                { _block = CfgBlock::Lab1172c60; continue; }
                            }
                        }
                    }
                } else {
                    { _block = CfgBlock::Lab1172ff2; continue; }
                }
                _block = CfgBlock::Lab1172c60;
                continue;
            }
            CfgBlock::Lab1172c60 => {
                v64 = (v52.wrapping_add(32_i64));
                if (0_i64 != v62) {
                    v67 = (0_i64 as i128);
                    v68 = (0_i64 as i128);
                    v69 = 0_i64;
                    // __asm_movups(*(int128_t *)(v69 + 16), v68);
                    // __asm_movups(*(int128_t *)v69, v67);
                    v66 = (v55.wrapping_add(1_i64));
                    v65 = v62;
                } else {
                    v66 = v55;
                    v65 = v62;
                    if (0_i64 == -40_i64) {
                        // free((int64_t *)*(int64_t *)(v52 + 40));
                        v66 = v55;
                        v65 = 0_i64;
                    }
                }
                v70 = v65;
                v71 = v66;
                v72 = (v58.wrapping_add((-1_i64.wrapping_sub((v55.wrapping_sub(1_i64))))));
                v73 = v72;
                while (v72 != 0_i64) {
                    v74 = v64;
                    v75 = v70;
                    v76 = v71;
                    v64 = (v74.wrapping_add(32_i64));
                    if (0_i64 != v75) {
                        v67 = (0_i64 as i128);
                        v68 = (0_i64 as i128);
                        v69 = 0_i64;
                        // __asm_movups(*(int128_t *)(v69 + 16), v68);
                        // __asm_movups(*(int128_t *)v69, v67);
                        v66 = (v76.wrapping_add(1_i64));
                        v65 = v75;
                    } else {
                        v66 = v76;
                        v65 = v75;
                        if (0_i64 == -40_i64) {
                            // free((int64_t *)*(int64_t *)(v74 + 40));
                            v66 = v76;
                            v65 = 0_i64;
                        }
                    }
                    v70 = v65;
                    v71 = v66;
                    v72 = (v73.wrapping_sub(1_i64));
                    v73 = v72;
                }
                v56 = v71;
                v54 = v70;
                v53 = 0_i64;
                { _block = CfgBlock::Lab1172ddd; continue; }
                _block = CfgBlock::Lab1172ddd;
                continue;
            }
            CfgBlock::Lab1172ddd => {
                // *(int64_t *)(v53 >= 3 ? v15 : v57) = v56;
                v21 = v54;
                { _block = CfgBlock::Lab1172de8; continue; }
                _block = CfgBlock::Lab1172ab0;
                continue;
            }
            CfgBlock::Lab1172ab0 => {
                v23 = (v77 | v78);
                v50 = 0_i64;
                v20 = 0_i64;
                v13 = -4611686018427387904_i64;
                { _block = CfgBlock::Lab1172bac; continue; }
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=322 | chunks=9
#[allow(dead_code)]
struct Locals11750D0 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i8,
    data: i64,
    data2: i64,
    data3: i64,
    data4: i64,
    data5: i64,
    data6: i64,
    dest_mem: i64,
    mem: Vec<u8>,
    n: i32,
    n2: u64,
    result: i64,
    size: i32,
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
    v109: i64,
    v11: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i128,
    v116: i128,
    v117: i128,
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
    v129: i64,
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
    v141: i32,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i32,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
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
    v55: u64,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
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
    v74: u64,
    v75: i64,
    v76: i64,
    v77: u16,
    v78: u32,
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
    v90: u32,
    v91: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part0(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // function_1174ae0(&v1, a3, a4);
            l.v2 = 0_i64;
            return Some(if (l.a4 < 0_i64) { 1 } else { 2 });
        }
        1 => {
            panic!("capacity overflow");
            return Some(2);
        }
        2 => {
            l.dest_mem = l.v2;
            l.data6 = 1_i64;
            return Some(if (l.a4 == 0_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(48);
        }
        4 => {
            return Some(11);
        }
        5 => {
            l.size = (l.a4 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v4 = l.a4;
            return Some(if l.mem.is_empty() { 6 } else { 8 });
        }
        6 => {
            return Some(147);
        }
        7 => {
            return Some(10);
        }
        8 => {
            l.dest_mem = 0_i64;
            l.v3 = l.a4;
            l.data6 = (l.mem.len() as i64);
            return Some(48);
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
            l.v6 = (l.v5.wrapping_add(1_i64));
            l.v8 = (l.v7.wrapping_add(48_i64));
            l.v9 = l.v6;
            l.v11 = l.v10;
            return Some(if ((l.v12 as i64) == l.v6) { 13 } else { 15 });
        }
        13 => {
            return Some(149);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(58);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v20 = (0_i64 as i32);
            l.v10 = (l.v20 as i64);
            return Some(if ((l.v20 as i64) == 0_i64) { 18 } else { 24 });
        }
        18 => {
            // function_11759a0(v7);
            l.v26 = l.v17;
            l.v23 = l.v5;
            return Some(if ((l.v5.wrapping_add(1_i64)) >= (l.v12 as i64)) { 19 } else { 21 });
        }
        19 => {
            return Some(206);
        }
        20 => {
            return Some(23);
        }
        21 => {
            l.v25 = l.v17;
            l.v21 = l.v7;
            l.v22 = l.v5;
            l.v24 = ((l.v12 as i64).wrapping_add((-1_i64.wrapping_sub(l.v5))));
            return Some(212);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(12);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v28 = (l.v27.wrapping_sub(48_i64));
            l.v30 = l.v29;
            l.v32 = (l.v31.wrapping_add(48_i64));
            l.v33 = l.v28;
            l.v34 = l.v29;
            l.v36 = l.v35;
            return Some(if (l.v28 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(96);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(80);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v29 = l.v35;
            // unsigned char v44;
            return Some(if (0_i64 == 0_i64) { 32 } else { 46 });
        }
        32 => {
            l.v43 = (l.v31.wrapping_add(47_i64));
            // v44 = *v43;
            return Some(if (0_i64 < 216_i64) { 33 } else { 39 });
        }
        33 => {
            // unsigned char v45 = v44 + 64;
            l.v46 = (l.v31.wrapping_add(24_i64));
            l.v40 = l.v46;
            l.data5 = l.v46;
            l.v42 = l.v35;
            l.v41 = l.v46;
            return Some(if ((l.n2 as i64) != 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(250);
        }
        35 => {
            return Some(38);
        }
        36 => {
            return Some(300);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(45);
        }
        39 => {
            l.v47 = (l.v31.wrapping_add(24_i64));
            l.v42 = l.v35;
            l.v41 = l.v47;
            return Some(if (0_i64 == (l.n2 as i64)) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part1(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.data5 = 0_i64;
            l.v40 = l.v47;
            return Some(300);
        }
        41 => {
            return Some(44);
        }
        42 => {
            return Some(250);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(26);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v48 = l.a4;
            l.v49 = l.dest_mem;
            l.v50 = l.a4;
            l.v51 = l.a5;
            return Some(if ((l.a7 as i64) != 0_i64) { 49 } else { 52 });
        }
        49 => {
            l.v52 = 0_i64;
            l.v49 = l.v52;
            l.v50 = l.a4;
            l.v51 = l.a5;
            return Some(if (l.v52 == 0_i64) { 50 } else { 51 });
        }
        50 => {
            // function_1dc630(&v48, a4, 11, 1, 1, a6);
            l.v53 = (l.data6.wrapping_add(l.a4));
            // *(int64_t *)v53 = 0x74726f706d692120;
            // *(int32_t *)(v53 + 7) = 0x746e6174;
            l.v49 = 8390891584407281952_i64;
            l.v50 = (l.a4.wrapping_add(11_i64));
            l.v51 = 1_i64;
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v54 = l.v51;
            l.n2 = (l.v50 as u64);
            l.v55 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.a2 as i64).wrapping_rem(_d) } }) as u64);
            l.v56 = (0_i64 as u64);
            return Some(if ((l.v56 as i64) > (l.v55 as i64)) { 53 } else { 144 });
        }
        53 => {
            l.v73 = 0_i64;
            l.v67 = 0_i64;
            l.v68 = 0_i64;
            l.v12 = (0_i64 as u64);
            return Some(if ((l.n2 as i64) == 0_i64) { 54 } else { 75 });
        }
        54 => {
            l.v11 = l.v49;
            return Some(if ((l.v12 as i64) != 0_i64) { 55 } else { 73 });
        }
        55 => {
            l.v69 = 0_i64;
            l.v18 = (l.n as i64);
            l.data2 = l.data4;
            l.v8 = l.v69;
            l.v9 = 0_i64;
            return Some(56);
        }
        56 => {
            return Some(if true { 57 } else { 72 });
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v5 = l.v9;
            l.v7 = l.v8;
            // unsigned char v13 = *(char *)(v7 + 23);
            l.v14 = 0_i64;
            return Some(if (0_i64 < 216_i64) { 59 } else { 65 });
        }
        59 => {
            // unsigned char v15 = v13 + 64;
            l.v16 = 0_i64;
            l.v17 = l.v16;
            l.data = l.v7;
            l.v10 = l.v14;
            return Some(if (l.v16 != l.v18) { 60 } else { 62 });
        }
        60 => {
            return Some(12);
        }
        61 => {
            return Some(64);
        }
        62 => {
            return Some(17);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(71);
        }
        65 => {
            l.v19 = 0_i64;
            l.v10 = l.v14;
            return Some(if (l.v19 != l.v18) { 66 } else { 68 });
        }
        66 => {
            return Some(12);
        }
        67 => {
            return Some(70);
        }
        68 => {
            l.data = 0_i64;
            l.v17 = l.v19;
            return Some(17);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(56);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(149);
        }
        74 => {
            return Some(143);
        }
        75 => {
            return Some(if ((l.v12 as i64) == 0_i64) { 76 } else { 77 });
        }
        76 => {
            l.v34 = l.v67;
            l.v36 = (l.n as i64);
            return Some(95);
        }
        77 => {
            l.v35 = (l.n as i64);
            l.v30 = l.v67;
            l.v32 = 0_i64;
            l.v33 = 0_i64;
            return Some(78);
        }
        78 => {
            return Some(if true { 79 } else { 94 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part2(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v27 = l.v33;
            l.v31 = l.v32;
            l.v37 = l.v30;
            // unsigned char v38 = *(char *)(v31 + 23);
            return Some(if (0_i64 < 216_i64) { 81 } else { 87 });
        }
        81 => {
            // unsigned char v39 = v38 + 64;
            l.data3 = l.v31;
            l.v29 = l.v37;
            return Some(if (0_i64 != l.v35) { 82 } else { 84 });
        }
        82 => {
            return Some(26);
        }
        83 => {
            return Some(86);
        }
        84 => {
            return Some(31);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(93);
        }
        87 => {
            l.v29 = l.v37;
            return Some(if (0_i64 != l.v35) { 88 } else { 90 });
        }
        88 => {
            return Some(26);
        }
        89 => {
            return Some(92);
        }
        90 => {
            l.data3 = 0_i64;
            return Some(31);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(78);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v74 = (l.v36 as u64);
            return Some(if ((l.v74 as i64) >= 25_i64) { 97 } else { 102 });
        }
        97 => {
            l.v75 = 0_i64;
            l.v71 = l.v75;
            l.v72 = (l.v74 as i64);
            l.v66 = l.v34;
            return Some(if (l.v75 == 0_i64) { 98 } else { 100 });
        }
        98 => {
            // function_1720b0(&g91);
            // function_1720b0(&g92);
            l._ret = 0_i64;
            return None;
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(156);
        }
        101 => {
            return Some(142);
        }
        102 => {
            l.v70 = 0_i64;
            return Some(if ((l.v74 as i64) < 16_i64) { 103 } else { 137 });
        }
        103 => {
            return Some(if ((l.v74 as i64) < 8_i64) { 104 } else { 126 });
        }
        104 => {
            return Some(if ((l.v74 as i64) < 4_i64) { 105 } else { 123 });
        }
        105 => {
            return Some(if ((l.v74 as i64) < 2_i64) { 106 } else { 120 });
        }
        106 => {
            return Some(if ((l.v74 as i64) != 1_i64) { 107 } else { 113 });
        }
        107 => {
            l.v59 = l.v70;
            l.v64 = 0_i64;
            l.v57 = 0_i64;
            l.v60 = l.v70;
            l.v61 = 0_i64;
            l.v58 = 0_i64;
            return Some(if ((l.n2 as i64) < 25_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(162);
        }
        109 => {
            return Some(112);
        }
        110 => {
            return Some(184);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(119);
        }
        113 => {
            l.v76 = 0_i64;
            l.v59 = l.v70;
            l.v64 = l.v76;
            l.v57 = 0_i64;
            l.v60 = l.v70;
            l.v61 = l.v76;
            l.v58 = 0_i64;
            return Some(if ((l.n2 as i64) < 25_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(162);
        }
        115 => {
            return Some(118);
        }
        116 => {
            return Some(184);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(122);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part3(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v77 = (0_i64 as u16);
            l.v62 = 0_i64;
            l.v65 = 0_i64;
            return Some(202);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(125);
        }
        123 => {
            l.v78 = (0_i64 as u32);
            l.v62 = 0_i64;
            l.v65 = 0_i64;
            return Some(202);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(136);
        }
        126 => {
            l.v79 = 0_i64;
            l.v63 = l.v79;
            return Some(if ((l.v74 as i64) == 8_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(194);
        }
        128 => {
            return Some(135);
        }
        129 => {
            l.v80 = 0_i64;
            l.v59 = l.v70;
            l.v64 = l.v79;
            l.v57 = l.v80;
            l.v60 = l.v70;
            l.v61 = l.v79;
            l.v58 = l.v80;
            return Some(if ((l.n2 as i64) < 25_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(162);
        }
        131 => {
            return Some(134);
        }
        132 => {
            return Some(184);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(141);
        }
        137 => {
            l.v81 = 0_i64;
            return Some(if ((l.v74 as i64) != 16_i64) { 138 } else { 139 });
        }
        138 => {
            l.v81 = 0_i64;
            return Some(139);
        }
        139 => {
            l.v71 = 0_i64;
            l.v72 = 0_i64;
            l.v66 = 0_i64;
            return Some(156);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(146);
        }
        144 => {
            panic!("index out of bounds");
            l.v4 = l.v3;
            return Some(147);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            panic!("allocation failed");
            // function_1720b0(&g91);
            // function_1720b0(&g92);
            l._ret = 0_i64;
            return None;
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.result = l.v11;
            return Some(if (l.v48 != 0_i64) { 150 } else { 151 });
        }
        150 => {
            // free((int64_t *)data6);
            l.result = 0_i64;
            return Some(151);
        }
        151 => {
            return Some(if (l.v1 == 0_i64) { 152 } else { 154 });
        }
        152 => {
            l._ret = l.result;
            return None;
        }
        153 => {
            return Some(154);
        }
        154 => {
            // free((int64_t *)data4);
            l._ret = 0_i64;
            return None;
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v59 = l.v66;
            l.v64 = l.v71;
            l.v57 = l.v72;
            l.v60 = l.v66;
            l.v61 = l.v71;
            l.v58 = l.v72;
            return Some(if ((l.n2 as i64) < 25_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(162);
        }
        158 => {
            return Some(161);
        }
        159 => {
            return Some(184);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part4(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v82 = 0_i64;
            return Some(if ((l.n2 as i64) < 16_i64) { 163 } else { 179 });
        }
        163 => {
            return Some(if ((l.n2 as i64) < 8_i64) { 164 } else { 174 });
        }
        164 => {
            return Some(if ((l.n2 as i64) < 4_i64) { 165 } else { 171 });
        }
        165 => {
            return Some(if ((l.n2 as i64) != 1_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(204);
        }
        167 => {
            return Some(170);
        }
        168 => {
            // unsigned char v92 = *(char *)v91;
            l.v85 = 0_i64;
            l.v89 = 0_i64;
            l.v87 = l.v82;
            l.v86 = l.v93;
            l.v88 = l.v94;
            l.v84 = l.v54;
            l.v83 = l.v95;
            return Some(190);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(173);
        }
        171 => {
            l.v90 = (0_i64 as u32);
            return Some(204);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(178);
        }
        174 => {
            l.v96 = 0_i64;
            l.v85 = l.v96;
            l.v89 = 0_i64;
            l.v87 = l.v82;
            l.v86 = l.v59;
            l.v88 = l.v64;
            l.v84 = l.v54;
            l.v83 = l.v57;
            return Some(if ((l.n2 as i64) != 8_i64) { 175 } else { 176 });
        }
        175 => {
            l.v85 = l.v96;
            l.v89 = 0_i64;
            l.v87 = l.v82;
            l.v86 = l.v59;
            l.v88 = l.v64;
            l.v84 = l.v54;
            l.v83 = l.v57;
            return Some(176);
        }
        176 => {
            return Some(190);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(183);
        }
        179 => {
            l.v97 = 0_i64;
            return Some(if ((l.n2 as i64) != 16_i64) { 180 } else { 181 });
        }
        180 => {
            l.v97 = 0_i64;
            return Some(181);
        }
        181 => {
            l.v85 = 0_i64;
            l.v89 = 0_i64;
            l.v87 = 0_i64;
            l.v86 = l.v59;
            l.v88 = l.v64;
            l.v84 = l.v97;
            l.v83 = l.v57;
            return Some(190);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v98 = 0_i64;
            l.v85 = l.v98;
            l.v89 = (l.n2 as i64);
            l.v87 = l.v34;
            l.v86 = l.v60;
            l.v88 = l.v61;
            l.v84 = l.v54;
            l.v83 = l.v58;
            return Some(if (l.v98 == 0_i64) { 185 } else { 188 });
        }
        185 => {
            // function_1720b0(&g92);
            return Some(186);
        }
        186 => {
            l._ret = 0_i64;
            return None;
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(190);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v99 = 0_i64;
            return Some(if (l.v99 == 0_i64) { 191 } else { 192 });
        }
        191 => {
            // function_1e3eb0((int64_t *)(v67 + 1736));
            return Some(192);
        }
        192 => {
            l.v100 = 0_i64;
            l.v101 = 0_i64;
            // *(int64_t *)v101 = v88;
            // *(int64_t *)(v101 + 8) = v83;
            // *(int64_t *)(v101 + 16) = v86;
            // *(int64_t *)(v101 + 24) = v85;
            // *(int64_t *)(v101 + 32) = v89;
            // *(int64_t *)(v101 + 40) = v87;
            // *(int64_t *)(v67 + 1752) = v99 + 1;
            l.v102 = l.v100;
            l.v103 = l.v84;
            return Some(200);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v59 = l.v70;
            l.v64 = l.v63;
            l.v57 = 0_i64;
            l.v60 = l.v70;
            l.v61 = l.v63;
            l.v58 = 0_i64;
            return Some(if ((l.n2 as i64) >= 25_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(184);
        }
        196 => {
            return Some(199);
        }
        197 => {
            return Some(162);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part5(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v11 = 0_i64;
            return Some(149);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v63 = (l.v65 | l.v62);
            return Some(194);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v104 = 0_i64;
            l.v85 = 0_i64;
            l.v89 = 0_i64;
            l.v87 = l.v82;
            l.v86 = l.v59;
            l.v88 = l.v64;
            l.v84 = l.v54;
            l.v83 = l.v57;
            return Some(190);
        }
        205 => {
            return Some(206);
        }
        206 => {
            // *(int64_t *)(v67 + 1752) = v23;
            l.v102 = l.v26;
            l.v103 = l.v54;
            l.v11 = l.v67;
            return Some(if (l.v23 != (l.v12 as i64)) { 207 } else { 209 });
        }
        207 => {
            return Some(200);
        }
        208 => {
            return Some(211);
        }
        209 => {
            return Some(149);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v105 = l.v22;
            l.v106 = l.v21;
            l.v107 = l.v25;
            // unsigned char v108 = *(char *)(v106 + 71);
            return Some(if (0_i64 < 216_i64) { 213 } else { 215 });
        }
        213 => {
            // unsigned char v110 = v108 + 64;
            l.v109 = 0_i64;
            return Some(218);
        }
        214 => {
            return Some(217);
        }
        215 => {
            l.v109 = 0_i64;
            return Some(218);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v111 = (l.v106.wrapping_add(48_i64));
            return Some(if (l.v109 != l.v18) { 219 } else { 221 });
        }
        219 => {
            return Some(240);
        }
        220 => {
            return Some(239);
        }
        221 => {
            l.v114 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(240);
        }
        223 => {
            return Some(238);
        }
        224 => {
            return Some(if (0_i64 == -40_i64) { 225 } else { 231 });
        }
        225 => {
            // free((int64_t *)v114);
            l.v113 = l.v107;
            l.v112 = l.v105;
            return Some(if (0_i64 != -40_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(242);
        }
        227 => {
            return Some(230);
        }
        228 => {
            return Some(248);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(237);
        }
        231 => {
            l.v113 = l.v107;
            l.v112 = l.v105;
            return Some(if (0_i64 != -40_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(242);
        }
        233 => {
            return Some(236);
        }
        234 => {
            return Some(248);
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

// split-helper 7/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part6(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            l.v115 = (0_i64 as i128);
            l.v116 = (0_i64 as i128);
            l.v117 = (0_i64 as i128);
            l.v118 = 0_i64;
            // __asm_movups(*(int128_t *)(v118 + 32), v117);
            // __asm_movups(*(int128_t *)(v118 + 16), v116);
            // __asm_movups(*(int128_t *)v118, v115);
            l.v113 = l.v69;
            l.v112 = (l.v105.wrapping_add(1_i64));
            return Some(242);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v119 = (l.v24.wrapping_sub(1_i64));
            l.v25 = l.v113;
            l.v21 = l.v111;
            l.v22 = l.v112;
            l.v24 = l.v119;
            l.v26 = l.v113;
            l.v23 = l.v112;
            return Some(if (l.v119 == 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(206);
        }
        244 => {
            return Some(247);
        }
        245 => {
            return Some(212);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            // free((int64_t *)*(int64_t *)(v106 + 72));
            l.v113 = l.v107;
            l.v112 = l.v105;
            return Some(242);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(if ((l.n2 as i64) >= 25_i64) { 251 } else { 261 });
        }
        251 => {
            l.v133 = 0_i64;
            return Some(if (l.v133 == 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(186);
        }
        253 => {
            return Some(260);
        }
        254 => {
            l.v126 = (l.n2 as i64);
            l.v128 = (l.n2 as i64);
            l.v124 = l.v42;
            l.v120 = l.v133;
            l.v127 = (l.n2 as i64);
            l.v129 = (l.n2 as i64);
            l.v125 = l.v42;
            l.v122 = l.v133;
            return Some(if (0_i64 != -40_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(306);
        }
        256 => {
            return Some(259);
        }
        257 => {
            return Some(308);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(299);
        }
        261 => {
            l.v132 = 0_i64;
            return Some(if ((l.n2 as i64) < 16_i64) { 262 } else { 292 });
        }
        262 => {
            return Some(if ((l.n2 as i64) < 8_i64) { 263 } else { 277 });
        }
        263 => {
            return Some(if ((l.n2 as i64) < 4_i64) { 264 } else { 274 });
        }
        264 => {
            return Some(if ((l.n2 as i64) != 1_i64) { 265 } else { 267 });
        }
        265 => {
            l.v131 = 0_i64;
            l.v121 = 0_i64;
            l.v130 = 0_i64;
            return Some(316);
        }
        266 => {
            return Some(273);
        }
        267 => {
            l.v134 = 0_i64;
            l.v126 = (l.n2 as i64);
            l.v128 = 0_i64;
            l.v124 = l.v132;
            l.v120 = l.v134;
            l.v127 = (l.n2 as i64);
            l.v129 = 0_i64;
            l.v125 = l.v132;
            l.v122 = l.v134;
            return Some(if (0_i64 != -40_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(306);
        }
        269 => {
            return Some(272);
        }
        270 => {
            return Some(308);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(276);
        }
        274 => {
            l.v135 = 0_i64;
            l.v131 = l.v135;
            l.v121 = 0_i64;
            l.v130 = 0_i64;
            return Some(316);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(291);
        }
        277 => {
            l.v136 = 0_i64;
            return Some(if ((l.n2 as i64) != 8_i64) { 278 } else { 284 });
        }
        278 => {
            l.v137 = 0_i64;
            l.v138 = (l.v137.wrapping_neg());
            l.v139 = 0_i64;
            l.v140 = 0_i64;
            l.v126 = l.v139;
            l.v128 = l.v140;
            l.v124 = l.v132;
            l.v120 = l.v136;
            l.v127 = l.v139;
            l.v129 = l.v140;
            l.v125 = l.v132;
            l.v122 = l.v136;
            return Some(if (0_i64 != -40_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(306);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part7(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(283);
        }
        281 => {
            return Some(308);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(290);
        }
        284 => {
            l.v126 = (l.n2 as i64);
            l.v128 = 0_i64;
            l.v124 = l.v132;
            l.v120 = l.v136;
            l.v127 = (l.n2 as i64);
            l.v129 = 0_i64;
            l.v125 = l.v132;
            l.v122 = l.v136;
            return Some(if (0_i64 != -40_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(306);
        }
        286 => {
            return Some(289);
        }
        287 => {
            return Some(308);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(298);
        }
        292 => {
            l.v123 = 0_i64;
            return Some(if ((l.n2 as i64) != 16_i64) { 293 } else { 295 });
        }
        293 => {
            l.v123 = 0_i64;
            return Some(310);
        }
        294 => {
            return Some(297);
        }
        295 => {
            return Some(310);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v141 = (0_i64 as i32);
            l.v42 = (l.n2 as i64);
            l.v41 = l.v40;
            l.v11 = 0_i64;
            return Some(if ((l.v141 as i64) == 0_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(149);
        }
        302 => {
            return Some(305);
        }
        303 => {
            return Some(250);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(306);
        }
        306 => {
            // *(int64_t *)(v31 + 24) = v120;
            // *(int64_t *)(v31 + 32) = v128;
            // *(int64_t *)(v31 + 40) = v124;
            l.v102 = l.v126;
            l.v103 = l.v54;
            return Some(200);
        }
        307 => {
            return Some(308);
        }
        308 => {
            // free((int64_t *)*(int64_t *)v41);
            l.v126 = l.v127;
            l.v128 = l.v129;
            l.v124 = l.v125;
            l.v120 = l.v122;
            return Some(306);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v142 = 0_i64;
            l.v143 = 0_i64;
            l.v144 = 0_i64;
            l.v126 = 0_i64;
            l.v128 = l.v143;
            l.v124 = l.v144;
            l.v120 = l.v142;
            l.v127 = 0_i64;
            l.v129 = l.v143;
            l.v125 = l.v144;
            l.v122 = l.v142;
            return Some(if (0_i64 == -40_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(308);
        }
        312 => {
            return Some(315);
        }
        313 => {
            return Some(306);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v145 = 0_i64;
            l.v146 = (l.v130 | l.v121);
            l.v126 = l.v145;
            l.v128 = 0_i64;
            l.v124 = l.v132;
            l.v120 = l.v146;
            l.v127 = l.v145;
            l.v129 = 0_i64;
            l.v125 = l.v132;
            l.v122 = l.v146;
            return Some(if (0_i64 != -40_i64) { 317 } else { 319 });
        }
        317 => {
            return Some(306);
        }
        318 => {
            return Some(321);
        }
        319 => {
            return Some(308);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x11750d0 | source=crates/kr-ui/src/domapi.rs:324 | blocks=320..322
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11750d0_part8(l: &mut Locals11750D0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x11750d0 | size=2256B | source=crates/kr-ui/src/domapi.rs:324
// attributed_module=kr_ui::domapi | attr_crate=kr-ui | attr_source=crates/kr-ui/src/domapi.rs:895 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_11750d0(a1: i64, a2: u64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i8) -> i64 {
    let mut l = Locals11750D0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        data: 0_i64,
        data2: 0_i64,
        data3: 0_i64,
        data4: 0_i64,
        data5: 0_i64,
        data6: 0_i64,
        dest_mem: 0_i64,
        mem: Vec::new(),
        n: 0_i32,
        n2: 0_u64,
        result: 0_i64,
        size: 0_i32,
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
        v109: 0_i64,
        v11: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i128,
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
        v129: 0_i64,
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
        v141: 0_i32,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i32,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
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
        v55: 0_u64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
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
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_u16,
        v78: 0_u32,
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
        v90: 0_u32,
        v91: 0_i64,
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
            0 => sub_11750d0_part0(&mut l, _pc),
            1 => sub_11750d0_part1(&mut l, _pc),
            2 => sub_11750d0_part2(&mut l, _pc),
            3 => sub_11750d0_part3(&mut l, _pc),
            4 => sub_11750d0_part4(&mut l, _pc),
            5 => sub_11750d0_part5(&mut l, _pc),
            6 => sub_11750d0_part6(&mut l, _pc),
            7 => sub_11750d0_part7(&mut l, _pc),
            8 => sub_11750d0_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x1174ef0 | size=478B | source=crates/kr-ui/src/domapi.rs:438
// attributed_module=kr_ui::dom | attr_crate=kr-ui | attr_source=crates/kr-ui/src/dom.rs:332 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1174ef0(a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i32 = 0_i32;
    let mut v25: i64 = 0_i64;
    let mut v26: i32 = 0_i32;
    let mut v27: i32 = 0_i32;
    let mut v28: i64 = 0_i64;
    let mut v29: u64 = 0_u64;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v31: u64 = 0_u64;
    let mut v32: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = ((v1 as i64) as i128);
                v3 = (0_i64 as u64);
                v4 = (a1.wrapping_add(16_i64));
                v5 = 0_i64;
                result = 0_i64;
                _pc = if (v5 >= (v3 as i64)) { 1 } else { 3 };
            }
            1 => {
                return result;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v6 = (a1.wrapping_add(8_i64));
                v7 = 0_i64;
                v8 = (0_i64 as i128);
                v9 = v5;
                _pc = 4;
            }
            4 => {
                _pc = if true { 5 } else { 37 };
            }
            5 => {
                v10 = v9;
                _pc = if (v10 == v5) { 6 } else { 8 };
            }
            6 => {
                _pc = 37;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v9 = (v10.wrapping_add(1_i64));
                v11 = 0_i64;
                _pc = if (0_i64 != 0_i64) { 9 } else { 32 };
            }
            9 => {
                _pc = if (0_i64 == 1_i64) { 10 } else { 31 };
            }
            10 => {
                _pc = if (0_i64 == 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 40;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                // unsigned char v12 = *(char *)(v11 + (int64_t)&g271);
                v13 = 0_i64;
                v14 = 0_i64;
                v15 = 0_i64;
                v16 = 0_i64;
                v17 = (0_i64 as i128);
                v18 = (0_i64 as i128);
                v19 = 0_i64;
                v20 = 0_i64;
                _pc = 14;
            }
            14 => {
                _pc = if true { 15 } else { 30 };
            }
            15 => {
                v21 = v20;
                v22 = 0_i64;
                v23 = (0_i64 as i128);
                v24 = (0_i64 as i32);
                _pc = if ((v24 as i64) != 0_i64) { 16 } else { 26 };
            }
            16 => {
                v25 = (v24 as i64);
                v26 = (0_i64 as i32);
                v27 = (0_i64 as i32);
                _pc = if ((v27 as i64) == v13) { 17 } else { 19 };
            }
            17 => {
                _pc = 33;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v28 = (v25.wrapping_add(4294967295_i64));
                v29 = (0_i64 as u64);
                _pc = 20;
            }
            20 => {
                _pc = if ((v29 as i64) != 0_i64) { 21 } else { 25 };
            }
            21 => {
                v25 = 0_i64;
                v26 = (0_i64 as i32);
                v27 = (0_i64 as i32);
                _pc = if ((v27 as i64) == v13) { 22 } else { 24 };
            }
            22 => {
                _pc = 33;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v28 = (v25.wrapping_add(4294967295_i64));
                v29 = (0_i64 as u64);
                _pc = 20;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = if (0_i64 != 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 40;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v20 = (v21.wrapping_add(16_i64));
                v19 = (v20.wrapping_add(v22));
                _pc = 14;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = if (v9 == (v3 as i64)) { 34 } else { 36 };
            }
            34 => {
                // *v4 = v3;
                result = 0_i64;
                return result;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 4;
            }
            37 => {
                v30 = (v5.wrapping_add(1_i64));
                // *v4 = v30;
                panic!("index out of bounds");
                v10 = v30;
                v31 = (v5 as u64);
                v9 = v5;
                _pc = 38;
            }
            38 => {
                v32 = v10;
                panic!("index out of bounds");
            }
            39 => {
                _pc = 40;
            }
            40 => {
                // *v4 = v9;
                v31 = (0_i64 as u64);
                result = 1_i64;
                _pc = if (v10 >= (v31 as i64)) { 41 } else { 43 };
            }
            41 => {
                _pc = 38;
            }
            42 => {
                _pc = 45;
            }
            43 => {
                return result;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=420 | chunks=11
#[allow(dead_code)]
struct Locals1176CC0 {
    a1: i64,
    a2: u32,
    a3: i64,
    a4: i64,
    dest_mem: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    result: i64,
    result2: u32,
    result3: u32,
    result4: i64,
    result5: i64,
    result6: i64,
    result7: i64,
    result8: i64,
    result9: i64,
    v1: i64,
    v10: i8,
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
    v113: i32,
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
    v123: u32,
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
    v151: i8,
    v152: i64,
    v153: i64,
    v154: i8,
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
    v164: u32,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: u32,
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
    v193: u32,
    v194: u32,
    v195: u32,
    v196: u32,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i64,
    v20: i32,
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
    v216: u32,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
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
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v25: u32,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i8,
    v31: i64,
    v33: u32,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i128,
    v39: i8,
    v4: i64,
    v40: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u32,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i128,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: u64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: u32,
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
    v82: i32,
    v83: i32,
    v84: i32,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i32,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u32,
    v98: i64,
    v99: i64,
    _ret: Result<i64, i64>,
}

// split-helper 1/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part0(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.a2 as i64).wrapping_rem(_d) } });
            l.v2 = 0_i64;
            l.v3 = 0_i64;
            l.v4 = l.a4;
            l.v5 = l.v3;
            l.v6 = l.v1;
            return Some(if (l.v3 > l.v1) { 1 } else { 62 });
        }
        1 => {
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.v11 = 0_i64;
            l.v12 = (l.v16.wrapping_add(l.v11));
            // unsigned char v17 = *(char *)(v12 + (int64_t)&g270);
            l.v13 = 0_i64;
            return Some(if (l.v13 != 1_i64) { 2 } else { 26 });
        }
        2 => {
            return Some(if (l.v13 == 0_i64) { 3 } else { 23 });
        }
        3 => {
            l.v18 = 0_i64;
            l.v19 = 0_i64;
            l.v20 = (2_i64 as i32);
            l.v21 = 6_i64;
            return Some(if (0_i64 != l.v18) { 4 } else { 7 });
        }
        4 => {
            l.v22 = 0_i64;
            l.v20 = (2_i64 as i32);
            l.v21 = 8_i64;
            return Some(if (0_i64 != l.v22) { 5 } else { 6 });
        }
        5 => {
            l.v23 = 0_i64;
            // unsigned char v24 = *(char *)(v23 + (int64_t)&g220);
            l.v20 = (0_i64 as i32);
            l.v21 = 8_i64;
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v25 = (0_i64 as u32);
            return Some(if ((l.v25 as i64) == -1_i64) { 8 } else { 13 });
        }
        8 => {
            l.v9 = ((l.v20 as i64) as i32);
            l.v10 = (0_i64 as i8);
            l.v7 = 2_i64;
            l.v8 = l.v21;
            return Some(if ((l.v20 as i64) == 0_i64) { 9 } else { 11 });
        }
        9 => {
            l._ret = Err(4294967295_i64);
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(111);
        }
        12 => {
            return Some(22);
        }
        13 => {
            l.v26 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v25 as i64).wrapping_rem(_d) } });
            l.v27 = 0_i64;
            l.v4 = 2_i64;
            l.v5 = l.v27;
            l.v6 = l.v26;
            return Some(if (l.v27 > l.v26) { 14 } else { 19 });
        }
        14 => {
            l.v28 = 0_i64;
            l.v29 = 0_i64;
            l.v30 = (0_i64 as i8);
            l.v9 = ((l.v20 as i64) as i32);
            l.v10 = (0_i64 as i8);
            l.v7 = l.v28;
            l.v8 = l.v27;
            return Some(if ((l.v20 as i64) == 0_i64) { 15 } else { 17 });
        }
        15 => {
            l._ret = Ok(0_i64);
            return None;
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(111);
        }
        18 => {
            return Some(21);
        }
        19 => {
            return Some(65);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(25);
        }
        23 => {
            l.v31 = 0_i64;
            // unsigned char v32 = *(char *)(v31 + (int64_t)&g220);
            l.v9 = (0_i64 as i32);
            l.v10 = (0_i64 as i8);
            l.v7 = l.v11;
            l.v8 = l.v3;
            return Some(111);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(61);
        }
        26 => {
            l.v33 = (0_i64 as u32);
            return Some(if ((l.v33 as i64) == -1_i64) { 27 } else { 29 });
        }
        27 => {
            l._ret = Err(4294967295_i64);
            return None;
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v34 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v33 as i64).wrapping_rem(_d) } });
            l.v4 = l.v11;
            l.v5 = l.v3;
            l.v6 = l.v34;
            return Some(if (l.v3 > l.v34) { 30 } else { 59 });
        }
        30 => {
            l.result = 0_i64;
            l.v35 = (l.result.wrapping_add(l.v16));
            l.v36 = 0_i64;
            l.v37 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 31 } else { 33 });
        }
        31 => {
            l._ret = Ok(l.result);
            return None;
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if (0_i64 != 0_i64) { 34 } else { 38 });
        }
        34 => {
            // function_1dd903(v34, v3, a3, v37, v14);
            l.result2 = (0_i64 as u32);
            return Some(if ((l.result2 as i64) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            l._ret = Ok((l.result2 as i64));
            return None;
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(42);
        }
        38 => {
            l.result3 = (0_i64 as u32);
            return Some(if ((l.result3 as i64) == 0_i64) { 39 } else { 41 });
        }
        39 => {
            l._ret = Ok((l.result3 as i64));
            return None;
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part1(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v38 = (0_i64 as i128);
            l.v39 = (1_i64 as i8);
            l.v40 = (l.v12.wrapping_add(1816_i64));
            // unsigned char v41 = *(char *)(v12 + (int64_t)&g249);
            // unsigned char v42 = v41 + 64;
            l.v43 = 0_i64;
            l.v44 = 0_i64;
            l.v45 = 0_i64;
            l.v46 = (0_i64 as u32);
            // function_1177c10(v43, v45, v46, (int64_t *)&v38, &v39);
            // unsigned char v47 = *(char *)(*v36 + 373);
            l.v48 = (0_i64.wrapping_add(4294967294_i64));
            return Some(if (l.v48 < 2_i64) { 43 } else { 47 });
        }
        43 => {
            l.v49 = (l.a3.wrapping_add(16_i64));
            l.v50 = 0_i64;
            return Some(if (l.v50 == (l.v46 as i64)) { 44 } else { 45 });
        }
        44 => {
            // function_1dd7c0(a3);
            return Some(45);
        }
        45 => {
            l.result4 = 0_i64;
            l.v51 = 0_i64;
            // *(int64_t *)(v51 + 16) = 0;
            // __asm_movups(*(int128_t *)v51, __asm_movups_97(0));
            // *(char *)(v51 + 24) = 0;
            // *v49 = v50 + 1;
            l._ret = Ok(l.result4);
            return None;
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if (0_i64 != 4_i64) { 48 } else { 51 });
        }
        48 => {
            // function_1178450((int64_t *)&v52, 1, 0, v48 & 0xffffffff);
            l.v53 = (l.a3.wrapping_add(16_i64));
            l.v54 = 0_i64;
            return Some(if (l.v54 == 0_i64) { 49 } else { 50 });
        }
        49 => {
            // function_1dd7c0(a3);
            return Some(50);
        }
        50 => {
            l.v55 = 0_i64;
            l.v56 = 0_i64;
            // __asm_movups(*(int128_t *)v56, __asm_movups_97(0));
            // *(char *)(v56 + 24) = 1;
            // *v53 = v54 + 1;
            l.result5 = l.v55;
            return Some(54);
        }
        51 => {
            l.v52 = (0_i64 as i128);
            // function_1178750(&v57, (int64_t *)&v52);
            // function_116d9e0((int64_t)&v52, v14, v14, &g70, 1);
            l.v58 = (l.a3.wrapping_add(16_i64));
            l.v59 = 0_i64;
            return Some(if (l.v59 == l.v14) { 52 } else { 53 });
        }
        52 => {
            // function_1dd7c0(a3);
            return Some(53);
        }
        53 => {
            l.v60 = 0_i64;
            // *(int64_t *)(v60 + 16) = 1;
            // __asm_movups(*(int128_t *)v60, __asm_movups_97(0));
            // *(char *)(v60 + 24) = 1;
            // *v58 = v59 + 1;
            l.result5 = 0_i64;
            return Some(54);
        }
        54 => {
            return Some(if ((l.v38 as i64) == 0_i64) { 55 } else { 57 });
        }
        55 => {
            l._ret = Ok(l.result5);
            return None;
        }
        56 => {
            return Some(57);
        }
        57 => {
            // free((int64_t *)1);
            l._ret = Ok(0_i64);
            return None;
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(65);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(64);
        }
        62 => {
            return Some(65);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            panic!("index out of bounds");
            l.v62 = l.v4;
            l.v63 = l.v5;
            l.v64 = l.v61;
            return Some(109);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v216 = (0_i64 as u32);
            l.v217 = (l.v216 as i64);
            return Some(if ((l.v216 as i64) != 0_i64) { 68 } else { 82 });
        }
        68 => {
            l.v192 = l.v108;
            l.v190 = l.v109;
            l.v188 = l.v110;
            l.v186 = l.a3;
            l.v183 = l.v12;
            return Some(if ((l.v10 as i64) != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(367);
        }
        70 => {
            return Some(81);
        }
        71 => {
            l.v206 = l.v217;
            l.v207 = l.v108;
            l.v208 = l.v109;
            l.v209 = l.v110;
            l.v210 = l.a3;
            l.v211 = l.v12;
            return Some(if ((l.v9 as i64) < 11_i64) { 72 } else { 78 });
        }
        72 => {
            l.v218 = (l.v9 as i64);
            l.v192 = 0_i64;
            l.v190 = l.v218;
            l.v188 = l.v110;
            l.v186 = l.a3;
            l.v183 = l.v12;
            l.v206 = l.v217;
            l.v207 = 0_i64;
            l.v208 = l.v218;
            l.v209 = l.v110;
            l.v210 = l.a3;
            l.v211 = l.v12;
            return Some(if (0_i64 == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(411);
        }
        74 => {
            return Some(77);
        }
        75 => {
            return Some(367);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(80);
        }
        78 => {
            return Some(411);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part2(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(88);
        }
        82 => {
            l.v219 = 0_i64;
            l.v201 = l.v217;
            l.v202 = 2_i64;
            l.v203 = l.v219;
            l.v204 = l.v108;
            l.v205 = l.v219;
            return Some(if (l.v219 < (l.v67 as i64)) { 83 } else { 85 });
        }
        83 => {
            return Some(400);
        }
        84 => {
            return Some(87);
        }
        85 => {
            return Some(402);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.mem2 = vec![0u8; (1_i64 as usize).min(65536)];
            return Some(if l.mem2.is_empty() { 90 } else { 92 });
        }
        90 => {
            return Some(127);
        }
        91 => {
            return Some(98);
        }
        92 => {
            // *(char *)mem2 = 10;
            l.v214 = 0_i64;
            return Some(if (l.v214 == 0_i64) { 93 } else { 95 });
        }
        93 => {
            // function_1dd7c0(a3);
            return Some(416);
        }
        94 => {
            return Some(97);
        }
        95 => {
            return Some(416);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.mem3 = vec![0u8; (1_i64 as usize).min(65536)];
            return Some(if l.mem3.is_empty() { 100 } else { 102 });
        }
        100 => {
            return Some(127);
        }
        101 => {
            return Some(108);
        }
        102 => {
            // *(char *)mem3 = 9;
            l.v220 = 0_i64;
            return Some(if (l.v220 == 0_i64) { 103 } else { 105 });
        }
        103 => {
            // function_1dd7c0(a3);
            return Some(418);
        }
        104 => {
            return Some(107);
        }
        105 => {
            return Some(418);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v65 = l.v64;
            panic!("index out of bounds");
            panic!("allocation failed");
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v66 = (l.a3.wrapping_add(16_i64));
            l.v67 = (0_i64 as u64);
            l.v68 = 0_i64;
            l.result6 = (l.v67 as i64);
            l.v69 = l.v8;
            return Some(if (l.v68 != 0_i64) { 112 } else { 116 });
        }
        112 => {
            l.v70 = 0_i64;
            l.v71 = 0_i64;
            l.v72 = (0_i64 as u32);
            l.v73 = 0_i64;
            // v71 += 4;
            return Some(113);
        }
        113 => {
            return Some(if (0_i64 != l.v71) { 114 } else { 115 });
        }
        114 => {
            l.v72 = (0_i64 as u32);
            l.v73 = 0_i64;
            // v71 += 4;
            return Some(113);
        }
        115 => {
            l.result6 = l.v73;
            l.v69 = (l.v72 as i64);
            return Some(116);
        }
        116 => {
            return Some(if (l.v13 != 0_i64) { 117 } else { 119 });
        }
        117 => {
            l._ret = Ok(l.result6);
            return None;
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v74 = 0_i64;
            l.result7 = 0_i64;
            return Some(if ((l.v9 as i64) == 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part3(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l._ret = Ok(l.result7);
            return None;
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(if (0_i64 != 0_i64) { 123 } else { 124 });
        }
        123 => {
            // function_1dd903(a3, v69, a3, v7, v14);
            return Some(124);
        }
        124 => {
            l.v75 = 0_i64;
            l.v76 = l.v7;
            l.v77 = l.a3;
            return Some(if (0_i64 == 0_i64) { 125 } else { 132 });
        }
        125 => {
            l.mem = vec![0u8; (1_i64 as usize).min(65536)];
            return Some(if l.mem.is_empty() { 126 } else { 129 });
        }
        126 => {
            return Some(127);
        }
        127 => {
            panic!("allocation failed");
        }
        128 => {
            return Some(129);
        }
        129 => {
            // *(char *)mem = 10;
            l.v78 = 0_i64;
            return Some(if (l.v78 == l.a3) { 130 } else { 131 });
        }
        130 => {
            // function_1dd7c0(a3);
            return Some(131);
        }
        131 => {
            l.v79 = 0_i64;
            l.v80 = 0_i64;
            l.v81 = (l.v79.wrapping_add(l.v80));
            // *(int64_t *)v81 = -0x8000000000000000;
            // *(int64_t *)(v81 + 8) = 1;
            // *(int64_t *)(v81 + 16) = (int64_t)mem;
            // *(int64_t *)(v81 + 24) = 1;
            // *v66 = v78 + 1;
            l.v76 = l.v79;
            l.v77 = l.v80;
            return Some(132);
        }
        132 => {
            return Some(if (0_i64 == 13_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(150);
        }
        134 => {
            return Some(149);
        }
        135 => {
            return Some(if (0_i64 != 0_i64) { 136 } else { 142 });
        }
        136 => {
            // function_1dd903(a3, v69, v77, v76, v1);
            l.v83 = (0_i64 as i32);
            return Some(if ((l.v83 as i64) != 0_i64) { 137 } else { 139 });
        }
        137 => {
            l.v82 = ((l.v83 as i64) as i32);
            return Some(196);
        }
        138 => {
            return Some(141);
        }
        139 => {
            return Some(150);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(148);
        }
        142 => {
            l.v84 = (0_i64 as i32);
            l.v82 = ((l.v84 as i64) as i32);
            return Some(if ((l.v84 as i64) == 0_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(150);
        }
        144 => {
            return Some(147);
        }
        145 => {
            return Some(196);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v85 = 0_i64;
            l.v62 = l.v76;
            l.v63 = l.v85;
            l.v64 = l.v1;
            return Some(if (l.v85 > l.v1) { 151 } else { 175 });
        }
        151 => {
            l.v96 = 0_i64;
            l.v97 = (0_i64 as u32);
            l.v89 = 4294967295_i64;
            l.v91 = l.v77;
            l.v92 = l.v85;
            l.v90 = 4294967295_i64;
            return Some(if ((l.v97 as i64) == -1_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(178);
        }
        153 => {
            return Some(174);
        }
        154 => {
            l.v93 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v97 as i64).wrapping_rem(_d) } });
            l.v4 = 4294967295_i64;
            l.v5 = l.v85;
            l.v6 = l.v93;
            l.v61 = l.v1;
            return Some(if (l.v85 > l.v93) { 155 } else { 171 });
        }
        155 => {
            l.v98 = 0_i64;
            l.v99 = (l.v98.wrapping_add(l.v96));
            l.v100 = 0_i64;
            l.v89 = l.v98;
            l.v91 = l.v77;
            l.v92 = l.v85;
            l.v90 = l.v93;
            return Some(if (l.v100 == 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(178);
        }
        157 => {
            return Some(170);
        }
        158 => {
            l.v94 = 0_i64;
            l.v95 = 0_i64;
            l.v101 = -4_i64;
            l.v102 = 0_i64;
            l.v88 = l.v98;
            l.v87 = -4_i64;
            l.v86 = 0_i64;
            return Some(if (0_i64 == (l.a2 as i64)) { 159 } else { 161 });
        }
        159 => {
            return Some(305);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part4(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(169);
        }
        161 => {
            l.v103 = (l.v101.wrapping_add(l.v95));
            return Some(162);
        }
        162 => {
            return Some(if (l.v103 != 0_i64) { 163 } else { 167 });
        }
        163 => {
            l.v104 = (l.v102.wrapping_add(1_i64));
            l.v105 = (l.v101.wrapping_sub(4_i64));
            l.v106 = 0_i64;
            l.v101 = l.v105;
            l.v102 = l.v104;
            return Some(if (0_i64 == (l.a2 as i64)) { 164 } else { 166 });
        }
        164 => {
            l.v88 = (l.v103.wrapping_sub(4_i64));
            l.v87 = l.v105;
            l.v86 = l.v106;
            return Some(305);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v103 = (l.v101.wrapping_add(l.v95));
            return Some(162);
        }
        167 => {
            l.v89 = (l.v103.wrapping_sub(4_i64));
            l.v91 = l.v77;
            l.v92 = l.v85;
            l.v90 = l.v93;
            return Some(178);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(173);
        }
        171 => {
            return Some(65);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(177);
        }
        175 => {
            return Some(109);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(if (0_i64 == 11_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(210);
        }
        180 => {
            return Some(195);
        }
        181 => {
            return Some(if (0_i64 != 0_i64) { 182 } else { 188 });
        }
        182 => {
            // function_1dd903(v90, v92, v91, v89, v1);
            l.v108 = l.v89;
            l.v109 = l.v91;
            l.v110 = l.v92;
            l.v107 = l.v1;
            return Some(if (0_i64 == 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(210);
        }
        184 => {
            return Some(187);
        }
        185 => {
            return Some(67);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(194);
        }
        188 => {
            l.v108 = l.v89;
            l.v109 = l.v91;
            l.v110 = l.v92;
            l.v107 = l.v1;
            return Some(if (0_i64 != 0_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(67);
        }
        190 => {
            return Some(193);
        }
        191 => {
            return Some(210);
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
            return Some(if (0_i64 != 0_i64) { 197 } else { 203 });
        }
        197 => {
            // function_1dd903(a3, v69, v77, v76, v1);
            l.v89 = l.v76;
            l.v91 = l.v77;
            l.v92 = l.v69;
            l.v90 = l.a3;
            return Some(if (0_i64 == 0_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(150);
        }
        199 => {
            return Some(202);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part5(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(178);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(209);
        }
        203 => {
            l.v89 = l.v76;
            l.v91 = l.v77;
            l.v92 = l.v69;
            l.v90 = l.a3;
            return Some(if ((l.v82 as i64) != 0_i64) { 204 } else { 206 });
        }
        204 => {
            return Some(178);
        }
        205 => {
            return Some(208);
        }
        206 => {
            return Some(150);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v111 = 0_i64;
            l.v112 = l.v89;
            l.v113 = ((l.a2 as i64) as i32);
            l.v114 = l.v111;
            l.v115 = l.v1;
            l.v62 = l.v89;
            l.v63 = l.v111;
            l.v64 = l.v1;
            return Some(if (l.v111 > l.v1) { 211 } else { 303 });
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(if true { 213 } else { 302 });
        }
        213 => {
            l.v118 = l.v115;
            l.v119 = l.v114;
            l.v120 = l.v112;
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v123 = (0_i64 as u32);
            l.v124 = l.v120;
            l.v125 = l.v119;
            l.v126 = l.v118;
            l.v127 = l.v121;
            return Some(if ((l.v123 as i64) != -1_i64) { 214 } else { 283 });
        }
        214 => {
            l.v128 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v123 as i64).wrapping_rem(_d) } });
            l.v4 = l.v120;
            l.v5 = l.v119;
            l.v6 = l.v128;
            l.v61 = l.v118;
            return Some(if (l.v119 <= l.v128) { 215 } else { 217 });
        }
        215 => {
            return Some(65);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v129 = 0_i64;
            l.v130 = 0_i64;
            l.v124 = l.v120;
            l.v125 = l.v119;
            l.v126 = l.v118;
            l.v127 = l.v121;
            return Some(if (l.v130 != 0_i64) { 218 } else { 282 });
        }
        218 => {
            l.v131 = 0_i64;
            l.v132 = 0_i64;
            l.v133 = 4_i64;
            l.v134 = l.v132;
            l.v135 = 0_i64;
            l.v136 = 0_i64;
            return Some(219);
        }
        219 => {
            return Some(if (0_i64 != (l.v113 as i64)) { 220 } else { 224 });
        }
        220 => {
            l.v137 = (l.v134.wrapping_sub(4_i64));
            l.v138 = (l.v135.wrapping_add(1_i64));
            l.v139 = (l.v133.wrapping_add(4_i64));
            l.v124 = l.v137;
            l.v125 = l.v119;
            l.v126 = l.v118;
            l.v127 = l.v121;
            return Some(if (l.v137 == 0_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(284);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v133 = l.v139;
            l.v134 = l.v137;
            l.v135 = l.v138;
            l.v136 = 0_i64;
            return Some(219);
        }
        224 => {
            l.v124 = l.v134;
            l.v125 = l.v119;
            l.v126 = l.v118;
            l.v127 = l.v121;
            return Some(if ((l.v136.wrapping_add(4_i64)) != l.v132) { 225 } else { 281 });
        }
        225 => {
            l.v140 = 0_i64;
            l.v141 = 0_i64;
            l.v142 = l.v133;
            l.v143 = l.v119;
            l.v4 = l.v134;
            l.v5 = l.v119;
            l.v6 = l.v141;
            l.v61 = l.v118;
            return Some(if (l.v119 <= l.v141) { 226 } else { 228 });
        }
        226 => {
            return Some(65);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v144 = l.v134;
            l.v145 = l.v118;
            l.v146 = l.v141;
            l.v147 = 0_i64;
            l.v148 = l.v144;
            l.v149 = l.v145;
            l.v150 = l.v132;
            return Some(if (0_i64 == 12_i64) { 229 } else { 251 });
        }
        229 => {
            l.v152 = l.v143;
            l.v153 = 0_i64;
            l.v154 = (0_i64 as i8);
            l.v117 = l.v152;
            l.v116 = l.v145;
            return Some(if ((l.v154 as i64) == 11_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(89);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(if (0_i64 != 0_i64) { 233 } else { 237 });
        }
        233 => {
            // function_1dd903(v146, v152, 0xffffffff, v144, v145);
            l.v117 = l.v152;
            l.v116 = l.v145;
            return Some(if (0_i64 == 0_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(89);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v151 = (0_i64 as i8);
            return Some(241);
        }
        237 => {
            l.v151 = ((l.v154 as i64) as i8);
            l.v117 = l.v152;
            l.v116 = l.v145;
            return Some(if (0_i64 == 0_i64) { 238 } else { 240 });
        }
        238 => {
            return Some(89);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part6(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v117 = l.v152;
            l.v116 = l.v145;
            return Some(if ((l.v151 as i64) == 12_i64) { 242 } else { 244 });
        }
        242 => {
            return Some(89);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v155 = 0_i64;
            l.v156 = 0_i64;
            l.v157 = 0_i64;
            l.v158 = (0_i64 as u32);
            l.v117 = 5_i64;
            l.v116 = l.v118;
            return Some(if ((l.v158 as i64) == 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(89);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v148 = (l.v158 as i64);
            l.v149 = l.v118;
            l.v150 = l.v140;
            l.v117 = 5_i64;
            l.v116 = l.v118;
            return Some(if ((l.v158 as i64) == l.v156) { 248 } else { 250 });
        }
        248 => {
            return Some(89);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v159 = l.v150;
            l.v160 = l.v149;
            l.v161 = l.v148;
            // v142 += 4;
            return Some(252);
        }
        252 => {
            return Some(if (l.v159 != l.v142) { 253 } else { 280 });
        }
        253 => {
            l.v162 = 0_i64;
            l.v163 = 0_i64;
            l.v4 = l.v161;
            l.v5 = l.v162;
            l.v6 = l.v163;
            l.v61 = l.v160;
            return Some(if (l.v162 <= l.v163) { 254 } else { 256 });
        }
        254 => {
            return Some(65);
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v143 = l.v162;
            l.v144 = l.v161;
            l.v145 = l.v160;
            l.v146 = l.v163;
            l.v147 = 0_i64;
            l.v148 = l.v144;
            l.v149 = l.v145;
            l.v150 = l.v159;
            return Some(if (0_i64 == 12_i64) { 257 } else { 279 });
        }
        257 => {
            l.v152 = l.v143;
            l.v153 = 0_i64;
            l.v154 = (0_i64 as i8);
            l.v117 = l.v152;
            l.v116 = l.v145;
            return Some(if ((l.v154 as i64) == 11_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(89);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(if (0_i64 != 0_i64) { 261 } else { 265 });
        }
        261 => {
            // function_1dd903(v146, v152, 0xffffffff, v144, v145);
            l.v117 = l.v152;
            l.v116 = l.v145;
            return Some(if (0_i64 == 0_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(89);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v151 = (0_i64 as i8);
            return Some(269);
        }
        265 => {
            l.v151 = ((l.v154 as i64) as i8);
            l.v117 = l.v152;
            l.v116 = l.v145;
            return Some(if (0_i64 == 0_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(89);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            l.v117 = l.v152;
            l.v116 = l.v145;
            return Some(if ((l.v151 as i64) == 12_i64) { 270 } else { 272 });
        }
        270 => {
            return Some(89);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v155 = 0_i64;
            l.v156 = 0_i64;
            l.v157 = 0_i64;
            l.v158 = (0_i64 as u32);
            l.v117 = 5_i64;
            l.v116 = l.v118;
            return Some(if ((l.v158 as i64) == 0_i64) { 273 } else { 275 });
        }
        273 => {
            return Some(89);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v148 = (l.v158 as i64);
            l.v149 = l.v118;
            l.v150 = l.v140;
            l.v117 = 5_i64;
            l.v116 = l.v118;
            return Some(if ((l.v158 as i64) == l.v156) { 276 } else { 278 });
        }
        276 => {
            return Some(89);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v159 = l.v150;
            l.v160 = l.v149;
            l.v161 = l.v148;
            // v142 += 4;
            return Some(252);
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part7(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v124 = l.v161;
            l.v125 = 0_i64;
            l.v126 = l.v160;
            l.v127 = 0_i64;
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v62 = l.v124;
            l.v63 = l.v125;
            l.v64 = l.v126;
            return Some(if (l.v125 <= l.v126) { 285 } else { 287 });
        }
        285 => {
            return Some(302);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v164 = (0_i64 as u32);
            l.v108 = l.v124;
            l.v109 = 4294967295_i64;
            l.v110 = l.v125;
            l.v107 = l.v126;
            return Some(if ((l.v164 as i64) == -1_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(67);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v165 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v164 as i64).wrapping_rem(_d) } });
            l.v62 = l.v124;
            l.v63 = l.v125;
            l.v64 = l.v165;
            return Some(if (l.v125 <= l.v165) { 291 } else { 293 });
        }
        291 => {
            return Some(302);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v166 = 0_i64;
            l.v167 = 0_i64;
            l.v168 = l.v167;
            l.v169 = l.v125;
            return Some(if (0_i64 != 12_i64) { 294 } else { 298 });
        }
        294 => {
            l.v170 = 0_i64;
            l.v171 = 0_i64;
            l.v172 = 0_i64;
            l.v173 = (0_i64 as u32);
            l.v168 = (l.v173 as i64);
            l.v108 = l.v168;
            l.v109 = 4294967295_i64;
            l.v110 = 5_i64;
            l.v107 = l.v165;
            return Some(if ((l.v173 as i64) != 0_i64) { 295 } else { 297 });
        }
        295 => {
            return Some(67);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v169 = 0_i64;
            return Some(298);
        }
        298 => {
            l.v112 = l.v168;
            l.v113 = ((l.v164 as i64) as i32);
            l.v114 = l.v169;
            l.v115 = l.v165;
            l.v62 = l.v168;
            l.v63 = l.v169;
            l.v64 = l.v165;
            return Some(if (l.v169 <= l.v165) { 299 } else { 301 });
        }
        299 => {
            return Some(302);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(212);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(109);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v89 = l.v88;
            l.v91 = l.v77;
            l.v92 = l.v85;
            l.v90 = l.v93;
            return Some(if ((l.v86.wrapping_add(4_i64)) == l.v95) { 306 } else { 308 });
        }
        306 => {
            return Some(178);
        }
        307 => {
            return Some(366);
        }
        308 => {
            l.v175 = 0_i64;
            l.v4 = l.v88;
            l.v5 = l.v85;
            l.v6 = l.v175;
            l.v61 = l.v1;
            return Some(if (l.v85 > l.v175) { 309 } else { 363 });
        }
        309 => {
            l.v176 = (l.v87.wrapping_neg());
            l.v174 = l.v85;
            l.v177 = 0_i64;
            return Some(if (0_i64 == 12_i64) { 310 } else { 332 });
        }
        310 => {
            l.v178 = 0_i64;
            return Some(if (0_i64 == 13_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(99);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(if (0_i64 != 0_i64) { 314 } else { 318 });
        }
        314 => {
            // function_1dd903(v175, v174, v77, v88, v1);
            return Some(if (0_i64 == 0_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(99);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(322);
        }
        318 => {
            return Some(if (0_i64 == 0_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(99);
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part8(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(if (0_i64 != 0_i64) { 323 } else { 327 });
        }
        323 => {
            // function_1dd903(v175, v174, v77, v88, v1);
            return Some(if (0_i64 == 0_i64) { 324 } else { 326 });
        }
        324 => {
            return Some(99);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(331);
        }
        327 => {
            return Some(if (0_i64 == 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(99);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(332);
        }
        332 => {
            // v176 += 4;
            l.v89 = l.v88;
            l.v91 = l.v77;
            l.v92 = l.v174;
            l.v90 = l.v175;
            return Some(333);
        }
        333 => {
            return Some(if (l.v95 != l.v176) { 334 } else { 361 });
        }
        334 => {
            l.v179 = 0_i64;
            l.v180 = 0_i64;
            l.v4 = l.v88;
            l.v5 = l.v179;
            l.v6 = l.v180;
            l.v61 = l.v1;
            return Some(if (l.v179 <= l.v180) { 335 } else { 337 });
        }
        335 => {
            return Some(65);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v174 = l.v179;
            l.v181 = l.v180;
            l.v177 = 0_i64;
            return Some(if (0_i64 == 12_i64) { 338 } else { 360 });
        }
        338 => {
            l.v178 = 0_i64;
            return Some(if (0_i64 == 13_i64) { 339 } else { 341 });
        }
        339 => {
            return Some(99);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(if (0_i64 != 0_i64) { 342 } else { 346 });
        }
        342 => {
            // function_1dd903(v181, v174, v77, v88, v1);
            return Some(if (0_i64 == 0_i64) { 343 } else { 345 });
        }
        343 => {
            return Some(99);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(350);
        }
        346 => {
            return Some(if (0_i64 == 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(99);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(if (0_i64 != 0_i64) { 351 } else { 355 });
        }
        351 => {
            // function_1dd903(v181, v174, v77, v88, v1);
            return Some(if (0_i64 == 0_i64) { 352 } else { 354 });
        }
        352 => {
            return Some(99);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(359);
        }
        355 => {
            return Some(if (0_i64 == 0_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(99);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part9(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            // v176 += 4;
            l.v89 = l.v88;
            l.v91 = l.v77;
            l.v92 = l.v174;
            l.v90 = l.v181;
            return Some(333);
        }
        361 => {
            return Some(178);
        }
        362 => {
            return Some(365);
        }
        363 => {
            return Some(65);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v182 = l.v183;
            l.v184 = 0_i64;
            l.result8 = l.v184;
            return Some(if (0_i64 == 13_i64) { 368 } else { 370 });
        }
        368 => {
            l._ret = Ok(l.result8);
            return None;
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v185 = l.v186;
            l.v187 = l.v188;
            l.v189 = l.v190;
            l.v191 = l.v192;
            return Some(if (0_i64 != 0_i64) { 371 } else { 375 });
        }
        371 => {
            // function_1dd903(v185, v187, v189, v191, v107);
            l.v193 = (0_i64 as u32);
            l.result8 = (l.v193 as i64);
            return Some(if ((l.v193 as i64) == 0_i64) { 372 } else { 374 });
        }
        372 => {
            l._ret = Ok(l.result8);
            return None;
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(379);
        }
        375 => {
            l.v194 = (0_i64 as u32);
            l.result8 = (l.v194 as i64);
            return Some(if ((l.v194 as i64) == 0_i64) { 376 } else { 378 });
        }
        376 => {
            l._ret = Ok(l.result8);
            return None;
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(if (0_i64 != 0_i64) { 380 } else { 384 });
        }
        380 => {
            // function_1dd903(v185, v187, v189, v191, v107);
            l.v195 = (0_i64 as u32);
            l.result8 = (l.v195 as i64);
            return Some(if ((l.v195 as i64) == 0_i64) { 381 } else { 383 });
        }
        381 => {
            l._ret = Ok(l.result8);
            return None;
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(388);
        }
        384 => {
            l.v196 = (0_i64 as u32);
            l.result8 = (l.v196 as i64);
            return Some(if ((l.v196 as i64) == 0_i64) { 385 } else { 387 });
        }
        385 => {
            l._ret = Ok(l.result8);
            return None;
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v197 = 0_i64;
            l.result8 = l.v197;
            return Some(if (l.v197 != 0_i64) { 389 } else { 391 });
        }
        389 => {
            l._ret = Ok(l.result8);
            return None;
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v198 = 0_i64;
            l.result8 = l.v198;
            return Some(if (l.v198 != 0_i64) { 392 } else { 394 });
        }
        392 => {
            l._ret = Ok(l.result8);
            return None;
        }
        393 => {
            return Some(394);
        }
        394 => {
            l.v199 = (l.v198 ^ 1_i64);
            l.v200 = 0_i64;
            l.v201 = l.v199;
            l.v202 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v199.wrapping_rem(_d) } });
            l.v203 = l.v200;
            l.v204 = l.v191;
            l.v205 = l.v200;
            return Some(if (l.v200 >= (l.v67 as i64)) { 395 } else { 397 });
        }
        395 => {
            return Some(402);
        }
        396 => {
            return Some(399);
        }
        397 => {
            return Some(400);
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

// split-helper 11/11 | addr=0x1176cc0 | source=crates/kr-ui/src/domapi.rs:570 | blocks=400..420
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1176cc0_part10(l: &mut Locals1176CC0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            l.v206 = 0_i64;
            l.v207 = l.v204;
            l.v208 = 0_i64;
            l.v209 = l.v205;
            l.v210 = (l.v67 as i64);
            l.v211 = l.v205;
            return Some(411);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.v224 = l.a3;
            l.v225 = l.v201;
            return Some(if (l.v203 == 0_i64) { 403 } else { 404 });
        }
        403 => {
            l.v225 = 0_i64;
            return Some(404);
        }
        404 => {
            l.v226 = (l.a3.wrapping_add(8_i64));
            l.v227 = 0_i64;
            l.v228 = 0_i64;
            l.v229 = (l.v203.wrapping_sub((l.v67 as i64)));
            return Some(if (0_i64 == 0_i64) { 405 } else { 406 });
        }
        405 => {
            l.v230 = l.v228;
            l.v231 = l.v225;
            return Some(407);
        }
        406 => {
            l.v232 = l.v228;
            l.dest_mem = 0_i64;
            l.v230 = l.v232;
            l.v231 = l.dest_mem;
            return Some(407);
        }
        407 => {
            // *v230 = -0x7fffffffffffffff;
            // *(int64_t *)(v228 + 8) = v202;
            l.v233 = (l.v203.wrapping_add(1_i64));
            // *v66 = v233;
            l.result9 = l.v231;
            l.v234 = l.v227;
            return Some(if (l.v233 == 0_i64) { 408 } else { 409 });
        }
        408 => {
            l.result9 = 0_i64;
            l.v234 = 0_i64;
            return Some(409);
        }
        409 => {
            l.v235 = 0_i64;
            // *(int64_t *)v235 = -0x7fffffffffffffff;
            // *(int64_t *)(v235 + 8) = v202;
            // *v66 = v203 + 2;
            l._ret = Ok(l.result9);
            return None;
        }
        410 => {
            return Some(411);
        }
        411 => {
            l.result8 = l.v206;
            l.v192 = l.v207;
            l.v190 = l.v208;
            l.v188 = l.v209;
            l.v186 = l.v210;
            l.v183 = l.v211;
            return Some(if (0_i64 != l.v206) { 412 } else { 414 });
        }
        412 => {
            l._ret = Ok(l.result8);
            return None;
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(367);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v212 = 0_i64;
            l.v213 = 0_i64;
            l.v215 = (l.v212.wrapping_add(l.v213));
            // *(int64_t *)v215 = -0x8000000000000000;
            // *(int64_t *)(v215 + 8) = 1;
            // *(int64_t *)(v215 + 16) = (int64_t)mem2;
            // *(int64_t *)(v215 + 24) = 1;
            // *v66 = v214 + 1;
            l.v108 = l.v212;
            l.v109 = l.v213;
            l.v110 = l.v117;
            l.v107 = l.v116;
            return Some(67);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v221 = 0_i64;
            l.v222 = 0_i64;
            l.v223 = (l.v221.wrapping_add(l.v222));
            // *(int64_t *)v223 = -0x8000000000000000;
            // *(int64_t *)(v223 + 8) = 1;
            // *(int64_t *)(v223 + 16) = (int64_t)mem3;
            // *(int64_t *)(v223 + 24) = 1;
            // *v66 = v220 + 1;
            l.v89 = l.v221;
            l.v91 = l.v222;
            l.v92 = l.v174;
            l.v90 = l.a3;
            return Some(178);
        }
        419 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1176cc0 | size=3490B | source=crates/kr-ui/src/domapi.rs:570
// attributed_module=kr_ui::domapi | attr_crate=kr-ui | attr_source=crates/kr-ui/src/domapi.rs:570 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1176cc0(a1: i64, a2: u32, a3: i64, a4: i64) -> Result<i64, i64> {
    let mut l = Locals1176CC0 {
        a1,
        a2,
        a3,
        a4,
        dest_mem: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        result: 0_i64,
        result2: 0_u32,
        result3: 0_u32,
        result4: 0_i64,
        result5: 0_i64,
        result6: 0_i64,
        result7: 0_i64,
        result8: 0_i64,
        result9: 0_i64,
        v1: 0_i64,
        v10: 0_i8,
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
        v113: 0_i32,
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
        v123: 0_u32,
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
        v151: 0_i8,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i8,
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
        v164: 0_u32,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u32,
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
        v193: 0_u32,
        v194: 0_u32,
        v195: 0_u32,
        v196: 0_u32,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i32,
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
        v216: 0_u32,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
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
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v25: 0_u32,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i8,
        v31: 0_i64,
        v33: 0_u32,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i128,
        v39: 0_i8,
        v4: 0_i64,
        v40: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u32,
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
        v82: 0_i32,
        v83: 0_i32,
        v84: 0_i32,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i32,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u32,
        v98: 0_i64,
        v99: 0_i64,
        _ret: Ok(0_i64),
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1176cc0_part0(&mut l, _pc),
            1 => sub_1176cc0_part1(&mut l, _pc),
            2 => sub_1176cc0_part2(&mut l, _pc),
            3 => sub_1176cc0_part3(&mut l, _pc),
            4 => sub_1176cc0_part4(&mut l, _pc),
            5 => sub_1176cc0_part5(&mut l, _pc),
            6 => sub_1176cc0_part6(&mut l, _pc),
            7 => sub_1176cc0_part7(&mut l, _pc),
            8 => sub_1176cc0_part8(&mut l, _pc),
            9 => sub_1176cc0_part9(&mut l, _pc),
            10 => sub_1176cc0_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-hexrays | addr=0x118d810 | size=713B | source=crates/kr-ui/src/domapi.rs:?
// attributed_module=kr_ui::domapi | attr_crate=kr-ui | attr_source=crates/kr-ui/src/domapi.rs:1008 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_118d810(mut a1: i64, mut a2: i64, mut a3: i32, mut a4: f64, mut a5: f64, mut a6: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: u8 = 0_u8;
    let mut v12: u8 = 0_u8;
    let mut v13: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: u8 = 0_u8;
    let mut v20: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: u8 = 0_u8;
    let mut v24: u8 = 0_u8;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: u64 = 0_u64;
    let mut v28: u64 = 0_u64;
    let mut v29: i8 = 0_i8;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __int64 (__fastcall **v34)();
                // __int64 (__fastcall *v36)();
                // __int64 (__fastcall *v38)();
                v6 = (((a3 as i64) & 16777215_i64) as u64);
                _pc = if (0_i64 <= (v6 as i64)) { 1 } else { 2 };
            }
            1 => {
                panic!("index out of bounds");
                _pc = 2;
            }
            2 => {
                v8 = (0_i64.wrapping_add((2184_i64.wrapping_mul((v6 as i64)))));
                v9 = 0_i64;
                _pc = if (v9 == 0_i64) { 3 } else { 5 };
            }
            3 => {
                _pc = 24;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v10 = 0_i64;
                _pc = if ((v10 == 0_i64) || (0_i64 == 2_i64)) { 6 } else { 8 };
            }
            6 => {
                _pc = 24;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v32 = (v10.wrapping_add(16_i64));
                v11 = (0_i64 as u8);
                v12 = (24_i64 as u8);
                _pc = if (((v11 as i64).wrapping_add(64_i64)) < 24_i64) { 9 } else { 10 };
            }
            9 => {
                v12 = (((v11 as i64).wrapping_add(64_i64)) as u8);
                _pc = 10;
            }
            10 => {
                _pc = if ((v11 as i64) < 216_i64) { 11 } else { 15 };
            }
            11 => {
                v13 = ((v12 as i64) as u64);
                _pc = if (0_i64 != (v12 as i64)) { 12 } else { 14 };
            }
            12 => {
                _pc = 24;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 19;
            }
            15 => {
                v13 = (0_i64 as u64);
                _pc = if (0_i64 != (v13 as i64)) { 16 } else { 18 };
            }
            16 => {
                _pc = 24;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if ((v11 as i64) < 216_i64) { 20 } else { 21 };
            }
            20 => {
                v14 = (v8.wrapping_add(1840_i64));
                _pc = 22;
            }
            21 => {
                v14 = 0_i64;
                _pc = 22;
            }
            22 => {
                v15 = 0_i64;
                _pc = if (0_i64 != 0_i64) { 23 } else { 44 };
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = if ((!(0_i64 != 0_i64)) || ((0_i64 != 0_i64) && (0_i64 != 0_i64))) { 25 } else { 34 };
            }
            25 => {
                v18 = (v8.wrapping_add(1840_i64));
                // *(_QWORD *)&v30 = 0;
                // *((_QWORD *)&v30 + 1) = 1;
                v31 = 0_i64;
                v35 = 1610612768_i64;
                v33 = 0_i64;
                // v34 = &off_31F5D50;
                v19 = (0_i64 as u8);
                v20 = (((v20 as i64) & !0xFF_i64) | (24_i64 & 0xFF_i64));
                _pc = if (((v19 as i64).wrapping_add(64_i64)) < 24_i64) { 26 } else { 27 };
            }
            26 => {
                v20 = (((v20 as i64) & !0xFF_i64) | (((v19 as i64).wrapping_add(64_i64)) & 0xFF_i64));
                _pc = 27;
            }
            27 => {
                _pc = if ((v19 as i64) >= 216_i64) { 28 } else { 29 };
            }
            28 => {
                v18 = 0_i64;
                _pc = 29;
            }
            29 => {
                let _ = v20;
                _pc = if ((v19 as i64) >= 216_i64) { 30 } else { 31 };
            }
            30 => {
                v20 = 0_i64;
                _pc = 31;
            }
            31 => {
                _pc = if (0_i64 != 0_i64) { 32 } else { 33 };
            }
            32 => {
                panic!("runtime panic");
                _pc = 33;
            }
            33 => {
                result = v31;
                // *(_QWORD *)(a1 + 16) = v31;
                // *(_OWORD *)a1 = v30;
                _pc = 42;
            }
            34 => {
                v22 = (v8.wrapping_add(1840_i64));
                v23 = (0_i64 as u8);
                v24 = (24_i64 as u8);
                _pc = if (((v23 as i64).wrapping_add(64_i64)) < 24_i64) { 35 } else { 36 };
            }
            35 => {
                v24 = (((v23 as i64).wrapping_add(64_i64)) as u8);
                _pc = 36;
            }
            36 => {
                _pc = if ((v23 as i64) >= 216_i64) { 37 } else { 38 };
            }
            37 => {
                v22 = 0_i64;
                _pc = 38;
            }
            38 => {
                v25 = (v24 as i64);
                _pc = if ((v23 as i64) >= 216_i64) { 39 } else { 40 };
            }
            39 => {
                v25 = 0_i64;
                _pc = 40;
            }
            40 => {
                return 0_i64;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                return result;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v26 = (0_i64 as u64);
                v27 = ((v26 as i64) as u64);
                _pc = if ((v13 as i64) < (v26 as i64)) { 45 } else { 46 };
            }
            45 => {
                v27 = ((v13 as i64) as u64);
                _pc = 46;
            }
            46 => {
                _pc = if ((v27 as i64) != 0_i64) { 47 } else { 52 };
            }
            47 => {
                v28 = ((v27 as i64) as u64);
                _pc = if ((v26 as i64) < (v13 as i64)) { 48 } else { 51 };
            }
            48 => {
                v28 = ((v27 as i64) as u64);
                _pc = if (0_i64 <= -65_i64) { 49 } else { 50 };
            }
            49 => {
                // sub_1726A0(v15, v13, 0, v27, &stru_31F3158, v16);
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                _pc = 53;
            }
            52 => {
                v28 = (0_i64 as u64);
                _pc = 53;
            }
            53 => {
                // v39[0] = v15;
                // v39[1] = v28;
                // *(_QWORD *)&v30 = &v15[v27];
                // *((_QWORD *)&v30 + 1) = v13 - v27;
                v33 = v39;
                // v34 = (__int64 (__fastcall **)())sub_1523580;
                v35 = 0_i64;
                // v36 = sub_1D708A0;
                v37 = 0_i64;
                // v38 = sub_1523580;
                return 0_i64;
            }
            54 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=348 | chunks=9
#[allow(dead_code)]
struct Locals137D510 {
    a2: i64,
    a3: i64,
    a4: i64,
    data: i64,
    data2: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    n: i32,
    result: i64,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: i128,
    v110: i128,
    v111: i128,
    v112: i64,
    v113: i128,
    v114: i128,
    v116: i64,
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
    v129: u64,
    v13: i8,
    v130: u64,
    v131: u64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i128,
    v140: u64,
    v141: i64,
    v142: u64,
    v143: u64,
    v144: u64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v152: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v162: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v173: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v179: i64,
    v18: i64,
    v181: i64,
    v183: i64,
    v184: i64,
    v187: i64,
    v188: u64,
    v19: i64,
    v2: i128,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v34: i64,
    v35: i8,
    v36: i64,
    v37: i8,
    v38: i8,
    v39: i8,
    v4: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: u64,
    v51: u32,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i128,
    v61: i128,
    v62: u64,
    v63: i64,
    v64: i128,
    v65: i64,
    v66: i8,
    v67: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i128,
    v73: i64,
    v74: i64,
    v75: i8,
    v76: i32,
    v77: i128,
    v78: i128,
    v79: i128,
    v8: i128,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: u64,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v97: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part0(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            return Some(if (l.a4 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v9 = (0_i64 as i128);
            // function_e78350((int64_t *)&v9);
            return Some(30);
        }
        2 => {
            return Some(20);
        }
        3 => {
            l.v12 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(30);
        }
        5 => {
            return Some(19);
        }
        6 => {
            // function_13e94c0((int64_t *)&v9, v12, a3);
            l.v13 = ((l.v9 as i64) as i8);
            return Some(if ((l.v13 as i64) == -1_i64) { 7 } else { 13 });
        }
        7 => {
            l.v14 = (0_i64 as i128);
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.v10 = l.v15;
            l.v11 = ((l.v14 as i64) as i128);
            l.v6 = 1_i64;
            l.v4 = l.v16;
            return Some(if (l.v16 != 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(41);
        }
        9 => {
            return Some(12);
        }
        10 => {
            return Some(36);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(18);
        }
        13 => {
            l.v17 = 0_i64;
            l.v18 = (l.v1 as i64);
            l.v19 = 0_i64;
            l.v20 = 0_i64;
            l.v8 = (0_i64 as i128);
            l.mem = vec![0u8; (88_i64 as usize).min(65536)];
            return Some(if !l.mem.is_empty() { 14 } else { 16 });
        }
        14 => {
            l.v21 = (l.mem.len() as i64);
            // *mem = 1;
            // *(int64_t *)(v21 + 8) = 1;
            // *(char *)(v21 + 16) = v13;
            // __asm_movups_93(*(int128_t *)(v21 + 24), __asm_movaps_92((int128_t)v17));
            // __asm_movups_93(*(int128_t *)(v21 + 40), __asm_movaps_92((int128_t)v19));
            // __asm_movups_93(*(int128_t *)(v21 + 56), __asm_movaps_92((int128_t)v20));
            // __asm_movups_93(*(int128_t *)(v21 + 72), __asm_movaps_92(v8));
            // __asm_movupd(*(int128_t *)(result + 56), __asm_movapd(v8));
            // *(char *)result = 9;
            // *(int64_t *)(result + 8) = 1;
            // *(int64_t *)(result + 16) = v21;
            // *(int64_t *)(result + 24) = -1;
            // *(int64_t *)(result + 32) = v18;
            // *(int64_t *)(result + 40) = 0;
            // *(int64_t *)(result + 48) = -1;
            l._ret = l.result;
            return None;
        }
        15 => {
            return Some(16);
        }
        16 => {
            panic!("allocation failed");
            l.v7 = l.a3;
            l.v3 = l.v18;
            return Some(81);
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
            return Some(21);
        }
        21 => {
            l.v25 = (l.v22.wrapping_add((l.v24.wrapping_add(l.v23))));
            l.v27 = (l.v26.wrapping_add(2_i64));
            l.v28 = l.v27;
            l.v29 = l.v25;
            return Some(if (l.v30 == l.v27) { 22 } else { 24 });
        }
        22 => {
            return Some(163);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(140);
        }
        25 => {
            return Some(26);
        }
        26 => {
            // unsigned char v40 = v37;
            l.v41 = l.v36;
            l.v22 = 0_i64;
            l.v23 = l.v41;
            return Some(if (0_i64 >= 192_i64) { 27 } else { 28 });
        }
        27 => {
            l.v22 = 0_i64;
            l.v23 = l.v41;
            return Some(28);
        }
        28 => {
            return Some(21);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v42 = 0_i64;
            l.v10 = (l.v1 as i64);
            l.v6 = 0_i64;
            l.v4 = l.v42;
            return Some(if (l.v42 == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(36);
        }
        32 => {
            return Some(35);
        }
        33 => {
            return Some(41);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v43 = 30_i64;
            l.mem2 = vec![0u8; (30_i64 as usize).min(65536)];
            return Some(if l.mem2.is_empty() { 37 } else { 39 });
        }
        37 => {
            panic!("allocation failed");
            // function_172823();
            l._ret = 0_i64;
            return None;
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v44 = (l.mem2.len() as i64);
            // __asm_movups_93(*(int128_t *)(v44 + 14), __asm_movups(0x656d617266204955206120666f206564));
            // __asm_movupd(*(int128_t *)mem2, __asm_movupd_95(0x6564697374756f2064657375204d4f44));
            // function_13369f0(v43);
            // *(char *)result = 1;
            // *(int64_t *)(result + 8) = 30;
            // *(int64_t *)(result + 16) = v44;
            // *(int64_t *)(result + 24) = 30;
            l._ret = l.result;
            return None;
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part1(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v45 = ((l.v11 as i64) as i128);
            l.v43 = l.v4;
            // function_1336e80(v4);
            l.v46 = (0_i64 as i128);
            l.v47 = (0_i64 as i128);
            // __asm_ucomisd(v47, v46);
            l.v48 = (0_i64 as i128);
            l.v49 = (0_i64 as i128);
            l.v50 = (0_i64 as u64);
            l.v51 = ((l.v50 as i64) as u32);
            return Some(if (0_i64 != 1_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(79);
        }
        43 => {
            return Some(78);
        }
        44 => {
            l.v62 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v50 as i64).wrapping_rem(_d) } }) as u64);
            return Some(if (0_i64 > (l.v62 as i64)) { 45 } else { 75 });
        }
        45 => {
            l.v63 = 0_i64;
            l.v59 = 0_i64;
            return Some(if (0_i64 != 1_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(79);
        }
        47 => {
            return Some(74);
        }
        48 => {
            l.v64 = (0_i64 as i128);
            l.v65 = 0_i64;
            l.v66 = (0_i64 as i8);
            l.v55 = l.v65;
            l.v60 = ((l.v64 as i64) as i128);
            l.v61 = ((l.v46 as i64) as i128);
            l.v53 = l.a3;
            return Some(if ((l.v66 as i64) != 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(83);
        }
        50 => {
            return Some(73);
        }
        51 => {
            l.v67 = 0_i64;
            return Some(if (l.v67 == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(133);
        }
        53 => {
            return Some(72);
        }
        54 => {
            l.v56 = 0_i64;
            return Some(if (l.v56 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(133);
        }
        56 => {
            return Some(71);
        }
        57 => {
            // unsigned char v68 = *(char *)(v59 + (int64_t)&g22);
            // unsigned char v69 = v68 + 64;
            l.v70 = 0_i64;
            l.v57 = 0_i64;
            return Some(if (0_i64 != l.v57) { 58 } else { 60 });
        }
        58 => {
            return Some(133);
        }
        59 => {
            return Some(70);
        }
        60 => {
            l.v71 = (l.v59.wrapping_add(1840_i64));
            l.v58 = 0_i64;
            l.data = l.v58;
            l.data2 = 0_i64;
            l.n = (l.v57 as i32);
            return Some(if (0_i64 != 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(187);
        }
        62 => {
            return Some(69);
        }
        63 => {
            return Some(if (0_i64 != 2_i64) { 64 } else { 66 });
        }
        64 => {
            l.v52 = 0_i64;
            l.v54 = l.v57;
            return Some(207);
        }
        65 => {
            return Some(68);
        }
        66 => {
            return Some(187);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(77);
        }
        75 => {
            return Some(79);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v72 = (0_i64 as i128);
            l.v55 = 0_i64;
            l.v60 = ((l.v72 as i64) as i128);
            l.v61 = ((l.v46 as i64) as i128);
            l.v53 = l.a3;
            return Some(83);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part2(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v82 = l.v5;
            l.v81 = 0_i64;
            l.v84 = l.v181;
            l.v86 = l.v3;
            return Some(96);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v73 = 0_i64;
            l.v74 = 0_i64;
            // function_13369f0(v43);
            return Some(if (0_i64 == 0_i64) { 84 } else { 86 });
        }
        84 => {
            // *(char *)result = 7;
            l._ret = l.result;
            return None;
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v8 = (4_i64 as i128);
            // __asm_movsd_94(__asm_movaps_92((int128_t)v55));
            // function_13d1770((int64_t *)&v9, v53, &v8);
            // function_e78350((int64_t *)&v8);
            return Some(if ((l.v9 as i64) == -1_i64) { 87 } else { 94 });
        }
        87 => {
            l.v8 = (4_i64 as i128);
            // __asm_movsd_94(__asm_movaps_92((int128_t)v73));
            // function_13d1770((int64_t *)&v9, v53, &v8);
            // function_e78350((int64_t *)&v8);
            return Some(if ((l.v9 as i64) == -1_i64) { 88 } else { 93 });
        }
        88 => {
            l.v8 = (4_i64 as i128);
            // __asm_movsd_94(__asm_movsd(v74));
            // function_13d1770((int64_t *)&v9, v53, &v8);
            // function_e78350((int64_t *)&v8);
            l.v75 = ((l.v9 as i64) as i8);
            return Some(if ((l.v75 as i64) == -1_i64) { 89 } else { 90 });
        }
        89 => {
            // *(int32_t *)(result + 4) = 3;
            // *(char *)result = -1;
            return Some(91);
        }
        90 => {
            // *(int16_t *)(result + 1) = (int16_t)v76;
            // __asm_movups_93(*(int128_t *)(result + 24), __asm_movups(v1));
            // __asm_movups_93(*(int128_t *)(result + 40), __asm_movups(v1));
            // __asm_movups_93(*(int128_t *)(result + 56), __asm_movups(v1));
            // __asm_movupd(*(int128_t *)(result + 8), __asm_movupd_95(v1));
            // *(char *)result = v75;
            return Some(91);
        }
        91 => {
            l._ret = l.result;
            return None;
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v77 = (0_i64 as i128);
            l.v78 = (0_i64 as i128);
            l.v79 = (0_i64 as i128);
            // __asm_movupd(*(int128_t *)(result + 48), __asm_movupd_95(v1));
            // __asm_movupd(*(int128_t *)(result + 32), v79);
            // __asm_movupd(*(int128_t *)(result + 16), v78);
            // __asm_movupd(*(int128_t *)&v43, v77);
            l._ret = l.result;
            return None;
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v80 = (l.v81.wrapping_add(l.v82));
            l.v83 = l.v84;
            l.v85 = l.v86;
            return Some(98);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v87 = (0_i64 as u64);
            l.v43 = (l.v87 as i64);
            l.v88 = l.v80;
            l.v89 = 0_i64;
            l.v90 = l.v85;
            return Some(if ((l.v87 as i64) == 0_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(131);
        }
        100 => {
            return Some(130);
        }
        101 => {
            l.v92 = 0_i64;
            l.v91 = 0_i64;
            l.v93 = 0_i64;
            return Some(if ((l.v87 as i64) != 1_i64) { 102 } else { 127 });
        }
        102 => {
            l.v93 = 0_i64;
            l.v94 = 0_i64;
            l.v95 = (l.v94.wrapping_add(l.v92));
            // unsigned char v96 = *(char *)v95;
            l.v97 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 103 } else { 106 });
        }
        103 => {
            l.v97 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 104 } else { 105 });
        }
        104 => {
            l.v97 = 0_i64;
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            // unsigned char v98 = *(char *)(v95 + 1);
            l.v99 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 107 } else { 110 });
        }
        107 => {
            l.v99 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 108 } else { 109 });
        }
        108 => {
            l.v99 = 0_i64;
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v100 = (l.v97.wrapping_add(l.v99));
            // v94 += 2;
            l.v101 = l.v100;
            return Some(111);
        }
        111 => {
            return Some(if (l.v93 != l.v94) { 112 } else { 121 });
        }
        112 => {
            l.v95 = (l.v94.wrapping_add(l.v92));
            // v96 = *(char *)v95;
            l.v97 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 113 } else { 116 });
        }
        113 => {
            l.v97 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 114 } else { 115 });
        }
        114 => {
            l.v97 = 0_i64;
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            // v98 = *(char *)(v95 + 1);
            l.v99 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 117 } else { 120 });
        }
        117 => {
            l.v99 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 118 } else { 119 });
        }
        118 => {
            l.v99 = 0_i64;
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part3(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v100 = (l.v97.wrapping_add((l.v101.wrapping_add(l.v99))));
            // v94 += 2;
            l.v101 = l.v100;
            return Some(111);
        }
        121 => {
            l.v88 = l.v80;
            l.v89 = l.v100;
            l.v90 = l.v85;
            l.v91 = l.v100;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v87 as i64).wrapping_rem(_d) } }) == 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(131);
        }
        123 => {
            return Some(126);
        }
        124 => {
            return Some(175);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(129);
        }
        127 => {
            return Some(175);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v102 = (l.v89.wrapping_add(l.v88));
            l.v103 = l.v102;
            l.v104 = l.v102;
            l.v105 = 0_i64;
            l.v106 = l.v90;
            return Some(173);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v184 = 0_i64;
            // unsigned char v185 = *(char *)(v59 + (int64_t)&g22);
            // unsigned char v186 = v185 + 64;
            l.v187 = 0_i64;
            l.v188 = (0_i64 as u64);
            l.v103 = 0_i64;
            l.v104 = 0_i64;
            l.v105 = 0_i64;
            l.v106 = l.a3;
            return Some(if ((l.v188 as i64) == 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(173);
        }
        135 => {
            return Some(172);
        }
        136 => {
            l.v32 = 0_i64;
            l.v118 = 0_i64;
            l.v119 = 0_i64;
            return Some(if ((l.v188 as i64) != 1_i64) { 137 } else { 169 });
        }
        137 => {
            l.v30 = 0_i64;
            l.v43 = l.v30;
            l.v28 = 0_i64;
            l.v29 = 0_i64;
            return Some(138);
        }
        138 => {
            return Some(if true { 139 } else { 162 });
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v24 = l.v29;
            l.v26 = l.v28;
            l.v31 = (l.v26.wrapping_add(l.v32));
            // unsigned char v33 = *(char *)v31;
            return Some(if (0_i64 < 0_i64) { 141 } else { 155 });
        }
        141 => {
            return Some(if (0_i64 >= 192_i64) { 142 } else { 148 });
        }
        142 => {
            l.v34 = 0_i64;
            l.v35 = (0_i64 as i8);
            l.v22 = 1_i64;
            l.v23 = l.v34;
            l.v36 = l.v34;
            l.v37 = ((l.v35 as i64) as i8);
            return Some(if ((l.v35 as i64) >= 0_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(21);
        }
        144 => {
            return Some(147);
        }
        145 => {
            return Some(26);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(154);
        }
        148 => {
            l.v38 = (0_i64 as i8);
            l.v22 = 1_i64;
            l.v23 = 0_i64;
            l.v36 = 0_i64;
            l.v37 = ((l.v38 as i64) as i8);
            return Some(if ((l.v38 as i64) >= 0_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(21);
        }
        150 => {
            return Some(153);
        }
        151 => {
            return Some(26);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(161);
        }
        155 => {
            l.v39 = (0_i64 as i8);
            l.v22 = 1_i64;
            l.v23 = 1_i64;
            l.v36 = 1_i64;
            l.v37 = ((l.v39 as i64) as i8);
            return Some(if ((l.v39 as i64) >= 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(21);
        }
        157 => {
            return Some(160);
        }
        158 => {
            return Some(26);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part4(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(138);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v118 = l.v30;
            l.v119 = l.v25;
            l.v103 = l.v25;
            l.v104 = l.v25;
            l.v105 = 0_i64;
            l.v106 = l.a3;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v188 as i64).wrapping_rem(_d) } }) == 0_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(173);
        }
        165 => {
            return Some(168);
        }
        166 => {
            return Some(181);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(171);
        }
        169 => {
            return Some(181);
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
            l.v107 = (0_i64 as i128);
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            l.v111 = (0_i64 as i128);
            l.v112 = 0_i64;
            l.v113 = (0_i64 as i128);
            l.v114 = (0_i64 as i128);
            // __asm_xorps(v110, v110);
            l.v55 = l.v112;
            l.v60 = ((l.v114 as i64) as i128);
            l.v61 = (0_i64 as i128);
            l.v53 = l.v106;
            return Some(83);
        }
        174 => {
            return Some(175);
        }
        175 => {
            // unsigned char v115 = *(char *)(v93 + v92);
            l.v116 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 176 } else { 179 });
        }
        176 => {
            l.v116 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 177 } else { 178 });
        }
        177 => {
            l.v116 = 0_i64;
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v88 = l.v80;
            l.v89 = (l.v116.wrapping_add(l.v91));
            l.v90 = l.v85;
            return Some(131);
        }
        180 => {
            return Some(181);
        }
        181 => {
            // unsigned char v117 = *(char *)(v118 + v32);
            l.v88 = 1_i64;
            l.v89 = l.v119;
            l.v90 = l.a3;
            return Some(if (0_i64 < 0_i64) { 182 } else { 185 });
        }
        182 => {
            l.v88 = 0_i64;
            l.v89 = l.v119;
            l.v90 = l.a3;
            return Some(if (0_i64 >= 192_i64) { 183 } else { 184 });
        }
        183 => {
            l.v88 = 0_i64;
            l.v89 = l.v119;
            l.v90 = l.a3;
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(131);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v43 = l.v58;
            return Some(if (0_i64 == 0_i64) { 188 } else { 198 });
        }
        188 => {
            l.v128 = 0_i64;
            l.v129 = (0_i64 as u64);
            l.v130 = (0_i64 as u64);
            l.v43 = 0_i64;
            l.v131 = (0_i64 as u64);
            l.v132 = 0_i64;
            l.v133 = 0_i64;
            l.v134 = 0_i64;
            l.v120 = l.v134;
            l.v124 = l.v132;
            l.v122 = l.v133;
            l.v126 = l.v57;
            return Some(if (0_i64 == 0_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(201);
        }
        190 => {
            return Some(197);
        }
        191 => {
            l.v121 = l.v134;
            l.v125 = l.v132;
            l.v123 = l.v133;
            l.v127 = l.v57;
            return Some(if (0_i64 > -65_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(231);
        }
        193 => {
            return Some(196);
        }
        194 => {
            // function_1726a0(v58, v57, 0, v134, &g8);
            l.v52 = l.v128;
            l.v54 = l.v133;
            return Some(207);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(200);
        }
        198 => {
            return Some(133);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part5(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v121 = l.v120;
            l.v125 = l.v124;
            l.v123 = l.v122;
            l.v127 = l.v126;
            l.v135 = l.v124;
            l.v136 = 0_i64;
            l.v137 = l.v122;
            l.v138 = l.v126;
            return Some(if (l.v120 == 0_i64) { 202 } else { 204 });
        }
        202 => {
            return Some(221);
        }
        203 => {
            return Some(206);
        }
        204 => {
            return Some(231);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v139 = l.v54;
            l.v140 = (0_i64 as u64);
            l.v141 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 208 } else { 214 });
        }
        208 => {
            l.v80 = 0_i64;
            l.v83 = l.v56;
            l.v85 = l.a3;
            return Some(if (l.v141 == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(98);
        }
        210 => {
            return Some(213);
        }
        211 => {
            return Some(266);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(220);
        }
        214 => {
            return Some(if (0_i64 > -65_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(266);
        }
        216 => {
            return Some(219);
        }
        217 => {
            l.v43 = l.v58;
            l.v120 = 0_i64;
            l.v124 = l.v141;
            l.v122 = l.v139;
            l.v126 = l.v139;
            return Some(201);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v142 = (l.v138 as u64);
            l.v143 = (l.v135 as u64);
            l.v144 = (0_i64 as u64);
            l.v145 = l.v136;
            return Some(if (0_i64 == 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(260);
        }
        223 => {
            return Some(230);
        }
        224 => {
            l.v146 = l.v136;
            return Some(if (0_i64 > -65_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(297);
        }
        226 => {
            return Some(229);
        }
        227 => {
            l.v43 = l.v58;
            // function_1726a0(v58, v142, 0, v144, &g8);
            l.v145 = 0_i64;
            return Some(260);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(if (l.v121 != 1_i64) { 232 } else { 257 });
        }
        232 => {
            l.v149 = 0_i64;
            l.v43 = 0_i64;
            l.v150 = 0_i64;
            // unsigned char v151 = *(char *)(v150 + v58);
            l.v152 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 233 } else { 236 });
        }
        233 => {
            l.v152 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 234 } else { 235 });
        }
        234 => {
            l.v152 = 0_i64;
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            // unsigned char v153 = *(char *)(v58 + 1 + v150);
            l.v154 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 237 } else { 240 });
        }
        237 => {
            l.v154 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 238 } else { 239 });
        }
        238 => {
            l.v154 = 0_i64;
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part6(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            l.v155 = (l.v152.wrapping_add(l.v154));
            // v150 += 2;
            l.v43 = l.v150;
            l.v156 = l.v155;
            return Some(241);
        }
        241 => {
            return Some(if (l.v149 != l.v150) { 242 } else { 251 });
        }
        242 => {
            // v151 = *(char *)(v150 + v58);
            l.v152 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 243 } else { 246 });
        }
        243 => {
            l.v152 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 244 } else { 245 });
        }
        244 => {
            l.v152 = 0_i64;
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            // v153 = *(char *)(v58 + 1 + v150);
            l.v154 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 247 } else { 250 });
        }
        247 => {
            l.v154 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 248 } else { 249 });
        }
        248 => {
            l.v154 = 0_i64;
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v155 = (l.v152.wrapping_add((l.v156.wrapping_add(l.v154))));
            // v150 += 2;
            l.v43 = l.v150;
            l.v156 = l.v155;
            return Some(241);
        }
        251 => {
            l.v147 = l.v149;
            l.v148 = l.v155;
            l.v135 = l.v125;
            l.v136 = l.v155;
            l.v137 = l.v123;
            l.v138 = l.v127;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v121.wrapping_rem(_d) } }) == 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(221);
        }
        253 => {
            return Some(256);
        }
        254 => {
            return Some(326);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(259);
        }
        257 => {
            l.v43 = 0_i64;
            l.v147 = 0_i64;
            l.v148 = 0_i64;
            return Some(326);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v103 = 0_i64;
            l.v104 = l.v145;
            l.v105 = l.v137;
            l.v106 = l.a3;
            l.v146 = l.v145;
            return Some(if ((l.v144 as i64) == 0_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(173);
        }
        262 => {
            return Some(265);
        }
        263 => {
            return Some(297);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v157 = 0_i64;
            l.v158 = 0_i64;
            return Some(if (l.v141 != 1_i64) { 267 } else { 294 });
        }
        267 => {
            l.v159 = 0_i64;
            l.v160 = 0_i64;
            // unsigned char v161 = *(char *)(v160 + v58);
            l.v43 = 1_i64;
            l.v162 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 268 } else { 271 });
        }
        268 => {
            l.v162 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 269 } else { 270 });
        }
        269 => {
            l.v162 = 0_i64;
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            // unsigned char v163 = *(char *)(v58 + 1 + v160);
            l.v164 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 272 } else { 276 });
        }
        272 => {
            return Some(if (0_i64 >= 192_i64) { 273 } else { 274 });
        }
        273 => {
            l.v165 = 0_i64;
            l.v43 = l.v165;
            l.v164 = l.v165;
            return Some(275);
        }
        274 => {
            l.v43 = 0_i64;
            l.v164 = 0_i64;
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v166 = (l.v162.wrapping_add(l.v164));
            // v160 += 2;
            l.v167 = l.v166;
            return Some(277);
        }
        277 => {
            return Some(if (l.v159 != l.v160) { 278 } else { 288 });
        }
        278 => {
            // v161 = *(char *)(v160 + v58);
            l.v43 = 1_i64;
            l.v162 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 279 } else { 282 });
        }
        279 => {
            l.v162 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part7(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v162 = 0_i64;
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            // v163 = *(char *)(v58 + 1 + v160);
            l.v164 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 283 } else { 287 });
        }
        283 => {
            return Some(if (0_i64 >= 192_i64) { 284 } else { 285 });
        }
        284 => {
            l.v165 = 0_i64;
            l.v43 = l.v165;
            l.v164 = l.v165;
            return Some(286);
        }
        285 => {
            l.v43 = 0_i64;
            l.v164 = 0_i64;
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v166 = (l.v162.wrapping_add((l.v167.wrapping_add(l.v164))));
            // v160 += 2;
            l.v167 = l.v166;
            return Some(277);
        }
        288 => {
            l.v157 = l.v166;
            l.v158 = l.v159;
            l.v80 = l.v166;
            l.v83 = l.v56;
            l.v85 = l.a3;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v141.wrapping_rem(_d) } }) == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(98);
        }
        290 => {
            return Some(293);
        }
        291 => {
            return Some(332);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(296);
        }
        294 => {
            return Some(332);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(if ((l.v144 as i64) != 1_i64) { 298 } else { 323 });
        }
        298 => {
            l.v170 = 0_i64;
            l.v43 = 0_i64;
            l.v171 = 0_i64;
            // unsigned char v172 = *(char *)(v171 + v58);
            l.v173 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 299 } else { 302 });
        }
        299 => {
            l.v173 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 300 } else { 301 });
        }
        300 => {
            l.v173 = 0_i64;
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            // unsigned char v174 = *(char *)(v58 + 1 + v171);
            l.v175 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 303 } else { 306 });
        }
        303 => {
            l.v175 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 304 } else { 305 });
        }
        304 => {
            l.v175 = 0_i64;
            return Some(305);
        }
        305 => {
            return Some(306);
        }
        306 => {
            l.v176 = (l.v173.wrapping_add(l.v175));
            // v171 += 2;
            l.v43 = l.v171;
            l.v177 = l.v176;
            return Some(307);
        }
        307 => {
            return Some(if (l.v170 != l.v171) { 308 } else { 317 });
        }
        308 => {
            // v172 = *(char *)(v171 + v58);
            l.v173 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 309 } else { 312 });
        }
        309 => {
            l.v173 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 310 } else { 311 });
        }
        310 => {
            l.v173 = 0_i64;
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            // v174 = *(char *)(v58 + 1 + v171);
            l.v175 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 313 } else { 316 });
        }
        313 => {
            l.v175 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 314 } else { 315 });
        }
        314 => {
            l.v175 = 0_i64;
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v176 = (l.v173.wrapping_add((l.v177.wrapping_add(l.v175))));
            // v171 += 2;
            l.v43 = l.v171;
            l.v177 = l.v176;
            return Some(307);
        }
        317 => {
            l.v103 = l.v176;
            l.v104 = l.v146;
            l.v105 = l.v137;
            l.v106 = l.a3;
            l.v168 = l.v170;
            l.v169 = l.v176;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v144 as i64).wrapping_rem(_d) } }) == 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(173);
        }
        319 => {
            return Some(322);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x137d510 | source=crates/kr-ui/src/domapi.rs:1022 | blocks=320..348
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_137d510_part8(l: &mut Locals137D510, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(342);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(325);
        }
        323 => {
            l.v43 = 0_i64;
            l.v168 = 0_i64;
            l.v169 = 0_i64;
            return Some(342);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(326);
        }
        326 => {
            // unsigned char v178 = *(char *)(v147 + v58);
            l.v43 = 0_i64;
            l.v179 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 327 } else { 330 });
        }
        327 => {
            l.v179 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 328 } else { 329 });
        }
        328 => {
            l.v179 = 0_i64;
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v135 = l.v125;
            l.v136 = (l.v179.wrapping_add(l.v148));
            l.v137 = l.v123;
            l.v138 = l.v127;
            return Some(221);
        }
        331 => {
            return Some(332);
        }
        332 => {
            // unsigned char v180 = *(char *)(v158 + v58);
            l.v82 = l.v157;
            l.v81 = 1_i64;
            l.v84 = l.v56;
            l.v86 = l.a3;
            return Some(if (0_i64 >= 0_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(96);
        }
        334 => {
            return Some(341);
        }
        335 => {
            l.v5 = l.v157;
            l.v7 = 0_i64;
            l.v181 = l.v56;
            l.v3 = l.a3;
            l.v82 = l.v157;
            l.v81 = 0_i64;
            l.v84 = l.v56;
            l.v86 = l.a3;
            return Some(if (0_i64 >= 192_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(81);
        }
        337 => {
            return Some(340);
        }
        338 => {
            return Some(96);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            // unsigned char v182 = *(char *)(v168 + v58);
            l.v43 = 0_i64;
            l.v183 = 1_i64;
            return Some(if (0_i64 < 0_i64) { 343 } else { 346 });
        }
        343 => {
            l.v183 = 0_i64;
            return Some(if (0_i64 >= 192_i64) { 344 } else { 345 });
        }
        344 => {
            l.v183 = 0_i64;
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v103 = (l.v183.wrapping_add(l.v169));
            l.v104 = l.v146;
            l.v105 = l.v137;
            l.v106 = l.a3;
            return Some(173);
        }
        347 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x137d510 | size=2560B | source=crates/kr-ui/src/domapi.rs:1022
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_137d510(result: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut l = Locals137D510 {
        a2,
        a3,
        a4,
        data: 0_i64,
        data2: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        n: 0_i32,
        result,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i128,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i64,
        v113: 0_i128,
        v114: 0_i128,
        v116: 0_i64,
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
        v129: 0_u64,
        v13: 0_i8,
        v130: 0_u64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i128,
        v140: 0_u64,
        v141: 0_i64,
        v142: 0_u64,
        v143: 0_u64,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v152: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v162: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v173: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v181: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v187: 0_i64,
        v188: 0_u64,
        v19: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v34: 0_i64,
        v35: 0_i8,
        v36: 0_i64,
        v37: 0_i8,
        v38: 0_i8,
        v39: 0_i8,
        v4: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_u32,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_i128,
        v65: 0_i64,
        v66: 0_i8,
        v67: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i8,
        v76: 0_i32,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v97: 0_i64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_137d510_part0(&mut l, _pc),
            1 => sub_137d510_part1(&mut l, _pc),
            2 => sub_137d510_part2(&mut l, _pc),
            3 => sub_137d510_part3(&mut l, _pc),
            4 => sub_137d510_part4(&mut l, _pc),
            5 => sub_137d510_part5(&mut l, _pc),
            6 => sub_137d510_part6(&mut l, _pc),
            7 => sub_137d510_part7(&mut l, _pc),
            8 => sub_137d510_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x1179220 | size=7970B | source=crates/kr-ui/src/domapi.rs:1165
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1179220(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    if (a3 == 0_i64) {
        return result;
    }
    v1 = 0_i64;
    return 0_i64;
    0_i64
}

// evidence=ida-hexrays | addr=0x11891d0 | size=259B | source=crates/kr-ui/src/domapi.rs:?
// attributed_module=kr_ui::domapi | attr_crate=kr-ui | attr_source=crates/kr-ui/src/domapi.rs:1582 | confidence=high
pub fn sub_11891d0(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i8 {
    #[allow(non_snake_case)]
    let sub_1726a0 = |_ptr: *const u8, len: u64, start: u64, end: u64| -> ! {
        panic!("slice index {start}..{end} out of bounds or not char boundary for len {len}")
    };
    let node = a1 as usize as *const i64;
    unsafe {
        let head = core::ptr::read_unaligned(node);
        let v6: u64 = if head < 0 {
            (head as u64) ^ 0x8000_0000_0000_0000_u64
        } else {
            1
        };
        if v6 == 2 {
            return 1;
        }
        if v6 == 1 {
            let attr_count = core::ptr::read_unaligned(node.add(5));
            if attr_count != 0 {
                let attrs = core::ptr::read_unaligned(node.add(4)) as usize as *const u8;
                let total_bytes = 48_i64.wrapping_mul(attr_count);
                let mut off: i64 = 0;
                loop {
                    let attr_ptr = attrs.add(off as usize);
                    let str_len =
                        core::ptr::read_unaligned(attr_ptr.add(16) as *const u64);
                    if str_len >= 3 {
                        let s = core::ptr::read_unaligned(attr_ptr.add(8) as *const u64)
                            as usize as *const u8;
                        if (*s.add(2) as i8) <= -65 {
                            sub_1726a0(s, str_len, 0, 2);
                        }
                        let v13 = *s;
                        let a6_lo = v13 | (32 * ((v13.wrapping_sub(65) < 0x1A_u8) as u8));
                        let c1 = *s.add(1);
                        let c1_lo = c1 | (32 * ((c1.wrapping_sub(65) < 0x1A_u8) as u8));
                        if a6_lo == 111 && c1_lo == 110 {
                            return 1;
                        }
                    }
                    off = off.wrapping_add(48);
                    if off == total_bytes {
                        break;
                    }
                }
            }
            let children_base = core::ptr::read_unaligned(node.add(7));
            let child_count = core::ptr::read_unaligned(node.add(8));
            let mut cur = children_base.wrapping_sub(72);
            let mut rem = 72_i64.wrapping_mul(child_count);
            while rem != 0 {
                cur = cur.wrapping_add(72);
                rem = rem.wrapping_sub(72);
                if sub_11891d0(cur, a2, a3, a4, a5, a6) != 0 {
                    return 1;
                }
            }
        }
    }
    0
}

#[cfg(test)]
mod domapi_lifted_tests {
    use super::*;

    #[test]
    fn test_11891d0_detects_on_attr_and_raw_html() {
        // Discriminant 2 (negative i64 ^ SIGN_BIT == 2) returns 1 immediately.
        let mut raw_node = [0_i64; 9];
        raw_node[0] = (2_u64 | 0x8000_0000_0000_0000_u64) as i64;
        assert_eq!(sub_11891d0(raw_node.as_ptr() as usize as i64, 0, 0, 0, 0, 0), 1);

        // Element node (head >= 0 -> v6 == 1) with "onclick" attribute.
        let onclick = b"onclick";
        let mut attr = [0_u8; 48];
        unsafe {
            core::ptr::write_unaligned(attr.as_mut_ptr().add(8) as *mut u64, onclick.as_ptr() as usize as u64);
            core::ptr::write_unaligned(attr.as_mut_ptr().add(16) as *mut u64, onclick.len() as u64);
        }
        let mut elem = [0_i64; 9];
        elem[4] = attr.as_ptr() as usize as i64;
        elem[5] = 1;
        assert_eq!(sub_11891d0(elem.as_ptr() as usize as i64, 0, 0, 0, 0, 0), 1);

        // Element node with safe "class" attribute returns 0.
        let class = b"class";
        unsafe {
            core::ptr::write_unaligned(attr.as_mut_ptr().add(8) as *mut u64, class.as_ptr() as usize as u64);
            core::ptr::write_unaligned(attr.as_mut_ptr().add(16) as *mut u64, class.len() as u64);
        }
        assert_eq!(sub_11891d0(elem.as_ptr() as usize as i64, 0, 0, 0, 0, 0), 0);

        // Recursive child containing "ONLOAD" returns 1.
        let onload = b"ONLOAD";
        let mut child_attr = [0_u8; 48];
        unsafe {
            core::ptr::write_unaligned(child_attr.as_mut_ptr().add(8) as *mut u64, onload.as_ptr() as usize as u64);
            core::ptr::write_unaligned(child_attr.as_mut_ptr().add(16) as *mut u64, onload.len() as u64);
        }
        let mut child = [0_i64; 9];
        child[4] = child_attr.as_ptr() as usize as i64;
        child[5] = 1;
        elem[7] = child.as_ptr() as usize as i64;
        elem[8] = 1;
        assert_eq!(sub_11891d0(elem.as_ptr() as usize as i64, 0, 0, 0, 0, 0), 1);
    }
}
