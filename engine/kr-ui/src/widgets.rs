// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/widgets.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=481 | chunks=13
#[allow(dead_code)]
struct Locals1317D80 {
    a1: i64,
    a2: i64,
    a3: i32,
    a4: i64,
    a5: i64,
    mem: Vec<u8>,
    result: i64,
    result2: i64,
    size: i32,
    v1: u64,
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
    v11: u64,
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
    v193: i8,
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
    v211: u64,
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
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i8,
    v232: i8,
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
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: u64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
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
    v328: i64,
    v329: u64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v34: i64,
    v340: i64,
    v341: i64,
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
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: u64,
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
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v39: i64,
    v4: i128,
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
    v52: u64,
    v53: u64,
    v54: i64,
    v55: i64,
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

// split-helper 1/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part0(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = ((l.a3 as i64) as u64);
            l.v2 = l.a2;
            l.v3 = 0_i64;
            l.v4 = (0_i64 as i128);
            // unsigned char v29;
            return Some(if ((l.a3 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(257);
        }
        2 => {
            return Some(58);
        }
        3 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(257);
        }
        5 => {
            return Some(57);
        }
        6 => {
            return Some(if (0_i64 != 125_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(257);
        }
        8 => {
            return Some(56);
        }
        9 => {
            l.result = (l.v3.wrapping_add(1_i64));
            l.v22 = 0_i64;
            l.v31 = ((l.v1 as i64).wrapping_sub(2_i64));
            l.v24 = 0_i64;
            l.v26 = 8_i64;
            l.v19 = 0_i64;
            l.v17 = l.result;
            l.v5 = 0_i64;
            l.v7 = 0_i64;
            return Some(if (l.v31 != 0_i64) { 10 } else { 54 });
        }
        10 => {
            l.v27 = (l.result.wrapping_add(l.v31));
            l.v32 = 0_i64;
            l.v2 = l.v32;
            l.v33 = l.result;
            l.v34 = l.v31;
            l.v35 = 0_i64;
            l.v36 = 0_i64;
            l.v37 = 0_i64;
            l.v38 = 0_i64;
            l.v39 = 0_i64;
            return Some(11);
        }
        11 => {
            return Some(if true { 12 } else { 52 });
        }
        12 => {
            l.v13 = l.v39;
            l.v11 = (l.v38 as u64);
            l.v10 = l.v37;
            l.v8 = l.v36;
            l.v20 = l.v34;
            l.v28 = ((l.v11 as i64).wrapping_add(1_i64));
            // v29 = *(char *)v33;
            l.v30 = (l.v33.wrapping_add(1_i64));
            return Some(if (l.v35 == 0_i64) { 13 } else { 41 });
        }
        13 => {
            return Some(if (0_i64 < 126_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(52);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v44 = l.v20;
            l.v43 = 1_i64;
            l.v40 = l.v8;
            l.v41 = l.v10;
            l.v42 = l.v13;
            return Some(if (0_i64 != 34_i64) { 17 } else { 40 });
        }
        17 => {
            l.v44 = l.v20;
            l.v43 = 0_i64;
            l.v40 = l.v8;
            l.v41 = l.v10;
            l.v42 = l.v13;
            return Some(if (0_i64 == 44_i64) { 18 } else { 39 });
        }
        18 => {
            return Some(if ((l.v11 as i64) > l.v20) { 19 } else { 21 });
        }
        19 => {
            return Some(220);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(if ((l.v11 as i64) < l.v13) { 22 } else { 24 });
        }
        22 => {
            return Some(220);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if (l.v13 != l.v20) { 25 } else { 36 });
        }
        25 => {
            return Some(if (l.v13 != 0_i64) { 26 } else { 30 });
        }
        26 => {
            return Some(if (0_i64 < -64_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(220);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((l.v11 as i64) != l.v20) { 31 } else { 35 });
        }
        31 => {
            return Some(if (0_i64 < -64_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(220);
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
            l.v45 = l.v20;
            return Some(if (l.v8 == l.v22) { 37 } else { 38 });
        }
        37 => {
            // function_16f4262(v2);
            l.v2 = l.v32;
            l.v45 = 0_i64;
            return Some(38);
        }
        38 => {
            l.v46 = 0_i64;
            // *(int64_t *)(v46 | 8) = v13 + result;
            // *(int64_t *)(v46 + 16) = v11 - v13;
            l.v44 = l.v45;
            l.v43 = 0_i64;
            l.v40 = (l.v8.wrapping_add(1_i64));
            l.v41 = l.v10;
            l.v42 = l.v28;
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part1(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(48);
        }
        41 => {
            l.v44 = l.v20;
            l.v43 = 1_i64;
            l.v40 = l.v8;
            l.v41 = 0_i64;
            l.v42 = l.v13;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v10.wrapping_rem(_d) } }) == 0_i64) { 42 } else { 47 });
        }
        42 => {
            l.v44 = l.v20;
            l.v43 = 0_i64;
            l.v40 = l.v8;
            l.v41 = 0_i64;
            l.v42 = l.v13;
            return Some(if (0_i64 != 34_i64) { 43 } else { 46 });
        }
        43 => {
            l.v44 = l.v20;
            l.v43 = 1_i64;
            l.v40 = l.v8;
            l.v41 = 0_i64;
            l.v42 = l.v13;
            return Some(if (0_i64 == 92_i64) { 44 } else { 45 });
        }
        44 => {
            l.v44 = l.v20;
            l.v43 = 1_i64;
            l.v40 = l.v8;
            l.v41 = 0_i64;
            l.v42 = l.v13;
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v47 = l.v42;
            l.v48 = l.v41;
            l.v49 = l.v40;
            l.v50 = l.v44;
            l.v33 = l.v30;
            l.v34 = l.v50;
            l.v35 = l.v43;
            l.v36 = l.v49;
            l.v37 = l.v48;
            l.v38 = l.v28;
            l.v39 = l.v47;
            return Some(if (l.v30 == l.v27) { 49 } else { 51 });
        }
        49 => {
            l.v23 = 0_i64;
            l.v25 = 8_i64;
            l.v16 = l.result;
            l.v18 = l.v27;
            l.v21 = l.v50;
            l.v15 = 0_i64;
            l.v6 = l.v49;
            l.v9 = l.v48;
            l.v12 = l.v28;
            l.v14 = l.v47;
            return Some(398);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(11);
        }
        52 => {
            l._ret = l.result;
            return None;
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(349);
        }
        55 => {
            return Some(56);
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
            // *(int64_t *)(a1 + 16) = result2;
            // __asm_movups_93(*(int128_t *)&v2, __asm_movups(0));
            l._ret = l.result2;
            return None;
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v52 = (l.v51 as u64);
            l.v53 = (((l.v52 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v52 as i64) >= (l.v1 as i64)) { 62 } else { 66 });
        }
        62 => {
            l.result2 = 0_i64;
            return Some(if ((l.v53 as i64) > (l.v1 as i64)) { 63 } else { 65 });
        }
        63 => {
            return Some(59);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(70);
        }
        66 => {
            l.result2 = 0_i64;
            return Some(if (0_i64 == 38_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(59);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v54 = (l.v53 as i64);
            return Some(321);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v70 = l.v66;
            l.v71 = (l.v70.wrapping_add(l.v55));
            l.v72 = 0_i64;
            l.v73 = 0_i64;
            l.v74 = l.v70;
            return Some(if (0_i64 != -9187201950435737472_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(78);
        }
        74 => {
            return Some(77);
        }
        75 => {
            l.v62 = l.v65;
            l.v63 = (l.v70.wrapping_add(16_i64));
            return Some(89);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.result2 = 0_i64;
            return Some(if ((l.v56 as i64) == l.v74) { 79 } else { 81 });
        }
        79 => {
            return Some(59);
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part2(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v75 = ((l.v56 as i64).wrapping_sub(l.v74));
            l.v2 = 0_i64;
            l.v76 = 0_i64;
            l.v77 = (l.v76.wrapping_add(l.v74));
            l.v78 = (l.v77.wrapping_add(l.v55));
            return Some(82);
        }
        82 => {
            return Some(if (0_i64 != 38_i64) { 83 } else { 87 });
        }
        83 => {
            l.v79 = (l.v76.wrapping_add(1_i64));
            l.v2 = l.v79;
            l.result2 = 0_i64;
            return Some(if (l.v75 == l.v79) { 84 } else { 86 });
        }
        84 => {
            return Some(59);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v76 = l.v79;
            l.v77 = (l.v76.wrapping_add(l.v74));
            l.v78 = (l.v77.wrapping_add(l.v55));
            return Some(82);
        }
        87 => {
            l.v2 = l.v77;
            l.v51 = l.v78;
            return Some(61);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v65 = l.v62;
            l.v66 = l.v63;
            return Some(if (l.v63 > l.v62) { 90 } else { 92 });
        }
        90 => {
            return Some(78);
        }
        91 => {
            return Some(94);
        }
        92 => {
            return Some(72);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v81 = l.v80;
            l.v83 = l.v82;
            l.v85 = l.v84;
            l.v87 = l.v86;
            l.v89 = (l.v88.wrapping_add(l.v3));
            l.v91 = (l.v88.wrapping_add(l.v90));
            l.v92 = l.v83;
            l.v93 = l.v3;
            l.v94 = 0_i64;
            l.v96 = l.v95;
            l.v98 = l.v97;
            l.v100 = l.v99;
            return Some(96);
        }
        96 => {
            return Some(if true { 97 } else { 127 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v121 = l.v98;
            l.v117 = l.v94;
            l.v122 = l.v93;
            l.v123 = l.v92;
            l.v119 = (l.v87.wrapping_sub(l.v117));
            l.v120 = (l.v117.wrapping_add(l.v89));
            return Some(if (l.v119 < 16_i64) { 99 } else { 110 });
        }
        99 => {
            l.v116 = l.v123;
            l.v113 = l.v122;
            l.v118 = l.v87;
            l.v109 = l.v96;
            l.v103 = l.v121;
            l.v106 = l.v100;
            return Some(if (l.v87 == l.v117) { 100 } else { 102 });
        }
        100 => {
            return Some(127);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v124 = 0_i64;
            l.v115 = l.v123;
            l.v112 = l.v122;
            l.v108 = l.v119;
            l.v105 = l.v124;
            return Some(103);
        }
        103 => {
            return Some(if (0_i64 != 61_i64) { 104 } else { 108 });
        }
        104 => {
            l.v125 = (l.v124.wrapping_add(1_i64));
            l.v116 = l.v123;
            l.v113 = l.v122;
            l.v118 = l.v117;
            l.v109 = l.v119;
            l.v103 = l.v121;
            l.v106 = l.v125;
            return Some(if (l.v119 == l.v125) { 105 } else { 107 });
        }
        105 => {
            return Some(128);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v124 = l.v125;
            l.v115 = l.v123;
            l.v112 = l.v122;
            l.v108 = l.v119;
            l.v105 = l.v124;
            return Some(103);
        }
        108 => {
            return Some(173);
        }
        109 => {
            return Some(126);
        }
        110 => {
            l.v126 = 0_i64;
            return Some(if (l.v126 != 0_i64) { 111 } else { 123 });
        }
        111 => {
            l.v127 = 0_i64;
            l.v115 = l.v123;
            l.v112 = l.v122;
            l.v108 = l.v126;
            l.v105 = l.v127;
            return Some(112);
        }
        112 => {
            return Some(if (0_i64 != 61_i64) { 113 } else { 121 });
        }
        113 => {
            l.v128 = (l.v127.wrapping_add(1_i64));
            l.v129 = l.v128;
            return Some(if (l.v126 == l.v128) { 114 } else { 120 });
        }
        114 => {
            l.v130 = (l.v119.wrapping_sub(16_i64));
            l.v110 = l.v126;
            l.v101 = l.v130;
            l.v114 = l.v123;
            l.v111 = l.v122;
            l.v107 = l.v126;
            l.v102 = l.v121;
            l.v104 = l.v128;
            return Some(if (l.v126 > l.v130) { 115 } else { 117 });
        }
        115 => {
            return Some(203);
        }
        116 => {
            return Some(119);
        }
        117 => {
            return Some(195);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part3(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v127 = l.v129;
            l.v115 = l.v123;
            l.v112 = l.v122;
            l.v108 = l.v126;
            l.v105 = l.v127;
            return Some(112);
        }
        121 => {
            return Some(173);
        }
        122 => {
            return Some(125);
        }
        123 => {
            l.v110 = 0_i64;
            l.v101 = (l.v119.wrapping_sub(16_i64));
            return Some(195);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(96);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v131 = l.v106;
            l.v132 = l.v103;
            l.v133 = l.v109;
            l.v134 = l.v116;
            l.v135 = l.v118;
            l.v136 = l.v133;
            l.v137 = l.v132;
            l.v138 = l.v131;
            l.v139 = l.v87;
            return Some(if (l.v87 < 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(169);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.size = (l.v87 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v140 = l.v89;
            l.v141 = l.v89;
            l.v142 = l.v113;
            l.v143 = l.v133;
            l.v144 = l.v132;
            l.v145 = l.v131;
            l.v146 = l.v81;
            l.v147 = l.v87;
            return Some(if l.mem.is_empty() { 132 } else { 134 });
        }
        132 => {
            return Some(171);
        }
        133 => {
            return Some(134);
        }
        134 => {
            // memcpy: memcpy(mem, (int64_t *)v89, size);
            l.v148 = 1_i64;
            l.v149 = (l.mem.len() as i64);
            l.v150 = l.v133;
            l.v151 = l.v132;
            l.v152 = l.v87;
            l.v153 = 0_i64;
            return Some(216);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v214 = l.v197;
            l.v213 = l.v196;
            l.v212 = l.v194;
            l.v211 = ((l.v195.wrapping_add(l.v188)) as u64);
            l.v209 = ((l.v211 as i64).wrapping_add(1_i64));
            return Some(if ((l.v211 as i64) < (l.v1 as i64)) { 137 } else { 141 });
        }
        137 => {
            return Some(if (0_i64 == 38_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(305);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v179 = l.v212;
            l.v180 = l.v213;
            l.v181 = l.v214;
            l.v182 = l.v209;
            l.v183 = l.v209;
            l.v184 = l.v213;
            l.v185 = l.v214;
            return Some(if (l.v209 > (l.v1 as i64)) { 142 } else { 144 });
        }
        142 => {
            return Some(310);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(275);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v367 = (l.v205 as u64);
            l.v368 = l.v204;
            l.v369 = 0_i64;
            l.v370 = (l.v369 ^ 2748926567846913574_i64);
            l.v371 = 0_i64;
            l.v206 = l.v368;
            l.v207 = 2748926567846913574_i64;
            l.v208 = l.v370;
            return Some(147);
        }
        147 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 148 } else { 152 });
        }
        148 => {
            l.v372 = (l.v368.wrapping_add(16_i64));
            l.v373 = l.v372;
            l.v206 = l.v372;
            l.v207 = 2748926567846913574_i64;
            l.v208 = l.v370;
            return Some(if (l.v372 > (l.v367 as i64)) { 149 } else { 151 });
        }
        149 => {
            return Some(152);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v368 = l.v373;
            l.v369 = 0_i64;
            l.v370 = (l.v369 ^ 2748926567846913574_i64);
            l.v371 = 0_i64;
            l.v206 = l.v368;
            l.v207 = 2748926567846913574_i64;
            l.v208 = l.v370;
            return Some(147);
        }
        152 => {
            return Some(154);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v374 = l.v208;
            l.v375 = l.v207;
            l.v376 = l.v206;
            return Some(if (l.v189 == l.v376) { 155 } else { 161 });
        }
        155 => {
            l.v377 = 0_i64;
            l.v2 = l.v88;
            l.v378 = ((l.v1 as i64).wrapping_sub(l.v88));
            l.v217 = l.v377;
            l.v218 = l.v189;
            l.v219 = l.v375;
            l.v220 = l.v374;
            l.v221 = (l.v1 as i64);
            l.v86 = l.v378;
            l.v84 = l.v88;
            l.v82 = l.v377;
            l.v95 = l.v189;
            l.v97 = l.v375;
            l.v99 = l.v374;
            l.v80 = (l.v1 as i64);
            return Some(if (l.v378 == 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(214);
        }
        157 => {
            return Some(160);
        }
        158 => {
            return Some(95);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part4(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v379 = ((l.v1 as i64).wrapping_sub((l.v376.wrapping_sub(l.v188))));
            l.v380 = 0_i64;
            l.v381 = (l.v380.wrapping_add(l.v376));
            l.v194 = l.v379;
            l.v195 = l.v381;
            l.v196 = l.v375;
            l.v197 = l.v374;
            return Some(162);
        }
        162 => {
            return Some(if (0_i64 != 38_i64) { 163 } else { 167 });
        }
        163 => {
            l.v382 = (l.v380.wrapping_add(1_i64));
            l.v179 = l.v379;
            l.v180 = l.v375;
            l.v181 = l.v374;
            l.v182 = (l.v1 as i64);
            l.v383 = l.v382;
            return Some(if (l.v379 == l.v382) { 164 } else { 166 });
        }
        164 => {
            return Some(310);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v380 = l.v383;
            l.v381 = (l.v380.wrapping_add(l.v376));
            l.v194 = l.v379;
            l.v195 = l.v381;
            l.v196 = l.v375;
            l.v197 = l.v374;
            return Some(162);
        }
        167 => {
            return Some(136);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v23 = l.v154;
            panic!("capacity overflow");
            l.v18 = l.v134;
            l.v21 = l.v135;
            l.v15 = l.v136;
            l.v6 = l.v137;
            l.v9 = l.v138;
            l.v12 = l.v81;
            l.v14 = l.v139;
            return Some(398);
        }
        170 => {
            return Some(171);
        }
        171 => {
            panic!("allocation failed");
            l.v222 = l.v140;
            l.v223 = l.v141;
            l.v224 = l.v142;
            l.v225 = l.v143;
            l.v226 = l.v144;
            l.v227 = l.v145;
            l.v228 = l.v146;
            l.v229 = l.v147;
            return Some(416);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v256 = l.v108;
            l.v289 = l.v112;
            l.v290 = l.v115;
            l.v258 = (l.v105.wrapping_add(l.v117));
            l.v291 = (l.v258.wrapping_add(1_i64));
            return Some(if (l.v258 < l.v87) { 174 } else { 190 });
        }
        174 => {
            return Some(if (0_i64 == 61_i64) { 175 } else { 189 });
        }
        175 => {
            l.v259 = (l.v87.wrapping_sub(l.v291));
            l.v257 = (l.v291.wrapping_add(l.v89));
            return Some(if (l.v258 < 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(169);
        }
        177 => {
            return Some(188);
        }
        178 => {
            l.v263 = l.v89;
            l.v254 = l.v290;
            l.v261 = 1_i64;
            l.v255 = l.v117;
            return Some(if (l.v258 == 0_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(426);
        }
        180 => {
            return Some(187);
        }
        181 => {
            l.v292 = 0_i64;
            l.v251 = l.v258;
            l.v252 = l.v81;
            return Some(if (l.v292 == 0_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(424);
        }
        183 => {
            return Some(186);
        }
        184 => {
            // memcpy: memcpy((int64_t *)v292, (int64_t *)v89, (int32_t)v258);
            l.v263 = l.v258;
            l.v254 = l.v89;
            l.v261 = l.v292;
            l.v255 = l.v89;
            return Some(426);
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
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v92 = l.v290;
            l.v93 = l.v289;
            l.v94 = l.v291;
            l.v96 = l.v256;
            l.v98 = l.v291;
            l.v100 = l.v258;
            l.v116 = l.v290;
            l.v113 = l.v289;
            l.v118 = l.v291;
            l.v109 = l.v256;
            l.v103 = l.v291;
            l.v106 = l.v258;
            return Some(if (l.v87 < l.v291) { 191 } else { 193 });
        }
        191 => {
            return Some(128);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(98);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v293 = (l.v101 as u64);
            l.v294 = (l.v91.wrapping_add(l.v117));
            l.v295 = l.v110;
            l.v296 = (l.v295.wrapping_add(l.v294));
            l.v297 = 0_i64;
            l.v298 = 0_i64;
            l.v299 = ((72340172838076672_i64.wrapping_sub(l.v298)) | l.v298);
            l.v300 = 0_i64;
            l.v114 = 72340172838076672_i64;
            l.v111 = l.v299;
            l.v107 = l.v295;
            l.v102 = l.v300;
            l.v104 = l.v294;
            return Some(196);
        }
        196 => {
            return Some(if (l.v300 == -9187201950435737472_i64) { 197 } else { 201 });
        }
        197 => {
            l.v301 = (l.v295.wrapping_add(16_i64));
            l.v302 = l.v301;
            l.v114 = 72340172838076672_i64;
            l.v111 = l.v299;
            l.v107 = l.v301;
            l.v102 = l.v300;
            l.v104 = l.v294;
            return Some(if (l.v301 > (l.v293 as i64)) { 198 } else { 200 });
        }
        198 => {
            return Some(201);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part5(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v295 = l.v302;
            l.v296 = (l.v295.wrapping_add(l.v294));
            l.v297 = 0_i64;
            l.v298 = 0_i64;
            l.v299 = ((72340172838076672_i64.wrapping_sub(l.v298)) | l.v298);
            l.v300 = 0_i64;
            l.v114 = 72340172838076672_i64;
            l.v111 = l.v299;
            l.v107 = l.v295;
            l.v102 = l.v300;
            l.v104 = l.v294;
            return Some(196);
        }
        201 => {
            return Some(203);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v303 = l.v102;
            l.v304 = l.v107;
            l.v305 = l.v111;
            l.v306 = l.v114;
            l.v116 = l.v306;
            l.v113 = l.v305;
            l.v118 = l.v117;
            l.v109 = l.v119;
            l.v103 = l.v303;
            l.v106 = l.v104;
            return Some(if (l.v119 == l.v304) { 204 } else { 206 });
        }
        204 => {
            return Some(128);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v307 = (l.v119.wrapping_sub(l.v304));
            l.v308 = 0_i64;
            l.v309 = (l.v308.wrapping_add(l.v304));
            l.v115 = l.v306;
            l.v112 = l.v305;
            l.v108 = l.v304;
            l.v105 = l.v309;
            return Some(207);
        }
        207 => {
            return Some(if (0_i64 != 61_i64) { 208 } else { 212 });
        }
        208 => {
            l.v310 = (l.v308.wrapping_add(1_i64));
            l.v311 = l.v310;
            l.v116 = l.v306;
            l.v113 = l.v305;
            l.v118 = l.v117;
            l.v109 = l.v304;
            l.v103 = l.v303;
            l.v106 = l.v310;
            return Some(if (l.v307 == l.v310) { 209 } else { 211 });
        }
        209 => {
            return Some(128);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v308 = l.v311;
            l.v309 = (l.v308.wrapping_add(l.v304));
            l.v115 = l.v306;
            l.v112 = l.v305;
            l.v108 = l.v304;
            l.v105 = l.v309;
            return Some(207);
        }
        212 => {
            return Some(173);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v165 = l.v88;
            l.v166 = 1_i64;
            l.v167 = l.v217;
            l.v168 = l.v218;
            l.v169 = l.v219;
            l.v170 = l.v220;
            l.v171 = l.v221;
            return Some(264);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(if (l.v154 == (l.v4 as i64)) { 217 } else { 218 });
        }
        217 => {
            // function_178a98d((int64_t)&v4);
            return Some(218);
        }
        218 => {
            l.v155 = 0_i64;
            // *(int64_t *)(v155 | 8) = v152;
            // *(int64_t *)(v155 + 16) = v149;
            // *(int64_t *)(v155 + 24) = v152;
            // *(int64_t *)(v155 + 32) = v153;
            // *(int64_t *)(v155 + 40) = v148;
            // *(int64_t *)(v155 + 48) = v153;
            l.v156 = 0_i64;
            l.v2 = l.v156;
            l.v157 = l.v156;
            l.v158 = (l.v154.wrapping_add(1_i64));
            l.v159 = 0_i64;
            l.v160 = 0_i64;
            l.v161 = l.v150;
            l.v162 = l.v151;
            l.v163 = l.v152;
            l.v164 = l.v81;
            return Some(261);
        }
        219 => {
            return Some(220);
        }
        220 => {
            // function_1726a0(result, v20, v13, v11, &g174, v29);
            l.v140 = l.v13;
            l.v141 = l.v27;
            l.v142 = l.v30;
            l.v143 = 0_i64;
            l.v144 = l.v8;
            l.v145 = l.v10;
            l.v146 = l.v28;
            l.v147 = l.v13;
            return Some(171);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v269 = l.v312;
            l.v314 = l.v313;
            l.v316 = l.v315;
            l.v317 = l.v314;
            l.v318 = l.v269;
            return Some(if (l.v319 == 58_i64) { 223 } else { 243 });
        }
        223 => {
            l.v316 = 1_i64;
            l.v317 = l.v314;
            l.v318 = l.v269;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v315.wrapping_rem(_d) } }) == 0_i64) { 224 } else { 242 });
        }
        224 => {
            return Some(if (l.v266 == 0_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(440);
        }
        226 => {
            return Some(241);
        }
        227 => {
            return Some(if (l.v266 >= l.v270) { 228 } else { 234 });
        }
        228 => {
            return Some(if (l.v266 != l.v270) { 229 } else { 231 });
        }
        229 => {
            return Some(468);
        }
        230 => {
            return Some(233);
        }
        231 => {
            return Some(440);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(240);
        }
        234 => {
            return Some(if (0_i64 > -65_i64) { 235 } else { 237 });
        }
        235 => {
            return Some(440);
        }
        236 => {
            return Some(239);
        }
        237 => {
            return Some(468);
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

// split-helper 7/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part6(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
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
            return Some(247);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v316 = (l.v315 ^ 1_i64);
            l.v317 = l.v333;
            l.v318 = l.v334;
            return Some(247);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v283 = l.v281;
            l.v284 = l.v277;
            l.v285 = l.v318;
            l.v286 = l.v320;
            l.v288 = l.v278;
            l.v321 = l.v316;
            l.v322 = ((l.v266.wrapping_sub(l.v267)).wrapping_add(l.v317));
            l.v323 = l.v317;
            l.v324 = l.v318;
            return Some(if (l.v317 == l.v325) { 248 } else { 250 });
        }
        248 => {
            return Some(252);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(359);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v344 = (l.v343.wrapping_add(16_i64));
            l.v345 = l.v283;
            l.v346 = l.v286;
            l.v347 = l.v288;
            l.v348 = l.v283;
            l.v349 = l.v284;
            l.v350 = l.v285;
            l.v351 = l.v286;
            l.v352 = l.v288;
            l.v353 = l.v344;
            return Some(if (l.v344 == l.v284) { 253 } else { 255 });
        }
        253 => {
            return Some(394);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(355);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v2 = 0_i64;
            l.v54 = 0_i64;
            return Some(if (l.v3 != 0_i64) { 258 } else { 318 });
        }
        258 => {
            l.v90 = (l.v3.wrapping_add(8_i64));
            l.v157 = 0_i64;
            l.v158 = 0_i64;
            l.v159 = 0_i64;
            l.v160 = 0_i64;
            l.v164 = 0_i64;
            return Some(259);
        }
        259 => {
            return Some(if true { 260 } else { 317 });
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v154 = l.v158;
            l.v165 = l.v157;
            l.v166 = l.v159;
            l.v167 = l.v160;
            l.v168 = l.v161;
            l.v169 = l.v162;
            l.v170 = l.v163;
            l.v171 = l.v164;
            return Some(262);
        }
        262 => {
            return Some(if true { 263 } else { 315 });
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v172 = l.v167;
            l.v173 = l.v165;
            l.v174 = l.v166;
            l.v175 = l.v168;
            l.v176 = l.v169;
            l.v177 = l.v170;
            l.v178 = l.v171;
            return Some(265);
        }
        265 => {
            return Some(if true { 266 } else { 309 });
        }
        266 => {
            l.result2 = l.v154;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v174.wrapping_rem(_d) } }) != 0_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(59);
        }
        268 => {
            return Some(269);
        }
        269 => {
            l.v88 = l.v173;
            l.v179 = l.v175;
            l.v180 = l.v176;
            l.v181 = l.v177;
            l.v182 = l.v178;
            l.v183 = l.v178;
            l.v184 = l.v176;
            l.v185 = l.v177;
            return Some(if (l.v178 > (l.v1 as i64)) { 270 } else { 272 });
        }
        270 => {
            return Some(309);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(if true { 274 } else { 304 });
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v186 = l.v185;
            l.v187 = l.v184;
            l.v188 = l.v183;
            l.v189 = ((l.v1 as i64).wrapping_sub(l.v188));
            l.v190 = (l.v188.wrapping_add(l.v3));
            return Some(if (l.v189 < 16_i64) { 276 } else { 287 });
        }
        276 => {
            l.v179 = l.v189;
            l.v180 = l.v187;
            l.v181 = l.v186;
            l.v182 = (l.v1 as i64);
            l.v191 = 0_i64;
            return Some(if (l.v188 == (l.v1 as i64)) { 277 } else { 279 });
        }
        277 => {
            return Some(310);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v192 = l.v191;
            l.v193 = (0_i64 as i8);
            l.v194 = l.v189;
            l.v195 = l.v192;
            l.v196 = l.v187;
            l.v197 = l.v186;
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part7(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(if ((l.v193 as i64) != 38_i64) { 281 } else { 285 });
        }
        281 => {
            l.v198 = (l.v192.wrapping_add(1_i64));
            l.v179 = l.v189;
            l.v180 = l.v187;
            l.v181 = l.v186;
            l.v182 = (l.v1 as i64);
            l.v191 = l.v198;
            return Some(if (l.v189 == l.v198) { 282 } else { 284 });
        }
        282 => {
            return Some(310);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v192 = l.v191;
            l.v193 = (0_i64 as i8);
            l.v194 = l.v189;
            l.v195 = l.v192;
            l.v196 = l.v187;
            l.v197 = l.v186;
            return Some(280);
        }
        285 => {
            return Some(136);
        }
        286 => {
            return Some(303);
        }
        287 => {
            l.v199 = 0_i64;
            return Some(if (l.v199 != 0_i64) { 288 } else { 300 });
        }
        288 => {
            l.v200 = 0_i64;
            l.v194 = l.v189;
            l.v195 = l.v200;
            l.v196 = l.v187;
            l.v197 = l.v186;
            return Some(289);
        }
        289 => {
            return Some(if (0_i64 != 38_i64) { 290 } else { 298 });
        }
        290 => {
            l.v201 = (l.v200.wrapping_add(1_i64));
            l.v202 = l.v201;
            return Some(if (l.v199 == l.v201) { 291 } else { 297 });
        }
        291 => {
            l.v203 = (l.v189.wrapping_sub(16_i64));
            l.v204 = l.v199;
            l.v205 = l.v203;
            l.v206 = l.v199;
            l.v207 = l.v187;
            l.v208 = l.v186;
            return Some(if (l.v199 > l.v203) { 292 } else { 294 });
        }
        292 => {
            return Some(154);
        }
        293 => {
            return Some(296);
        }
        294 => {
            return Some(146);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v200 = l.v202;
            l.v194 = l.v189;
            l.v195 = l.v200;
            l.v196 = l.v187;
            l.v197 = l.v186;
            return Some(289);
        }
        298 => {
            return Some(136);
        }
        299 => {
            return Some(302);
        }
        300 => {
            l.v204 = 0_i64;
            l.v205 = (l.v189.wrapping_sub(16_i64));
            return Some(146);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(273);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v2 = l.v209;
            l.v210 = ((l.v211 as i64).wrapping_sub(l.v88));
            l.v173 = l.v209;
            l.v174 = 0_i64;
            l.v175 = l.v212;
            l.v176 = l.v213;
            l.v177 = l.v214;
            l.v178 = l.v209;
            l.v86 = l.v210;
            l.v84 = l.v209;
            l.v82 = l.v172;
            l.v95 = l.v212;
            l.v97 = l.v213;
            l.v99 = l.v214;
            l.v80 = l.v209;
            return Some(if (l.v210 != 0_i64) { 306 } else { 308 });
        }
        306 => {
            return Some(95);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(265);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v215 = 0_i64;
            l.v2 = l.v88;
            l.v216 = ((l.v1 as i64).wrapping_sub(l.v88));
            l.v217 = l.v215;
            l.v218 = l.v179;
            l.v219 = l.v180;
            l.v220 = l.v181;
            l.v221 = l.v182;
            l.v86 = l.v216;
            l.v84 = l.v88;
            l.v82 = l.v215;
            l.v95 = l.v179;
            l.v97 = l.v180;
            l.v99 = l.v181;
            l.v80 = l.v182;
            return Some(if (l.v216 != 0_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(315);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(214);
        }
        314 => {
            return Some(262);
        }
        315 => {
            return Some(95);
        }
        316 => {
            return Some(259);
        }
        317 => {
            return Some(347);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(if true { 320 } else { 346 });
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part8(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v55 = l.v54;
            l.v56 = (((l.v1 as i64).wrapping_sub(l.v55)) as u64);
            return Some(if ((l.v56 as i64) >= 16_i64) { 322 } else { 334 });
        }
        322 => {
            l.v57 = 0_i64;
            return Some(if (l.v57 != 0_i64) { 323 } else { 331 });
        }
        323 => {
            l.v2 = 0_i64;
            l.v58 = 0_i64;
            l.v59 = (l.v58.wrapping_add(l.v55));
            l.v51 = l.v59;
            return Some(324);
        }
        324 => {
            return Some(if (0_i64 != 38_i64) { 325 } else { 329 });
        }
        325 => {
            l.v60 = (l.v58.wrapping_add(1_i64));
            l.v2 = l.v60;
            return Some(if (l.v57 == l.v60) { 326 } else { 328 });
        }
        326 => {
            l.v61 = ((l.v56 as i64).wrapping_sub(16_i64));
            l.v2 = l.v61;
            l.v62 = l.v61;
            l.v63 = l.v57;
            return Some(89);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v58 = l.v60;
            l.v59 = (l.v58.wrapping_add(l.v55));
            l.v51 = l.v59;
            return Some(324);
        }
        329 => {
            return Some(61);
        }
        330 => {
            return Some(333);
        }
        331 => {
            l.v64 = ((l.v56 as i64).wrapping_sub(16_i64));
            l.v2 = l.v64;
            l.v65 = l.v64;
            l.v66 = 0_i64;
            return Some(72);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(345);
        }
        334 => {
            l.result2 = 0_i64;
            return Some(if (l.v55 == (l.v1 as i64)) { 335 } else { 337 });
        }
        335 => {
            return Some(346);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v2 = 0_i64;
            l.v67 = 0_i64;
            l.v68 = (l.v67.wrapping_add(l.v55));
            l.v51 = l.v68;
            return Some(338);
        }
        338 => {
            return Some(if (0_i64 != 38_i64) { 339 } else { 343 });
        }
        339 => {
            l.v69 = (l.v67.wrapping_add(1_i64));
            l.v2 = l.v69;
            l.result2 = 0_i64;
            return Some(if ((l.v56 as i64) == l.v69) { 340 } else { 342 });
        }
        340 => {
            return Some(59);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v67 = l.v69;
            l.v68 = (l.v67.wrapping_add(l.v55));
            l.v51 = l.v68;
            return Some(338);
        }
        343 => {
            return Some(61);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(319);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(59);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v272 = l.v26;
            l.v355 = l.v22;
            return Some(if (l.v7 == l.v22) { 350 } else { 351 });
        }
        350 => {
            // function_16f4262((int64_t)&v22);
            l.v355 = l.v22;
            return Some(351);
        }
        351 => {
            l.v356 = 0_i64;
            // *(int64_t *)v356 = v5 + v17;
            // *(int64_t *)(v356 + 8) = v19 - v5;
            l.v345 = l.v24;
            l.v346 = l.v355;
            l.v347 = l.v272;
            return Some(if (l.v7 != -1_i64) { 352 } else { 393 });
        }
        352 => {
            l.v287 = 0_i64;
            l.v348 = l.v24;
            l.v349 = (l.v356.wrapping_add(16_i64));
            l.v350 = l.v357;
            l.v351 = l.v355;
            l.v352 = l.v272;
            l.v353 = l.v272;
            return Some(353);
        }
        353 => {
            return Some(if true { 354 } else { 392 });
        }
        354 => {
            return Some(355);
        }
        355 => {
            l.v343 = l.v353;
            l.v278 = l.v352;
            l.v320 = l.v351;
            l.v354 = l.v350;
            l.v277 = l.v349;
            l.v281 = l.v348;
            l.v270 = 0_i64;
            l.v283 = l.v281;
            l.v284 = l.v277;
            l.v285 = l.v354;
            l.v286 = l.v320;
            l.v288 = l.v278;
            return Some(if (l.v270 != 0_i64) { 356 } else { 390 });
        }
        356 => {
            l.v265 = 0_i64;
            l.v325 = (l.v265.wrapping_add(l.v270));
            l.v321 = 0_i64;
            l.v322 = 0_i64;
            l.v323 = l.v265;
            l.v324 = l.v354;
            return Some(357);
        }
        357 => {
            return Some(if true { 358 } else { 389 });
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v326 = l.v324;
            l.v267 = l.v323;
            l.v266 = l.v322;
            l.v315 = l.v321;
            // unsigned char v327 = *(char *)v267;
            l.v328 = 0_i64;
            l.v2 = l.v328;
            return Some(if (0_i64 < 0_i64) { 360 } else { 382 });
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part9(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            l.v329 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v328.wrapping_rem(_d) } }) as u64);
            l.v330 = 0_i64;
            l.v331 = (l.v267.wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 361 } else { 367 });
        }
        361 => {
            l.v332 = 0_i64;
            l.v2 = l.v332;
            l.v333 = l.v331;
            l.v334 = l.v326;
            l.v319 = l.v332;
            l.v313 = l.v331;
            l.v312 = l.v326;
            return Some(if (l.v332 != 34_i64) { 362 } else { 364 });
        }
        362 => {
            return Some(222);
        }
        363 => {
            return Some(366);
        }
        364 => {
            return Some(245);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(381);
        }
        367 => {
            l.v335 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 368 } else { 374 });
        }
        368 => {
            l.v336 = (l.v267.wrapping_add(3_i64));
            l.v337 = 0_i64;
            l.v2 = l.v337;
            l.v333 = l.v336;
            l.v334 = 34_i64;
            l.v319 = l.v337;
            l.v313 = l.v336;
            l.v312 = l.v337;
            return Some(if (l.v337 == 34_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(245);
        }
        370 => {
            return Some(373);
        }
        371 => {
            return Some(222);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(380);
        }
        374 => {
            l.v338 = (l.v267.wrapping_add(4_i64));
            // unsigned char v339 = *(char *)(v267 + 3);
            l.v340 = 0_i64;
            l.v341 = 0_i64;
            l.v2 = l.v341;
            l.v333 = l.v338;
            l.v334 = l.v340;
            l.v319 = l.v341;
            l.v313 = l.v338;
            l.v312 = l.v340;
            return Some(if (l.v341 != 34_i64) { 375 } else { 377 });
        }
        375 => {
            return Some(222);
        }
        376 => {
            return Some(379);
        }
        377 => {
            return Some(245);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(388);
        }
        382 => {
            l.v342 = (l.v267.wrapping_add(1_i64));
            l.v333 = l.v342;
            l.v334 = l.v326;
            l.v319 = l.v328;
            l.v313 = l.v342;
            l.v312 = l.v326;
            return Some(if (0_i64 != 34_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(222);
        }
        384 => {
            return Some(387);
        }
        385 => {
            return Some(245);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(357);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(252);
        }
        391 => {
            return Some(353);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(394);
        }
        394 => {
            l.result2 = l.v345;
            return Some(if (l.v346 != 0_i64) { 395 } else { 396 });
        }
        395 => {
            // free((int64_t *)v347);
            l.result2 = l.v345;
            return Some(396);
        }
        396 => {
            return Some(59);
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v358 = l.v14;
            l.v359 = l.v6;
            l.v360 = l.v15;
            l.v361 = l.v21;
            l.v362 = l.v16;
            l.v363 = l.v23;
            l.v24 = l.v363;
            l.v26 = l.v25;
            l.v19 = l.v361;
            l.v17 = l.v362;
            l.v357 = l.v360;
            l.v5 = 0_i64;
            l.v7 = l.v359;
            return Some(if (l.v358 == 0_i64) { 399 } else { 401 });
        }
        399 => {
            return Some(349);
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part10(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(415);
        }
        401 => {
            l.v364 = l.v12;
            l.v365 = l.v9;
            l.v366 = l.v18;
            return Some(if (l.v358 >= l.v361) { 402 } else { 408 });
        }
        402 => {
            l.v24 = l.v363;
            l.v26 = l.v25;
            l.v19 = l.v361;
            l.v17 = l.v362;
            l.v357 = l.v360;
            l.v5 = l.v361;
            l.v7 = l.v359;
            l.v222 = l.v361;
            l.v223 = l.v366;
            l.v224 = l.v362;
            l.v225 = l.v360;
            l.v226 = l.v359;
            l.v227 = l.v365;
            l.v228 = l.v364;
            l.v229 = l.v358;
            return Some(if (l.v358 != l.v361) { 403 } else { 405 });
        }
        403 => {
            return Some(416);
        }
        404 => {
            return Some(407);
        }
        405 => {
            return Some(349);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(414);
        }
        408 => {
            l.v24 = l.v363;
            l.v26 = l.v25;
            l.v19 = l.v361;
            l.v17 = l.v362;
            l.v357 = l.v360;
            l.v5 = l.v358;
            l.v7 = l.v359;
            l.v222 = l.v361;
            l.v223 = l.v366;
            l.v224 = l.v362;
            l.v225 = l.v360;
            l.v226 = l.v359;
            l.v227 = l.v365;
            l.v228 = l.v364;
            l.v229 = l.v358;
            return Some(if (0_i64 < -64_i64) { 409 } else { 411 });
        }
        409 => {
            return Some(416);
        }
        410 => {
            return Some(413);
        }
        411 => {
            return Some(349);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(415);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v230 = l.v222;
            l.v231 = (l.v225 as i8);
            // function_1726a0(v224, v230, v229, v230, &g171, v231);
            l.v232 = ((l.v231 as i64) as i8);
            l.v233 = l.v223;
            l.v234 = l.v224;
            l.v235 = l.v225;
            l.v236 = l.v226;
            l.v237 = l.v227;
            l.v238 = l.v228;
            return Some(418);
        }
        417 => {
            return Some(418);
        }
        418 => {
            // function_1726a0(v237, v236, 0, v234, &g172, v232);
            l.v239 = l.v233;
            l.v240 = l.v234;
            l.v241 = l.v235;
            l.v242 = l.v236;
            l.v243 = l.v237;
            l.v244 = l.v238;
            return Some(420);
        }
        419 => {
            return Some(420);
        }
        420 => {
            panic!("allocation failed");
            l.v245 = l.v240;
            l.v246 = l.v241;
            l.v247 = l.v242;
            l.v248 = l.v243;
            l.v249 = l.v244;
            return Some(422);
        }
        421 => {
            return Some(422);
        }
        422 => {
            l.v250 = l.v247;
            // function_1726a0(v248, v250, v245, v250, &g173, (char)v246);
            l.v251 = l.v248;
            l.v252 = l.v249;
            return Some(424);
        }
        423 => {
            return Some(424);
        }
        424 => {
            panic!("allocation failed");
            panic!("allocation failed");
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v253 = l.v254;
            l.v134 = l.v253;
            l.v135 = l.v255;
            l.v136 = l.v256;
            l.v137 = l.v257;
            l.v138 = l.v258;
            l.v139 = l.v259;
            return Some(if (l.v259 < 0_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(169);
        }
        428 => {
            return Some(439);
        }
        429 => {
            l.v260 = l.v261;
            l.v148 = 1_i64;
            l.v149 = l.v260;
            l.v150 = l.v256;
            l.v151 = l.v257;
            l.v152 = l.v258;
            l.v153 = 0_i64;
            return Some(if (l.v259 == 0_i64) { 430 } else { 432 });
        }
        430 => {
            return Some(216);
        }
        431 => {
            return Some(438);
        }
        432 => {
            l.v262 = 0_i64;
            l.v140 = l.v263;
            l.v141 = l.v253;
            l.v142 = l.v260;
            l.v143 = l.v256;
            l.v144 = l.v257;
            l.v145 = l.v258;
            l.v146 = l.v81;
            l.v147 = l.v259;
            return Some(if (l.v262 == 0_i64) { 433 } else { 435 });
        }
        433 => {
            return Some(171);
        }
        434 => {
            return Some(437);
        }
        435 => {
            // memcpy: memcpy((int64_t *)v262, (int64_t *)v257, (int32_t)v259);
            l.v148 = l.v262;
            l.v149 = l.v260;
            l.v150 = l.v256;
            l.v151 = l.v257;
            l.v152 = l.v258;
            l.v153 = l.v259;
            return Some(216);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(439);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part11(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            l.v264 = 0_i64;
            l.v268 = 0_i64;
            l.v239 = 34_i64;
            l.v240 = l.v266;
            l.v241 = l.v269;
            l.v242 = l.v270;
            l.v243 = l.v265;
            l.v244 = l.v264;
            return Some(if (l.v268 == 0_i64) { 441 } else { 443 });
        }
        441 => {
            return Some(420);
        }
        442 => {
            return Some(461);
        }
        443 => {
            // memcpy: memcpy((int64_t *)v268, (int64_t *)v264, 34);
            l.v271 = (l.v266.wrapping_add(1_i64));
            return Some(if (l.v271 == 0_i64) { 444 } else { 446 });
        }
        444 => {
            return Some(462);
        }
        445 => {
            return Some(460);
        }
        446 => {
            return Some(if (l.v270 > l.v271) { 447 } else { 453 });
        }
        447 => {
            l.v245 = l.v271;
            l.v246 = l.v269;
            l.v247 = l.v270;
            l.v248 = l.v265;
            l.v249 = l.v272;
            return Some(if (0_i64 > -65_i64) { 448 } else { 450 });
        }
        448 => {
            return Some(462);
        }
        449 => {
            return Some(452);
        }
        450 => {
            return Some(422);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(459);
        }
        453 => {
            l.v245 = l.v271;
            l.v246 = l.v269;
            l.v247 = l.v270;
            l.v248 = l.v265;
            l.v249 = l.v272;
            return Some(if (l.v270 != l.v271) { 454 } else { 456 });
        }
        454 => {
            return Some(422);
        }
        455 => {
            return Some(458);
        }
        456 => {
            return Some(462);
        }
        457 => {
            return Some(458);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(460);
        }
        460 => {
            return Some(461);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v273 = 0_i64;
            l.v274 = l.v273;
            l.v275 = 34_i64;
            return Some(if (0_i64 != 34_i64) { 463 } else { 465 });
        }
        463 => {
            return Some(470);
        }
        464 => {
            return Some(467);
        }
        465 => {
            l.v276 = 0_i64;
            l.v274 = 0_i64;
            l.v275 = 0_i64;
            return Some(470);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(468);
        }
        468 => {
            l.v232 = (l.v269 as i8);
            l.v233 = l.v277;
            l.v234 = l.v266;
            l.v235 = l.v269;
            l.v236 = l.v270;
            l.v237 = l.v265;
            l.v238 = l.v278;
            return Some(418);
        }
        469 => {
            return Some(470);
        }
        470 => {
            l.v279 = 0_i64;
            l.v280 = l.v275;
            return Some(if (l.v279 == 0_i64) { 471 } else { 473 });
        }
        471 => {
            panic!("allocation failed");
        }
        472 => {
            return Some(473);
        }
        473 => {
            // memcpy: memcpy((int64_t *)v279, (int64_t *)v274, (int32_t)v275);
            return Some(if (l.v281 != (l.v4 as i64)) { 474 } else { 476 });
        }
        474 => {
            return Some(479);
        }
        475 => {
            return Some(478);
        }
        476 => {
            // function_178a98d((int64_t)&v4);
            return Some(479);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            l.v282 = 0_i64;
            // *(int64_t *)(v282 | 8) = 34;
            // *(int64_t *)(v282 + 16) = v268;
            // *(int64_t *)(v282 + 24) = 34;
            // *(int64_t *)(v282 + 32) = v275;
            // *(int64_t *)(v282 + 40) = v279;
            // *(int64_t *)(v282 + 48) = v275;
            l.v283 = (l.v281.wrapping_add(1_i64));
            l.v284 = 0_i64;
            l.v285 = l.v269;
            l.v286 = l.v287;
            l.v288 = l.v272;
            return Some(252);
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0x1317d80 | source=crates/kr-ui/src/widgets.rs:222 | blocks=480..481
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1317d80_part12(l: &mut Locals1317D80, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1317d80 | size=3111B | source=crates/kr-ui/src/widgets.rs:222
// attributed_module=kr_ui::widgets | attr_crate=kr-ui | attr_source=crates/kr-ui/src/widgets.rs:222 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1317d80(a1: i64, a2: i64, a3: i32, a4: i64, a5: i64) -> i64 {
    let mut l = Locals1317D80 {
        a1,
        a2,
        a3,
        a4,
        a5,
        mem: Vec::new(),
        result: 0_i64,
        result2: 0_i64,
        size: 0_i32,
        v1: 0_u64,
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
        v11: 0_u64,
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
        v193: 0_i8,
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
        v211: 0_u64,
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
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i8,
        v232: 0_i8,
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
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_u64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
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
        v328: 0_i64,
        v329: 0_u64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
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
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_u64,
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
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v39: 0_i64,
        v4: 0_i128,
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
        v52: 0_u64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_i64,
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
            11 => sub_1317d80_part11(&mut l, _pc),
            12 => sub_1317d80_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x1320d00 | size=1832B | source=crates/kr-ui/src/widgets.rs:994
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1320d00(a1: i64, result4: i64, a3: i64, a4: i64) -> Result<i64, i64> {
    let mut result: u64 = 0_u64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut result5: i64 = 0_i64;
    let mut result6: i64 = 0_i64;
    let mut result7: i64 = 0_i64;
    let mut result8: i64 = 0_i64;
    let mut v1: u32 = 0_u32;
    let mut v10: i128 = 0_i128;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v103: i128 = 0_i128;
    let mut v104: i64 = 0_i64;
    let mut v105: i64 = 0_i64;
    let mut v106: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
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
    let mut v30: u64 = 0_u64;
    let mut v31: i64 = 0_i64;
    let mut v32: u64 = 0_u64;
    let mut v33: i64 = 0_i64;
    let mut v34: u64 = 0_u64;
    let mut v35: i64 = 0_i64;
    let mut v36: u64 = 0_u64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i128 = 0_i128;
    let mut v5: i8 = 0_i8;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i128 = 0_i128;
    let mut v53: i128 = 0_i128;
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
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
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
    let mut v84: i128 = 0_i128;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i128 = 0_i128;
    let mut v92: i128 = 0_i128;
    let mut v93: i128 = 0_i128;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i128 = 0_i128;
    let mut v99: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab1320f9f,
        Lab1320efe,
        Lab1320fac,
        Lab132119f,
        Lab13211f4,
        Lab1320f79,
        Lab132130c,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = (0_i64 as u32);
                if ((v1 as i64) == -1_i64) {
                    return Err(4294967295_i64);
                }
                v2 = ((v1 as i64) as u64);
                result = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (v2 as i64).wrapping_rem(_d) } }) as u64);
                if (0_i64 <= (result as i64)) {
                    return Ok((result as i64));
                }
                result2 = 0_i64;
                v3 = 0_i64;
                if (0_i64 != 1_i64) {
                    return Ok(result2);
                }
                v4 = 0_i64;
                v5 = (0_i64 as i8);
                result3 = 0_i64;
                if ((v5 as i64) != result3) {
                    return Ok(result3);
                }
                v6 = 0_i64;
                if (v6 == 0_i64) {
                    return Ok(result3);
                }
                v7 = (0_i64 as i128);
                if (0_i64 != 0_i64) {
                    return Ok(result4);
                }
                v8 = 0_i64;
                v9 = 0_i64;
                if (v8 > v9) {
                    v12 = v8;
                    v11 = v9;
                    v10 = (0_i64 as i128);
                    result5 = 0_i64;
                    return Ok(result5);
                }
                v13 = 0_i64;
                v14 = 0_i64;
                v15 = 0_i64;
                v16 = (v15.wrapping_sub(v9));
                v17 = 0_i64;
                v18 = (v15.wrapping_sub(v8));
                v19 = 0_i64;
                if (v19 != v13) {
                    result7 = result4;
                    if (0_i64 == 0_i64) {
                        { _block = CfgBlock::Lab1320f9f; continue; }
                    } else {
                        v28 = 0_i64;
                        // *(int64_t *)v6 = 0;
                        result7 = result4;
                        if (0_i64 != 1_i64) {
                            { _block = CfgBlock::Lab1320f9f; continue; }
                        } else {
                            v31 = 0_i64;
                            v32 = (0_i64 as u64);
                            if ((v32 as i64) == 0_i64) {
                                { _block = CfgBlock::Lab1320f9f; continue; }
                            } else {
                                v35 = 0_i64;
                                v36 = (({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (v32 as i64).wrapping_rem(_d) } }) as u64);
                                v20 = 0_i64;
                                if ((v32 as i64) >= 4_i64) {
                                    v37 = 0_i64;
                                    v38 = (v35.wrapping_add(96_i64));
                                    v39 = 0_i64;
                                    v40 = v38;
                                    while (0_i64 != v28) {
                                        if (0_i64 == v28) {
                                            v41 = (v39 | 1_i64);
                                            v24 = 0_i64;
                                            v26 = v37;
                                            v21 = v41;
                                            { _block = CfgBlock::Lab132130c; continue; }
                                        }
                                        if (0_i64 == v28) {
                                            v24 = 0_i64;
                                            v26 = v37;
                                            v21 = (v39 | 2_i64);
                                            { _block = CfgBlock::Lab132130c; continue; }
                                        }
                                        if (0_i64 == v28) {
                                            v24 = 0_i64;
                                            v26 = v37;
                                            v21 = (v39 | 3_i64);
                                            { _block = CfgBlock::Lab132130c; continue; }
                                        }
                                        v42 = (v39.wrapping_add(4_i64));
                                        v43 = (v40.wrapping_add(192_i64));
                                        if (v37 == v42) {
                                            v20 = v42;
                                            result7 = v43;
                                            if ((v36 as i64) == 0_i64) {
                                                { _block = CfgBlock::Lab1320f9f; continue; }
                                            } else {
                                                { _block = CfgBlock::Lab1320f79; continue; }
                                            }
                                        }
                                        v39 = v42;
                                        v40 = v43;
                                    }
                                    v24 = (v40.wrapping_sub(96_i64));
                                    v26 = v37;
                                    v21 = v39;
                                    { _block = CfgBlock::Lab132130c; continue; }
                                } else {
                                    { _block = CfgBlock::Lab1320f79; continue; }
                                }
                            }
                        }
                    }
                } else {
                    v27 = 0_i64;
                    // *(int64_t *)v6 = 0;
                    if (0_i64 == 0_i64) {
                        return Ok(result4);
                    }
                    v29 = 0_i64;
                    v30 = (0_i64 as u64);
                    if ((v30 as i64) == 0_i64) {
                        return Ok(result4);
                    }
                    v33 = 0_i64;
                    v34 = (({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (v30 as i64).wrapping_rem(_d) } }) as u64);
                    v22 = 0_i64;
                    if ((v30 as i64) >= 4_i64) {
                        v44 = (v33.wrapping_add(96_i64));
                        v45 = 0_i64;
                        v46 = v44;
                        while (0_i64 != v27) {
                            if (0_i64 == v27) {
                                v47 = (v45 | 1_i64);
                                v25 = 0_i64;
                                v23 = v47;
                                { _block = CfgBlock::Lab13211f4; continue; }
                            }
                            if (0_i64 == v27) {
                                v25 = 0_i64;
                                v23 = (v45 | 2_i64);
                                { _block = CfgBlock::Lab13211f4; continue; }
                            }
                            if (0_i64 == v27) {
                                v25 = 0_i64;
                                v23 = (v45 | 3_i64);
                                { _block = CfgBlock::Lab13211f4; continue; }
                            }
                            v48 = (v45.wrapping_add(4_i64));
                            if (0_i64 == v48) {
                                v22 = v48;
                                result6 = result4;
                                if ((v34 as i64) == 0_i64) {
                                    return Ok(result6);
                                } else {
                                    { _block = CfgBlock::Lab1320efe; continue; }
                                }
                            }
                            v45 = v48;
                            // v46 += 192;
                        }
                        v25 = (v46.wrapping_sub(96_i64));
                        v23 = v45;
                        { _block = CfgBlock::Lab13211f4; continue; }
                    } else {
                        { _block = CfgBlock::Lab1320efe; continue; }
                    }
                }
                _block = CfgBlock::Lab1320f9f;
                continue;
            }
            CfgBlock::Lab1320f9f => {
                v49 = ((v7 as i64) as i128);
                result8 = result7;
                if (0_i64 != 1_i64) {
                    return Ok(result7);
                }
                { _block = CfgBlock::Lab1320fac; continue; }
                _block = CfgBlock::Lab1320efe;
                continue;
            }
            CfgBlock::Lab1320efe => {
                v104 = 0_i64;
                v105 = 0_i64;
                while (0_i64 != v27) {
                    v106 = (v104.wrapping_sub(1_i64));
                    if (v106 == ((v34 as i64).wrapping_neg())) {
                        return Ok(result4);
                    }
                    v104 = v106;
                    // v105 += 48;
                }
                v25 = v105;
                v23 = (v22.wrapping_sub(v104));
                { _block = CfgBlock::Lab13211f4; continue; }
                _block = CfgBlock::Lab1320fac;
                continue;
            }
            CfgBlock::Lab1320fac => {
                if (0_i64 != (v5 as i64)) {
                    return Ok(result8);
                }
                v50 = 0_i64;
                if (v50 == 0_i64) {
                    return Ok(result8);
                }
                result6 = a1;
                if (v51 == 0_i64) {
                    v52 = ((v49 as i64) as i128);
                    // *(int64_t *)(v50 + 16) = v19;
                    v53 = (0_i64 as i128);
                    // __asm_movdqu_92(v53);
                    // __asm_movdqu_92(v53);
                    // __asm_movdqu_92(v53);
                    // __asm_movdqu_92(v53);
                    // __asm_movdqu_92(v53);
                    // __asm_movdqu_92(v53);
                    v10 = (0_i64 as i128);
                    // __asm_movdqu_92(v53);
                    v11 = a3;
                    // *(char *)(result4 + (int64_t)&g24) = 1;
                    v54 = 0_i64;
                    result6 = v54;
                }
                _block = CfgBlock::Lab132119f;
                continue;
            }
            CfgBlock::Lab132119f => {
                return Ok(result6);
                _block = CfgBlock::Lab13211f4;
                continue;
            }
            CfgBlock::Lab13211f4 => {
                v55 = v25;
                v56 = (v55.wrapping_add(16_i64));
                v57 = 0_i64;
                v58 = v57;
                v59 = 0_i64;
                // *v58 = v59;
                if (v59 == 0_i64) {
                    // function_1307e60(*v56, *(int64_t *)(v55 + 24), v57, v55, v15);
                }
                v60 = v23;
                if ((v23.wrapping_add(1_i64)) < (v30 as i64)) {
                    v61 = ((v30 as i64).wrapping_add((-1_i64.wrapping_sub(v23))));
                    v62 = v23;
                    v63 = 0_i64;
                    if (0_i64 != v27) {
                        v69 = (0_i64 as i128);
                        v70 = (0_i64 as i128);
                        v71 = (0_i64 as i128);
                        v72 = 0_i64;
                        // __asm_movups_93(*(int128_t *)(v72 + 32), v71);
                        // __asm_movups_93(*(int128_t *)(v72 + 16), v70);
                        // *(int128_t *)v72 = (int128_t)__asm_movdqu_92(v69);
                    } else {
                        v65 = v57;
                        v67 = 0_i64;
                        v68 = 0_i64;
                        // *v67 = v68;
                        if (v68 == 0_i64) {
                            // function_1307e60(*v73, *(int64_t *)(v63 - 8), v65, v66, v15);
                        }
                    }
                    v74 = v65;
                    // v61--;
                    v75 = (v63.wrapping_add(48_i64));
                    v60 = v62;
                    while (v61 != 0_i64) {
                        v63 = v75;
                        if (0_i64 != v27) {
                            v69 = (0_i64 as i128);
                            v70 = (0_i64 as i128);
                            v71 = (0_i64 as i128);
                            v72 = 0_i64;
                            // __asm_movups_93(*(int128_t *)(v72 + 32), v71);
                            // __asm_movups_93(*(int128_t *)(v72 + 16), v70);
                            // *(int128_t *)v72 = (int128_t)__asm_movdqu_92(v69);
                        } else {
                            v65 = v74;
                            v73 = (v63.wrapping_sub(16_i64));
                            v66 = 0_i64;
                            v67 = v66;
                            v68 = 0_i64;
                            // *v67 = v68;
                            if (v68 == 0_i64) {
                                // function_1307e60(*v73, *(int64_t *)(v63 - 8), v65, v66, v15);
                            }
                        }
                        v74 = v65;
                        // v61--;
                        v75 = (v63.wrapping_add(48_i64));
                        v60 = v62;
                    }
                }
                // *v29 = v60;
                return Ok(result4);
                _block = CfgBlock::Lab1320f79;
                continue;
            }
            CfgBlock::Lab1320f79 => {
                v76 = 0_i64;
                v77 = 0_i64;
                while (0_i64 != v28) {
                    v78 = (v76.wrapping_sub(1_i64));
                    v79 = (v77.wrapping_add(48_i64));
                    result7 = v79;
                    if (v78 == ((v36 as i64).wrapping_neg())) {
                        { _block = CfgBlock::Lab1320f9f; continue; }
                    }
                    v76 = v78;
                    v77 = v79;
                }
                v24 = v77;
                v26 = v76;
                v21 = (v20.wrapping_sub(v76));
                { _block = CfgBlock::Lab132130c; continue; }
                _block = CfgBlock::Lab132130c;
                continue;
            }
            CfgBlock::Lab132130c => {
                v80 = (v24.wrapping_add(16_i64));
                v81 = 0_i64;
                v82 = v81;
                v83 = 0_i64;
                // *v82 = v83;
                if (v83 == 0_i64) {
                    // function_1307e60(*v80, *(int64_t *)(v24 + 24), v26, v81, v15);
                }
                v84 = ((v7 as i64) as i128);
                v85 = v21;
                if ((v21.wrapping_add(1_i64)) < (v32 as i64)) {
                    v86 = ((v32 as i64).wrapping_add((-1_i64.wrapping_sub(v21))));
                    v87 = 0_i64;
                    if (0_i64 != v28) {
                        v90 = 0_i64;
                        v91 = (0_i64 as i128);
                        v92 = (0_i64 as i128);
                        v93 = (0_i64 as i128);
                        v94 = (v90.wrapping_add(v35));
                        // __asm_movups_93(*(int128_t *)(v94 + 32), v93);
                        // __asm_movups_93(*(int128_t *)(v94 + 16), v92);
                        // *(int128_t *)v94 = (int128_t)__asm_movdqu_92(v91);
                        v98 = ((v91 as i64) as i128);
                        v89 = v90;
                        v88 = (v21.wrapping_add(1_i64));
                    } else {
                        v95 = (v87.wrapping_sub(16_i64));
                        v96 = 0_i64;
                        v97 = 0_i64;
                        // *v96 = v97;
                        v98 = ((v7 as i64) as i128);
                        v89 = v81;
                        v88 = v21;
                        if (v97 == 0_i64) {
                            // function_1307e60(*v95, *(int64_t *)(v87 - 8), v35, v81, v87);
                            v98 = ((v7 as i64) as i128);
                            v89 = v81;
                            v88 = v21;
                        }
                    }
                    v99 = v88;
                    // v86--;
                    v100 = (v87.wrapping_add(48_i64));
                    v84 = ((v98 as i64) as i128);
                    v85 = v99;
                    while (v86 != 0_i64) {
                        v101 = v99;
                        v87 = v100;
                        if (0_i64 != v28) {
                            v90 = 0_i64;
                            v91 = (0_i64 as i128);
                            v92 = (0_i64 as i128);
                            v93 = (0_i64 as i128);
                            v94 = (v90.wrapping_add(v35));
                            // __asm_movups_93(*(int128_t *)(v94 + 32), v93);
                            // __asm_movups_93(*(int128_t *)(v94 + 16), v92);
                            // *(int128_t *)v94 = (int128_t)__asm_movdqu_92(v91);
                            v98 = ((v91 as i64) as i128);
                            v89 = v90;
                            v88 = (v101.wrapping_add(1_i64));
                        } else {
                            v102 = v89;
                            v103 = ((v98 as i64) as i128);
                            v95 = (v87.wrapping_sub(16_i64));
                            v96 = 0_i64;
                            v97 = 0_i64;
                            // *v96 = v97;
                            v98 = ((v103 as i64) as i128);
                            v89 = v102;
                            v88 = v101;
                            if (v97 == 0_i64) {
                                // function_1307e60(*v95, *(int64_t *)(v87 - 8), v35, v102, v87);
                                v98 = ((v103 as i64) as i128);
                                v89 = v102;
                                v88 = v101;
                            }
                        }
                        v99 = v88;
                        // v86--;
                        v100 = (v87.wrapping_add(48_i64));
                        v84 = ((v98 as i64) as i128);
                        v85 = v99;
                    }
                }
                // *v31 = v85;
                v49 = ((v84 as i64) as i128);
                result8 = result4;
                if (0_i64 != 1_i64) {
                    return Ok(result4);
                }
                { _block = CfgBlock::Lab1320fac; continue; }
                break;
            }
        }
    }
    Ok(0_i64)
}
