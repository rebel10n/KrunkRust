// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/gpu.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=746 | chunks=19
#[allow(dead_code)]
struct LocalsC428E0 {
    a1: i64,
    a2: i64,
    a3: i64,
    data: i64,
    data2: i64,
    data3: i64,
    data4: i64,
    data5: i64,
    data6: i64,
    data7: i64,
    data8: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    result: i64,
    size: i32,
    size2: i64,
    v1: bool,
    v10: i64,
    v100: i64,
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
    v128: i64,
    v129: i8,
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
    v158: i32,
    v159: i64,
    v16: i8,
    v160: i64,
    v161: i64,
    v162: i64,
    v164: bool,
    v165: bool,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i8,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v176: bool,
    v177: i64,
    v178: i8,
    v179: i64,
    v18: i64,
    v180: bool,
    v181: i64,
    v182: i64,
    v183: i32,
    v184: i64,
    v185: u64,
    v187: bool,
    v188: bool,
    v189: i64,
    v19: i8,
    v190: i32,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i32,
    v195: i8,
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
    v206: i128,
    v207: i128,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i128,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v224: i64,
    v225: i64,
    v226: u64,
    v227: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v233: i64,
    v234: i64,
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
    v268: bool,
    v269: bool,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i8,
    v273: i64,
    v274: i32,
    v275: i64,
    v277: i64,
    v278: bool,
    v279: bool,
    v28: i64,
    v280: i64,
    v281: i64,
    v283: i32,
    v284: i64,
    v285: u64,
    v287: i64,
    v288: bool,
    v289: bool,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i32,
    v295: bool,
    v296: bool,
    v297: i64,
    v298: u64,
    v299: u32,
    v3: i64,
    v30: i64,
    v300: i64,
    v301: u64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: u64,
    v307: i64,
    v308: u64,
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
    v32: i8,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: u64,
    v329: bool,
    v33: i64,
    v330: bool,
    v331: i32,
    v332: i32,
    v333: u64,
    v335: i64,
    v336: bool,
    v337: bool,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i8,
    v341: i32,
    v342: i32,
    v343: i64,
    v344: u64,
    v346: i64,
    v347: bool,
    v348: bool,
    v349: i32,
    v35: i8,
    v350: i64,
    v352: i64,
    v353: bool,
    v354: bool,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i32,
    v36: i64,
    v360: bool,
    v361: bool,
    v362: i32,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i32,
    v367: u64,
    v369: i64,
    v37: i64,
    v370: bool,
    v371: bool,
    v372: i64,
    v373: i64,
    v374: i32,
    v375: i32,
    v377: bool,
    v378: bool,
    v379: i32,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i32,
    v385: u64,
    v387: i64,
    v388: bool,
    v389: bool,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i32,
    v395: u64,
    v397: bool,
    v398: bool,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i64,
    v401: i32,
    v402: u64,
    v404: bool,
    v405: bool,
    v406: i32,
    v408: i64,
    v409: bool,
    v41: i64,
    v410: bool,
    v411: i32,
    v412: u64,
    v414: i64,
    v415: bool,
    v416: bool,
    v417: i32,
    v419: i64,
    v42: i64,
    v420: bool,
    v421: bool,
    v422: i32,
    v423: u64,
    v425: i64,
    v426: bool,
    v427: bool,
    v428: i64,
    v429: i32,
    v43: i64,
    v431: i64,
    v432: bool,
    v433: bool,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i32,
    v440: i32,
    v442: i64,
    v443: bool,
    v444: bool,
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
    v99: i8,
    _ret: i64,
}

// split-helper 1/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part0(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = (0_i64 != 0_i64);
            return Some(if (l.a3 < 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(574);
        }
        2 => {
            return Some(13);
        }
        3 => {
            l.v2 = 1_i64;
            return Some(if (l.a3 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(723);
        }
        5 => {
            return Some(12);
        }
        6 => {
            l.size = (l.a3 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            return Some(if l.mem.is_empty() { 7 } else { 9 });
        }
        7 => {
            return Some(744);
        }
        8 => {
            return Some(11);
        }
        9 => {
            // memcpy: memcpy(mem, (int64_t *)a2, size);
            l.v2 = (l.mem.len() as i64);
            return Some(723);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v4 = l.v3;
            l.v6 = l.v5;
            l.v8 = l.v7;
            l.v9 = l.v4;
            l.v11 = l.v10;
            l.v12 = l.v8;
            l.v13 = l.v6;
            l.v15 = l.v14;
            l.v16 = (1_i64 as i8);
            l.v18 = l.v17;
            return Some(if (l.v14 == l.v10) { 15 } else { 17 });
        }
        15 => {
            return Some(714);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(490);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v219 = l.v181;
            // function_1726a0(v41, v155, v154, v155, (char (**)[29])v219);
            return Some(744);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v191 = l.v177;
            l.v192 = l.v179;
            l.v193 = l.v155;
            l.v181 = 0_i64;
            return Some(if ((l.v178 as i64) < -64_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(19);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(48);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v440 = (0_i64 as i32);
            return Some(if ((l.v440 as i64) == 0_i64) { 27 } else { 41 });
        }
        27 => {
            l.v159 = 7_i64;
            l.v160 = 7_i64;
            l.v161 = 0_i64;
            l.v162 = l.v153;
            return Some(if (l.v40 == 7_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(74);
        }
        29 => {
            return Some(40);
        }
        30 => {
            // unsigned char v441 = *v140;
            l.v442 = 0_i64;
            l.v266 = l.v442;
            return Some(if (0_i64 == 95_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(106);
        }
        32 => {
            return Some(39);
        }
        33 => {
            l.v443 = (0_i64 != 0_i64);
            l.v444 = (0_i64 != 0_i64);
            l.v266 = l.v442;
            l.v159 = l.v442;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v153;
            return Some(if ((l.v444 as i64) != 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(74);
        }
        35 => {
            return Some(38);
        }
        36 => {
            return Some(106);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part1(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(47);
        }
        41 => {
            l.v266 = 7_i64;
            l.v167 = 0_i64;
            return Some(if (l.v40 < 8_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(79);
        }
        43 => {
            return Some(46);
        }
        44 => {
            return Some(106);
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
            l.v220 = l.v193;
            l.v221 = l.v192;
            l.v222 = l.v191;
            // unsigned char v223 = (char)v221;
            l.v224 = l.v221;
            return Some(if (0_i64 < 0_i64) { 49 } else { 71 });
        }
        49 => {
            l.v226 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v221.wrapping_rem(_d) } }) as u64);
            l.v227 = (l.v154.wrapping_add(l.v41));
            // unsigned char v228 = *(char *)(v227 + 1);
            l.v229 = ({ let _d = 64_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } });
            return Some(if (0_i64 < 224_i64) { 50 } else { 56 });
        }
        50 => {
            l.v230 = 0_i64;
            l.v231 = (l.v230 | l.v229);
            l.v224 = l.v231;
            l.v225 = l.v231;
            return Some(if (l.v230 >= 128_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(188);
        }
        52 => {
            return Some(55);
        }
        53 => {
            return Some(97);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(70);
        }
        56 => {
            // unsigned char v232 = *(char *)(v227 + 2);
            l.v233 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 57 } else { 63 });
        }
        57 => {
            l.v234 = 0_i64;
            l.v224 = l.v234;
            l.v225 = l.v234;
            return Some(if (l.v234 < 128_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(97);
        }
        59 => {
            return Some(62);
        }
        60 => {
            return Some(188);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(69);
        }
        63 => {
            // unsigned char v235 = *(char *)(v227 + 3);
            l.v236 = 0_i64;
            l.v237 = 0_i64;
            l.v224 = l.v237;
            l.v225 = l.v237;
            return Some(if (l.v236 < 128_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(97);
        }
        65 => {
            return Some(68);
        }
        66 => {
            return Some(188);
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
            return Some(73);
        }
        71 => {
            return Some(97);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v238 = l.v162;
            l.v239 = l.v161;
            l.v240 = l.v160;
            l.v241 = l.v134;
            return Some(if ((l.v241.wrapping_sub(l.v157)) < 5_i64) { 75 } else { 76 });
        }
        75 => {
            // function_1b97a0(&v134, v157, 5, 1, 1, v240);
            l.v244 = 5_i64;
            l.v242 = l.v201;
            l.v243 = l.v40;
            return Some(77);
        }
        76 => {
            l.v245 = l.v159;
            l.v244 = l.v245;
            l.v242 = 0_i64;
            l.v243 = l.v240;
            return Some(77);
        }
        77 => {
            l.v246 = l.v243;
            l.v247 = l.v242;
            l.v248 = l.v244;
            l.v249 = (l.v247.wrapping_add(l.v157));
            // *(char *)(v249 + 4) = 112;
            // *(int32_t *)v249 = 0x616d5f74;
            l.v250 = 0_i64;
            l.v251 = (l.v157.wrapping_add(5_i64));
            l.v252 = l.v250;
            l.v253 = l.v248;
            l.v254 = l.v247;
            l.v255 = l.v246;
            l.v256 = l.v238;
            return Some(101);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v428 = l.v167;
            l.v429 = (0_i64 as i32);
            l.v169 = 6_i64;
            l.v170 = (0_i64 as i8);
            l.v171 = l.v40;
            l.v172 = l.v428;
            return Some(if ((l.v429 as i64) == 0_i64) { 80 } else { 94 });
        }
        _ => None,
    }
}

// split-helper 3/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part2(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v159 = 6_i64;
            l.v160 = 6_i64;
            l.v161 = 0_i64;
            l.v162 = l.v428;
            return Some(if (l.v40 == 6_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(74);
        }
        82 => {
            return Some(93);
        }
        83 => {
            // unsigned char v430 = *v142;
            l.v431 = 0_i64;
            l.v169 = l.v431;
            l.v170 = (0_i64 as i8);
            l.v171 = l.v40;
            l.v172 = l.v428;
            return Some(if (0_i64 == 95_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(124);
        }
        85 => {
            return Some(92);
        }
        86 => {
            l.v432 = (0_i64 != 0_i64);
            l.v433 = (0_i64 != 0_i64);
            l.v169 = l.v431;
            l.v170 = (0_i64 as i8);
            l.v171 = l.v40;
            l.v172 = l.v428;
            l.v159 = l.v431;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v428;
            return Some(if ((l.v433 as i64) != 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(74);
        }
        88 => {
            return Some(91);
        }
        89 => {
            return Some(124);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(96);
        }
        94 => {
            return Some(124);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v434 = l.v224;
            l.v435 = l.v134;
            l.v436 = l.v222;
            l.v437 = l.v220;
            return Some(if (l.v435 == l.v157) { 98 } else { 99 });
        }
        98 => {
            // function_1b97a0(&v134, v157, 1, 1, 1, v220);
            l.v436 = 1_i64;
            l.v437 = l.v40;
            return Some(99);
        }
        99 => {
            l.v438 = l.v437;
            l.v439 = l.v436;
            // *(char *)(v157 + v201) = (char)v434;
            l.v251 = (l.v157.wrapping_add(1_i64));
            l.v252 = 1_i64;
            l.v253 = l.v439;
            l.v254 = l.v201;
            l.v255 = l.v438;
            l.v256 = l.v434;
            return Some(101);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v257 = l.v256;
            l.v258 = l.v255;
            l.v259 = l.v254;
            l.v260 = l.v253;
            l.v261 = l.v252;
            l.v262 = l.v251;
            l.v263 = (l.v261.wrapping_add(l.v154));
            l.v147 = l.v262;
            l.v148 = l.v260;
            l.v149 = l.v259;
            l.v150 = l.v258;
            l.v151 = l.v263;
            l.v152 = l.v257;
            l.v136 = l.v258;
            l.v137 = l.v262;
            return Some(if (l.v263 >= l.v258) { 102 } else { 104 });
        }
        102 => {
            return Some(707);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(624);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v264 = 0_i64;
            l.v167 = 0_i64;
            return Some(if (l.v264 == 7809643567100354420_i64) { 107 } else { 121 });
        }
        107 => {
            l.v265 = l.v266;
            l.v159 = l.v265;
            l.v160 = 8_i64;
            l.v161 = 0_i64;
            l.v162 = l.v153;
            return Some(if (l.v40 == 8_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(74);
        }
        109 => {
            return Some(120);
        }
        110 => {
            // unsigned char v267 = *v141;
            l.v167 = 0_i64;
            return Some(if (0_i64 == 95_i64) { 111 } else { 113 });
        }
        111 => {
            return Some(79);
        }
        112 => {
            return Some(119);
        }
        113 => {
            l.v268 = (0_i64 != 0_i64);
            l.v269 = (0_i64 != 0_i64);
            l.v167 = 0_i64;
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = 0_i64;
            return Some(if ((l.v269 as i64) != 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(74);
        }
        115 => {
            return Some(118);
        }
        116 => {
            return Some(79);
        }
        117 => {
            return Some(118);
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

// split-helper 4/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part3(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            return Some(79);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v270 = l.v172;
            l.v271 = l.v171;
            l.v272 = ((l.v170 as i64) as i8);
            l.v273 = l.v169;
            l.v274 = (0_i64 as i32);
            l.v275 = l.v273;
            return Some(if ((l.v274 as i64) == 1868652404_i64) { 125 } else { 139 });
        }
        125 => {
            l.v159 = l.v273;
            l.v160 = 4_i64;
            l.v161 = 0_i64;
            l.v162 = l.v270;
            return Some(if (l.v271 == 4_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(74);
        }
        127 => {
            return Some(138);
        }
        128 => {
            // unsigned char v276 = *v144;
            l.v277 = 0_i64;
            l.v275 = l.v277;
            return Some(if (0_i64 == 95_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(162);
        }
        130 => {
            return Some(137);
        }
        131 => {
            l.v278 = (0_i64 != 0_i64);
            l.v279 = (0_i64 != 0_i64);
            l.v275 = l.v277;
            l.v159 = l.v277;
            l.v160 = l.v271;
            l.v161 = 0_i64;
            l.v162 = l.v270;
            return Some(if ((l.v279 as i64) != 0_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(74);
        }
        133 => {
            return Some(136);
        }
        134 => {
            return Some(162);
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
            return Some(141);
        }
        139 => {
            return Some(162);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v280 = l.v174;
            l.v281 = l.v173;
            // unsigned char v282 = *v146;
            l.v191 = l.v281;
            l.v192 = 0_i64;
            l.v193 = l.v280;
            return Some(48);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.data4 = l.v184;
            l.v283 = (0_i64 as i32);
            l.v284 = 7_i64;
            return Some(if ((l.v283 as i64) == 0_i64) { 145 } else { 159 });
        }
        145 => {
            l.v285 = ((l.v154.wrapping_add(7_i64)) as u64);
            l.v159 = 7_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v285 as i64) >= l.v40) { 146 } else { 148 });
        }
        146 => {
            return Some(74);
        }
        147 => {
            return Some(158);
        }
        148 => {
            // unsigned char v286 = *(char *)(v285 + v41);
            l.v287 = 0_i64;
            l.v284 = l.v287;
            return Some(if (0_i64 == 95_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(198);
        }
        150 => {
            return Some(157);
        }
        151 => {
            l.v288 = (0_i64 != 0_i64);
            l.v289 = (0_i64 != 0_i64);
            l.v284 = l.v287;
            l.v159 = l.v287;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v289 as i64) != 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(74);
        }
        153 => {
            return Some(156);
        }
        154 => {
            return Some(198);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(161);
        }
        159 => {
            return Some(198);
        }
        _ => None,
    }
}

// split-helper 5/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part4(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(if (l.v270 == 0_i64) { 163 } else { 181 });
        }
        163 => {
            l.v293 = (0_i64 as i32);
            return Some(if ((l.v293 as i64) == 0_i64) { 164 } else { 178 });
        }
        164 => {
            l.v159 = 7_i64;
            l.v160 = 7_i64;
            l.v161 = 0_i64;
            l.v162 = l.v270;
            return Some(if (l.v40 == 7_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(74);
        }
        166 => {
            return Some(177);
        }
        167 => {
            // unsigned char v294 = *v140;
            return Some(if (0_i64 == 95_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(256);
        }
        169 => {
            return Some(176);
        }
        170 => {
            l.v295 = (0_i64 != 0_i64);
            l.v296 = (0_i64 != 0_i64);
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v270;
            return Some(if ((l.v296 as i64) != 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(74);
        }
        172 => {
            return Some(175);
        }
        173 => {
            return Some(256);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(180);
        }
        178 => {
            return Some(256);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(187);
        }
        181 => {
            l.v297 = l.v275;
            l.v292 = l.v297;
            l.v291 = l.v271;
            l.v290 = l.v270;
            return Some(if (l.v271 >= 5_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(256);
        }
        183 => {
            return Some(186);
        }
        184 => {
            return Some(274);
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
            l.v298 = (l.v225 as u64);
            l.v299 = ((l.v298 as i64) as u32);
            l.v300 = 0_i64;
            l.v301 = (0_i64 as u64);
            l.v302 = l.v134;
            l.v303 = l.v220;
            return Some(if ((l.v301 as i64) > (l.v302.wrapping_sub(l.v157))) { 189 } else { 190 });
        }
        189 => {
            // function_1b97a0(&v134, v157, v301, 1, 1, v220);
            l.v303 = l.v40;
            return Some(190);
        }
        190 => {
            l.v304 = l.v303;
            l.v305 = (({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v298 as i64).wrapping_rem(_d) } }) | 128_i64);
            l.v306 = (0_i64 as u64);
            return Some(if ((l.v299 as i64) >= 0_i64) { 191 } else { 195 });
        }
        191 => {
            l.v307 = 0_i64;
            l.v308 = (0_i64 as u64);
            return Some(if ((l.v299 as i64) > 0_i64) { 192 } else { 193 });
        }
        192 => {
            l.v315 = 0_i64;
            l.v316 = (l.v157.wrapping_add(l.v201));
            // *(char *)(v316 + 3) = (char)v305;
            l.v309 = l.v316;
            l.v311 = l.v307;
            l.v312 = 4_i64;
            l.v314 = l.v315;
            l.v313 = 0_i64;
            l.v310 = l.v315;
            return Some(194);
        }
        193 => {
            l.v309 = (l.v157.wrapping_add(l.v201));
            l.v311 = l.v305;
            l.v312 = 3_i64;
            l.v314 = 0_i64;
            l.v313 = l.v307;
            l.v310 = (l.v298 as i64);
            return Some(194);
        }
        194 => {
            l.v317 = l.v310;
            l.v318 = l.v313;
            l.v319 = l.v314;
            l.v320 = l.v312;
            l.v321 = l.v311;
            l.v322 = l.v309;
            // *(char *)v322 = (char)v319;
            // *(char *)(v322 + 1) = (char)v318;
            // *(char *)(v322 + 2) = (char)v321;
            l.v251 = ((l.v301 as i64).wrapping_add(l.v157));
            l.v252 = l.v320;
            l.v253 = l.v307;
            l.v254 = l.v201;
            l.v255 = l.v304;
            l.v256 = l.v317;
            return Some(196);
        }
        195 => {
            l.v323 = (({ let _d = 64_i64; if _d == 0 { 0_i64 } else { (l.v306 as i64).wrapping_rem(_d) } }) | 192_i64);
            l.v324 = (l.v157.wrapping_add(l.v201));
            // *(char *)v324 = (char)v323;
            // *(char *)(v324 + 1) = (char)v305;
            l.v251 = ((l.v301 as i64).wrapping_add(l.v157));
            l.v252 = 2_i64;
            l.v253 = 0_i64;
            l.v254 = l.v201;
            l.v255 = l.v304;
            l.v256 = (l.v298 as i64);
            return Some(196);
        }
        196 => {
            return Some(101);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v189 = l.data4;
            l.v190 = (0_i64 as i32);
            return Some(if (l.v182 < 8_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(220);
        }
        _ => None,
    }
}

// split-helper 6/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part5(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(219);
        }
        201 => {
            l.v325 = 0_i64;
            l.v189 = l.data4;
            l.v190 = (0_i64 as i32);
            return Some(if (l.v325 == 7809643567100354420_i64) { 202 } else { 216 });
        }
        202 => {
            l.v326 = l.v284;
            l.v327 = ((l.v154.wrapping_add(8_i64)) as u64);
            l.v159 = l.v326;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v327 as i64) >= l.v40) { 203 } else { 205 });
        }
        203 => {
            return Some(74);
        }
        204 => {
            return Some(215);
        }
        205 => {
            // unsigned char v328 = *(char *)(v327 + v41);
            l.v189 = l.data4;
            l.v190 = (0_i64 as i32);
            return Some(if (0_i64 == 95_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(220);
        }
        207 => {
            return Some(214);
        }
        208 => {
            l.v329 = (0_i64 != 0_i64);
            l.v330 = (0_i64 != 0_i64);
            l.v189 = l.data4;
            l.v190 = (0_i64 as i32);
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v330 as i64) != 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(74);
        }
        210 => {
            return Some(213);
        }
        211 => {
            return Some(220);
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
            return Some(218);
        }
        216 => {
            return Some(220);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v331 = ((l.v190 as i64) as i32);
            l.data5 = l.v189;
            l.v332 = (0_i64 as i32);
            l.v194 = ((l.v331 as i64) as i32);
            l.v195 = (0_i64 as i8);
            l.v196 = 6_i64;
            l.v197 = l.v40;
            return Some(if ((l.v332 as i64) == 0_i64) { 221 } else { 235 });
        }
        221 => {
            l.v333 = ((l.v154.wrapping_add(6_i64)) as u64);
            l.v159 = 6_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v333 as i64) >= l.v40) { 222 } else { 224 });
        }
        222 => {
            return Some(74);
        }
        223 => {
            return Some(234);
        }
        224 => {
            // unsigned char v334 = *(char *)(v333 + v41);
            l.v335 = 0_i64;
            l.v194 = ((l.v331 as i64) as i32);
            l.v195 = (0_i64 as i8);
            l.v196 = l.v335;
            l.v197 = l.v40;
            return Some(if (0_i64 == 95_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(238);
        }
        226 => {
            return Some(233);
        }
        227 => {
            l.v336 = (0_i64 != 0_i64);
            l.v337 = (0_i64 != 0_i64);
            l.v194 = ((l.v331 as i64) as i32);
            l.v195 = (0_i64 as i8);
            l.v196 = l.v335;
            l.v197 = l.v40;
            l.v159 = l.v335;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v337 as i64) != 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(74);
        }
        229 => {
            return Some(232);
        }
        230 => {
            return Some(238);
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
            return Some(237);
        }
        235 => {
            return Some(238);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v338 = l.v197;
            l.v339 = l.v196;
            l.v340 = ((l.v195 as i64) as i8);
            l.v341 = ((l.v194 as i64) as i32);
            l.v342 = (0_i64 as i32);
            l.v343 = l.v339;
            return Some(if ((l.v342 as i64) == 1868652404_i64) { 239 } else { 253 });
        }
        239 => {
            l.v344 = ((l.v154.wrapping_add(4_i64)) as u64);
            l.v159 = l.v339;
            l.v160 = l.v338;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v344 as i64) >= l.v338) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part6(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(74);
        }
        241 => {
            return Some(252);
        }
        242 => {
            // unsigned char v345 = *(char *)(v344 + v41);
            l.v346 = 0_i64;
            l.v343 = l.v346;
            return Some(if (0_i64 == 95_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(304);
        }
        244 => {
            return Some(251);
        }
        245 => {
            l.v347 = (0_i64 != 0_i64);
            l.v348 = (0_i64 != 0_i64);
            l.v343 = l.v346;
            l.v159 = l.v346;
            l.v160 = l.v338;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v348 as i64) != 0_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(74);
        }
        247 => {
            return Some(250);
        }
        248 => {
            return Some(304);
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
            return Some(255);
        }
        253 => {
            return Some(304);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v349 = (0_i64 as i32);
            l.v350 = 5_i64;
            return Some(if ((l.v349 as i64) == 0_i64) { 257 } else { 271 });
        }
        257 => {
            l.v159 = 5_i64;
            l.v160 = 5_i64;
            l.v161 = 0_i64;
            l.v162 = l.v270;
            return Some(if (l.v40 == 5_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(74);
        }
        259 => {
            return Some(270);
        }
        260 => {
            // unsigned char v351 = *v145;
            l.v352 = 0_i64;
            l.v350 = l.v352;
            return Some(if (0_i64 == 95_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(326);
        }
        262 => {
            return Some(269);
        }
        263 => {
            l.v353 = (0_i64 != 0_i64);
            l.v354 = (0_i64 != 0_i64);
            l.v350 = l.v352;
            l.v159 = l.v352;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v270;
            return Some(if ((l.v354 as i64) != 0_i64) { 264 } else { 266 });
        }
        264 => {
            return Some(74);
        }
        265 => {
            return Some(268);
        }
        266 => {
            return Some(326);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(273);
        }
        271 => {
            return Some(326);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v355 = l.v291;
            l.v356 = l.v292;
            l.v173 = l.v356;
            l.v174 = l.v355;
            return Some(if ((l.v272 as i64) != 0_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(142);
        }
        276 => {
            return Some(303);
        }
        277 => {
            l.v357 = l.v290;
            l.v358 = (0_i64 as i32);
            return Some(if ((l.v358 as i64) == 0_i64) { 278 } else { 292 });
        }
        278 => {
            l.v159 = 6_i64;
            l.v160 = 6_i64;
            l.v161 = 0_i64;
            l.v162 = l.v357;
            return Some(if (l.v40 == 6_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(74);
        }
        _ => None,
    }
}

// split-helper 8/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part7(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(291);
        }
        281 => {
            // unsigned char v359 = *v142;
            return Some(if (0_i64 == 95_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(422);
        }
        283 => {
            return Some(290);
        }
        284 => {
            l.v360 = (0_i64 != 0_i64);
            l.v361 = (0_i64 != 0_i64);
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v357;
            return Some(if ((l.v361 as i64) != 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(74);
        }
        286 => {
            return Some(289);
        }
        287 => {
            return Some(422);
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
            return Some(302);
        }
        292 => {
            l.v362 = (0_i64 as i32);
            l.v173 = 6_i64;
            l.v174 = l.v40;
            return Some(if ((l.v362 as i64) == 0_i64) { 293 } else { 299 });
        }
        293 => {
            l.v159 = 6_i64;
            l.v160 = 6_i64;
            l.v161 = 0_i64;
            l.v162 = l.v357;
            return Some(if (l.v40 == 6_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(74);
        }
        295 => {
            return Some(298);
        }
        296 => {
            return Some(428);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(301);
        }
        299 => {
            return Some(142);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v363 = l.v343;
            l.v364 = l.v363;
            l.v365 = l.v338;
            return Some(if ((l.v341 as i64) != 0_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(356);
        }
        306 => {
            return Some(325);
        }
        307 => {
            l.v366 = (0_i64 as i32);
            l.v364 = 7_i64;
            l.v365 = l.v40;
            return Some(if ((l.v366 as i64) == 0_i64) { 308 } else { 322 });
        }
        308 => {
            l.v367 = ((l.v154.wrapping_add(7_i64)) as u64);
            l.v159 = 7_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v367 as i64) >= l.v40) { 309 } else { 311 });
        }
        309 => {
            return Some(74);
        }
        310 => {
            return Some(321);
        }
        311 => {
            // unsigned char v368 = *(char *)(v367 + v41);
            l.v369 = 0_i64;
            l.v364 = l.v369;
            l.v365 = l.v40;
            return Some(if (0_i64 == 95_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(356);
        }
        313 => {
            return Some(320);
        }
        314 => {
            l.v370 = (0_i64 != 0_i64);
            l.v371 = (0_i64 != 0_i64);
            l.v364 = l.v369;
            l.v365 = l.v40;
            l.v159 = l.v369;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v371 as i64) != 0_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(74);
        }
        316 => {
            return Some(319);
        }
        317 => {
            return Some(356);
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

// split-helper 9/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part8(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(324);
        }
        322 => {
            return Some(356);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v372 = l.v350;
            l.v292 = l.v372;
            l.v291 = l.v40;
            l.v290 = l.v270;
            return Some(if (l.v270 != 0_i64) { 327 } else { 329 });
        }
        327 => {
            return Some(274);
        }
        328 => {
            return Some(355);
        }
        329 => {
            l.v374 = (0_i64 as i32);
            l.v373 = (l.v374 as i64);
            l.v375 = (0_i64 as i32);
            return Some(if ((l.v375 as i64) == 0_i64) { 330 } else { 344 });
        }
        330 => {
            l.v159 = 7_i64;
            l.v160 = 7_i64;
            l.v161 = 0_i64;
            l.v162 = l.v373;
            return Some(if (l.v40 == 7_i64) { 331 } else { 333 });
        }
        331 => {
            return Some(74);
        }
        332 => {
            return Some(343);
        }
        333 => {
            // unsigned char v376 = *v140;
            return Some(if (0_i64 == 95_i64) { 334 } else { 336 });
        }
        334 => {
            return Some(456);
        }
        335 => {
            return Some(342);
        }
        336 => {
            l.v377 = (0_i64 != 0_i64);
            l.v378 = (0_i64 != 0_i64);
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v373;
            return Some(if ((l.v378 as i64) != 0_i64) { 337 } else { 339 });
        }
        337 => {
            return Some(74);
        }
        338 => {
            return Some(341);
        }
        339 => {
            return Some(456);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(354);
        }
        344 => {
            l.v379 = (0_i64 as i32);
            l.v292 = 7_i64;
            l.v291 = l.v40;
            l.v290 = l.v373;
            return Some(if ((l.v379 as i64) == 0_i64) { 345 } else { 351 });
        }
        345 => {
            l.v159 = 7_i64;
            l.v160 = 7_i64;
            l.v161 = 0_i64;
            l.v162 = l.v373;
            return Some(if (l.v40 == 7_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(74);
        }
        347 => {
            return Some(350);
        }
        348 => {
            return Some(462);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(353);
        }
        351 => {
            return Some(274);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v380 = l.v365;
            l.v381 = l.v364;
            l.v382 = l.v381;
            l.v383 = l.v380;
            return Some(if (l.v182 < 5_i64) { 357 } else { 359 });
        }
        357 => {
            return Some(378);
        }
        358 => {
            return Some(377);
        }
        359 => {
            l.v384 = (0_i64 as i32);
            l.v382 = 5_i64;
            l.v383 = l.v40;
            return Some(if ((l.v384 as i64) == 0_i64) { 360 } else { 374 });
        }
        _ => None,
    }
}

// split-helper 10/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part9(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            l.v385 = ((l.v154.wrapping_add(5_i64)) as u64);
            l.v159 = 5_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v385 as i64) >= l.v40) { 361 } else { 363 });
        }
        361 => {
            return Some(74);
        }
        362 => {
            return Some(373);
        }
        363 => {
            // unsigned char v386 = *(char *)(v385 + v41);
            l.v387 = 0_i64;
            l.v382 = l.v387;
            l.v383 = l.v40;
            return Some(if (0_i64 == 95_i64) { 364 } else { 366 });
        }
        364 => {
            return Some(378);
        }
        365 => {
            return Some(372);
        }
        366 => {
            l.v388 = (0_i64 != 0_i64);
            l.v389 = (0_i64 != 0_i64);
            l.v382 = l.v387;
            l.v383 = l.v40;
            l.v159 = l.v387;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v389 as i64) != 0_i64) { 367 } else { 369 });
        }
        367 => {
            return Some(74);
        }
        368 => {
            return Some(371);
        }
        369 => {
            return Some(378);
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
            return Some(376);
        }
        374 => {
            return Some(378);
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
            l.v390 = l.v383;
            l.v391 = l.v382;
            l.v392 = l.v391;
            l.v393 = l.v390;
            return Some(if ((l.v341 as i64) != 0_i64) { 379 } else { 381 });
        }
        379 => {
            return Some(400);
        }
        380 => {
            return Some(399);
        }
        381 => {
            l.data7 = l.data6;
            l.v394 = (0_i64 as i32);
            return Some(if ((l.v394 as i64) == 0_i64) { 382 } else { 396 });
        }
        382 => {
            l.v395 = ((l.v154.wrapping_add(7_i64)) as u64);
            l.v159 = 7_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v395 as i64) >= l.v40) { 383 } else { 385 });
        }
        383 => {
            return Some(74);
        }
        384 => {
            return Some(395);
        }
        385 => {
            // unsigned char v396 = *(char *)(v395 + v41);
            return Some(if (0_i64 == 95_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(438);
        }
        387 => {
            return Some(394);
        }
        388 => {
            l.v397 = (0_i64 != 0_i64);
            l.v398 = (0_i64 != 0_i64);
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v398 as i64) != 0_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(74);
        }
        390 => {
            return Some(393);
        }
        391 => {
            return Some(438);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(398);
        }
        396 => {
            return Some(438);
        }
        397 => {
            return Some(398);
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

// split-helper 11/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part10(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            l.v399 = l.v393;
            l.v400 = l.v392;
            l.v191 = l.v400;
            l.v192 = l.v179;
            l.v193 = l.v399;
            return Some(if ((l.v340 as i64) != 0_i64) { 401 } else { 403 });
        }
        401 => {
            return Some(48);
        }
        402 => {
            return Some(421);
        }
        403 => {
            l.data8 = l.data6;
            l.v401 = (0_i64 as i32);
            return Some(if ((l.v401 as i64) == 0_i64) { 404 } else { 418 });
        }
        404 => {
            l.v402 = ((l.v154.wrapping_add(6_i64)) as u64);
            l.v159 = 6_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v402 as i64) >= l.v40) { 405 } else { 407 });
        }
        405 => {
            return Some(74);
        }
        406 => {
            return Some(417);
        }
        407 => {
            // unsigned char v403 = *(char *)(v402 + v41);
            return Some(if (0_i64 == 95_i64) { 408 } else { 410 });
        }
        408 => {
            return Some(472);
        }
        409 => {
            return Some(416);
        }
        410 => {
            l.v404 = (0_i64 != 0_i64);
            l.v405 = (0_i64 != 0_i64);
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v405 as i64) != 0_i64) { 411 } else { 413 });
        }
        411 => {
            return Some(74);
        }
        412 => {
            return Some(415);
        }
        413 => {
            return Some(472);
        }
        414 => {
            return Some(415);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(420);
        }
        418 => {
            return Some(472);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(422);
        }
        422 => {
            l.v406 = (0_i64 as i32);
            l.v173 = 6_i64;
            l.v174 = l.v40;
            return Some(if ((l.v406 as i64) != 0_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(142);
        }
        424 => {
            return Some(427);
        }
        425 => {
            return Some(428);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(428);
        }
        428 => {
            // unsigned char v407 = *v142;
            l.v408 = 0_i64;
            l.v173 = l.v408;
            l.v174 = l.v40;
            return Some(if (0_i64 == 95_i64) { 429 } else { 431 });
        }
        429 => {
            return Some(142);
        }
        430 => {
            return Some(437);
        }
        431 => {
            l.v409 = (0_i64 != 0_i64);
            l.v410 = (0_i64 != 0_i64);
            l.v173 = l.v408;
            l.v174 = l.v40;
            l.v159 = l.v408;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v357;
            return Some(if ((l.v410 as i64) != 0_i64) { 432 } else { 434 });
        }
        432 => {
            return Some(74);
        }
        433 => {
            return Some(436);
        }
        434 => {
            return Some(142);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            l.v411 = (0_i64 as i32);
            l.v392 = 7_i64;
            l.v393 = l.v40;
            return Some(if ((l.v411 as i64) == 0_i64) { 439 } else { 453 });
        }
        439 => {
            l.v412 = ((l.v154.wrapping_add(7_i64)) as u64);
            l.v159 = 7_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v412 as i64) >= l.v40) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part11(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(74);
        }
        441 => {
            return Some(452);
        }
        442 => {
            // unsigned char v413 = *(char *)(v412 + v41);
            l.v414 = 0_i64;
            l.v392 = l.v414;
            l.v393 = l.v40;
            return Some(if (0_i64 == 95_i64) { 443 } else { 445 });
        }
        443 => {
            return Some(400);
        }
        444 => {
            return Some(451);
        }
        445 => {
            l.v415 = (0_i64 != 0_i64);
            l.v416 = (0_i64 != 0_i64);
            l.v392 = l.v414;
            l.v393 = l.v40;
            l.v159 = l.v414;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v416 as i64) != 0_i64) { 446 } else { 448 });
        }
        446 => {
            return Some(74);
        }
        447 => {
            return Some(450);
        }
        448 => {
            return Some(400);
        }
        449 => {
            return Some(450);
        }
        450 => {
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(455);
        }
        453 => {
            return Some(400);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(456);
        }
        456 => {
            l.v417 = (0_i64 as i32);
            l.v292 = 7_i64;
            l.v291 = l.v40;
            l.v290 = l.v373;
            return Some(if ((l.v417 as i64) != 0_i64) { 457 } else { 459 });
        }
        457 => {
            return Some(274);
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
            // unsigned char v418 = *v140;
            l.v419 = 0_i64;
            l.v292 = l.v419;
            l.v291 = l.v40;
            l.v290 = l.v373;
            return Some(if (0_i64 == 95_i64) { 463 } else { 465 });
        }
        463 => {
            return Some(274);
        }
        464 => {
            return Some(471);
        }
        465 => {
            l.v420 = (0_i64 != 0_i64);
            l.v421 = (0_i64 != 0_i64);
            l.v292 = l.v419;
            l.v291 = l.v40;
            l.v290 = l.v373;
            l.v159 = l.v419;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v373;
            return Some(if (0_i64 != 0_i64) { 466 } else { 468 });
        }
        466 => {
            return Some(274);
        }
        467 => {
            return Some(470);
        }
        468 => {
            return Some(74);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(472);
        }
        472 => {
            l.v422 = (0_i64 as i32);
            l.v191 = 6_i64;
            l.v192 = l.v179;
            l.v193 = l.v40;
            return Some(if ((l.v422 as i64) == 0_i64) { 473 } else { 487 });
        }
        473 => {
            l.v423 = ((l.v154.wrapping_add(6_i64)) as u64);
            l.v159 = 6_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v423 as i64) >= l.v40) { 474 } else { 476 });
        }
        474 => {
            return Some(74);
        }
        475 => {
            return Some(486);
        }
        476 => {
            // unsigned char v424 = *(char *)(v423 + v41);
            l.v425 = 0_i64;
            l.v191 = l.v425;
            l.v192 = l.v179;
            l.v193 = l.v40;
            return Some(if (0_i64 == 95_i64) { 477 } else { 479 });
        }
        477 => {
            return Some(48);
        }
        478 => {
            return Some(485);
        }
        479 => {
            l.v426 = (0_i64 != 0_i64);
            l.v427 = (0_i64 != 0_i64);
            l.v191 = l.v425;
            l.v192 = l.v179;
            l.v193 = l.v40;
            l.v159 = l.v425;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v427 as i64) != 0_i64) { 480 } else { 482 });
        }
        _ => None,
    }
}

// split-helper 13/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part12(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(74);
        }
        481 => {
            return Some(484);
        }
        482 => {
            return Some(48);
        }
        483 => {
            return Some(484);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(489);
        }
        487 => {
            return Some(48);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v19 = ((l.v16 as i64) as i8);
            l.v20 = l.v15;
            l.v21 = l.v13;
            l.v22 = l.v12;
            l.v23 = l.v11;
            l.v24 = l.v9;
            l.v26 = (l.v10.wrapping_add(l.v25));
            l.v27 = (l.v20.wrapping_sub(l.v10));
            l.v28 = l.v22;
            l.v29 = l.v26;
            l.v30 = l.v27;
            return Some(if (l.v27 != 0_i64) { 491 } else { 496 });
        }
        491 => {
            l.v31 = (l.v27.wrapping_sub(1_i64));
            l.v32 = (0_i64 as i8);
            l.v28 = l.v22;
            l.v29 = l.v26;
            l.v30 = l.v27;
            return Some(if ((l.v32 as i64) == 10_i64) { 492 } else { 495 });
        }
        492 => {
            l.v33 = (l.v27.wrapping_sub(2_i64));
            l.v34 = 0_i64;
            return Some(if (l.v31 != 0_i64) { 493 } else { 494 });
        }
        493 => {
            l.v35 = (0_i64 as i8);
            l.v36 = 0_i64;
            l.v34 = l.v36;
            return Some(494);
        }
        494 => {
            l.v37 = l.v34;
            l.v38 = 0_i64;
            l.v39 = 0_i64;
            l.v28 = l.v37;
            l.v29 = l.v39;
            l.v30 = l.v38;
            return Some(495);
        }
        495 => {
            return Some(496);
        }
        496 => {
            l.v40 = l.v30;
            l.v41 = l.v29;
            l.data = 0_i64;
            l.v42 = l.v21;
            l.v43 = -9187201950435737472_i64;
            return Some(if (l.v21 < 9_i64) { 497 } else { 499 });
        }
        497 => {
            return Some(620);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v44 = (0_i64 as i32);
            l.v42 = 9_i64;
            l.v43 = -9187201950435737472_i64;
            return Some(if ((l.v44 as i64) != 0_i64) { 500 } else { 502 });
        }
        500 => {
            return Some(620);
        }
        501 => {
            return Some(502);
        }
        502 => {
            l.v45 = l.v28;
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v45);
            l.v51 = l.v50;
            l.v52 = l.v49;
            l.v54 = 0_i64;
            return Some(if (l.v52 != 0_i64) { 503 } else { 504 });
        }
        503 => {
            // free(v55);
            return Some(504);
        }
        504 => {
            return Some(if (l.v54 == 0_i64) { 505 } else { 547 });
        }
        505 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v56 = l.v50;
            l.v57 = l.v49;
            l.v58 = 0_i64;
            return Some(if (l.v57 != 0_i64) { 506 } else { 507 });
        }
        506 => {
            // free(v55);
            return Some(507);
        }
        507 => {
            return Some(if (l.v58 == 0_i64) { 508 } else { 546 });
        }
        508 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v59 = l.v50;
            l.v60 = l.v49;
            l.v61 = 0_i64;
            return Some(if (l.v60 != 0_i64) { 509 } else { 510 });
        }
        509 => {
            // free(v55);
            return Some(510);
        }
        510 => {
            return Some(if (l.v61 == 0_i64) { 511 } else { 545 });
        }
        511 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v62 = l.v50;
            l.v63 = l.v49;
            l.v64 = 0_i64;
            return Some(if (l.v63 != 0_i64) { 512 } else { 513 });
        }
        512 => {
            // free(v55);
            return Some(513);
        }
        513 => {
            return Some(if (l.v64 == 0_i64) { 514 } else { 544 });
        }
        514 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v65 = l.v50;
            l.v66 = l.v49;
            l.v67 = 0_i64;
            return Some(if (l.v66 != 0_i64) { 515 } else { 516 });
        }
        515 => {
            // free(v55);
            return Some(516);
        }
        516 => {
            return Some(if (l.v67 == 0_i64) { 517 } else { 543 });
        }
        517 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v68 = l.v50;
            l.v69 = l.v49;
            l.v70 = 0_i64;
            return Some(if (l.v69 != 0_i64) { 518 } else { 519 });
        }
        518 => {
            // free(v55);
            return Some(519);
        }
        519 => {
            return Some(if (l.v70 == 0_i64) { 520 } else { 542 });
        }
        _ => None,
    }
}

// split-helper 14/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part13(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v71 = l.v50;
            l.v72 = l.v49;
            l.v73 = 0_i64;
            return Some(if (l.v72 != 0_i64) { 521 } else { 522 });
        }
        521 => {
            // free(v55);
            return Some(522);
        }
        522 => {
            return Some(if (l.v73 == 0_i64) { 523 } else { 541 });
        }
        523 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v74 = l.v50;
            l.v75 = l.v49;
            l.v76 = 0_i64;
            return Some(if (l.v75 != 0_i64) { 524 } else { 525 });
        }
        524 => {
            // free(v55);
            return Some(525);
        }
        525 => {
            return Some(if (l.v76 == 0_i64) { 526 } else { 540 });
        }
        526 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v77 = l.v50;
            l.v78 = l.v49;
            l.v79 = 0_i64;
            return Some(if (l.v78 != 0_i64) { 527 } else { 528 });
        }
        527 => {
            // free(v55);
            return Some(528);
        }
        528 => {
            return Some(if (l.v79 == 0_i64) { 529 } else { 539 });
        }
        529 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v80 = l.v50;
            l.v81 = l.v49;
            l.v82 = 0_i64;
            return Some(if (l.v81 != 0_i64) { 530 } else { 531 });
        }
        530 => {
            // free(v55);
            return Some(531);
        }
        531 => {
            return Some(if (l.v82 == 0_i64) { 532 } else { 538 });
        }
        532 => {
            l.v46 = 0_i64;
            l.v48 = l.v47;
            // function_30d440(&v49, &g140, &v48, v40);
            l.v83 = l.v50;
            l.v84 = l.v49;
            l.v85 = 0_i64;
            return Some(if (l.v84 != 0_i64) { 533 } else { 534 });
        }
        533 => {
            // free(v55);
            return Some(534);
        }
        534 => {
            l.v42 = l.v41;
            l.v43 = l.v84;
            return Some(if (l.v85 == 0_i64) { 535 } else { 537 });
        }
        535 => {
            return Some(620);
        }
        536 => {
            return Some(537);
        }
        537 => {
            return Some(538);
        }
        538 => {
            return Some(539);
        }
        539 => {
            return Some(540);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(542);
        }
        542 => {
            return Some(543);
        }
        543 => {
            return Some(544);
        }
        544 => {
            return Some(545);
        }
        545 => {
            return Some(546);
        }
        546 => {
            return Some(547);
        }
        547 => {
            l.v86 = l.v24;
            l.v87 = l.v23;
            l.v89 = 0_i64;
            l.v90 = l.v41;
            l.v92 = l.v91;
            l.v18 = l.v17;
            return Some(if ((l.v19 as i64) != 0_i64) { 548 } else { 550 });
        }
        548 => {
            return Some(714);
        }
        549 => {
            return Some(550);
        }
        550 => {
            return Some(585);
        }
        551 => {
            return Some(552);
        }
        552 => {
            l.v112 = l.v101;
            l.v113 = l.v100;
            l.v114 = (l.v94.wrapping_add((1_i64.wrapping_add(l.v112))));
            l.v9 = l.v114;
            l.v11 = l.v114;
            l.v12 = l.v96;
            l.v13 = l.v113;
            l.v15 = l.v114;
            l.v16 = (0_i64 as i8);
            return Some(490);
        }
        553 => {
            return Some(554);
        }
        554 => {
            l.v115 = (l.v110 as u64);
            l.v116 = l.v109;
            l.v117 = l.v116;
            l.v118 = l.v117;
            l.v119 = (l.v118.wrapping_add(l.v96));
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = (l.v121 ^ 723401728380766730_i64);
            l.v111 = l.v118;
            return Some(555);
        }
        555 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 556 } else { 560 });
        }
        556 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v123 = (l.v118.wrapping_add(16_i64));
            l.v117 = l.v123;
            l.v111 = l.v123;
            return Some(if (l.v123 > (l.v115 as i64)) { 557 } else { 559 });
        }
        557 => {
            return Some(560);
        }
        558 => {
            return Some(559);
        }
        559 => {
            l.v118 = l.v117;
            l.v119 = (l.v118.wrapping_add(l.v96));
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = (l.v121 ^ 723401728380766730_i64);
            l.v111 = l.v118;
            return Some(555);
        }
        _ => None,
    }
}

// split-helper 15/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part14(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            return Some(562);
        }
        561 => {
            return Some(562);
        }
        562 => {
            l.v124 = l.v111;
            l.v7 = l.v96;
            l.v5 = l.v95;
            l.v3 = l.v14;
            return Some(if (l.v95 == l.v124) { 563 } else { 565 });
        }
        563 => {
            return Some(14);
        }
        564 => {
            return Some(573);
        }
        565 => {
            l.v125 = (l.v95.wrapping_sub(l.v124));
            l.v126 = 0_i64;
            l.v127 = l.v126;
            l.v128 = (l.v127.wrapping_add(l.v124));
            l.v129 = (0_i64 as i8);
            return Some(566);
        }
        566 => {
            return Some(if ((l.v129 as i64) != 10_i64) { 567 } else { 571 });
        }
        567 => {
            l.v130 = (l.v127.wrapping_add(1_i64));
            l.v126 = l.v130;
            l.v7 = l.v96;
            l.v5 = l.v124;
            l.v3 = l.v14;
            return Some(if (l.v125 == l.v130) { 568 } else { 570 });
        }
        568 => {
            return Some(14);
        }
        569 => {
            return Some(570);
        }
        570 => {
            l.v127 = l.v126;
            l.v128 = (l.v127.wrapping_add(l.v124));
            l.v129 = (0_i64 as i8);
            return Some(566);
        }
        571 => {
            l.v131 = (l.v94.wrapping_add((1_i64.wrapping_add(l.v128))));
            l.v9 = l.v131;
            l.v11 = l.v131;
            l.v12 = l.v96;
            l.v13 = l.v131;
            l.v15 = l.v131;
            l.v16 = (0_i64 as i8);
            return Some(490);
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(574);
        }
        574 => {
            panic!("capacity overflow");
            l.size2 = l.v132;
            l.v133 = l.v132;
            return Some(if ((l.v1 as i64) != 0_i64) { 575 } else { 577 });
        }
        575 => {
            return Some(580);
        }
        576 => {
            return Some(579);
        }
        577 => {
            return Some(718);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(580);
        }
        580 => {
            l.v134 = l.v133;
            return Some(581);
        }
        581 => {
            return Some(if true { 582 } else { 713 });
        }
        582 => {
            return Some(583);
        }
        583 => {
            return Some(if true { 584 } else { 619 });
        }
        584 => {
            return Some(585);
        }
        585 => {
            l.v14 = l.v92;
            l.v93 = l.v90;
            l.v88 = l.v89;
            l.v10 = l.v87;
            l.v94 = l.v86;
            l.v7 = l.v88;
            l.v5 = l.v93;
            l.v3 = l.v94;
            return Some(if (l.v14 < l.v94) { 586 } else { 588 });
        }
        586 => {
            return Some(14);
        }
        587 => {
            return Some(618);
        }
        588 => {
            l.v95 = (l.v14.wrapping_sub(l.v94));
            l.v96 = (l.v94.wrapping_add(l.v25));
            return Some(if (l.v95 < 16_i64) { 589 } else { 601 });
        }
        589 => {
            l.v97 = 0_i64;
            l.v7 = l.v96;
            l.v5 = 0_i64;
            l.v3 = l.v14;
            return Some(if (l.v95 == 0_i64) { 590 } else { 592 });
        }
        590 => {
            return Some(14);
        }
        591 => {
            return Some(600);
        }
        592 => {
            l.v98 = l.v97;
            l.v99 = (0_i64 as i8);
            l.v100 = l.v95;
            l.v101 = l.v98;
            return Some(593);
        }
        593 => {
            return Some(if ((l.v99 as i64) != 10_i64) { 594 } else { 598 });
        }
        594 => {
            l.v102 = (l.v98.wrapping_add(1_i64));
            l.v97 = l.v102;
            l.v7 = l.v96;
            l.v5 = l.v95;
            l.v3 = l.v14;
            return Some(if (l.v95 == l.v102) { 595 } else { 597 });
        }
        595 => {
            return Some(14);
        }
        596 => {
            return Some(597);
        }
        597 => {
            l.v98 = l.v97;
            l.v99 = (0_i64 as i8);
            l.v100 = l.v95;
            l.v101 = l.v98;
            return Some(593);
        }
        598 => {
            return Some(552);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part15(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(617);
        }
        601 => {
            l.v103 = 0_i64;
            l.v104 = 0_i64;
            return Some(if (l.v103 != 0_i64) { 602 } else { 614 });
        }
        602 => {
            l.v105 = l.v104;
            l.v106 = (0_i64 as i8);
            l.v100 = l.v103;
            l.v101 = l.v105;
            return Some(603);
        }
        603 => {
            return Some(if ((l.v106 as i64) != 10_i64) { 604 } else { 612 });
        }
        604 => {
            l.v107 = (l.v105.wrapping_add(1_i64));
            l.v104 = l.v107;
            return Some(if (l.v103 == l.v107) { 605 } else { 611 });
        }
        605 => {
            l.v108 = (l.v95.wrapping_sub(16_i64));
            l.v109 = l.v103;
            l.v110 = l.v108;
            l.v111 = l.v103;
            return Some(if (l.v103 > l.v108) { 606 } else { 608 });
        }
        606 => {
            return Some(562);
        }
        607 => {
            return Some(610);
        }
        608 => {
            return Some(554);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(611);
        }
        611 => {
            l.v105 = l.v104;
            l.v106 = (0_i64 as i8);
            l.v100 = l.v103;
            l.v101 = l.v105;
            return Some(603);
        }
        612 => {
            return Some(552);
        }
        613 => {
            return Some(616);
        }
        614 => {
            l.v109 = 0_i64;
            l.v110 = (l.v95.wrapping_sub(16_i64));
            return Some(554);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(618);
        }
        618 => {
            return Some(583);
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v135 = l.v42;
            l.v136 = 0_i64;
            l.v137 = l.v17;
            return Some(if (l.v40 != 0_i64) { 621 } else { 706 });
        }
        621 => {
            l.v138 = l.v43;
            l.data2 = l.v41;
            l.v139 = (l.v41.wrapping_add(10_i64));
            l.v140 = (l.v41.wrapping_add(7_i64));
            l.v141 = (l.v41.wrapping_add(8_i64));
            l.v142 = (l.v41.wrapping_add(6_i64));
            l.v143 = l.v41;
            l.v144 = (l.v41.wrapping_add(4_i64));
            l.v145 = (l.v41.wrapping_add(5_i64));
            l.v146 = l.v41;
            l.v147 = l.v17;
            l.v148 = l.v135;
            l.v149 = 0_i64;
            l.v150 = l.v40;
            l.v151 = 0_i64;
            l.v152 = l.v138;
            return Some(622);
        }
        622 => {
            return Some(if true { 623 } else { 705 });
        }
        623 => {
            return Some(624);
        }
        624 => {
            l.v153 = l.v152;
            l.v154 = l.v151;
            l.v155 = l.v150;
            l.v156 = l.v149;
            l.v157 = l.v147;
            return Some(if (l.v154 == 0_i64) { 625 } else { 659 });
        }
        625 => {
            return Some(if (l.v155 >= 10_i64) { 626 } else { 644 });
        }
        626 => {
            l.v158 = (0_i64 as i32);
            return Some(if ((l.v158 as i64) == 0_i64) { 627 } else { 641 });
        }
        627 => {
            l.v159 = 10_i64;
            l.v160 = 10_i64;
            l.v161 = 0_i64;
            l.v162 = l.v153;
            return Some(if (l.v40 == 10_i64) { 628 } else { 630 });
        }
        628 => {
            return Some(74);
        }
        629 => {
            return Some(640);
        }
        630 => {
            // unsigned char v163 = *v139;
            return Some(if (0_i64 == 95_i64) { 631 } else { 633 });
        }
        631 => {
            return Some(26);
        }
        632 => {
            return Some(639);
        }
        633 => {
            l.v164 = (0_i64 != 0_i64);
            l.v165 = (0_i64 != 0_i64);
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v153;
            return Some(if ((l.v165 as i64) != 0_i64) { 634 } else { 636 });
        }
        634 => {
            return Some(74);
        }
        635 => {
            return Some(638);
        }
        636 => {
            return Some(26);
        }
        637 => {
            return Some(638);
        }
        638 => {
            return Some(639);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part16(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            return Some(643);
        }
        641 => {
            return Some(26);
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(658);
        }
        644 => {
            return Some(if (l.v155 >= 7_i64) { 645 } else { 647 });
        }
        645 => {
            return Some(26);
        }
        646 => {
            return Some(657);
        }
        647 => {
            l.v166 = 0_i64;
            l.v167 = l.v166;
            return Some(if (l.v155 >= 6_i64) { 648 } else { 650 });
        }
        648 => {
            return Some(79);
        }
        649 => {
            return Some(656);
        }
        650 => {
            l.v168 = l.v148;
            l.v169 = l.v168;
            l.v170 = (1_i64 as i8);
            l.v171 = l.v155;
            l.v172 = l.v166;
            l.v173 = l.v168;
            l.v174 = l.v155;
            return Some(if (l.v155 >= 4_i64) { 651 } else { 653 });
        }
        651 => {
            return Some(124);
        }
        652 => {
            return Some(655);
        }
        653 => {
            return Some(142);
        }
        654 => {
            return Some(655);
        }
        655 => {
            return Some(656);
        }
        656 => {
            return Some(657);
        }
        657 => {
            return Some(658);
        }
        658 => {
            return Some(704);
        }
        659 => {
            l.data6 = (l.v154.wrapping_add(l.v41));
            // unsigned char v175 = *(char *)(data6 - 1);
            l.v176 = (0_i64 != 0_i64);
            l.v177 = (l.v176 as i64);
            l.v178 = (0_i64 as i8);
            l.v179 = (l.v178 as i64);
            return Some(if (0_i64 == 95_i64) { 660 } else { 662 });
        }
        660 => {
            return Some(21);
        }
        661 => {
            return Some(703);
        }
        662 => {
            l.v180 = (0_i64 != 0_i64);
            return Some(if ((l.v180 as i64) != 0_i64) { 663 } else { 665 });
        }
        663 => {
            return Some(21);
        }
        664 => {
            return Some(702);
        }
        665 => {
            l.v181 = 0_i64;
            return Some(if ((l.v178 as i64) < -64_i64) { 666 } else { 668 });
        }
        666 => {
            return Some(19);
        }
        667 => {
            return Some(668);
        }
        668 => {
            l.v182 = (l.v155.wrapping_sub(l.v154));
            return Some(if (l.v182 >= 10_i64) { 669 } else { 687 });
        }
        669 => {
            l.data3 = l.data6;
            l.v183 = (0_i64 as i32);
            l.v184 = l.data3;
            return Some(if ((l.v183 as i64) == 0_i64) { 670 } else { 684 });
        }
        670 => {
            l.v185 = ((l.v154.wrapping_add(10_i64)) as u64);
            l.v159 = 10_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v185 as i64) >= l.v40) { 671 } else { 673 });
        }
        671 => {
            return Some(74);
        }
        672 => {
            return Some(683);
        }
        673 => {
            // unsigned char v186 = *(char *)(v185 + v41);
            l.v184 = l.data3;
            return Some(if (0_i64 == 95_i64) { 674 } else { 676 });
        }
        674 => {
            return Some(144);
        }
        675 => {
            return Some(682);
        }
        676 => {
            l.v187 = (0_i64 != 0_i64);
            l.v188 = (0_i64 != 0_i64);
            l.v184 = l.data3;
            l.v159 = 0_i64;
            l.v160 = l.v40;
            l.v161 = 0_i64;
            l.v162 = l.v182;
            return Some(if ((l.v188 as i64) != 0_i64) { 677 } else { 679 });
        }
        677 => {
            return Some(74);
        }
        678 => {
            return Some(681);
        }
        679 => {
            return Some(144);
        }
        _ => None,
    }
}

// split-helper 18/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part17(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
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
            return Some(686);
        }
        684 => {
            return Some(144);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(701);
        }
        687 => {
            return Some(if (l.v182 >= 7_i64) { 688 } else { 690 });
        }
        688 => {
            l.v184 = l.data6;
            return Some(144);
        }
        689 => {
            return Some(700);
        }
        690 => {
            return Some(if (l.v182 == 6_i64) { 691 } else { 693 });
        }
        691 => {
            l.v189 = l.data6;
            l.v190 = (1_i64 as i32);
            return Some(220);
        }
        692 => {
            return Some(699);
        }
        693 => {
            l.v191 = l.v177;
            l.v192 = l.v179;
            l.v193 = l.v155;
            l.v194 = (1_i64 as i32);
            l.v195 = (1_i64 as i8);
            l.v196 = l.v177;
            l.v197 = l.v155;
            return Some(if (l.v182 < 4_i64) { 694 } else { 696 });
        }
        694 => {
            return Some(48);
        }
        695 => {
            return Some(698);
        }
        696 => {
            return Some(238);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(703);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(622);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(707);
        }
        707 => {
            l.v198 = l.v137;
            l.v199 = l.v134;
            return Some(if (l.v199 == l.v198) { 708 } else { 709 });
        }
        708 => {
            l.v200 = l.v136;
            // function_1b97a0(&v134, v198, 1, 1, 1, v200);
            return Some(709);
        }
        709 => {
            // *(char *)(v198 + v201) = 10;
            l.v202 = (l.v198.wrapping_add(1_i64));
            l.v18 = l.v202;
            return Some(if ((l.v19 as i64) != 0_i64) { 710 } else { 712 });
        }
        710 => {
            return Some(713);
        }
        711 => {
            return Some(712);
        }
        712 => {
            return Some(581);
        }
        713 => {
            return Some(714);
        }
        714 => {
            l.v203 = l.v18;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v204 + 16) = v203;
            l.v205 = l.v134;
            l.v206 = (0_i64 as i128);
            l.v207 = (0_i64 as i128);
            // __asm_movups_95(v207, v206);
            l.v208 = l.v203;
            return Some(if (l.v209 != 0_i64) { 715 } else { 716 });
        }
        715 => {
            // free((int64_t *)v25);
            l.v208 = 0_i64;
            return Some(716);
        }
        716 => {
            l.result = l.v208;
            l._ret = l.result;
            return None;
        }
        717 => {
            return Some(718);
        }
        718 => {
            l.mem2 = vec![0u8; (l.size2 as usize).min(65536)];
            l.v210 = l.size2;
            return Some(if l.mem2.is_empty() { 719 } else { 721 });
        }
        719 => {
            panic!("allocation failed");
        }
        _ => None,
    }
}

// split-helper 19/19 | addr=0xc428e0 | source=crates/kr-render/src/gpu.rs:535 | blocks=720..746
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c428e0_part18(l: &mut LocalsC428E0, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            l.v133 = l.size2;
            return Some(580);
        }
        722 => {
            return Some(723);
        }
        723 => {
            // memcpy: memcpy(&v50, (int64_t *)&g287, 320);
            l.v212 = 0_i64;
            l.v213 = 1_i64;
            l.v49 = l.v213;
            l.v214 = (0_i64 as i128);
            // __asm_movups_95((int128_t)(int64_t)v46, __asm_movups(v214));
            l.v48 = 0_i64;
            // function_30d440(&v134, &g150, &v48, v215);
            // function_c447c0(&v134, v2, a3, v216, v216, (int64_t)&g243, 5);
            return Some(if (l.a3 != 0_i64) { 724 } else { 725 });
        }
        724 => {
            // free((int64_t *)v2);
            return Some(725);
        }
        725 => {
            return Some(if (l.v134 != 0_i64) { 726 } else { 727 });
        }
        726 => {
            // free((int64_t *)v216);
            return Some(727);
        }
        727 => {
            l.v217 = l.v134;
            // v212 += 16;
            l.v218 = (l.v213.wrapping_add(1_i64));
            return Some(728);
        }
        728 => {
            return Some(if (l.v213 != 20_i64) { 729 } else { 734 });
        }
        729 => {
            l.v213 = l.v218;
            l.v49 = l.v213;
            l.v214 = (0_i64 as i128);
            // __asm_movups_95((int128_t)(int64_t)v46, __asm_movups(v214));
            l.v48 = 0_i64;
            // function_30d440(&v134, &g150, &v48, v215);
            // function_c447c0(&v134, v2, a3, v216, v216, (int64_t)&g243, 5);
            return Some(if (l.v217 != 0_i64) { 730 } else { 731 });
        }
        730 => {
            // free((int64_t *)v2);
            return Some(731);
        }
        731 => {
            return Some(if (l.v134 != 0_i64) { 732 } else { 733 });
        }
        732 => {
            // free((int64_t *)v216);
            return Some(733);
        }
        733 => {
            l.v217 = l.v134;
            // v212 += 16;
            l.v218 = (l.v213.wrapping_add(1_i64));
            return Some(728);
        }
        734 => {
            l.v1 = (0_i64 != 0_i64);
            return Some(if (l.v216 >= 0_i64) { 735 } else { 741 });
        }
        735 => {
            l.v133 = 0_i64;
            return Some(if (l.v216 == 0_i64) { 736 } else { 738 });
        }
        736 => {
            return Some(580);
        }
        737 => {
            return Some(740);
        }
        738 => {
            return Some(718);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(743);
        }
        741 => {
            return Some(574);
        }
        742 => {
            return Some(743);
        }
        743 => {
            return Some(744);
        }
        744 => {
            panic!("allocation failed");
            panic!("allocation failed");
        }
        745 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc428e0 | size=6569B | source=crates/kr-render/src/gpu.rs:535
// attributed_module=kr_render::gpu | attr_crate=kr-render | attr_source=crates/kr-render/src/gpu.rs:535 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c428e0(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = LocalsC428E0 {
        a1,
        a2,
        a3,
        data: 0_i64,
        data2: 0_i64,
        data3: 0_i64,
        data4: 0_i64,
        data5: 0_i64,
        data6: 0_i64,
        data7: 0_i64,
        data8: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        result: 0_i64,
        size: 0_i32,
        size2: 0_i64,
        v1: false,
        v10: 0_i64,
        v100: 0_i64,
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
        v128: 0_i64,
        v129: 0_i8,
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
        v158: 0_i32,
        v159: 0_i64,
        v16: 0_i8,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v164: false,
        v165: false,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i8,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v176: false,
        v177: 0_i64,
        v178: 0_i8,
        v179: 0_i64,
        v18: 0_i64,
        v180: false,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i32,
        v184: 0_i64,
        v185: 0_u64,
        v187: false,
        v188: false,
        v189: 0_i64,
        v19: 0_i8,
        v190: 0_i32,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i32,
        v195: 0_i8,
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
        v206: 0_i128,
        v207: 0_i128,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i128,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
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
        v268: false,
        v269: false,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i8,
        v273: 0_i64,
        v274: 0_i32,
        v275: 0_i64,
        v277: 0_i64,
        v278: false,
        v279: false,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v283: 0_i32,
        v284: 0_i64,
        v285: 0_u64,
        v287: 0_i64,
        v288: false,
        v289: false,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i32,
        v295: false,
        v296: false,
        v297: 0_i64,
        v298: 0_u64,
        v299: 0_u32,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_u64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_u64,
        v307: 0_i64,
        v308: 0_u64,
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
        v32: 0_i8,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_u64,
        v329: false,
        v33: 0_i64,
        v330: false,
        v331: 0_i32,
        v332: 0_i32,
        v333: 0_u64,
        v335: 0_i64,
        v336: false,
        v337: false,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i8,
        v341: 0_i32,
        v342: 0_i32,
        v343: 0_i64,
        v344: 0_u64,
        v346: 0_i64,
        v347: false,
        v348: false,
        v349: 0_i32,
        v35: 0_i8,
        v350: 0_i64,
        v352: 0_i64,
        v353: false,
        v354: false,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i32,
        v36: 0_i64,
        v360: false,
        v361: false,
        v362: 0_i32,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i32,
        v367: 0_u64,
        v369: 0_i64,
        v37: 0_i64,
        v370: false,
        v371: false,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i32,
        v375: 0_i32,
        v377: false,
        v378: false,
        v379: 0_i32,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i32,
        v385: 0_u64,
        v387: 0_i64,
        v388: false,
        v389: false,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i32,
        v395: 0_u64,
        v397: false,
        v398: false,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i32,
        v402: 0_u64,
        v404: false,
        v405: false,
        v406: 0_i32,
        v408: 0_i64,
        v409: false,
        v41: 0_i64,
        v410: false,
        v411: 0_i32,
        v412: 0_u64,
        v414: 0_i64,
        v415: false,
        v416: false,
        v417: 0_i32,
        v419: 0_i64,
        v42: 0_i64,
        v420: false,
        v421: false,
        v422: 0_i32,
        v423: 0_u64,
        v425: 0_i64,
        v426: false,
        v427: false,
        v428: 0_i64,
        v429: 0_i32,
        v43: 0_i64,
        v431: 0_i64,
        v432: false,
        v433: false,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i32,
        v440: 0_i32,
        v442: 0_i64,
        v443: false,
        v444: false,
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
        v99: 0_i8,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c428e0_part0(&mut l, _pc),
            1 => sub_c428e0_part1(&mut l, _pc),
            2 => sub_c428e0_part2(&mut l, _pc),
            3 => sub_c428e0_part3(&mut l, _pc),
            4 => sub_c428e0_part4(&mut l, _pc),
            5 => sub_c428e0_part5(&mut l, _pc),
            6 => sub_c428e0_part6(&mut l, _pc),
            7 => sub_c428e0_part7(&mut l, _pc),
            8 => sub_c428e0_part8(&mut l, _pc),
            9 => sub_c428e0_part9(&mut l, _pc),
            10 => sub_c428e0_part10(&mut l, _pc),
            11 => sub_c428e0_part11(&mut l, _pc),
            12 => sub_c428e0_part12(&mut l, _pc),
            13 => sub_c428e0_part13(&mut l, _pc),
            14 => sub_c428e0_part14(&mut l, _pc),
            15 => sub_c428e0_part15(&mut l, _pc),
            16 => sub_c428e0_part16(&mut l, _pc),
            17 => sub_c428e0_part17(&mut l, _pc),
            18 => sub_c428e0_part18(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xc36630 | source=crates/kr-render/src/gpu.rs:1169 | blocks=181 | chunks=5
#[allow(dead_code)]
struct LocalsC36630 {
    a1: i64,
    a2: i64,
    result: i64,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i128,
    v102: i32,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i32,
    v107: i32,
    v108: i32,
    v109: i8,
    v11: i64,
    v110: i64,
    v111: u64,
    v112: i64,
    v113: i32,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i8,
    v119: i64,
    v12: i64,
    v120: i8,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i8,
    v125: i128,
    v126: i64,
    v127: i128,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i128,
    v135: i64,
    v136: i128,
    v137: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i32,
    v18: i128,
    v19: i128,
    v2: i128,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i128,
    v28: i128,
    v29: i64,
    v3: u32,
    v30: i64,
    v31: i64,
    v32: i128,
    v33: i32,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i128,
    v39: i32,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: u64,
    v44: i128,
    v45: i64,
    v46: i128,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: u64,
    v52: i64,
    v53: i128,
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
    v66: i128,
    v67: i64,
    v68: i64,
    v69: u64,
    v7: i64,
    v70: i128,
    v71: i128,
    v72: i128,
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
    v83: i128,
    v84: i32,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: u64,
    v91: i64,
    v92: i32,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/5 | addr=0xc36630 | source=crates/kr-render/src/gpu.rs:1169 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36630_part0(l: &mut LocalsC36630, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = (0_i64 as u32);
            l.v4 = l.a2;
            l.v5 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 1 } else { 2 });
        }
        1 => {
            l.v20 = 0_i64;
            l.v7 = 0_i64;
            l.v6 = l.v20;
            l.v8 = l.v20;
            l.v14 = (l.v17 as i64);
            l.v9 = (l.v3 as i64);
            l.v11 = 0_i64;
            return Some(76);
        }
        2 => {
            l.v21 = 0_i64;
            l.v22 = l.v21;
            l.v23 = 0_i64;
            l.v24 = 0_i64;
            l.v25 = 0_i64;
            l.v26 = 0_i64;
            l.v27 = (0_i64 as i128);
            l.v28 = (0_i64 as i128);
            l.v29 = 0_i64;
            l.v30 = (l.v17 as i64);
            l.v31 = (l.v3 as i64);
            l.v32 = (0_i64 as i128);
            l.v33 = (l.v4 as i32);
            l.v34 = (l.v25.wrapping_sub(24_i64));
            l.v35 = 0_i64;
            return Some(if ((l.v33 as i64) != 76_i64) { 3 } else { 37 });
        }
        3 => {
            l.v36 = 0_i64;
            l.v37 = 0_i64;
            l.v38 = (0_i64 as i128);
            l.v39 = (0_i64 as i32);
            return Some(if ((l.v39 as i64) != 0_i64) { 4 } else { 18 });
        }
        4 => {
            l.v40 = (l.v39 as i64);
            l.v41 = 0_i64;
            return Some(if (0_i64 == (l.v33 as i64)) { 5 } else { 9 });
        }
        5 => {
            l.v19 = ((l.v32 as i64) as i128);
            l.v16 = l.v25;
            l.v15 = l.v30;
            l.v10 = l.v31;
            l.v12 = l.v29;
            l.v13 = l.a2;
            return Some(if (0_i64 == 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(82);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v42 = (l.v40.wrapping_add(4294967295_i64));
            l.v43 = (0_i64 as u64);
            l.v40 = 0_i64;
            return Some(10);
        }
        10 => {
            return Some(if ((l.v43 as i64) != 0_i64) { 11 } else { 17 });
        }
        11 => {
            l.v41 = 0_i64;
            return Some(if (0_i64 == (l.v33 as i64)) { 12 } else { 16 });
        }
        12 => {
            l.v19 = ((l.v32 as i64) as i128);
            l.v16 = l.v25;
            l.v15 = l.v30;
            l.v10 = l.v31;
            l.v12 = l.v29;
            l.v13 = l.a2;
            return Some(if (0_i64 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(82);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v42 = (l.v40.wrapping_add(4294967295_i64));
            l.v43 = (0_i64 as u64);
            l.v40 = 0_i64;
            return Some(10);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v44 = (0_i64 as i128);
            l.v7 = l.v23;
            l.v6 = l.v22;
            l.v8 = l.v21;
            l.v18 = ((l.v32 as i64) as i128);
            l.v14 = l.v30;
            l.v9 = l.v31;
            l.v11 = l.v29;
            return Some(19);
        }
        19 => {
            return Some(if (0_i64 == 0_i64) { 20 } else { 36 });
        }
        20 => {
            // v36 += 16;
            l.v37 = 0_i64;
            l.v38 = (0_i64 as i128);
            l.v39 = (0_i64 as i32);
            return Some(if ((l.v39 as i64) != 0_i64) { 21 } else { 35 });
        }
        21 => {
            l.v40 = (l.v39 as i64);
            l.v41 = 0_i64;
            return Some(if (0_i64 == (l.v33 as i64)) { 22 } else { 26 });
        }
        22 => {
            l.v19 = ((l.v32 as i64) as i128);
            l.v16 = l.v25;
            l.v15 = l.v30;
            l.v10 = l.v31;
            l.v12 = l.v29;
            l.v13 = l.a2;
            return Some(if (0_i64 == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(82);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v42 = (l.v40.wrapping_add(4294967295_i64));
            l.v43 = (0_i64 as u64);
            l.v40 = 0_i64;
            return Some(27);
        }
        27 => {
            return Some(if ((l.v43 as i64) != 0_i64) { 28 } else { 34 });
        }
        28 => {
            l.v41 = 0_i64;
            return Some(if (0_i64 == (l.v33 as i64)) { 29 } else { 33 });
        }
        29 => {
            l.v19 = ((l.v32 as i64) as i128);
            l.v16 = l.v25;
            l.v15 = l.v30;
            l.v10 = l.v31;
            l.v12 = l.v29;
            l.v13 = l.a2;
            return Some(if (0_i64 == 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(82);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v42 = (l.v40.wrapping_add(4294967295_i64));
            l.v43 = (0_i64 as u64);
            l.v40 = 0_i64;
            return Some(27);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v44 = (0_i64 as i128);
            l.v7 = l.v23;
            l.v6 = l.v22;
            l.v8 = l.v21;
            l.v18 = ((l.v32 as i64) as i128);
            l.v14 = l.v30;
            l.v9 = l.v31;
            l.v11 = l.v29;
            return Some(19);
        }
        36 => {
            return Some(75);
        }
        37 => {
            l.v45 = 0_i64;
            l.v46 = (0_i64 as i128);
            l.v47 = (0_i64 as i32);
            return Some(if ((l.v47 as i64) != 0_i64) { 38 } else { 54 });
        }
        38 => {
            l.v48 = (l.v47 as i64);
            l.v49 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 39 } else { 44 });
        }
        39 => {
            l.v52 = (l.v49.wrapping_add(l.v25));
            return Some(if (0_i64 == (l.v17 as i64)) { 40 } else { 43 });
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xc36630 | source=crates/kr-render/src/gpu.rs:1169 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36630_part1(l: &mut LocalsC36630, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(if (0_i64 == (l.v3 as i64)) { 41 } else { 42 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v50 = (l.v48.wrapping_add(4294967295_i64));
            l.v51 = (0_i64 as u64);
            l.v48 = 0_i64;
            return Some(45);
        }
        45 => {
            return Some(if ((l.v51 as i64) != 0_i64) { 46 } else { 53 });
        }
        46 => {
            l.v49 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 47 } else { 52 });
        }
        47 => {
            l.v52 = (l.v49.wrapping_add(l.v25));
            return Some(if (0_i64 == (l.v17 as i64)) { 48 } else { 51 });
        }
        48 => {
            return Some(if (0_i64 == (l.v3 as i64)) { 49 } else { 50 });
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
            l.v50 = (l.v48.wrapping_add(4294967295_i64));
            l.v51 = (0_i64 as u64);
            l.v48 = 0_i64;
            return Some(45);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v53 = (0_i64 as i128);
            l.v7 = l.v23;
            l.v6 = l.v22;
            l.v8 = l.v21;
            l.v18 = ((l.v32 as i64) as i128);
            l.v14 = l.v30;
            l.v9 = l.v31;
            l.v11 = l.v29;
            return Some(55);
        }
        55 => {
            return Some(if (0_i64 == 0_i64) { 56 } else { 74 });
        }
        56 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v54 = (l.v35.wrapping_add(16_i64));
            l.v35 = l.v54;
            l.v45 = 0_i64;
            l.v46 = (0_i64 as i128);
            l.v47 = (0_i64 as i32);
            return Some(if ((l.v47 as i64) != 0_i64) { 57 } else { 73 });
        }
        57 => {
            l.v48 = (l.v47 as i64);
            l.v49 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 58 } else { 63 });
        }
        58 => {
            l.v52 = (l.v49.wrapping_add(l.v25));
            return Some(if (0_i64 == (l.v17 as i64)) { 59 } else { 62 });
        }
        59 => {
            return Some(if (0_i64 == (l.v3 as i64)) { 60 } else { 61 });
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
            l.v50 = (l.v48.wrapping_add(4294967295_i64));
            l.v51 = (0_i64 as u64);
            l.v48 = 0_i64;
            return Some(64);
        }
        64 => {
            return Some(if ((l.v51 as i64) != 0_i64) { 65 } else { 72 });
        }
        65 => {
            l.v49 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 66 } else { 71 });
        }
        66 => {
            l.v52 = (l.v49.wrapping_add(l.v25));
            return Some(if (0_i64 == (l.v17 as i64)) { 67 } else { 70 });
        }
        67 => {
            return Some(if (0_i64 == (l.v3 as i64)) { 68 } else { 69 });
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
            l.v50 = (l.v48.wrapping_add(4294967295_i64));
            l.v51 = (0_i64 as u64);
            l.v48 = 0_i64;
            return Some(64);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v53 = (0_i64 as i128);
            l.v7 = l.v23;
            l.v6 = l.v22;
            l.v8 = l.v21;
            l.v18 = ((l.v32 as i64) as i128);
            l.v14 = l.v30;
            l.v9 = l.v31;
            l.v11 = l.v29;
            return Some(55);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            // __asm_movups_95(v1, __asm_movups(g168));
            l.v55 = 0_i64;
            // __asm_movups_95(v1, __asm_movaps(g127));
            l.v56 = 0_i64;
            l.v57 = 0_i64;
            l.v58 = 0_i64;
            l.v5 = l.v57;
            l.v59 = l.v8;
            l.v19 = ((l.v18 as i64) as i128);
            l.v60 = l.v58;
            l.v15 = l.v14;
            l.v10 = l.v9;
            l.v12 = l.v11;
            l.v13 = l.v56;
            return Some(if (0_i64 == 0_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(107);
        }
        78 => {
            return Some(81);
        }
        79 => {
            return Some(109);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xc36630 | source=crates/kr-render/src/gpu.rs:1169 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36630_part2(l: &mut LocalsC36630, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.result = 0_i64;
            return Some(if (l.result != 0_i64) { 83 } else { 85 });
        }
        83 => {
            l._ret = l.result;
            return None;
        }
        84 => {
            return Some(85);
        }
        85 => {
            panic!("runtime panic");
            l.v59 = 0_i64;
            return Some(107);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v130 = (l.v88.wrapping_sub(8_i64));
            l.v131 = 0_i64;
            // *v130 = v61;
            l.v132 = l.v131;
            l.v133 = 0_i64;
            // *v132 = v133;
            l.v19 = ((l.v72 as i64) as i128);
            l.v16 = l.v67;
            l.v15 = l.v64;
            l.v10 = l.v63;
            l.v12 = l.v62;
            l.v13 = l.v61;
            return Some(if (l.v133 != 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(82);
        }
        89 => {
            return Some(92);
        }
        90 => {
            // function_119d430(v131);
            l.v19 = ((l.v72 as i64) as i128);
            l.v16 = l.v67;
            l.v15 = l.v64;
            l.v10 = l.v63;
            l.v12 = l.v62;
            l.v13 = l.v61;
            return Some(82);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v134 = (0_i64 as i128);
            l.v93 = l.v91;
            l.v94 = 1_i64;
            l.v117 = l.v91;
            return Some(if (0_i64 != 0_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(177);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(98);
        }
        97 => {
            return Some(98);
        }
        98 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v135 = (l.v80.wrapping_add(16_i64));
            l.v75 = (l.v135.wrapping_add(l.v82));
            l.v76 = l.v93;
            l.v77 = l.v135;
            l.v78 = l.v94;
            return Some(113);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v136 = (0_i64 as i128);
            l.v114 = l.v112;
            l.v115 = 1_i64;
            l.v117 = l.v112;
            return Some(if (0_i64 != 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(177);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(105);
        }
        104 => {
            return Some(105);
        }
        105 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v137 = (l.v99.wrapping_add(16_i64));
            l.v95 = (l.v137.wrapping_add(l.v100));
            l.v96 = l.v114;
            l.v97 = l.v137;
            l.v98 = l.v115;
            return Some(142);
        }
        106 => {
            return Some(107);
        }
        107 => {
            // function_1b5fd0(v5, v59);
            return Some(109);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v61 = l.v13;
            l.v62 = l.v12;
            l.v63 = l.v10;
            l.v64 = l.v15;
            l.v65 = l.v60;
            l.v66 = ((l.v19 as i64) as i128);
            l.v67 = 0_i64;
            l.v68 = 0_i64;
            l.v69 = (0_i64 as u64);
            l.v70 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v73 = (l.v62 as i32);
            l.v74 = (l.v67.wrapping_sub(24_i64));
            l.v75 = l.v65;
            l.v76 = l.v5;
            l.v77 = 0_i64;
            l.v78 = 0_i64;
            return Some(if ((l.v73 as i64) != 76_i64) { 110 } else { 139 });
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(if true { 112 } else { 138 });
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v79 = l.v78;
            l.v80 = l.v77;
            l.v81 = l.v76;
            l.v82 = 0_i64;
            l.v83 = (0_i64 as i128);
            l.v84 = (0_i64 as i32);
            return Some(if ((l.v84 as i64) != 0_i64) { 114 } else { 128 });
        }
        114 => {
            l.v85 = (l.v84 as i64);
            l.v86 = 0_i64;
            return Some(if (0_i64 == (l.v73 as i64)) { 115 } else { 119 });
        }
        115 => {
            l.v87 = (l.v86.wrapping_add(l.v67));
            l.v88 = l.v87;
            return Some(if (0_i64 == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(87);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v89 = (l.v85.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xc36630 | source=crates/kr-render/src/gpu.rs:1169 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36630_part3(l: &mut LocalsC36630, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(if ((l.v90 as i64) != 0_i64) { 121 } else { 127 });
        }
        121 => {
            l.v85 = 0_i64;
            l.v86 = 0_i64;
            return Some(if (0_i64 == (l.v73 as i64)) { 122 } else { 126 });
        }
        122 => {
            l.v87 = (l.v86.wrapping_add(l.v67));
            l.v88 = l.v87;
            return Some(if (0_i64 == 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(87);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v89 = (l.v85.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            return Some(120);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v91 = l.v81;
            return Some(if (l.v79 == 1_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(93);
        }
        130 => {
            return Some(137);
        }
        131 => {
            l.v92 = (0_i64 as i32);
            l.v93 = 0_i64;
            l.v94 = 0_i64;
            return Some(if ((l.v92 as i64) == 0_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(98);
        }
        133 => {
            return Some(136);
        }
        134 => {
            l.v91 = 0_i64;
            return Some(93);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(111);
        }
        138 => {
            return Some(176);
        }
        139 => {
            l.v95 = l.v65;
            l.v96 = l.v5;
            l.v97 = 0_i64;
            l.v98 = 0_i64;
            return Some(140);
        }
        140 => {
            return Some(if true { 141 } else { 175 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v99 = l.v97;
            l.v100 = 0_i64;
            l.v101 = (0_i64 as i128);
            l.v102 = (0_i64 as i32);
            return Some(if ((l.v102 as i64) != 0_i64) { 143 } else { 165 });
        }
        143 => {
            l.v103 = (l.v102 as i64);
            l.v104 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 144 } else { 152 });
        }
        144 => {
            return Some(if (0_i64 == (l.v106 as i64)) { 145 } else { 151 });
        }
        145 => {
            l.v108 = (0_i64 as i32);
            return Some(if ((l.v108 as i64) == (l.v107 as i64)) { 146 } else { 150 });
        }
        146 => {
            l.v109 = (0_i64 as i8);
            l.v88 = l.v105;
            return Some(if ((l.v109 as i64) == 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(87);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v110 = (l.v103.wrapping_add(4294967295_i64));
            l.v111 = (0_i64 as u64);
            l.v103 = 0_i64;
            return Some(153);
        }
        153 => {
            return Some(if ((l.v111 as i64) != 0_i64) { 154 } else { 164 });
        }
        154 => {
            l.v104 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 155 } else { 163 });
        }
        155 => {
            l.v105 = (l.v104.wrapping_add(l.v67));
            return Some(if (0_i64 == (l.v106 as i64)) { 156 } else { 162 });
        }
        156 => {
            return Some(if (0_i64 == (l.v107 as i64)) { 157 } else { 161 });
        }
        157 => {
            l.v88 = l.v105;
            return Some(if (0_i64 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(87);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xc36630 | source=crates/kr-render/src/gpu.rs:1169 | blocks=160..181
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36630_part4(l: &mut LocalsC36630, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v110 = (l.v103.wrapping_add(4294967295_i64));
            l.v111 = (0_i64 as u64);
            l.v103 = 0_i64;
            return Some(153);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v112 = l.v96;
            return Some(if (l.v98 == 1_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(100);
        }
        167 => {
            return Some(174);
        }
        168 => {
            l.v113 = (0_i64 as i32);
            l.v114 = 0_i64;
            l.v115 = 0_i64;
            return Some(if ((l.v113 as i64) == 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(105);
        }
        170 => {
            return Some(173);
        }
        171 => {
            l.v112 = 0_i64;
            return Some(100);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(140);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v116 = (l.v117.wrapping_add(l.v67));
            l.v118 = (0_i64 as i8);
            l.v119 = l.v116;
            l.v120 = ((l.v118 as i64) as i8);
            l.v121 = l.v117;
            return Some(if ((l.v118 as i64) >= 0_i64) { 178 } else { 179 });
        }
        178 => {
            l.v122 = 0_i64;
            l.v123 = (l.v67.wrapping_add(l.v122));
            l.v119 = l.v123;
            l.v120 = (0_i64 as i8);
            l.v121 = l.v122;
            return Some(179);
        }
        179 => {
            l.v124 = ((l.v69 as i64) as i8);
            // *v119 = v124;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v67 + 16 + (v121 - 16 & v68)) = v124;
            l.v125 = (0_i64 as i128);
            l.v126 = 0_i64;
            l.v127 = (0_i64 as i128);
            // *v126 = (int128_t)__asm_movdqu_102(v127);
            l.v128 = 0_i64;
            l.v129 = 0_i64;
            // *(int128_t *)(v129 + v74) = (int128_t)v128;
            // *(int64_t *)(v67 - 8 + v129) = v61;
            l.v19 = ((l.v127 as i64) as i128);
            l.v16 = l.v67;
            l.v15 = l.v64;
            l.v10 = l.v63;
            l.v12 = l.v62;
            l.v13 = l.v61;
            return Some(82);
        }
        180 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc36630 | size=1483B | source=crates/kr-render/src/gpu.rs:1169
// attributed_module=kr_render::gpu | attr_crate=kr-render | attr_source=crates/kr-render/src/gpu.rs:1169 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c36630(a1: i64, a2: i64) -> i64 {
    let mut l = LocalsC36630 {
        a1,
        a2,
        result: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i32,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i32,
        v107: 0_i32,
        v108: 0_i32,
        v109: 0_i8,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_u64,
        v112: 0_i64,
        v113: 0_i32,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i8,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i8,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i8,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i128,
        v135: 0_i64,
        v136: 0_i128,
        v137: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i32,
        v18: 0_i128,
        v19: 0_i128,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i64,
        v3: 0_u32,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i128,
        v33: 0_i32,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i128,
        v39: 0_i32,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i128,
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
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_u64,
        v7: 0_i64,
        v70: 0_i128,
        v71: 0_i128,
        v72: 0_i128,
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
        v83: 0_i128,
        v84: 0_i32,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_i64,
        v92: 0_i32,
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
            0 => sub_c36630_part0(&mut l, _pc),
            1 => sub_c36630_part1(&mut l, _pc),
            2 => sub_c36630_part2(&mut l, _pc),
            3 => sub_c36630_part3(&mut l, _pc),
            4 => sub_c36630_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=287 | chunks=8
#[allow(dead_code)]
struct LocalsC35E50 {
    a1: i64,
    a2: i64,
    a3: i64,
    result: i64,
    result2: i64,
    v1: i128,
    v10: i64,
    v100: i32,
    v101: i32,
    v102: i64,
    v103: i64,
    v104: i128,
    v105: i32,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: i64,
    v110: i128,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i128,
    v119: i128,
    v12: i32,
    v120: i128,
    v121: i128,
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
    v137: i32,
    v138: i128,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i32,
    v142: i32,
    v143: i32,
    v144: i64,
    v145: u64,
    v146: i32,
    v147: i128,
    v148: i128,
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
    v159: i32,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i32,
    v163: i32,
    v164: i32,
    v165: i32,
    v166: i64,
    v167: u64,
    v168: i32,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i128,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: u64,
    v177: i128,
    v178: i64,
    v179: i8,
    v18: i128,
    v180: i64,
    v181: i8,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i8,
    v186: i128,
    v187: i64,
    v188: i128,
    v189: i64,
    v19: i32,
    v190: i64,
    v191: i64,
    v192: i128,
    v193: i64,
    v2: i128,
    v20: i128,
    v21: i128,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i128,
    v27: i128,
    v28: i128,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i128,
    v32: i32,
    v33: i32,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: i128,
    v39: i64,
    v4: i32,
    v40: i128,
    v41: i64,
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i128,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i128,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i128,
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
    v74: i128,
    v75: i64,
    v76: i64,
    v77: i128,
    v78: i128,
    v79: i128,
    v8: i64,
    v80: i32,
    v81: i32,
    v82: i64,
    v83: i64,
    v84: i128,
    v85: i32,
    v86: i64,
    v87: i32,
    v88: i64,
    v89: i64,
    v9: i32,
    v90: u64,
    v91: i128,
    v92: i64,
    v93: i128,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/8 | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c35e50_part0(l: &mut LocalsC35E50, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = (l.a2.wrapping_add(8_i64));
            l.v4 = (0_i64 as i32);
            l.v5 = l.a2;
            l.v6 = 0_i64;
            l.v7 = 0_i64;
            l.v9 = (l.v8 as i32);
            return Some(if (0_i64 == 0_i64) { 1 } else { 2 });
        }
        1 => {
            l.v11 = 0_i64;
            l.v10 = 0_i64;
            l.v12 = ((l.v9 as i64) as i32);
            return Some(66);
        }
        2 => {
            l.v22 = 0_i64;
            l.v13 = 0_i64;
            l.v23 = 0_i64;
            l.v14 = 0_i64;
            l.v24 = 0_i64;
            l.v15 = 0_i64;
            l.v25 = 0_i64;
            l.v16 = 0_i64;
            l.v17 = 0_i64;
            l.v26 = (0_i64 as i128);
            l.v27 = (0_i64 as i128);
            l.v18 = (0_i64 as i128);
            l.v28 = (0_i64 as i128);
            l.v29 = 0_i64;
            return Some(if (l.v5 != 76_i64) { 3 } else { 7 });
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 6 });
        }
        5 => {
            return Some(4);
        }
        6 => {
            return Some(65);
        }
        7 => {
            l.v30 = 0_i64;
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i32);
            l.v33 = ((l.v9 as i64) as i32);
            return Some(if ((l.v32 as i64) != 0_i64) { 8 } else { 34 });
        }
        8 => {
            l.v34 = (l.v32 as i64);
            l.v35 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 9 } else { 19 });
        }
        9 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 10 } else { 18 });
        }
        10 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 11 } else { 17 });
        }
        11 => {
            return Some(if (0_i64 == l.a3) { 12 } else { 16 });
        }
        12 => {
            return Some(if (0_i64 == l.v13) { 13 } else { 15 });
        }
        13 => {
            return Some(72);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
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
            l.v36 = (l.v34.wrapping_add(4294967295_i64));
            l.v37 = (0_i64 as u64);
            l.v34 = 0_i64;
            return Some(20);
        }
        20 => {
            return Some(if ((l.v37 as i64) != 0_i64) { 21 } else { 33 });
        }
        21 => {
            l.v35 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 22 } else { 32 });
        }
        22 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 23 } else { 31 });
        }
        23 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 24 } else { 30 });
        }
        24 => {
            return Some(if (0_i64 == l.a3) { 25 } else { 29 });
        }
        25 => {
            return Some(if (0_i64 == l.v13) { 26 } else { 28 });
        }
        26 => {
            return Some(72);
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
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v36 = (l.v34.wrapping_add(4294967295_i64));
            l.v37 = (0_i64 as u64);
            l.v34 = 0_i64;
            return Some(20);
        }
        33 => {
            l.v33 = (l.v35 as i32);
            return Some(34);
        }
        34 => {
            l.v38 = (0_i64 as i128);
            l.v11 = l.v24;
            l.v10 = l.v23;
            l.v12 = ((l.v33 as i64) as i32);
            l.v20 = ((l.v28 as i64) as i128);
            l.v21 = ((l.v18 as i64) as i128);
            return Some(35);
        }
        35 => {
            return Some(if (0_i64 == 0_i64) { 36 } else { 64 });
        }
        36 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v39 = (l.v29.wrapping_add(16_i64));
            l.v29 = l.v39;
            l.v30 = 0_i64;
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i32);
            return Some(if ((l.v32 as i64) != 0_i64) { 37 } else { 63 });
        }
        37 => {
            l.v34 = (l.v32 as i64);
            l.v35 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 38 } else { 48 });
        }
        38 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 39 } else { 47 });
        }
        39 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 40 } else { 46 });
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c35e50_part1(l: &mut LocalsC35E50, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(if (0_i64 == l.a3) { 41 } else { 45 });
        }
        41 => {
            return Some(if (0_i64 == l.v13) { 42 } else { 44 });
        }
        42 => {
            return Some(72);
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
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v36 = (l.v34.wrapping_add(4294967295_i64));
            l.v37 = (0_i64 as u64);
            l.v34 = 0_i64;
            return Some(49);
        }
        49 => {
            return Some(if ((l.v37 as i64) != 0_i64) { 50 } else { 62 });
        }
        50 => {
            l.v35 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 51 } else { 61 });
        }
        51 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 52 } else { 60 });
        }
        52 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 53 } else { 59 });
        }
        53 => {
            return Some(if (0_i64 == l.a3) { 54 } else { 58 });
        }
        54 => {
            return Some(if (0_i64 == l.v13) { 55 } else { 57 });
        }
        55 => {
            return Some(72);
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
            l.v36 = (l.v34.wrapping_add(4294967295_i64));
            l.v37 = (0_i64 as u64);
            l.v34 = 0_i64;
            return Some(49);
        }
        62 => {
            l.v33 = (l.v35 as i32);
            return Some(63);
        }
        63 => {
            l.v38 = (0_i64 as i128);
            l.v11 = l.v24;
            l.v10 = l.v23;
            l.v12 = ((l.v33 as i64) as i32);
            l.v20 = ((l.v28 as i64) as i128);
            l.v21 = ((l.v18 as i64) as i128);
            return Some(35);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v40 = ((l.v21 as i64) as i128);
            // __asm_xorps(v40, v40);
            l.v41 = 0_i64;
            l.v42 = (0_i64 as i128);
            l.v43 = 0_i64;
            l.v44 = 0_i64;
            // __asm_xorps(v42, v42);
            l.v45 = (0_i64 as i128);
            // __asm_movsd_101(__asm_movsd(0x100000000 * v41 >> 32));
            l.v46 = (0_i64 as i128);
            // __asm_movq(v8, v46);
            // __asm_movsd_101(v45);
            l.v47 = 0_i64;
            // __asm_movups_95(v1, __asm_movaps(g127));
            l.v48 = 0_i64;
            l.v49 = 0_i64;
            l.v50 = 0_i64;
            l.v51 = l.v49;
            l.v52 = l.a1;
            l.v53 = (l.v6.wrapping_shr((32_i64 as u32)));
            l.v54 = ((l.v46 as i64) as i128);
            l.v55 = l.v50;
            l.v56 = 0_i64;
            l.v57 = 0_i64;
            l.v58 = l.a1;
            l.v59 = l.v48;
            return Some(if (0_i64 == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(94);
        }
        68 => {
            return Some(71);
        }
        69 => {
            return Some(96);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v60 = (l.v6.wrapping_shr((32_i64 as u32)));
            l.v61 = ((l.v18 as i64) as i128);
            l.v62 = l.v5;
            l.v63 = 0_i64;
            l.v64 = l.v15;
            l.v65 = l.v16;
            l.v66 = l.v17;
            l.v67 = l.v14;
            return Some(184);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v113 = (l.v112.wrapping_sub(8_i64));
            l.v114 = 0_i64;
            // *v113 = v115;
            l.v116 = l.v114;
            l.v117 = 0_i64;
            // *v116 = v117;
            l.v119 = ((l.v118 as i64) as i128);
            return Some(if (l.v117 != 0_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(176);
        }
        76 => {
            return Some(79);
        }
        77 => {
            // function_119d430(v114);
            l.v119 = ((l.v118 as i64) as i128);
            return Some(176);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c35e50_part2(l: &mut LocalsC35E50, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v121 = (0_i64 as i128);
            l.v123 = l.v122;
            l.v124 = 1_i64;
            l.v125 = l.v122;
            return Some(if (0_i64 != 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(172);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(85);
        }
        84 => {
            return Some(85);
        }
        85 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v127 = (l.v126.wrapping_add(16_i64));
            l.v129 = (l.v127.wrapping_add(l.v128));
            l.v130 = l.v123;
            l.v131 = l.v127;
            l.v132 = l.v124;
            return Some(100);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v148 = (0_i64 as i128);
            l.v150 = l.v149;
            l.v151 = 1_i64;
            l.v125 = l.v149;
            return Some(if (0_i64 != 0_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(172);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(92);
        }
        91 => {
            return Some(92);
        }
        92 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v153 = (l.v152.wrapping_add(16_i64));
            l.v155 = (l.v153.wrapping_add(l.v154));
            l.v156 = l.v150;
            l.v157 = l.v153;
            l.v158 = l.v151;
            return Some(133);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v52 = l.v58;
            l.v51 = 0_i64;
            // function_1b64c0(v51, v52 + (int64_t)&g327);
            return Some(96);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v115 = l.v59;
            l.v169 = l.v52;
            l.v170 = l.v57;
            l.v171 = l.v56;
            l.v172 = ((l.v54 as i64) as i128);
            l.v173 = l.v53;
            l.v174 = 0_i64;
            l.v136 = 0_i64;
            l.v175 = 0_i64;
            l.v135 = 0_i64;
            l.v176 = (0_i64 as u64);
            l.v177 = (0_i64 as i128);
            l.v138 = (0_i64 as i128);
            l.v118 = (0_i64 as i128);
            l.v141 = (l.v170 as i32);
            l.v142 = (l.v173 as i32);
            l.v143 = (l.v171 as i32);
            l.v155 = l.v55;
            l.v156 = l.v51;
            l.v157 = 0_i64;
            l.v158 = 0_i64;
            l.v129 = l.v55;
            l.v130 = l.v51;
            l.v131 = 0_i64;
            l.v132 = 0_i64;
            return Some(if ((l.v141 as i64) != 76_i64) { 97 } else { 130 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if true { 99 } else { 129 });
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v133 = l.v132;
            l.v126 = l.v131;
            l.v134 = l.v130;
            l.v128 = 0_i64;
            l.v120 = (0_i64 as i128);
            l.v137 = (0_i64 as i32);
            return Some(if ((l.v137 as i64) != 0_i64) { 101 } else { 119 });
        }
        101 => {
            l.v139 = (l.v137 as i64);
            l.v140 = 0_i64;
            return Some(if (0_i64 == (l.v141 as i64)) { 102 } else { 108 });
        }
        102 => {
            return Some(if (0_i64 == (l.v142 as i64)) { 103 } else { 107 });
        }
        103 => {
            l.v112 = l.v140;
            return Some(if (0_i64 == (l.v143 as i64)) { 104 } else { 106 });
        }
        104 => {
            return Some(74);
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
            l.v144 = (l.v139.wrapping_add(4294967295_i64));
            l.v145 = (0_i64 as u64);
            return Some(109);
        }
        109 => {
            return Some(if ((l.v145 as i64) != 0_i64) { 110 } else { 118 });
        }
        110 => {
            l.v139 = 0_i64;
            l.v140 = 0_i64;
            return Some(if (0_i64 == (l.v141 as i64)) { 111 } else { 117 });
        }
        111 => {
            return Some(if (0_i64 == (l.v142 as i64)) { 112 } else { 116 });
        }
        112 => {
            l.v112 = l.v140;
            return Some(if (0_i64 == (l.v143 as i64)) { 113 } else { 115 });
        }
        113 => {
            return Some(74);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v144 = (l.v139.wrapping_add(4294967295_i64));
            l.v145 = (0_i64 as u64);
            return Some(109);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v122 = l.v134;
            return Some(if (l.v133 == 1_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c35e50_part3(l: &mut LocalsC35E50, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(80);
        }
        121 => {
            return Some(128);
        }
        122 => {
            l.v146 = (0_i64 as i32);
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            return Some(if ((l.v146 as i64) == 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(85);
        }
        124 => {
            return Some(127);
        }
        125 => {
            l.v122 = 0_i64;
            return Some(80);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(98);
        }
        129 => {
            return Some(171);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if true { 132 } else { 170 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v152 = l.v157;
            l.v154 = 0_i64;
            l.v147 = (0_i64 as i128);
            l.v159 = (0_i64 as i32);
            return Some(if ((l.v159 as i64) != 0_i64) { 134 } else { 160 });
        }
        134 => {
            l.v160 = (l.v159 as i64);
            l.v161 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 135 } else { 145 });
        }
        135 => {
            return Some(if ((l.v162 as i64) == 0_i64) { 136 } else { 144 });
        }
        136 => {
            l.v163 = (0_i64 as i32);
            return Some(if ((l.v4 as i64) == (l.v163 as i64)) { 137 } else { 143 });
        }
        137 => {
            l.v164 = (0_i64 as i32);
            return Some(if ((l.v164 as i64) == (l.v142 as i64)) { 138 } else { 142 });
        }
        138 => {
            l.v165 = (0_i64 as i32);
            l.v112 = l.v161;
            return Some(if ((l.v165 as i64) == (l.v143 as i64)) { 139 } else { 141 });
        }
        139 => {
            return Some(74);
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
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v166 = (l.v160.wrapping_add(4294967295_i64));
            l.v167 = (0_i64 as u64);
            l.v160 = 0_i64;
            return Some(146);
        }
        146 => {
            return Some(if ((l.v167 as i64) != 0_i64) { 147 } else { 159 });
        }
        147 => {
            l.v161 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 148 } else { 158 });
        }
        148 => {
            return Some(if ((l.v162 as i64) == 0_i64) { 149 } else { 157 });
        }
        149 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 150 } else { 156 });
        }
        150 => {
            return Some(if (0_i64 == (l.v142 as i64)) { 151 } else { 155 });
        }
        151 => {
            l.v112 = l.v161;
            return Some(if (0_i64 == (l.v143 as i64)) { 152 } else { 154 });
        }
        152 => {
            return Some(74);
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
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v166 = (l.v160.wrapping_add(4294967295_i64));
            l.v167 = (0_i64 as u64);
            l.v160 = 0_i64;
            return Some(146);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c35e50_part4(l: &mut LocalsC35E50, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v149 = l.v156;
            return Some(if (l.v158 == 1_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(87);
        }
        162 => {
            return Some(169);
        }
        163 => {
            l.v168 = (0_i64 as i32);
            l.v150 = 0_i64;
            l.v151 = 0_i64;
            return Some(if ((l.v168 as i64) == 0_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(92);
        }
        165 => {
            return Some(168);
        }
        166 => {
            l.v149 = 0_i64;
            return Some(87);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(131);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v178 = (l.v125.wrapping_add(l.v136));
            l.v179 = (0_i64 as i8);
            l.v180 = l.v178;
            l.v181 = ((l.v179 as i64) as i8);
            l.v182 = l.v125;
            return Some(if ((l.v179 as i64) >= 0_i64) { 173 } else { 174 });
        }
        173 => {
            l.v183 = 0_i64;
            l.v184 = (l.v136.wrapping_add(l.v183));
            l.v180 = l.v184;
            l.v181 = (0_i64 as i8);
            l.v182 = l.v183;
            return Some(174);
        }
        174 => {
            l.v185 = ((l.v176 as i64) as i8);
            // *v180 = v185;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v136 + 16 + (v182 - 16 & v135)) = v185;
            l.v186 = (0_i64 as i128);
            l.v187 = 0_i64;
            l.v188 = (0_i64 as i128);
            // *v187 = (int128_t)__asm_movdqu_102(v188);
            l.v189 = 0_i64;
            l.v190 = (l.v136.wrapping_sub(l.v189));
            // *(int32_t *)(v190 - 16) = (int32_t)v7;
            l.v191 = 0_i64;
            // *(int128_t *)(v190 - 32) = (int128_t)v191;
            // *(int64_t *)(v136 - 8 - v189) = v115;
            l.v119 = ((l.v188 as i64) as i128);
            return Some(176);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v192 = ((l.v119 as i64) as i128);
            l.v92 = l.v173;
            l.v93 = ((l.v192 as i64) as i128);
            l.v94 = l.v136;
            l.v95 = l.v171;
            l.v96 = l.v170;
            l.v97 = l.v169;
            l.v98 = l.v115;
            return Some(if (0_i64 == 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(182);
        }
        178 => {
            return Some(181);
        }
        179 => {
            l.v60 = l.v173;
            l.v61 = ((l.v192 as i64) as i128);
            l.v62 = l.v170;
            l.v63 = l.v171;
            l.v64 = 0_i64;
            l.v65 = 0_i64;
            l.v66 = 0_i64;
            l.v67 = 0_i64;
            return Some(184);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            panic!("runtime panic");
            l.v53 = l.v92;
            l.v54 = ((l.v93 as i64) as i128);
            l.v55 = l.v193;
            l.v56 = l.v95;
            l.v57 = l.v96;
            l.v58 = l.v97;
            l.v59 = l.v98;
            return Some(94);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v68 = l.v67;
            l.v69 = l.v66;
            l.v70 = l.v65;
            l.v71 = l.v64;
            l.v72 = l.v63;
            l.v73 = l.v62;
            l.v74 = ((l.v61 as i64) as i128);
            l.v75 = l.v60;
            l.v76 = 0_i64;
            l.v77 = (0_i64 as i128);
            l.v78 = (0_i64 as i128);
            l.v79 = (0_i64 as i128);
            return Some(if (0_i64 != 76_i64) { 185 } else { 227 });
        }
        185 => {
            l.v80 = (l.v73 as i32);
            l.v81 = (l.v75 as i32);
            l.v82 = 0_i64;
            l.v83 = 0_i64;
            l.v84 = (0_i64 as i128);
            l.v85 = (0_i64 as i32);
            return Some(if ((l.v85 as i64) != 0_i64) { 186 } else { 204 });
        }
        186 => {
            l.v86 = (l.v85 as i64);
            l.v88 = 0_i64;
            return Some(if (0_i64 == (l.v80 as i64)) { 187 } else { 193 });
        }
        187 => {
            return Some(if (0_i64 == (l.v81 as i64)) { 188 } else { 192 });
        }
        188 => {
            l.result = l.v83;
            return Some(if (0_i64 == (l.v87 as i64)) { 189 } else { 191 });
        }
        189 => {
            l._ret = l.result;
            return None;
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
            l.v89 = (l.v86.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            l.v86 = 0_i64;
            return Some(194);
        }
        194 => {
            return Some(if ((l.v90 as i64) != 0_i64) { 195 } else { 203 });
        }
        195 => {
            l.v88 = 0_i64;
            return Some(if (0_i64 == (l.v80 as i64)) { 196 } else { 202 });
        }
        196 => {
            return Some(if (0_i64 == (l.v81 as i64)) { 197 } else { 201 });
        }
        197 => {
            return Some(if (0_i64 == (l.v87 as i64)) { 198 } else { 200 });
        }
        198 => {
            l.result2 = l.result;
            l._ret = l.result2;
            return None;
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c35e50_part5(l: &mut LocalsC35E50, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v89 = (l.v86.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            l.v86 = 0_i64;
            return Some(194);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v91 = (0_i64 as i128);
            l.v92 = l.v75;
            l.v93 = ((l.v79 as i64) as i128);
            l.v94 = l.v82;
            l.v95 = l.v72;
            l.v96 = l.v71;
            l.v97 = l.v69;
            l.v98 = l.v68;
            return Some(205);
        }
        205 => {
            return Some(if (0_i64 == 0_i64) { 206 } else { 226 });
        }
        206 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v99 = (l.v82.wrapping_add(16_i64));
            l.v82 = l.v99;
            l.v83 = 0_i64;
            l.v84 = (0_i64 as i128);
            l.v85 = (0_i64 as i32);
            return Some(if ((l.v85 as i64) != 0_i64) { 207 } else { 225 });
        }
        207 => {
            l.v86 = (l.v85 as i64);
            l.v88 = 0_i64;
            return Some(if (0_i64 == (l.v80 as i64)) { 208 } else { 214 });
        }
        208 => {
            return Some(if (0_i64 == (l.v81 as i64)) { 209 } else { 213 });
        }
        209 => {
            l.result = l.v83;
            return Some(if (0_i64 == (l.v87 as i64)) { 210 } else { 212 });
        }
        210 => {
            l._ret = l.result;
            return None;
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v89 = (l.v86.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            l.v86 = 0_i64;
            return Some(215);
        }
        215 => {
            return Some(if ((l.v90 as i64) != 0_i64) { 216 } else { 224 });
        }
        216 => {
            l.v88 = 0_i64;
            return Some(if (0_i64 == (l.v80 as i64)) { 217 } else { 223 });
        }
        217 => {
            return Some(if (0_i64 == (l.v81 as i64)) { 218 } else { 222 });
        }
        218 => {
            l.result = l.v83;
            return Some(if (0_i64 == (l.v87 as i64)) { 219 } else { 221 });
        }
        219 => {
            l._ret = l.result;
            return None;
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v89 = (l.v86.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            l.v86 = 0_i64;
            return Some(215);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v91 = (0_i64 as i128);
            l.v92 = l.v75;
            l.v93 = ((l.v79 as i64) as i128);
            l.v94 = l.v82;
            l.v95 = l.v72;
            l.v96 = l.v71;
            l.v97 = l.v69;
            l.v98 = l.v68;
            return Some(205);
        }
        226 => {
            return Some(285);
        }
        227 => {
            l.v100 = (l.v75 as i32);
            l.v101 = (l.v72 as i32);
            l.v102 = 0_i64;
            l.v103 = 0_i64;
            l.v104 = (0_i64 as i128);
            l.v105 = (0_i64 as i32);
            return Some(if ((l.v105 as i64) != 0_i64) { 228 } else { 254 });
        }
        228 => {
            l.v106 = (l.v105 as i64);
            l.v107 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 229 } else { 239 });
        }
        229 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 230 } else { 238 });
        }
        230 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 231 } else { 237 });
        }
        231 => {
            return Some(if (0_i64 == (l.v100 as i64)) { 232 } else { 236 });
        }
        232 => {
            l.result = l.v103;
            return Some(if (0_i64 == (l.v101 as i64)) { 233 } else { 235 });
        }
        233 => {
            l._ret = l.result;
            return None;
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
            l.v108 = (l.v106.wrapping_add(4294967295_i64));
            l.v109 = (0_i64 as u64);
            l.v106 = 0_i64;
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c35e50_part6(l: &mut LocalsC35E50, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(if ((l.v109 as i64) != 0_i64) { 241 } else { 253 });
        }
        241 => {
            l.v107 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 242 } else { 252 });
        }
        242 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 243 } else { 251 });
        }
        243 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 244 } else { 250 });
        }
        244 => {
            return Some(if (0_i64 == (l.v100 as i64)) { 245 } else { 249 });
        }
        245 => {
            l.result = l.v103;
            return Some(if (0_i64 == (l.v101 as i64)) { 246 } else { 248 });
        }
        246 => {
            l._ret = l.result;
            return None;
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
            l.v108 = (l.v106.wrapping_add(4294967295_i64));
            l.v109 = (0_i64 as u64);
            l.v106 = 0_i64;
            return Some(240);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v110 = (0_i64 as i128);
            l.v92 = l.v75;
            l.v93 = ((l.v79 as i64) as i128);
            l.v94 = l.v102;
            l.v95 = l.v72;
            l.v96 = l.v71;
            l.v97 = l.v69;
            l.v98 = l.v68;
            return Some(255);
        }
        255 => {
            return Some(if (0_i64 == 0_i64) { 256 } else { 284 });
        }
        256 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v111 = (l.v102.wrapping_add(16_i64));
            l.v102 = l.v111;
            l.v103 = 0_i64;
            l.v104 = (0_i64 as i128);
            l.v105 = (0_i64 as i32);
            return Some(if ((l.v105 as i64) != 0_i64) { 257 } else { 283 });
        }
        257 => {
            l.v106 = (l.v105 as i64);
            l.v107 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 258 } else { 268 });
        }
        258 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 259 } else { 267 });
        }
        259 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 260 } else { 266 });
        }
        260 => {
            return Some(if (0_i64 == (l.v100 as i64)) { 261 } else { 265 });
        }
        261 => {
            l.result = l.v103;
            return Some(if (0_i64 == (l.v101 as i64)) { 262 } else { 264 });
        }
        262 => {
            l._ret = l.result;
            return None;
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
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v108 = (l.v106.wrapping_add(4294967295_i64));
            l.v109 = (0_i64 as u64);
            l.v106 = 0_i64;
            return Some(269);
        }
        269 => {
            return Some(if ((l.v109 as i64) != 0_i64) { 270 } else { 282 });
        }
        270 => {
            l.v107 = 0_i64;
            return Some(if (0_i64 == 76_i64) { 271 } else { 281 });
        }
        271 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 272 } else { 280 });
        }
        272 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 273 } else { 279 });
        }
        273 => {
            return Some(if (0_i64 == (l.v100 as i64)) { 274 } else { 278 });
        }
        274 => {
            l.result = l.v103;
            return Some(if (0_i64 == (l.v101 as i64)) { 275 } else { 277 });
        }
        275 => {
            l._ret = l.result;
            return None;
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xc35e50 | source=crates/kr-render/src/gpu.rs:1206 | blocks=280..287
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c35e50_part7(l: &mut LocalsC35E50, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v108 = (l.v106.wrapping_add(4294967295_i64));
            l.v109 = (0_i64 as u64);
            l.v106 = 0_i64;
            return Some(269);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v110 = (0_i64 as i128);
            l.v92 = l.v75;
            l.v93 = ((l.v79 as i64) as i128);
            l.v94 = l.v102;
            l.v95 = l.v72;
            l.v96 = l.v71;
            l.v97 = l.v69;
            l.v98 = l.v68;
            return Some(255);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(182);
        }
        286 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc35e50 | size=2001B | source=crates/kr-render/src/gpu.rs:1206
// attributed_module=kr_render::gpu | attr_crate=kr-render | attr_source=crates/kr-render/src/gpu.rs:1206 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c35e50(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = LocalsC35E50 {
        a1,
        a2,
        a3,
        result: 0_i64,
        result2: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i32,
        v101: 0_i32,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i128,
        v105: 0_i32,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0_i32,
        v120: 0_i128,
        v121: 0_i128,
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
        v137: 0_i32,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i32,
        v142: 0_i32,
        v143: 0_i32,
        v144: 0_i64,
        v145: 0_u64,
        v146: 0_i32,
        v147: 0_i128,
        v148: 0_i128,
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
        v159: 0_i32,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i32,
        v163: 0_i32,
        v164: 0_i32,
        v165: 0_i32,
        v166: 0_i64,
        v167: 0_u64,
        v168: 0_i32,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i128,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_u64,
        v177: 0_i128,
        v178: 0_i64,
        v179: 0_i8,
        v18: 0_i128,
        v180: 0_i64,
        v181: 0_i8,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i8,
        v186: 0_i128,
        v187: 0_i64,
        v188: 0_i128,
        v189: 0_i64,
        v19: 0_i32,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i64,
        v2: 0_i128,
        v20: 0_i128,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i32,
        v33: 0_i32,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i128,
        v39: 0_i64,
        v4: 0_i32,
        v40: 0_i128,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i128,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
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
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i32,
        v81: 0_i32,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i32,
        v86: 0_i64,
        v87: 0_i32,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i32,
        v90: 0_u64,
        v91: 0_i128,
        v92: 0_i64,
        v93: 0_i128,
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
            0 => sub_c35e50_part0(&mut l, _pc),
            1 => sub_c35e50_part1(&mut l, _pc),
            2 => sub_c35e50_part2(&mut l, _pc),
            3 => sub_c35e50_part3(&mut l, _pc),
            4 => sub_c35e50_part4(&mut l, _pc),
            5 => sub_c35e50_part5(&mut l, _pc),
            6 => sub_c35e50_part6(&mut l, _pc),
            7 => sub_c35e50_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=438 | chunks=11
#[allow(dead_code)]
struct LocalsC36D70 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i8,
    a5: i16,
    result: i64,
    result2: i64,
    result3: i64,
    v1: i128,
    v10: i128,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: i128,
    v106: i128,
    v107: i64,
    v108: i128,
    v109: i128,
    v11: i128,
    v110: i64,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i64,
    v115: i64,
    v116: u32,
    v117: u32,
    v118: i32,
    v119: i64,
    v12: i128,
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
    v13: i128,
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
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i128,
    v148: i32,
    v149: i64,
    v15: i64,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i64,
    v154: i64,
    v155: u64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: u64,
    v161: i128,
    v162: i128,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i128,
    v167: i128,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i128,
    v18: i64,
    v180: i64,
    v181: i128,
    v182: i128,
    v183: i64,
    v184: i64,
    v185: i128,
    v186: i32,
    v187: i128,
    v188: i128,
    v189: i128,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: u64,
    v197: i128,
    v198: i128,
    v199: i128,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i128,
    v204: i64,
    v205: i128,
    v206: i128,
    v207: i128,
    v208: i64,
    v209: i64,
    v21: i128,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i32,
    v215: i32,
    v216: i64,
    v217: i64,
    v218: i32,
    v219: i64,
    v22: i128,
    v220: i64,
    v221: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i8,
    v228: i64,
    v229: i128,
    v23: i32,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i128,
    v234: i64,
    v235: i128,
    v236: u32,
    v237: u32,
    v238: i32,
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
    v25: i32,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i128,
    v259: i128,
    v26: i16,
    v260: i128,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i128,
    v266: i32,
    v267: i64,
    v268: i128,
    v269: i128,
    v27: i16,
    v270: i128,
    v271: i64,
    v272: u64,
    v273: i64,
    v274: i128,
    v275: i64,
    v276: i64,
    v277: u64,
    v278: i128,
    v279: i128,
    v28: i64,
    v280: i128,
    v281: i128,
    v282: i64,
    v283: i128,
    v284: i128,
    v285: i128,
    v286: i128,
    v287: u32,
    v288: u32,
    v289: i32,
    v29: i16,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i64,
    v30: i32,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i128,
    v31: i8,
    v310: i128,
    v311: i128,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i128,
    v317: i32,
    v318: i64,
    v319: i128,
    v32: i64,
    v320: i128,
    v321: i128,
    v322: i64,
    v323: i64,
    v324: u64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: u64,
    v329: i128,
    v33: i128,
    v330: i128,
    v331: i128,
    v332: i128,
    v333: i64,
    v334: i128,
    v335: i128,
    v336: i128,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i128,
    v340: i64,
    v341: u64,
    v342: i64,
    v343: i128,
    v344: i128,
    v345: i128,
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
    v356: i128,
    v357: i32,
    v358: i128,
    v359: i128,
    v36: i64,
    v360: i128,
    v361: i64,
    v362: i64,
    v363: i64,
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
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i8,
    v385: i8,
    v386: i8,
    v387: i8,
    v388: i32,
    v389: i32,
    v39: i64,
    v390: i128,
    v391: i128,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: u64,
    v396: i128,
    v397: i128,
    v398: i8,
    v399: i8,
    v4: i8,
    v40: i128,
    v400: i8,
    v401: i128,
    v402: i64,
    v403: i128,
    v404: i128,
    v41: i128,
    v42: i32,
    v43: i64,
    v44: i32,
    v45: i16,
    v46: i16,
    v47: i16,
    v48: i32,
    v49: i8,
    v5: i32,
    v50: i64,
    v51: i128,
    v52: i128,
    v53: i64,
    v54: i64,
    v55: i128,
    v56: i64,
    v57: i64,
    v58: i8,
    v59: i8,
    v6: i32,
    v60: i32,
    v61: i8,
    v62: i128,
    v63: u32,
    v64: u32,
    v65: i32,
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
    v8: i128,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i128,
    v87: i128,
    v88: i128,
    v89: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i128,
    v94: i32,
    v95: i64,
    v96: i128,
    v97: i128,
    v98: i128,
    v99: i64,
    _ret: i64,
}

// split-helper 1/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part0(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = l.a2;
            l.v4 = (0_i64 as i8);
            l.v5 = (0_i64 as i32);
            l.v6 = (0_i64 as i32);
            // __asm_movups_95(v1, __asm_movups(*(int128_t *)(a2 + 12)));
            l.v7 = 0_i64;
            l.v8 = (l.v7 as i128);
            return Some(if ((l.v4 as i64) == 0_i64) { 1 } else { 11 });
        }
        1 => {
            // unsigned char v9 = *(char *)(v3 + 8);
            return Some(if (0_i64 < 2_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(391);
        }
        3 => {
            return Some(10);
        }
        4 => {
            return Some(if (0_i64 == 3_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(391);
        }
        6 => {
            return Some(9);
        }
        7 => {
            return Some(148);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(13);
        }
        11 => {
            return Some(148);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v11 = ((l.v10 as i64) as i128);
            l.v13 = ((l.v12 as i64) as i128);
            l.v15 = l.v14;
            l.v17 = 0_i64;
            l.v20 = 0_i64;
            l.v21 = (0_i64 as i128);
            l.v22 = (0_i64 as i128);
            l.v23 = (0_i64 as i32);
            l.v24 = (l.v17.wrapping_add(l.v18));
            l.v25 = (0_i64 as i32);
            l.v26 = ((l.v23 as i64) as i16);
            l.v27 = (0_i64 as i16);
            l.v29 = (0_i64 as i16);
            l.v30 = (0_i64 as i32);
            l.v31 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 15 } else { 17 });
        }
        15 => {
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v32 = (l.a1.wrapping_add(128_i64));
            // *v32 = *v32 + 1;
            l.v31 = (-1_i64 as i8);
            return Some(434);
        }
        16 => {
            return Some(19);
        }
        17 => {
            return Some(434);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v34 = ((l.v33 as i64) as i128);
            l.v36 = 0_i64;
            l.v39 = 0_i64;
            l.v40 = (0_i64 as i128);
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i32);
            l.v43 = (l.v36.wrapping_add(l.v37));
            l.v44 = (0_i64 as i32);
            l.v45 = ((l.v42 as i64) as i16);
            l.v46 = (0_i64 as i16);
            l.v47 = (0_i64 as i16);
            l.v48 = (0_i64 as i32);
            l.v49 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 21 } else { 23 });
        }
        21 => {
            // field: Material::grad2 ([f32; 4] @ +160)
            l.v50 = (l.a1.wrapping_add(160_i64));
            // *v50 = *v50 + 1;
            l.v49 = (-1_i64 as i8);
            return Some(436);
        }
        22 => {
            return Some(25);
        }
        23 => {
            return Some(436);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v52 = ((l.v51 as i64) as i128);
            l.v53 = (l.a1.wrapping_add(136_i64));
            return Some(if (0_i64 == 0_i64) { 27 } else { 28 });
        }
        27 => {
            // field: Material::wave ([f32; 4] @ +112)
            l.v54 = (l.a1.wrapping_add(112_i64));
            l.v62 = ((l.v52 as i64) as i128);
            return Some(105);
        }
        28 => {
            l.v63 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v60 as i64).wrapping_rem(_d) } }) as u32);
            l.v64 = (((l.v63 as i64).wrapping_sub(3_i64)) as u32);
            return Some(if ((l.v64 as i64) < 10_i64) { 29 } else { 31 });
        }
        29 => {
            l.v65 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v66 = ((l.v63 as i64) ^ 9102791416354202809_i64);
            l.v67 = 0_i64;
            l.v68 = 0_i64;
            l.v69 = 0_i64;
            l.v70 = 0_i64;
            l.v71 = 0_i64;
            l.v72 = 0_i64;
            l.v73 = 0_i64;
            l.v74 = 0_i64;
            l.v75 = 0_i64;
            l.v76 = 0_i64;
            l.v77 = 0_i64;
            l.v78 = 0_i64;
            l.v79 = 0_i64;
            l.v80 = 0_i64;
            l.v81 = 0_i64;
            l.v82 = 0_i64;
            // field: Material::wave ([f32; 4] @ +112)
            l.v83 = (l.a1.wrapping_add(112_i64));
            l.v84 = 0_i64;
            l.v85 = 0_i64;
            l.v86 = (0_i64 as i128);
            l.v87 = (0_i64 as i128);
            l.v88 = (0_i64 as i128);
            l.v89 = 0_i64;
            l.v90 = (l.v84.wrapping_sub(28_i64));
            l.v91 = 0_i64;
            l.v92 = 0_i64;
            l.v93 = (0_i64 as i128);
            l.v94 = (0_i64 as i32);
            l.v95 = l.v15;
            l.v96 = ((l.v87 as i64) as i128);
            l.v97 = ((l.v88 as i64) as i128);
            l.v98 = ((l.v93 as i64) as i128);
            return Some(if ((l.v94 as i64) != 0_i64) { 32 } else { 66 });
        }
        32 => {
            // __asm_movdqa_99(v87);
            l.v100 = (0_i64 as u64);
            l.v101 = (l.v100 as i64);
            l.v99 = (l.v94 as i64);
            l.v102 = 0_i64;
            return Some(if (l.v102 != 0_i64) { 33 } else { 47 });
        }
        33 => {
            l.v15 = l.v101;
            l.result = l.v102;
            return Some(if (l.a3 == 0_i64) { 34 } else { 36 });
        }
        34 => {
            l._ret = l.result;
            return None;
        }
        35 => {
            return Some(46);
        }
        36 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            // field: Material::grad1 ([f32; 4] @ +144)
            l.v107 = 0_i64;
            l.result = l.v107;
            return Some(if (l.v107 != 0_i64) { 37 } else { 39 });
        }
        37 => {
            l._ret = l.result;
            return None;
        }
        38 => {
            return Some(45);
        }
        39 => {
            return Some(if (0_i64 == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part1(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(432);
        }
        41 => {
            return Some(44);
        }
        42 => {
            l.v55 = (l.v89 as i128);
            // field: Material::specular ([f32; 4] @ +64)
            l.v57 = 0_i64;
            l.v56 = 14_i64;
            // function_18cc590(&g146, &v55, 3, (int128_t *)&v57);
            return Some(432);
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
            return Some(47);
        }
        47 => {
            l.v108 = ((l.v88 as i64) as i128);
            l.v103 = (l.v99.wrapping_add(4294967295_i64));
            l.v104 = (0_i64 as u64);
            l.v105 = (0_i64 as i128);
            l.v106 = (0_i64 as i128);
            l.v99 = 0_i64;
            l.v95 = l.v101;
            l.v96 = ((l.v105 as i64) as i128);
            l.v97 = ((l.v106 as i64) as i128);
            l.v98 = (0_i64 as i128);
            return Some(48);
        }
        48 => {
            return Some(if ((l.v104 as i64) != 0_i64) { 49 } else { 65 });
        }
        49 => {
            l.v102 = 0_i64;
            return Some(if (l.v102 != 0_i64) { 50 } else { 64 });
        }
        50 => {
            l.v15 = l.v101;
            l.result = l.v102;
            return Some(if (l.a3 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            l._ret = l.result;
            return None;
        }
        52 => {
            return Some(63);
        }
        53 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            // field: Material::grad1 ([f32; 4] @ +144)
            l.v107 = 0_i64;
            l.result = l.v107;
            return Some(if (l.v107 != 0_i64) { 54 } else { 56 });
        }
        54 => {
            l._ret = l.result;
            return None;
        }
        55 => {
            return Some(62);
        }
        56 => {
            return Some(if (0_i64 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(432);
        }
        58 => {
            return Some(61);
        }
        59 => {
            l.v55 = (l.v89 as i128);
            // field: Material::specular ([f32; 4] @ +64)
            l.v57 = 0_i64;
            l.v56 = 14_i64;
            // function_18cc590(&g146, &v55, 3, (int128_t *)&v57);
            return Some(432);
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
            l.v108 = ((l.v106 as i64) as i128);
            l.v103 = (l.v99.wrapping_add(4294967295_i64));
            l.v104 = (0_i64 as u64);
            l.v105 = (0_i64 as i128);
            l.v106 = (0_i64 as i128);
            l.v99 = 0_i64;
            l.v95 = l.v101;
            l.v96 = ((l.v105 as i64) as i128);
            l.v97 = ((l.v106 as i64) as i128);
            l.v98 = (0_i64 as i128);
            return Some(48);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v109 = ((l.v97 as i64) as i128);
            l.v110 = l.v95;
            return Some(67);
        }
        67 => {
            return Some(if (0_i64 == 0_i64) { 68 } else { 104 });
        }
        68 => {
            // v91 += 16;
            l.v111 = ((l.v109 as i64) as i128);
            l.v112 = ((l.v96 as i64) as i128);
            l.v92 = 0_i64;
            l.v93 = (0_i64 as i128);
            l.v94 = (0_i64 as i32);
            l.v95 = l.v110;
            l.v96 = ((l.v112 as i64) as i128);
            l.v97 = ((l.v111 as i64) as i128);
            l.v98 = ((l.v93 as i64) as i128);
            return Some(if ((l.v94 as i64) != 0_i64) { 69 } else { 103 });
        }
        69 => {
            // __asm_movdqa_99(v112);
            l.v100 = (0_i64 as u64);
            l.v101 = (l.v100 as i64);
            l.v99 = (l.v94 as i64);
            l.v102 = 0_i64;
            return Some(if (l.v102 != 0_i64) { 70 } else { 84 });
        }
        70 => {
            l.v15 = l.v101;
            l.result = l.v102;
            return Some(if (l.a3 == 0_i64) { 71 } else { 73 });
        }
        71 => {
            l._ret = l.result;
            return None;
        }
        72 => {
            return Some(83);
        }
        73 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            // field: Material::grad1 ([f32; 4] @ +144)
            l.v107 = 0_i64;
            l.result = l.v107;
            return Some(if (l.v107 != 0_i64) { 74 } else { 76 });
        }
        74 => {
            l._ret = l.result;
            return None;
        }
        75 => {
            return Some(82);
        }
        76 => {
            return Some(if (0_i64 == 0_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(432);
        }
        78 => {
            return Some(81);
        }
        79 => {
            l.v55 = (l.v89 as i128);
            // field: Material::specular ([f32; 4] @ +64)
            l.v57 = 0_i64;
            l.v56 = 14_i64;
            // function_18cc590(&g146, &v55, 3, (int128_t *)&v57);
            return Some(432);
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part2(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v108 = ((l.v111 as i64) as i128);
            l.v103 = (l.v99.wrapping_add(4294967295_i64));
            l.v104 = (0_i64 as u64);
            l.v105 = (0_i64 as i128);
            l.v106 = (0_i64 as i128);
            l.v99 = 0_i64;
            l.v95 = l.v101;
            l.v96 = ((l.v105 as i64) as i128);
            l.v97 = ((l.v106 as i64) as i128);
            l.v98 = (0_i64 as i128);
            return Some(85);
        }
        85 => {
            return Some(if ((l.v104 as i64) != 0_i64) { 86 } else { 102 });
        }
        86 => {
            l.v102 = 0_i64;
            return Some(if (l.v102 != 0_i64) { 87 } else { 101 });
        }
        87 => {
            l.v15 = l.v101;
            l.result = l.v102;
            return Some(if (l.a3 == 0_i64) { 88 } else { 90 });
        }
        88 => {
            l._ret = l.result;
            return None;
        }
        89 => {
            return Some(100);
        }
        90 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            // field: Material::grad1 ([f32; 4] @ +144)
            l.v107 = 0_i64;
            l.result = l.v107;
            return Some(if (l.v107 != 0_i64) { 91 } else { 93 });
        }
        91 => {
            l._ret = l.result;
            return None;
        }
        92 => {
            return Some(99);
        }
        93 => {
            return Some(if (0_i64 == 0_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(432);
        }
        95 => {
            return Some(98);
        }
        96 => {
            l.v55 = (l.v89 as i128);
            // field: Material::specular ([f32; 4] @ +64)
            l.v57 = 0_i64;
            l.v56 = 14_i64;
            // function_18cc590(&g146, &v55, 3, (int128_t *)&v57);
            return Some(432);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v108 = ((l.v106 as i64) as i128);
            l.v103 = (l.v99.wrapping_add(4294967295_i64));
            l.v104 = (0_i64 as u64);
            l.v105 = (0_i64 as i128);
            l.v106 = (0_i64 as i128);
            l.v99 = 0_i64;
            l.v95 = l.v101;
            l.v96 = ((l.v105 as i64) as i128);
            l.v97 = ((l.v106 as i64) as i128);
            l.v98 = (0_i64 as i128);
            return Some(85);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v109 = ((l.v97 as i64) as i128);
            l.v110 = l.v95;
            return Some(67);
        }
        104 => {
            l.v15 = l.v110;
            l.v54 = l.v83;
            l.v62 = ((l.v109 as i64) as i128);
            return Some(105);
        }
        105 => {
            l.v113 = ((l.v62 as i64) as i128);
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            // function_c38180(v54, (int128_t *)&v57);
            return Some(if (l.a3 != 0_i64) { 106 } else { 107 });
        }
        106 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            // field: Material::grad1 ([f32; 4] @ +144) | function_c38180(a1 + 144, (int128_t *)&v57);
            return Some(107);
        }
        107 => {
            return Some(if (0_i64 != 0_i64) { 108 } else { 109 });
        }
        108 => {
            l.v114 = 0_i64;
            l.v115 = l.v114;
            l.v55 = (0_i64 as i128);
            l.v57 = 0_i64;
            // field: Material::specular ([f32; 4] @ +64)
            l.v56 = 0_i64;
            return Some(109);
        }
        109 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            l.v3 = 0_i64;
            return Some(if (l.a3 == 0_i64) { 110 } else { 114 });
        }
        110 => {
            l.result2 = 0_i64;
            return Some(if (l.result2 != 0_i64) { 111 } else { 113 });
        }
        111 => {
            l._ret = l.result2;
            return None;
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(118);
        }
        114 => {
            l.result3 = 0_i64;
            return Some(if (l.result3 != 0_i64) { 115 } else { 117 });
        }
        115 => {
            l._ret = l.result3;
            return None;
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v116 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v60 as i64).wrapping_rem(_d) } }) as u32);
            l.v117 = (((l.v116 as i64).wrapping_sub(3_i64)) as u32);
            return Some(if ((l.v117 as i64) < 10_i64) { 119 } else { 121 });
        }
        119 => {
            l.v118 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part3(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v119 = ((l.v116 as i64) ^ 9102791416354202809_i64);
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            l.v125 = 0_i64;
            l.v126 = 0_i64;
            l.v127 = 0_i64;
            l.v128 = 0_i64;
            l.v129 = 0_i64;
            l.v130 = 0_i64;
            l.v131 = (l.v60 as i64);
            l.v132 = 0_i64;
            l.v133 = 0_i64;
            l.v134 = 0_i64;
            l.v135 = (l.v58 as i64);
            l.v136 = 0_i64;
            l.v137 = (l.v61 as i64);
            l.v138 = 0_i64;
            l.v139 = (l.v61 as i64);
            l.v140 = 0_i64;
            l.v19 = 0_i64;
            l.v141 = (0_i64 as i128);
            l.v142 = (0_i64 as i128);
            l.v3 = 0_i64;
            l.v143 = (0_i64 as i128);
            l.v144 = 0_i64;
            l.v145 = 0_i64;
            l.v146 = 0_i64;
            l.v147 = (0_i64 as i128);
            l.v148 = (0_i64 as i32);
            l.v149 = l.v15;
            l.v150 = ((l.v142 as i64) as i128);
            l.v151 = ((l.v143 as i64) as i128);
            l.v152 = ((l.v147 as i64) as i128);
            l.v153 = l.v145;
            return Some(if ((l.v148 as i64) != 0_i64) { 122 } else { 132 });
        }
        122 => {
            // __asm_movdqa_99(v142);
            l.v155 = (0_i64 as u64);
            l.v14 = (l.v155 as i64);
            l.v154 = 0_i64;
            l.v156 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 123 } else { 125 });
        }
        123 => {
            l.v18 = (l.v154.wrapping_shr((32_i64 as u32)));
            l.v12 = ((l.v142 as i64) as i128);
            l.v10 = ((l.v143 as i64) as i128);
            l.v16 = l.v156;
            return Some(14);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v157 = (l.v154.wrapping_shr((32_i64 as u32)));
            l.v158 = (l.v157.wrapping_sub(28_i64));
            l.v163 = (l.v148 as i64);
            l.v166 = ((l.v143 as i64) as i128);
            l.v159 = (l.v163.wrapping_add(4294967295_i64));
            l.v160 = (0_i64 as u64);
            l.v161 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            l.v149 = l.v14;
            l.v150 = ((l.v161 as i64) as i128);
            l.v151 = ((l.v162 as i64) as i128);
            l.v152 = (0_i64 as i128);
            l.v153 = l.v157;
            return Some(126);
        }
        126 => {
            return Some(if ((l.v160 as i64) != 0_i64) { 127 } else { 131 });
        }
        127 => {
            l.v163 = 0_i64;
            l.v164 = 0_i64;
            l.v165 = 0_i64;
            l.v18 = l.v157;
            l.v12 = ((l.v161 as i64) as i128);
            l.v10 = ((l.v162 as i64) as i128);
            l.v16 = l.v164;
            return Some(if (l.v165 != 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(14);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v166 = ((l.v162 as i64) as i128);
            l.v159 = (l.v163.wrapping_add(4294967295_i64));
            l.v160 = (0_i64 as u64);
            l.v161 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            l.v149 = l.v14;
            l.v150 = ((l.v161 as i64) as i128);
            l.v151 = ((l.v162 as i64) as i128);
            l.v152 = (0_i64 as i128);
            l.v153 = l.v157;
            return Some(126);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v167 = ((l.v151 as i64) as i128);
            l.v168 = l.v149;
            return Some(133);
        }
        133 => {
            return Some(if (0_i64 == 0_i64) { 134 } else { 146 });
        }
        134 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v169 = (l.v3.wrapping_add(16_i64));
            l.v3 = l.v169;
            l.v145 = l.v153;
            l.v170 = ((l.v167 as i64) as i128);
            l.v171 = ((l.v150 as i64) as i128);
            l.v146 = 0_i64;
            l.v147 = (0_i64 as i128);
            l.v148 = (0_i64 as i32);
            l.v149 = l.v168;
            l.v150 = ((l.v171 as i64) as i128);
            l.v151 = ((l.v170 as i64) as i128);
            l.v152 = ((l.v147 as i64) as i128);
            l.v153 = l.v145;
            return Some(if ((l.v148 as i64) != 0_i64) { 135 } else { 145 });
        }
        135 => {
            // __asm_movdqa_99(v171);
            l.v155 = (0_i64 as u64);
            l.v14 = (l.v155 as i64);
            l.v154 = 0_i64;
            l.v156 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 136 } else { 138 });
        }
        136 => {
            l.v18 = (l.v154.wrapping_shr((32_i64 as u32)));
            l.v12 = ((l.v171 as i64) as i128);
            l.v10 = ((l.v170 as i64) as i128);
            l.v16 = l.v156;
            return Some(14);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v157 = (l.v154.wrapping_shr((32_i64 as u32)));
            l.v158 = (l.v157.wrapping_sub(28_i64));
            l.v163 = (l.v148 as i64);
            l.v166 = ((l.v170 as i64) as i128);
            l.v159 = (l.v163.wrapping_add(4294967295_i64));
            l.v160 = (0_i64 as u64);
            l.v161 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            l.v149 = l.v14;
            l.v150 = ((l.v161 as i64) as i128);
            l.v151 = ((l.v162 as i64) as i128);
            l.v152 = (0_i64 as i128);
            l.v153 = l.v157;
            return Some(139);
        }
        139 => {
            return Some(if ((l.v160 as i64) != 0_i64) { 140 } else { 144 });
        }
        140 => {
            l.v163 = 0_i64;
            l.v164 = 0_i64;
            l.v165 = 0_i64;
            l.v18 = l.v157;
            l.v12 = ((l.v161 as i64) as i128);
            l.v10 = ((l.v162 as i64) as i128);
            l.v16 = l.v164;
            return Some(if (l.v165 != 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(14);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v166 = ((l.v162 as i64) as i128);
            l.v159 = (l.v163.wrapping_add(4294967295_i64));
            l.v160 = (0_i64 as u64);
            l.v161 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            l.v149 = l.v14;
            l.v150 = ((l.v161 as i64) as i128);
            l.v151 = ((l.v162 as i64) as i128);
            l.v152 = (0_i64 as i128);
            l.v153 = l.v157;
            return Some(139);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v167 = ((l.v151 as i64) as i128);
            l.v168 = l.v149;
            return Some(133);
        }
        146 => {
            l.v15 = l.v168;
            l.v172 = ((l.v167 as i64) as i128);
            return Some(393);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if (0_i64 != 0_i64) { 149 } else { 178 });
        }
        149 => {
            l.v236 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v60 as i64).wrapping_rem(_d) } }) as u32);
            l.v237 = (((l.v236 as i64).wrapping_sub(3_i64)) as u32);
            return Some(if ((l.v237 as i64) < 10_i64) { 150 } else { 152 });
        }
        150 => {
            l.v238 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v239 = ((l.v236 as i64) ^ 9102791416354202809_i64);
            l.v240 = 0_i64;
            l.v241 = 0_i64;
            l.v242 = 0_i64;
            l.v243 = 0_i64;
            l.v244 = 0_i64;
            l.v245 = 0_i64;
            l.v246 = 0_i64;
            l.v247 = 0_i64;
            l.v248 = 0_i64;
            l.v249 = 0_i64;
            l.v250 = 0_i64;
            l.v251 = 0_i64;
            l.v252 = 0_i64;
            l.v253 = 0_i64;
            l.v254 = 0_i64;
            l.v255 = 0_i64;
            l.v256 = 0_i64;
            l.v257 = 0_i64;
            l.v258 = (0_i64 as i128);
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i128);
            l.v261 = 0_i64;
            l.v262 = (l.v256.wrapping_sub(40_i64));
            l.v263 = 0_i64;
            l.v264 = 0_i64;
            l.v265 = (0_i64 as i128);
            l.v266 = (0_i64 as i32);
            l.v267 = l.v15;
            l.v268 = ((l.v259 as i64) as i128);
            l.v269 = ((l.v260 as i64) as i128);
            l.v270 = ((l.v265 as i64) as i128);
            return Some(if ((l.v266 as i64) != 0_i64) { 153 } else { 163 });
        }
        153 => {
            l.v272 = (0_i64 as u64);
            l.v273 = (l.v272 as i64);
            l.v274 = (0_i64 as i128);
            l.v271 = (l.v266 as i64);
            l.v275 = 0_i64;
            return Some(if (l.v275 != 0_i64) { 154 } else { 156 });
        }
        154 => {
            l.v15 = l.v273;
            l.result = l.v275;
            return Some(421);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v280 = ((l.v260 as i64) as i128);
            l.v276 = (l.v271.wrapping_add(4294967295_i64));
            l.v277 = (0_i64 as u64);
            l.v278 = (0_i64 as i128);
            l.v279 = (0_i64 as i128);
            l.v271 = 0_i64;
            l.v267 = l.v273;
            l.v268 = ((l.v278 as i64) as i128);
            l.v269 = ((l.v279 as i64) as i128);
            l.v270 = (0_i64 as i128);
            return Some(157);
        }
        157 => {
            return Some(if ((l.v277 as i64) != 0_i64) { 158 } else { 162 });
        }
        158 => {
            l.v275 = 0_i64;
            return Some(if (l.v275 != 0_i64) { 159 } else { 161 });
        }
        159 => {
            l.v15 = l.v273;
            l.result = l.v275;
            return Some(421);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part4(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v280 = ((l.v279 as i64) as i128);
            l.v276 = (l.v271.wrapping_add(4294967295_i64));
            l.v277 = (0_i64 as u64);
            l.v278 = (0_i64 as i128);
            l.v279 = (0_i64 as i128);
            l.v271 = 0_i64;
            l.v267 = l.v273;
            l.v268 = ((l.v278 as i64) as i128);
            l.v269 = ((l.v279 as i64) as i128);
            l.v270 = (0_i64 as i128);
            return Some(157);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v281 = ((l.v269 as i64) as i128);
            l.v282 = l.v267;
            return Some(164);
        }
        164 => {
            return Some(if (0_i64 == 0_i64) { 165 } else { 177 });
        }
        165 => {
            // v263 += 16;
            l.v283 = ((l.v281 as i64) as i128);
            l.v284 = ((l.v268 as i64) as i128);
            l.v264 = 0_i64;
            l.v265 = (0_i64 as i128);
            l.v266 = (0_i64 as i32);
            l.v267 = l.v282;
            l.v268 = ((l.v284 as i64) as i128);
            l.v269 = ((l.v283 as i64) as i128);
            l.v270 = ((l.v265 as i64) as i128);
            return Some(if ((l.v266 as i64) != 0_i64) { 166 } else { 176 });
        }
        166 => {
            l.v272 = (0_i64 as u64);
            l.v273 = (l.v272 as i64);
            l.v274 = (0_i64 as i128);
            l.v271 = (l.v266 as i64);
            l.v275 = 0_i64;
            return Some(if (l.v275 != 0_i64) { 167 } else { 169 });
        }
        167 => {
            l.v15 = l.v273;
            l.result = l.v275;
            return Some(421);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v280 = ((l.v283 as i64) as i128);
            l.v276 = (l.v271.wrapping_add(4294967295_i64));
            l.v277 = (0_i64 as u64);
            l.v278 = (0_i64 as i128);
            l.v279 = (0_i64 as i128);
            l.v271 = 0_i64;
            l.v267 = l.v273;
            l.v268 = ((l.v278 as i64) as i128);
            l.v269 = ((l.v279 as i64) as i128);
            l.v270 = (0_i64 as i128);
            return Some(170);
        }
        170 => {
            return Some(if ((l.v277 as i64) != 0_i64) { 171 } else { 175 });
        }
        171 => {
            l.v275 = 0_i64;
            return Some(if (l.v275 != 0_i64) { 172 } else { 174 });
        }
        172 => {
            l.v15 = l.v273;
            l.result = l.v275;
            return Some(421);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v280 = ((l.v279 as i64) as i128);
            l.v276 = (l.v271.wrapping_add(4294967295_i64));
            l.v277 = (0_i64 as u64);
            l.v278 = (0_i64 as i128);
            l.v279 = (0_i64 as i128);
            l.v271 = 0_i64;
            l.v267 = l.v273;
            l.v268 = ((l.v278 as i64) as i128);
            l.v269 = ((l.v279 as i64) as i128);
            l.v270 = (0_i64 as i128);
            return Some(170);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v281 = ((l.v269 as i64) as i128);
            l.v282 = l.v267;
            return Some(164);
        }
        177 => {
            l.v15 = l.v282;
            l.v235 = ((l.v281 as i64) as i128);
            return Some(178);
        }
        178 => {
            l.v285 = ((l.v235 as i64) as i128);
            l.v286 = ((l.v285 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 179 } else { 208 });
        }
        179 => {
            l.v287 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v60 as i64).wrapping_rem(_d) } }) as u32);
            l.v288 = (((l.v287 as i64).wrapping_sub(3_i64)) as u32);
            return Some(if ((l.v288 as i64) < 10_i64) { 180 } else { 182 });
        }
        180 => {
            l.v289 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v290 = ((l.v287 as i64) ^ 9102791416354202809_i64);
            l.v291 = 0_i64;
            l.v292 = 0_i64;
            l.v293 = 0_i64;
            l.v294 = 0_i64;
            l.v295 = 0_i64;
            l.v296 = 0_i64;
            l.v297 = 0_i64;
            l.v298 = 0_i64;
            l.v299 = 0_i64;
            l.v300 = 0_i64;
            l.v301 = 0_i64;
            l.v302 = 0_i64;
            l.v303 = 0_i64;
            l.v304 = 0_i64;
            l.v305 = 0_i64;
            l.v306 = 0_i64;
            l.v307 = 0_i64;
            l.v308 = 0_i64;
            l.v309 = (0_i64 as i128);
            l.v310 = (0_i64 as i128);
            l.v311 = (0_i64 as i128);
            l.v312 = (l.v307.wrapping_sub(28_i64));
            l.v313 = 0_i64;
            l.v314 = 0_i64;
            l.v315 = 0_i64;
            l.v316 = (0_i64 as i128);
            l.v317 = (0_i64 as i32);
            l.v318 = l.v15;
            l.v319 = ((l.v310 as i64) as i128);
            l.v320 = ((l.v311 as i64) as i128);
            l.v321 = ((l.v316 as i64) as i128);
            return Some(if ((l.v317 as i64) != 0_i64) { 183 } else { 193 });
        }
        183 => {
            l.v323 = 0_i64;
            l.v324 = (0_i64 as u64);
            l.v325 = (l.v324 as i64);
            l.v322 = (l.v317 as i64);
            l.v326 = 0_i64;
            return Some(if (l.v326 != 0_i64) { 184 } else { 186 });
        }
        184 => {
            l.v15 = l.v325;
            l.result = l.v326;
            return Some(421);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v331 = ((l.v311 as i64) as i128);
            l.v327 = (l.v322.wrapping_add(4294967295_i64));
            l.v328 = (0_i64 as u64);
            l.v329 = (0_i64 as i128);
            l.v330 = (0_i64 as i128);
            l.v322 = 0_i64;
            l.v318 = l.v325;
            l.v319 = ((l.v329 as i64) as i128);
            l.v320 = ((l.v330 as i64) as i128);
            l.v321 = (0_i64 as i128);
            return Some(187);
        }
        187 => {
            return Some(if ((l.v328 as i64) != 0_i64) { 188 } else { 192 });
        }
        188 => {
            l.v326 = 0_i64;
            return Some(if (l.v326 != 0_i64) { 189 } else { 191 });
        }
        189 => {
            l.v15 = l.v325;
            l.result = l.v326;
            return Some(421);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v331 = ((l.v330 as i64) as i128);
            l.v327 = (l.v322.wrapping_add(4294967295_i64));
            l.v328 = (0_i64 as u64);
            l.v329 = (0_i64 as i128);
            l.v330 = (0_i64 as i128);
            l.v322 = 0_i64;
            l.v318 = l.v325;
            l.v319 = ((l.v329 as i64) as i128);
            l.v320 = ((l.v330 as i64) as i128);
            l.v321 = (0_i64 as i128);
            return Some(187);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v332 = ((l.v320 as i64) as i128);
            l.v333 = l.v318;
            return Some(194);
        }
        194 => {
            return Some(if (0_i64 == 0_i64) { 195 } else { 207 });
        }
        195 => {
            // v314 += 16;
            l.v334 = ((l.v332 as i64) as i128);
            l.v335 = ((l.v319 as i64) as i128);
            l.v315 = 0_i64;
            l.v316 = (0_i64 as i128);
            l.v317 = (0_i64 as i32);
            l.v318 = l.v333;
            l.v319 = ((l.v335 as i64) as i128);
            l.v320 = ((l.v334 as i64) as i128);
            l.v321 = ((l.v316 as i64) as i128);
            return Some(if ((l.v317 as i64) != 0_i64) { 196 } else { 206 });
        }
        196 => {
            l.v323 = 0_i64;
            l.v324 = (0_i64 as u64);
            l.v325 = (l.v324 as i64);
            l.v322 = (l.v317 as i64);
            l.v326 = 0_i64;
            return Some(if (l.v326 != 0_i64) { 197 } else { 199 });
        }
        197 => {
            l.v15 = l.v325;
            l.result = l.v326;
            return Some(421);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v331 = ((l.v334 as i64) as i128);
            l.v327 = (l.v322.wrapping_add(4294967295_i64));
            l.v328 = (0_i64 as u64);
            l.v329 = (0_i64 as i128);
            l.v330 = (0_i64 as i128);
            l.v322 = 0_i64;
            l.v318 = l.v325;
            l.v319 = ((l.v329 as i64) as i128);
            l.v320 = ((l.v330 as i64) as i128);
            l.v321 = (0_i64 as i128);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part5(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(if ((l.v328 as i64) != 0_i64) { 201 } else { 205 });
        }
        201 => {
            l.v326 = 0_i64;
            return Some(if (l.v326 != 0_i64) { 202 } else { 204 });
        }
        202 => {
            l.v15 = l.v325;
            l.result = l.v326;
            return Some(421);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v331 = ((l.v330 as i64) as i128);
            l.v327 = (l.v322.wrapping_add(4294967295_i64));
            l.v328 = (0_i64 as u64);
            l.v329 = (0_i64 as i128);
            l.v330 = (0_i64 as i128);
            l.v322 = 0_i64;
            l.v318 = l.v325;
            l.v319 = ((l.v329 as i64) as i128);
            l.v320 = ((l.v330 as i64) as i128);
            l.v321 = (0_i64 as i128);
            return Some(200);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v332 = ((l.v320 as i64) as i128);
            l.v333 = l.v318;
            return Some(194);
        }
        207 => {
            l.v15 = l.v333;
            l.v286 = ((l.v332 as i64) as i128);
            return Some(208);
        }
        208 => {
            l.v336 = ((l.v286 as i64) as i128);
            l.v51 = ((l.v336 as i64) as i128);
            return Some(if (l.a3 == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(26);
        }
        210 => {
            return Some(390);
        }
        211 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            return Some(if ((l.v4 as i64) == 0_i64) { 212 } else { 219 });
        }
        212 => {
            return Some(if (0_i64 != 0_i64) { 213 } else { 218 });
        }
        213 => {
            // field: CFrag::vcolor ([f32; 4] @ +224)
            l.v337 = (l.a1.wrapping_add(224_i64));
            return Some(if (0_i64 == 0_i64) { 214 } else { 215 });
        }
        214 => {
            // field: CFrag::mpos ([f32; 3] @ +240) | __asm_movups_95(*(int128_t *)(a1 + 240), __asm_movaps(g306));
            l.v338 = 0_i64;
            // *(int128_t *)v337 = (int128_t)v338;
            return Some(215);
        }
        215 => {
            return Some(if (0_i64 == 0_i64) { 216 } else { 217 });
        }
        216 => {
            // function_c38380("kr_draw_pipesSATHUEfs_blit_gradefs_blit_tonekr-grade-blitvs_blitPIPEQPIPEUkr-materialkr-instkr-inst-fastkr-blitkr-meshkr...
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v51 = ((l.v336 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 220 } else { 222 });
        }
        220 => {
            return Some(26);
        }
        221 => {
            return Some(389);
        }
        222 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            // field: CFrag::base ([f32; 3] @ +208)
            l.v339 = (l.a1.wrapping_add(208_i64));
            l.v340 = 0_i64;
            l.v213 = 0_i64;
            l.v341 = (0_i64 as u64);
            // field: Material::flags ([u32; 4] @ +176)
            l.v342 = (l.a1.wrapping_add(176_i64));
            l.v209 = l.v342;
            l.v211 = (l.a1.wrapping_add(184_i64));
            l.v3 = 0_i64;
            l.v227 = ((l.v341 as i64) as i8);
            l.v343 = (0_i64 as i128);
            l.v344 = (0_i64 as i128);
            // *(int64_t *)&v15 = (int64_t)v57;
            l.v345 = (0_i64 as i128);
            l.v346 = 0_i64;
            l.v347 = (l.v61 as i64);
            l.v348 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v1 as i64).wrapping_rem(_d) } });
            l.v349 = (l.v61 as i64);
            l.v350 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v60 as i64).wrapping_rem(_d) } });
            l.v351 = (l.v61 as i64);
            l.v352 = (l.v61 as i64);
            l.v353 = 0_i64;
            l.v354 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v60 as i64).wrapping_rem(_d) } });
            l.v355 = 0_i64;
            l.v356 = (0_i64 as i128);
            l.v357 = (0_i64 as i32);
            l.v358 = ((l.v344 as i64) as i128);
            l.v359 = ((l.v345 as i64) as i128);
            l.v360 = ((l.v356 as i64) as i128);
            l.v361 = l.v354;
            l.v362 = l.v353;
            l.v363 = l.v352;
            l.v364 = l.v351;
            l.v365 = l.v350;
            l.v366 = l.v349;
            l.v367 = l.v348;
            l.v368 = l.v347;
            return Some(if ((l.v357 as i64) != 0_i64) { 223 } else { 297 });
        }
        223 => {
            l.v390 = (0_i64 as i128);
            l.v391 = (0_i64 as i128);
            l.v392 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v351.wrapping_rem(_d) } });
            l.v378 = (l.v357 as i64);
            l.v382 = l.v354;
            l.v383 = l.v353;
            l.v380 = l.v352;
            l.v372 = l.v348;
            l.v374 = l.v347;
            l.v369 = l.v349;
            l.v376 = l.v350;
            l.v401 = ((l.v345 as i64) as i128);
            l.v393 = 0_i64;
            return Some(if (0_i64 == l.v351) { 224 } else { 258 });
        }
        224 => {
            return Some(if (0_i64 == l.v376) { 225 } else { 257 });
        }
        225 => {
            return Some(if (0_i64 == l.v369) { 226 } else { 256 });
        }
        226 => {
            return Some(if (0_i64 == l.v371) { 227 } else { 255 });
        }
        227 => {
            return Some(if (0_i64 == l.v379) { 228 } else { 254 });
        }
        228 => {
            return Some(if (0_i64 == l.v373) { 229 } else { 253 });
        }
        229 => {
            return Some(if (0_i64 == (l.v386 as i64)) { 230 } else { 252 });
        }
        230 => {
            return Some(if (0_i64 == (l.v387 as i64)) { 231 } else { 251 });
        }
        231 => {
            return Some(if (0_i64 == (l.v389 as i64)) { 232 } else { 250 });
        }
        232 => {
            return Some(if (0_i64 == (l.v388 as i64)) { 233 } else { 249 });
        }
        233 => {
            return Some(if (0_i64 == (l.v385 as i64)) { 234 } else { 248 });
        }
        234 => {
            return Some(if (0_i64 == (l.v384 as i64)) { 235 } else { 247 });
        }
        235 => {
            return Some(if (0_i64 == l.v381) { 236 } else { 246 });
        }
        236 => {
            return Some(if (0_i64 != 0_i64) { 237 } else { 245 });
        }
        237 => {
            return Some(if (0_i64 == (l.v400 as i64)) { 238 } else { 244 });
        }
        238 => {
            return Some(if (0_i64 == (l.v399 as i64)) { 239 } else { 243 });
        }
        239 => {
            l.v51 = ((l.v401 as i64) as i128);
            return Some(if (0_i64 == (l.v398 as i64)) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part6(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(26);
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
            l.v370 = l.v369;
            l.v377 = l.v376;
            l.v394 = 0_i64;
            l.v395 = (0_i64 as u64);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i128);
            l.v378 = 0_i64;
            l.v375 = l.v392;
            l.v358 = ((l.v396 as i64) as i128);
            l.v359 = ((l.v397 as i64) as i128);
            l.v360 = (0_i64 as i128);
            l.v361 = l.v382;
            l.v362 = l.v383;
            l.v363 = l.v380;
            l.v364 = l.v392;
            l.v365 = l.v377;
            l.v366 = l.v370;
            l.v367 = l.v372;
            l.v368 = l.v374;
            return Some(259);
        }
        259 => {
            return Some(if ((l.v395 as i64) != 0_i64) { 260 } else { 296 });
        }
        260 => {
            l.v369 = l.v370;
            l.v376 = l.v377;
            l.v401 = ((l.v397 as i64) as i128);
            l.v393 = 0_i64;
            return Some(if (0_i64 == l.v375) { 261 } else { 295 });
        }
        261 => {
            return Some(if (0_i64 == l.v376) { 262 } else { 294 });
        }
        262 => {
            return Some(if (0_i64 == l.v369) { 263 } else { 293 });
        }
        263 => {
            return Some(if (0_i64 == l.v371) { 264 } else { 292 });
        }
        264 => {
            return Some(if (0_i64 == l.v379) { 265 } else { 291 });
        }
        265 => {
            return Some(if (0_i64 == l.v373) { 266 } else { 290 });
        }
        266 => {
            return Some(if (0_i64 == (l.v386 as i64)) { 267 } else { 289 });
        }
        267 => {
            return Some(if (0_i64 == (l.v387 as i64)) { 268 } else { 288 });
        }
        268 => {
            return Some(if (0_i64 == (l.v389 as i64)) { 269 } else { 287 });
        }
        269 => {
            return Some(if (0_i64 == (l.v388 as i64)) { 270 } else { 286 });
        }
        270 => {
            return Some(if (0_i64 == (l.v385 as i64)) { 271 } else { 285 });
        }
        271 => {
            return Some(if (0_i64 == (l.v384 as i64)) { 272 } else { 284 });
        }
        272 => {
            return Some(if (0_i64 == l.v381) { 273 } else { 283 });
        }
        273 => {
            return Some(if (0_i64 != 0_i64) { 274 } else { 282 });
        }
        274 => {
            return Some(if (0_i64 == (l.v400 as i64)) { 275 } else { 281 });
        }
        275 => {
            return Some(if (0_i64 == (l.v399 as i64)) { 276 } else { 280 });
        }
        276 => {
            l.v51 = ((l.v401 as i64) as i128);
            return Some(if (0_i64 == (l.v398 as i64)) { 277 } else { 279 });
        }
        277 => {
            return Some(26);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part7(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        280 => {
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
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(292);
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
            l.v370 = l.v369;
            l.v377 = l.v376;
            l.v394 = 0_i64;
            l.v395 = (0_i64 as u64);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i128);
            l.v378 = 0_i64;
            l.v375 = l.v392;
            l.v358 = ((l.v396 as i64) as i128);
            l.v359 = ((l.v397 as i64) as i128);
            l.v360 = (0_i64 as i128);
            l.v361 = l.v382;
            l.v362 = l.v383;
            l.v363 = l.v380;
            l.v364 = l.v392;
            l.v365 = l.v377;
            l.v366 = l.v370;
            l.v367 = l.v372;
            l.v368 = l.v374;
            return Some(259);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v402 = l.v361;
            l.v233 = ((l.v359 as i64) as i128);
            return Some(298);
        }
        298 => {
            return Some(if (0_i64 == 0_i64) { 299 } else { 375 });
        }
        299 => {
            // v346 += 16;
            l.v347 = l.v368;
            l.v348 = l.v367;
            l.v349 = l.v366;
            l.v350 = l.v365;
            l.v351 = l.v364;
            l.v352 = l.v363;
            l.v353 = l.v362;
            l.v354 = l.v402;
            l.v403 = ((l.v233 as i64) as i128);
            l.v404 = ((l.v358 as i64) as i128);
            l.v355 = 0_i64;
            l.v356 = (0_i64 as i128);
            l.v357 = (0_i64 as i32);
            l.v358 = ((l.v404 as i64) as i128);
            l.v359 = ((l.v403 as i64) as i128);
            l.v360 = ((l.v356 as i64) as i128);
            l.v361 = l.v354;
            l.v362 = l.v353;
            l.v363 = l.v352;
            l.v364 = l.v351;
            l.v365 = l.v350;
            l.v366 = l.v349;
            l.v367 = l.v348;
            l.v368 = l.v347;
            return Some(if ((l.v357 as i64) != 0_i64) { 300 } else { 374 });
        }
        300 => {
            l.v390 = (0_i64 as i128);
            l.v391 = (0_i64 as i128);
            l.v392 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v351.wrapping_rem(_d) } });
            l.v378 = (l.v357 as i64);
            l.v382 = l.v354;
            l.v383 = l.v353;
            l.v380 = l.v352;
            l.v372 = l.v348;
            l.v374 = l.v347;
            l.v369 = l.v349;
            l.v376 = l.v350;
            l.v401 = ((l.v403 as i64) as i128);
            l.v393 = 0_i64;
            return Some(if (0_i64 == l.v351) { 301 } else { 335 });
        }
        301 => {
            return Some(if (0_i64 == l.v376) { 302 } else { 334 });
        }
        302 => {
            return Some(if (0_i64 == l.v369) { 303 } else { 333 });
        }
        303 => {
            return Some(if (0_i64 == l.v371) { 304 } else { 332 });
        }
        304 => {
            return Some(if (0_i64 == l.v379) { 305 } else { 331 });
        }
        305 => {
            return Some(if (0_i64 == l.v373) { 306 } else { 330 });
        }
        306 => {
            return Some(if (0_i64 == (l.v386 as i64)) { 307 } else { 329 });
        }
        307 => {
            return Some(if (0_i64 == (l.v387 as i64)) { 308 } else { 328 });
        }
        308 => {
            return Some(if (0_i64 == (l.v389 as i64)) { 309 } else { 327 });
        }
        309 => {
            return Some(if (0_i64 == (l.v388 as i64)) { 310 } else { 326 });
        }
        310 => {
            return Some(if (0_i64 == (l.v385 as i64)) { 311 } else { 325 });
        }
        311 => {
            return Some(if (0_i64 == (l.v384 as i64)) { 312 } else { 324 });
        }
        312 => {
            return Some(if (0_i64 == l.v381) { 313 } else { 323 });
        }
        313 => {
            return Some(if (0_i64 != 0_i64) { 314 } else { 322 });
        }
        314 => {
            return Some(if (0_i64 == (l.v400 as i64)) { 315 } else { 321 });
        }
        315 => {
            return Some(if (0_i64 == (l.v399 as i64)) { 316 } else { 320 });
        }
        316 => {
            l.v51 = ((l.v401 as i64) as i128);
            return Some(if (0_i64 == (l.v398 as i64)) { 317 } else { 319 });
        }
        317 => {
            return Some(26);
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

// split-helper 9/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part8(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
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
            return Some(329);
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
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v370 = l.v369;
            l.v377 = l.v376;
            l.v394 = 0_i64;
            l.v395 = (0_i64 as u64);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i128);
            l.v378 = 0_i64;
            l.v375 = l.v392;
            l.v358 = ((l.v396 as i64) as i128);
            l.v359 = ((l.v397 as i64) as i128);
            l.v360 = (0_i64 as i128);
            l.v361 = l.v382;
            l.v362 = l.v383;
            l.v363 = l.v380;
            l.v364 = l.v392;
            l.v365 = l.v377;
            l.v366 = l.v370;
            l.v367 = l.v372;
            l.v368 = l.v374;
            return Some(336);
        }
        336 => {
            return Some(if ((l.v395 as i64) != 0_i64) { 337 } else { 373 });
        }
        337 => {
            l.v369 = l.v370;
            l.v376 = l.v377;
            l.v401 = ((l.v397 as i64) as i128);
            l.v393 = 0_i64;
            return Some(if (0_i64 == l.v375) { 338 } else { 372 });
        }
        338 => {
            return Some(if (0_i64 == l.v376) { 339 } else { 371 });
        }
        339 => {
            return Some(if (0_i64 == l.v369) { 340 } else { 370 });
        }
        340 => {
            return Some(if (0_i64 == l.v371) { 341 } else { 369 });
        }
        341 => {
            return Some(if (0_i64 == l.v379) { 342 } else { 368 });
        }
        342 => {
            return Some(if (0_i64 == l.v373) { 343 } else { 367 });
        }
        343 => {
            return Some(if (0_i64 == (l.v386 as i64)) { 344 } else { 366 });
        }
        344 => {
            return Some(if (0_i64 == (l.v387 as i64)) { 345 } else { 365 });
        }
        345 => {
            return Some(if (0_i64 == (l.v389 as i64)) { 346 } else { 364 });
        }
        346 => {
            return Some(if (0_i64 == (l.v388 as i64)) { 347 } else { 363 });
        }
        347 => {
            return Some(if (0_i64 == (l.v385 as i64)) { 348 } else { 362 });
        }
        348 => {
            return Some(if (0_i64 == (l.v384 as i64)) { 349 } else { 361 });
        }
        349 => {
            return Some(if (0_i64 == l.v381) { 350 } else { 360 });
        }
        350 => {
            return Some(if (0_i64 != 0_i64) { 351 } else { 359 });
        }
        351 => {
            return Some(if (0_i64 == (l.v400 as i64)) { 352 } else { 358 });
        }
        352 => {
            return Some(if (0_i64 == (l.v399 as i64)) { 353 } else { 357 });
        }
        353 => {
            l.v51 = ((l.v401 as i64) as i128);
            return Some(if (0_i64 == (l.v398 as i64)) { 354 } else { 356 });
        }
        354 => {
            return Some(26);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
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

// split-helper 10/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part9(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(364);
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
            return Some(368);
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            l.v370 = l.v369;
            l.v377 = l.v376;
            l.v394 = 0_i64;
            l.v395 = (0_i64 as u64);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i128);
            l.v378 = 0_i64;
            l.v375 = l.v392;
            l.v358 = ((l.v396 as i64) as i128);
            l.v359 = ((l.v397 as i64) as i128);
            l.v360 = (0_i64 as i128);
            l.v361 = l.v382;
            l.v362 = l.v383;
            l.v363 = l.v380;
            l.v364 = l.v392;
            l.v365 = l.v377;
            l.v366 = l.v370;
            l.v367 = l.v372;
            l.v368 = l.v374;
            return Some(336);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v402 = l.v361;
            l.v233 = ((l.v359 as i64) as i128);
            return Some(298);
        }
        375 => {
            // field: Material::cp (Vec<vec4<f32> @ +192)
            l.v228 = (l.a1.wrapping_add(192_i64));
            return Some(if (0_i64 == 0_i64) { 376 } else { 382 });
        }
        376 => {
            // function_1accd0(v342, v339);
            l.v231 = 0_i64;
            l.v51 = ((l.v233 as i64) as i128);
            return Some(if (l.v402 != 2_i64) { 377 } else { 379 });
        }
        377 => {
            return Some(423);
        }
        378 => {
            return Some(381);
        }
        379 => {
            return Some(26);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(388);
        }
        382 => {
            l.v231 = l.v402;
            l.v51 = ((l.v233 as i64) as i128);
            return Some(if (l.v402 == 2_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(26);
        }
        384 => {
            return Some(387);
        }
        385 => {
            return Some(423);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v58 = (0_i64 as i8);
            l.v59 = (1_i64 as i8);
            return Some(148);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v173 = ((l.v172 as i64) as i128);
            l.v174 = 0_i64;
            l.v175 = 0_i64;
            l.v176 = 0_i64;
            l.v177 = 0_i64;
            l.v178 = 0_i64;
            // field: Material::grad1 ([f32; 4] @ +144)
            l.v37 = 0_i64;
            l.v38 = 0_i64;
            l.v179 = (0_i64 as i128);
            l.v180 = (l.v37.wrapping_sub(28_i64));
            l.v181 = (0_i64 as i128);
            l.v182 = (0_i64 as i128);
            l.v183 = 0_i64;
            l.v184 = 0_i64;
            l.v185 = (0_i64 as i128);
            l.v186 = (0_i64 as i32);
            l.v187 = ((l.v181 as i64) as i128);
            l.v188 = ((l.v182 as i64) as i128);
            l.v189 = ((l.v185 as i64) as i128);
            l.v190 = l.v183;
            return Some(if ((l.v186 as i64) != 0_i64) { 394 } else { 404 });
        }
        394 => {
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            l.v193 = 0_i64;
            l.v194 = 0_i64;
            l.v33 = ((l.v181 as i64) as i128);
            l.v35 = l.v193;
            return Some(if (l.v194 != 0_i64) { 395 } else { 397 });
        }
        395 => {
            return Some(20);
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v200 = (l.v186 as i64);
            l.v203 = ((l.v182 as i64) as i128);
            l.v195 = (l.v200.wrapping_add(4294967295_i64));
            l.v196 = (0_i64 as u64);
            l.v197 = (0_i64 as i128);
            l.v198 = (0_i64 as i128);
            l.v199 = (0_i64 as i128);
            return Some(398);
        }
        398 => {
            return Some(if ((l.v196 as i64) != 0_i64) { 399 } else { 403 });
        }
        399 => {
            l.v200 = 0_i64;
            l.v201 = 0_i64;
            l.v202 = 0_i64;
            l.v33 = ((l.v197 as i64) as i128);
            l.v35 = l.v201;
            return Some(if (l.v202 != 0_i64) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0xc36d70 | source=crates/kr-render/src/gpu.rs:1496 | blocks=400..438
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c36d70_part10(l: &mut LocalsC36D70, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(20);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.v203 = ((l.v198 as i64) as i128);
            l.v195 = (l.v200.wrapping_add(4294967295_i64));
            l.v196 = (0_i64 as u64);
            l.v197 = (0_i64 as i128);
            l.v198 = (0_i64 as i128);
            l.v199 = (0_i64 as i128);
            return Some(398);
        }
        403 => {
            l.v187 = ((l.v197 as i64) as i128);
            l.v188 = ((l.v198 as i64) as i128);
            l.v189 = ((l.v199 as i64) as i128);
            l.v190 = 0_i64;
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(if (0_i64 == 0_i64) { 406 } else { 418 });
        }
        406 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v204 = (l.v190.wrapping_add(16_i64));
            l.v183 = l.v204;
            l.v205 = ((l.v188 as i64) as i128);
            l.v206 = ((l.v187 as i64) as i128);
            l.v184 = 0_i64;
            l.v185 = (0_i64 as i128);
            l.v186 = (0_i64 as i32);
            l.v187 = ((l.v206 as i64) as i128);
            l.v188 = ((l.v205 as i64) as i128);
            l.v189 = ((l.v185 as i64) as i128);
            l.v190 = l.v183;
            return Some(if ((l.v186 as i64) != 0_i64) { 407 } else { 417 });
        }
        407 => {
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            l.v193 = 0_i64;
            l.v194 = 0_i64;
            l.v33 = ((l.v206 as i64) as i128);
            l.v35 = l.v193;
            return Some(if (l.v194 != 0_i64) { 408 } else { 410 });
        }
        408 => {
            return Some(20);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v200 = (l.v186 as i64);
            l.v203 = ((l.v205 as i64) as i128);
            l.v195 = (l.v200.wrapping_add(4294967295_i64));
            l.v196 = (0_i64 as u64);
            l.v197 = (0_i64 as i128);
            l.v198 = (0_i64 as i128);
            l.v199 = (0_i64 as i128);
            return Some(411);
        }
        411 => {
            return Some(if ((l.v196 as i64) != 0_i64) { 412 } else { 416 });
        }
        412 => {
            l.v200 = 0_i64;
            l.v201 = 0_i64;
            l.v202 = 0_i64;
            l.v33 = ((l.v197 as i64) as i128);
            l.v35 = l.v201;
            return Some(if (l.v202 != 0_i64) { 413 } else { 415 });
        }
        413 => {
            return Some(20);
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v203 = ((l.v198 as i64) as i128);
            l.v195 = (l.v200.wrapping_add(4294967295_i64));
            l.v196 = (0_i64 as u64);
            l.v197 = (0_i64 as i128);
            l.v198 = (0_i64 as i128);
            l.v199 = (0_i64 as i128);
            return Some(411);
        }
        416 => {
            l.v187 = ((l.v197 as i64) as i128);
            l.v188 = ((l.v198 as i64) as i128);
            l.v189 = ((l.v199 as i64) as i128);
            l.v190 = 0_i64;
            return Some(417);
        }
        417 => {
            return Some(405);
        }
        418 => {
            return Some(420);
        }
        419 => {
            return Some(420);
        }
        420 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            l.result = 0_i64;
            return Some(421);
        }
        421 => {
            l._ret = l.result;
            return None;
        }
        422 => {
            return Some(423);
        }
        423 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v207 = (0_i64 as i128);
            l.v55 = (0_i64 as i128);
            // function_b68380();
            l.v208 = 0_i64;
            l.v210 = 0_i64;
            l.v212 = 0_i64;
            l.v214 = (0_i64 as i32);
            l.v215 = ((l.v214 as i64) as i32);
            l.v216 = l.v212;
            return Some(if ((l.v214 as i64) == 0_i64) { 424 } else { 428 });
        }
        424 => {
            l.v3 = 16_i64;
            l.v217 = l.v212;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v217 = 0_i64;
            l.v218 = (0_i64 as i32);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v219 = (l.v3.wrapping_add(16_i64));
            l.v3 = l.v219;
            l.v215 = ((l.v218 as i64) as i32);
            l.v216 = l.v217;
            return Some(425);
        }
        425 => {
            return Some(if ((l.v218 as i64) == 0_i64) { 426 } else { 427 });
        }
        426 => {
            l.v217 = 0_i64;
            l.v218 = (0_i64 as i32);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v219 = (l.v3.wrapping_add(16_i64));
            l.v3 = l.v219;
            l.v215 = ((l.v218 as i64) as i32);
            l.v216 = l.v217;
            return Some(425);
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.v220 = 0_i64;
            l.v221 = (l.v220.wrapping_add(l.v208));
            // unsigned char v222 = *v221;
            l.v3 = 0_i64;
            l.v223 = l.v221;
            l.v224 = l.v220;
            return Some(if (0_i64 >= 0_i64) { 429 } else { 430 });
        }
        429 => {
            l.v225 = 0_i64;
            l.v226 = (l.v208.wrapping_add(l.v225));
            l.v3 = 0_i64;
            l.v223 = l.v226;
            l.v224 = l.v225;
            return Some(430);
        }
        430 => {
            // *v223 = v227;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v208 + 16 + (v224 - 16 & v210)) = v227;
            // *v228 = *v228 - v3 % 2;
            l.v229 = (0_i64 as i128);
            l.v230 = 0_i64;
            // __asm_movups_95(*(int128_t *)(v230 - 31), v229);
            // *(int128_t *)(v230 - 40) = (int128_t)__asm_movdqu_102(__asm_movdqa(v55));
            // *(char *)(v230 - 15) = (char)v231;
            // __asm_movq(*(int64_t *)(v230 - 8), v207);
            l.v232 = (l.a1.wrapping_add(200_i64));
            // *v232 = *v232 + 1;
            l.v51 = ((l.v233 as i64) as i128);
            return Some(26);
        }
        431 => {
            return Some(432);
        }
        432 => {
            // __asm_movups_95(v1, __asm_movups(v1));
            l.v57 = 0_i64;
            l.result = 0_i64;
            return Some(421);
        }
        433 => {
            return Some(434);
        }
        434 => {
            // *(char *)v24 = v31;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v20 + 16) = v31;
            // *v53 = *v53 - 1;
            l.v172 = ((l.v11 as i64) as i128);
            return Some(393);
        }
        435 => {
            return Some(436);
        }
        436 => {
            // *(char *)v43 = v49;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v39 + 16) = v49;
            l.v234 = (l.a1.wrapping_add(168_i64));
            // *v234 = *v234 - 1;
            return Some(420);
        }
        437 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc36d70 | size=5136B | source=crates/kr-render/src/gpu.rs:1496
// attributed_module=kr_render::gpu | attr_crate=kr-render | attr_source=crates/kr-render/src/gpu.rs:1496 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c36d70(a1: i64, a2: i64, a3: i64, a4: i8, a5: i16) -> i64 {
    let mut l = LocalsC36D70 {
        a1,
        a2,
        a3,
        a4,
        a5,
        result: 0_i64,
        result2: 0_i64,
        result3: 0_i64,
        v1: 0_i128,
        v10: 0_i128,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i64,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i128,
        v110: 0_i64,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u32,
        v117: 0_u32,
        v118: 0_i32,
        v119: 0_i64,
        v12: 0_i128,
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
        v13: 0_i128,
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
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i128,
        v148: 0_i32,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_u64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_u64,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i128,
        v186: 0_i32,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i128,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i128,
        v204: 0_i64,
        v205: 0_i128,
        v206: 0_i128,
        v207: 0_i128,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i128,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i32,
        v215: 0_i32,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i32,
        v219: 0_i64,
        v22: 0_i128,
        v220: 0_i64,
        v221: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i8,
        v228: 0_i64,
        v229: 0_i128,
        v23: 0_i32,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i128,
        v234: 0_i64,
        v235: 0_i128,
        v236: 0_u32,
        v237: 0_u32,
        v238: 0_i32,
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
        v25: 0_i32,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i16,
        v260: 0_i128,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i128,
        v266: 0_i32,
        v267: 0_i64,
        v268: 0_i128,
        v269: 0_i128,
        v27: 0_i16,
        v270: 0_i128,
        v271: 0_i64,
        v272: 0_u64,
        v273: 0_i64,
        v274: 0_i128,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_u64,
        v278: 0_i128,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i128,
        v281: 0_i128,
        v282: 0_i64,
        v283: 0_i128,
        v284: 0_i128,
        v285: 0_i128,
        v286: 0_i128,
        v287: 0_u32,
        v288: 0_u32,
        v289: 0_i32,
        v29: 0_i16,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i32,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i128,
        v31: 0_i8,
        v310: 0_i128,
        v311: 0_i128,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i128,
        v317: 0_i32,
        v318: 0_i64,
        v319: 0_i128,
        v32: 0_i64,
        v320: 0_i128,
        v321: 0_i128,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_u64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_u64,
        v329: 0_i128,
        v33: 0_i128,
        v330: 0_i128,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i64,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i128,
        v340: 0_i64,
        v341: 0_u64,
        v342: 0_i64,
        v343: 0_i128,
        v344: 0_i128,
        v345: 0_i128,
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
        v356: 0_i128,
        v357: 0_i32,
        v358: 0_i128,
        v359: 0_i128,
        v36: 0_i64,
        v360: 0_i128,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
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
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i8,
        v385: 0_i8,
        v386: 0_i8,
        v387: 0_i8,
        v388: 0_i32,
        v389: 0_i32,
        v39: 0_i64,
        v390: 0_i128,
        v391: 0_i128,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_u64,
        v396: 0_i128,
        v397: 0_i128,
        v398: 0_i8,
        v399: 0_i8,
        v4: 0_i8,
        v40: 0_i128,
        v400: 0_i8,
        v401: 0_i128,
        v402: 0_i64,
        v403: 0_i128,
        v404: 0_i128,
        v41: 0_i128,
        v42: 0_i32,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i16,
        v46: 0_i16,
        v47: 0_i16,
        v48: 0_i32,
        v49: 0_i8,
        v5: 0_i32,
        v50: 0_i64,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i8,
        v59: 0_i8,
        v6: 0_i32,
        v60: 0_i32,
        v61: 0_i8,
        v62: 0_i128,
        v63: 0_u32,
        v64: 0_u32,
        v65: 0_i32,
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
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i128,
        v94: 0_i32,
        v95: 0_i64,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c36d70_part0(&mut l, _pc),
            1 => sub_c36d70_part1(&mut l, _pc),
            2 => sub_c36d70_part2(&mut l, _pc),
            3 => sub_c36d70_part3(&mut l, _pc),
            4 => sub_c36d70_part4(&mut l, _pc),
            5 => sub_c36d70_part5(&mut l, _pc),
            6 => sub_c36d70_part6(&mut l, _pc),
            7 => sub_c36d70_part7(&mut l, _pc),
            8 => sub_c36d70_part8(&mut l, _pc),
            9 => sub_c36d70_part9(&mut l, _pc),
            10 => sub_c36d70_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=307 | chunks=8
#[allow(dead_code)]
struct LocalsC45DF0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i8,
    a5: i16,
    mem: Vec<u8>,
    result: i64,
    result2: i64,
    v1: i64,
    v10: i64,
    v100: i128,
    v101: i128,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: u64,
    v109: i128,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i128,
    v117: i128,
    v118: i64,
    v119: i128,
    v12: i128,
    v120: i64,
    v121: i128,
    v122: i128,
    v123: i32,
    v124: i128,
    v125: i128,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i128,
    v130: i64,
    v131: i64,
    v132: u64,
    v133: i128,
    v134: i128,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i128,
    v14: i32,
    v140: i32,
    v141: i128,
    v142: i64,
    v143: i64,
    v144: i128,
    v145: i128,
    v146: i128,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i128,
    v152: i64,
    v153: i128,
    v154: i64,
    v155: i128,
    v156: i64,
    v158: i128,
    v159: i64,
    v16: i32,
    v160: i128,
    v161: i64,
    v162: i128,
    v163: i64,
    v164: i32,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i16,
    v170: i128,
    v171: i64,
    v172: i128,
    v173: i64,
    v174: i128,
    v175: i64,
    v176: i128,
    v177: i128,
    v178: i32,
    v179: i128,
    v18: i16,
    v180: i128,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: u64,
    v187: i128,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i128,
    v195: i128,
    v196: i64,
    v197: i128,
    v199: i64,
    v2: i64,
    v20: i16,
    v200: i128,
    v201: i32,
    v202: u32,
    v203: u32,
    v204: i32,
    v205: i64,
    v206: i8,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i32,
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
    v22: i8,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i128,
    v224: i128,
    v225: i128,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i128,
    v231: i32,
    v232: i128,
    v233: i128,
    v234: i128,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i128,
    v240: u64,
    v241: i128,
    v242: i128,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i128,
    v247: i32,
    v248: i64,
    v249: i128,
    v25: i128,
    v250: i128,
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
    v260: i8,
    v261: i8,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i128,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i128,
    v275: i64,
    v276: i64,
    v277: i128,
    v278: i64,
    v279: i128,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: u64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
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
    v306: i128,
    v307: i64,
    v308: i64,
    v31: i128,
    v32: i128,
    v33: i32,
    v34: i64,
    v35: i32,
    v36: i16,
    v37: i16,
    v38: i16,
    v39: i32,
    v4: i32,
    v40: i8,
    v41: i64,
    v42: i128,
    v43: i128,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i128,
    v5: i128,
    v50: i128,
    v51: i32,
    v52: i64,
    v53: i32,
    v54: i16,
    v55: i16,
    v56: i32,
    v57: i8,
    v58: i64,
    v59: i64,
    v6: i128,
    v60: i64,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i128,
    v71: i128,
    v72: i32,
    v73: i64,
    v74: i32,
    v75: i16,
    v76: i16,
    v77: i32,
    v78: i8,
    v79: i64,
    v8: i64,
    v80: i128,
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
    v91: i128,
    v92: i64,
    v93: i128,
    v94: i64,
    v95: i128,
    v96: i64,
    v97: i128,
    v98: i128,
    v99: i32,
    _ret: i64,
}

// split-helper 1/8 | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c45df0_part0(l: &mut LocalsC45DF0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            return Some(if (l.a1 != 1_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(110);
        }
        2 => {
            return Some(17);
        }
        3 => {
            l.v2 = (l.a1.wrapping_add(8_i64));
            l.v3 = l.v2;
            l.v4 = (0_i64 as i32);
            // *v3 = v4 == 0 ? 1 : v4;
            return Some(if ((l.v4 as i64) != 0_i64) { 4 } else { 10 });
        }
        4 => {
            // function_220730(v2);
            l.v1 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(147);
        }
        6 => {
            return Some(9);
        }
        7 => {
            l.v1 = 0_i64;
            return Some(147);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(16);
        }
        10 => {
            l.v1 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 11 } else { 13 });
        }
        11 => {
            l.v1 = 0_i64;
            return Some(147);
        }
        12 => {
            return Some(15);
        }
        13 => {
            return Some(147);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v6 = ((l.v5 as i64) as i128);
            l.v8 = 0_i64;
            l.v11 = 0_i64;
            l.v12 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v14 = (0_i64 as i32);
            l.v15 = (l.v8.wrapping_add(l.v9));
            l.v16 = (0_i64 as i32);
            l.v17 = ((l.v14 as i64) as i16);
            l.v18 = (0_i64 as i16);
            l.v20 = (0_i64 as i16);
            l.v21 = (0_i64 as i32);
            l.v22 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 19 } else { 21 });
        }
        19 => {
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v23 = (l.a1.wrapping_add(128_i64));
            // *v23 = *v23 + 1;
            l.v22 = (-1_i64 as i8);
            return Some(281);
        }
        20 => {
            return Some(23);
        }
        21 => {
            return Some(281);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v25 = ((l.v24 as i64) as i128);
            l.v27 = 0_i64;
            l.v30 = 0_i64;
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v33 = (0_i64 as i32);
            l.v34 = (l.v27.wrapping_add(l.v28));
            l.v35 = (0_i64 as i32);
            l.v36 = ((l.v33 as i64) as i16);
            l.v38 = (0_i64 as i16);
            l.v39 = (0_i64 as i32);
            l.v40 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 25 } else { 27 });
        }
        25 => {
            // *v41 = *v41 + 1;
            l.v40 = (-1_i64 as i8);
            return Some(283);
        }
        26 => {
            return Some(29);
        }
        27 => {
            return Some(283);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v43 = ((l.v42 as i64) as i128);
            l.v45 = 0_i64;
            l.v48 = 0_i64;
            l.v49 = (0_i64 as i128);
            l.v50 = (0_i64 as i128);
            l.v51 = (0_i64 as i32);
            l.v52 = (l.v45.wrapping_add(l.v46));
            l.v53 = (0_i64 as i32);
            l.v54 = ((l.v51 as i64) as i16);
            l.v55 = (0_i64 as i16);
            l.v56 = (0_i64 as i32);
            l.v57 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 31 } else { 33 });
        }
        31 => {
            // *v58 = *v58 + 1;
            l.v57 = (-1_i64 as i8);
            return Some(285);
        }
        32 => {
            return Some(35);
        }
        33 => {
            return Some(285);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v60 = l.v59;
            l.v62 = ((l.v61 as i64) as i128);
            l.v64 = ((l.v63 as i64) as i128);
            l.v66 = 0_i64;
            l.v69 = 0_i64;
            l.v70 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.v72 = (0_i64 as i32);
            l.v73 = (l.v66.wrapping_add(l.v67));
            l.v74 = (0_i64 as i32);
            l.v75 = ((l.v72 as i64) as i16);
            l.v76 = (0_i64 as i16);
            l.v77 = (0_i64 as i32);
            l.v78 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 37 } else { 39 });
        }
        37 => {
            // *v79 = *v79 + 1;
            l.v78 = (-1_i64 as i8);
            return Some(287);
        }
        38 => {
            return Some(41);
        }
        39 => {
            return Some(287);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c45df0_part1(l: &mut LocalsC45DF0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v82 = 0_i64;
            l.v84 = 0_i64;
            l.v86 = 0_i64;
            l.v88 = 0_i64;
            l.v90 = 0_i64;
            // field: Material::grad1 ([f32; 4] @ +144)
            l.v46 = 0_i64;
            l.v47 = 0_i64;
            l.v91 = (0_i64 as i128);
            l.v92 = (l.v46.wrapping_sub(28_i64));
            l.v93 = (0_i64 as i128);
            l.v94 = 0_i64;
            l.v95 = ((l.v93 as i64) as i128);
            l.v96 = 0_i64;
            l.v97 = (0_i64 as i128);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i32);
            l.v100 = ((l.v95 as i64) as i128);
            l.v101 = ((l.v97 as i64) as i128);
            return Some(if ((l.v99 as i64) != 0_i64) { 43 } else { 53 });
        }
        43 => {
            l.v103 = 0_i64;
            l.v104 = 0_i64;
            l.v105 = 0_i64;
            l.v106 = 0_i64;
            l.v42 = ((l.v95 as i64) as i128);
            l.v44 = l.v105;
            return Some(if (l.v106 != 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(30);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v110 = (l.v99 as i64);
            l.v107 = (l.v110.wrapping_add(4294967295_i64));
            l.v108 = (0_i64 as u64);
            l.v109 = (0_i64 as i128);
            l.v100 = ((l.v109 as i64) as i128);
            l.v101 = (0_i64 as i128);
            return Some(47);
        }
        47 => {
            return Some(if ((l.v108 as i64) != 0_i64) { 48 } else { 52 });
        }
        48 => {
            l.v110 = 0_i64;
            l.v111 = 0_i64;
            l.v112 = 0_i64;
            l.v42 = ((l.v109 as i64) as i128);
            l.v44 = l.v111;
            return Some(if (l.v112 != 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(30);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v107 = (l.v110.wrapping_add(4294967295_i64));
            l.v108 = (0_i64 as u64);
            l.v109 = (0_i64 as i128);
            l.v100 = ((l.v109 as i64) as i128);
            l.v101 = (0_i64 as i128);
            return Some(47);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if (0_i64 == 0_i64) { 55 } else { 67 });
        }
        55 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v113 = (l.v94.wrapping_add(16_i64));
            l.v94 = l.v113;
            l.v95 = ((l.v100 as i64) as i128);
            l.v96 = 0_i64;
            l.v97 = (0_i64 as i128);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i32);
            l.v100 = ((l.v95 as i64) as i128);
            l.v101 = ((l.v97 as i64) as i128);
            return Some(if ((l.v99 as i64) != 0_i64) { 56 } else { 66 });
        }
        56 => {
            l.v103 = 0_i64;
            l.v104 = 0_i64;
            l.v105 = 0_i64;
            l.v106 = 0_i64;
            l.v42 = ((l.v95 as i64) as i128);
            l.v44 = l.v105;
            return Some(if (l.v106 != 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(30);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v110 = (l.v99 as i64);
            l.v107 = (l.v110.wrapping_add(4294967295_i64));
            l.v108 = (0_i64 as u64);
            l.v109 = (0_i64 as i128);
            l.v100 = ((l.v109 as i64) as i128);
            l.v101 = (0_i64 as i128);
            return Some(60);
        }
        60 => {
            return Some(if ((l.v108 as i64) != 0_i64) { 61 } else { 65 });
        }
        61 => {
            l.v110 = 0_i64;
            l.v111 = 0_i64;
            l.v112 = 0_i64;
            l.v42 = ((l.v109 as i64) as i128);
            l.v44 = l.v111;
            return Some(if (l.v112 != 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(30);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v107 = (l.v110.wrapping_add(4294967295_i64));
            l.v108 = (0_i64 as u64);
            l.v109 = (0_i64 as i128);
            l.v100 = ((l.v109 as i64) as i128);
            l.v101 = (0_i64 as i128);
            return Some(60);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(54);
        }
        67 => {
            return Some(69);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v114 = 0_i64;
            // field: CFrag::base ([f32; 3] @ +208)
            l.v115 = 0_i64;
            // field: Material::flags ([u32; 4] @ +176)
            l.v67 = 0_i64;
            l.v68 = 0_i64;
            l.v116 = (0_i64 as i128);
            l.v117 = (0_i64 as i128);
            l.v118 = 0_i64;
            l.v119 = ((l.v117 as i64) as i128);
            l.v120 = 0_i64;
            l.v121 = (0_i64 as i128);
            l.v122 = (0_i64 as i128);
            l.v123 = (0_i64 as i32);
            l.v124 = ((l.v119 as i64) as i128);
            l.v125 = ((l.v121 as i64) as i128);
            return Some(if ((l.v123 as i64) != 0_i64) { 70 } else { 80 });
        }
        70 => {
            l.v126 = 0_i64;
            l.v127 = 0_i64;
            l.v128 = 0_i64;
            l.v129 = 0_i64;
            l.v130 = 0_i64;
            l.v63 = ((l.v119 as i64) as i128);
            l.v61 = ((l.v121 as i64) as i128);
            l.v65 = l.v128;
            l.v59 = l.v129;
            return Some(if (l.v130 != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(36);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v135 = (l.v123 as i64);
            l.v131 = (l.v135.wrapping_add(4294967295_i64));
            l.v132 = (0_i64 as u64);
            l.v133 = (0_i64 as i128);
            l.v134 = (0_i64 as i128);
            l.v124 = ((l.v133 as i64) as i128);
            l.v125 = ((l.v134 as i64) as i128);
            return Some(74);
        }
        74 => {
            return Some(if ((l.v132 as i64) != 0_i64) { 75 } else { 79 });
        }
        75 => {
            l.v135 = 0_i64;
            l.v136 = 0_i64;
            l.v137 = 0_i64;
            l.v138 = 0_i64;
            l.v63 = ((l.v133 as i64) as i128);
            l.v61 = ((l.v134 as i64) as i128);
            l.v65 = l.v136;
            l.v59 = l.v137;
            return Some(if (l.v138 != 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(36);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v131 = (l.v135.wrapping_add(4294967295_i64));
            l.v132 = (0_i64 as u64);
            l.v133 = (0_i64 as i128);
            l.v134 = (0_i64 as i128);
            l.v124 = ((l.v133 as i64) as i128);
            l.v125 = ((l.v134 as i64) as i128);
            return Some(74);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c45df0_part2(l: &mut LocalsC45DF0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v139 = (0_i64 as i128);
            l.v140 = (0_i64 as i32);
            l.v141 = ((l.v139 as i64) as i128);
            return Some(81);
        }
        81 => {
            return Some(if ((l.v140 as i64) == 0_i64) { 82 } else { 94 });
        }
        82 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v142 = (l.v118.wrapping_add(16_i64));
            l.v118 = l.v142;
            l.v119 = ((l.v124 as i64) as i128);
            l.v120 = 0_i64;
            l.v121 = (0_i64 as i128);
            l.v122 = (0_i64 as i128);
            l.v123 = (0_i64 as i32);
            l.v124 = ((l.v119 as i64) as i128);
            l.v125 = ((l.v121 as i64) as i128);
            return Some(if ((l.v123 as i64) != 0_i64) { 83 } else { 93 });
        }
        83 => {
            l.v126 = 0_i64;
            l.v127 = 0_i64;
            l.v128 = 0_i64;
            l.v129 = 0_i64;
            l.v130 = 0_i64;
            l.v63 = ((l.v119 as i64) as i128);
            l.v61 = ((l.v121 as i64) as i128);
            l.v65 = l.v128;
            l.v59 = l.v129;
            return Some(if (l.v130 != 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(36);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v135 = (l.v123 as i64);
            l.v131 = (l.v135.wrapping_add(4294967295_i64));
            l.v132 = (0_i64 as u64);
            l.v133 = (0_i64 as i128);
            l.v134 = (0_i64 as i128);
            l.v124 = ((l.v133 as i64) as i128);
            l.v125 = ((l.v134 as i64) as i128);
            return Some(87);
        }
        87 => {
            return Some(if ((l.v132 as i64) != 0_i64) { 88 } else { 92 });
        }
        88 => {
            l.v135 = 0_i64;
            l.v136 = 0_i64;
            l.v137 = 0_i64;
            l.v138 = 0_i64;
            l.v63 = ((l.v133 as i64) as i128);
            l.v61 = ((l.v134 as i64) as i128);
            l.v65 = l.v136;
            l.v59 = l.v137;
            return Some(if (l.v138 != 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(36);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v131 = (l.v135.wrapping_add(4294967295_i64));
            l.v132 = (0_i64 as u64);
            l.v133 = (0_i64 as i128);
            l.v134 = (0_i64 as i128);
            l.v124 = ((l.v133 as i64) as i128);
            l.v125 = ((l.v134 as i64) as i128);
            return Some(87);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v139 = (0_i64 as i128);
            l.v140 = (0_i64 as i32);
            l.v141 = ((l.v139 as i64) as i128);
            return Some(81);
        }
        94 => {
            return Some(96);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if (0_i64 == 0_i64) { 97 } else { 100 });
        }
        97 => {
            return Some(if (0_i64 != 0_i64) { 98 } else { 99 });
        }
        98 => {
            l.v144 = (l.v102 as i128);
            l.v145 = (0_i64 as i128);
            return Some(99);
        }
        99 => {
            // __asm_movups_95(v146, __asm_movups(v146));
            l.v145 = (0_i64 as i128);
            // function_c38180(a1 + (int64_t)&g314, &v145);
            return Some(105);
        }
        100 => {
            // __asm_movups_95(v146, __asm_movups(v146));
            l.v145 = (0_i64 as i128);
            l.v147 = 0_i64;
            return Some(if (l.v147 != 0_i64) { 101 } else { 104 });
        }
        101 => {
            l.v148 = l.v147;
            l.v149 = 0_i64;
            // *v148 = v149;
            return Some(if (l.v149 == 0_i64) { 102 } else { 103 });
        }
        102 => {
            // function_119d430(v147);
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            // *v150 = *v150 + 1;
            l.v151 = ((l.v141 as i64) as i128);
            l.v143 = l.v152;
            l.v153 = ((l.v141 as i64) as i128);
            return Some(if (l.v152 == l.v154) { 106 } else { 108 });
        }
        106 => {
            return Some(271);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(221);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v192 = (l.a1.wrapping_add(104_i64));
            l.v193 = 0_i64;
            return Some(if (l.v193 == 0_i64) { 111 } else { 113 });
        }
        111 => {
            l.result = l.result2;
            l._ret = l.result;
            return None;
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v195 = ((l.v194 as i64) as i128);
            // field: Material::extra ([f32; 4] @ +96)
            l.v196 = 0_i64;
            l.v197 = (0_i64 as i128);
            // __asm_movups_95(v146, __asm_movups(*(int128_t *)(v196 + 9)));
            l.v145 = (0_i64 as i128);
            // unsigned char v198 = *(char *)(v196 + 25);
            // memmove((int64_t *)v196, (int64_t *)(v196 + 28), 28 * (int32_t)v193 - 28);
            l.v199 = (l.v193.wrapping_sub(1_i64));
            // *v192 = v199;
            return Some(if (0_i64 == 2_i64) { 114 } else { 116 });
        }
        114 => {
            panic!("slice index out of bounds");
        }
        115 => {
            return Some(116);
        }
        116 => {
            // __asm_movups_95(v146, __asm_movups(v146));
            l.v200 = (0_i64 as i128);
            // function_c3a5b0(a1, &v200);
            l.v202 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v201 as i64).wrapping_rem(_d) } }) as u32);
            l.v203 = (((l.v202 as i64).wrapping_sub(3_i64)) as u32);
            return Some(if ((l.v203 as i64) < 10_i64) { 117 } else { 119 });
        }
        117 => {
            l.v204 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v205 = ((l.v202 as i64) ^ 9102791416354202809_i64);
            l.v207 = 0_i64;
            l.v208 = 0_i64;
            l.v209 = 0_i64;
            l.v210 = 0_i64;
            l.v211 = 0_i64;
            l.v212 = 0_i64;
            l.v213 = 0_i64;
            l.v214 = 0_i64;
            l.v215 = 0_i64;
            l.v216 = 0_i64;
            l.v217 = 0_i64;
            l.v218 = 0_i64;
            l.v219 = 0_i64;
            l.v220 = 0_i64;
            l.v221 = 0_i64;
            l.v222 = 0_i64;
            // field: Material::wave ([f32; 4] @ +112)
            l.v9 = 0_i64;
            l.v10 = 0_i64;
            l.v223 = (0_i64 as i128);
            l.v224 = (0_i64 as i128);
            l.v225 = (0_i64 as i128);
            l.v226 = (l.v9.wrapping_sub(28_i64));
            l.v227 = 0_i64;
            l.v228 = 0_i64;
            l.v229 = 0_i64;
            l.v230 = (0_i64 as i128);
            l.v231 = (0_i64 as i32);
            l.v232 = ((l.v224 as i64) as i128);
            l.v233 = ((l.v225 as i64) as i128);
            l.v234 = ((l.v230 as i64) as i128);
            return Some(if ((l.v231 as i64) != 0_i64) { 120 } else { 130 });
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c45df0_part3(l: &mut LocalsC45DF0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v235 = 0_i64;
            l.v236 = 0_i64;
            l.v237 = 0_i64;
            l.v238 = 0_i64;
            l.v5 = ((l.v224 as i64) as i128);
            l.v7 = l.v237;
            return Some(if (l.v238 != 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(18);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v243 = (l.v231 as i64);
            l.v246 = ((l.v225 as i64) as i128);
            l.v239 = (l.v243.wrapping_add(4294967295_i64));
            l.v240 = (0_i64 as u64);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v232 = ((l.v241 as i64) as i128);
            l.v233 = ((l.v242 as i64) as i128);
            l.v234 = (0_i64 as i128);
            return Some(124);
        }
        124 => {
            return Some(if ((l.v240 as i64) != 0_i64) { 125 } else { 129 });
        }
        125 => {
            l.v243 = 0_i64;
            l.v244 = 0_i64;
            l.v245 = 0_i64;
            l.v5 = ((l.v241 as i64) as i128);
            l.v7 = l.v244;
            return Some(if (l.v245 != 0_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(18);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v246 = ((l.v242 as i64) as i128);
            l.v239 = (l.v243.wrapping_add(4294967295_i64));
            l.v240 = (0_i64 as u64);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v232 = ((l.v241 as i64) as i128);
            l.v233 = ((l.v242 as i64) as i128);
            l.v234 = (0_i64 as i128);
            return Some(124);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v247 = (0_i64 as i32);
            return Some(131);
        }
        131 => {
            return Some(if ((l.v247 as i64) == 0_i64) { 132 } else { 144 });
        }
        132 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v248 = (l.v228.wrapping_add(16_i64));
            l.v228 = l.v248;
            l.v249 = ((l.v233 as i64) as i128);
            l.v250 = ((l.v232 as i64) as i128);
            l.v229 = 0_i64;
            l.v230 = (0_i64 as i128);
            l.v231 = (0_i64 as i32);
            l.v232 = ((l.v250 as i64) as i128);
            l.v233 = ((l.v249 as i64) as i128);
            l.v234 = ((l.v230 as i64) as i128);
            return Some(if ((l.v231 as i64) != 0_i64) { 133 } else { 143 });
        }
        133 => {
            l.v235 = 0_i64;
            l.v236 = 0_i64;
            l.v237 = 0_i64;
            l.v238 = 0_i64;
            l.v5 = ((l.v250 as i64) as i128);
            l.v7 = l.v237;
            return Some(if (l.v238 != 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(18);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v243 = (l.v231 as i64);
            l.v246 = ((l.v249 as i64) as i128);
            l.v239 = (l.v243.wrapping_add(4294967295_i64));
            l.v240 = (0_i64 as u64);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v232 = ((l.v241 as i64) as i128);
            l.v233 = ((l.v242 as i64) as i128);
            l.v234 = (0_i64 as i128);
            return Some(137);
        }
        137 => {
            return Some(if ((l.v240 as i64) != 0_i64) { 138 } else { 142 });
        }
        138 => {
            l.v243 = 0_i64;
            l.v244 = 0_i64;
            l.v245 = 0_i64;
            l.v5 = ((l.v241 as i64) as i128);
            l.v7 = l.v244;
            return Some(if (l.v245 != 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(18);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v246 = ((l.v242 as i64) as i128);
            l.v239 = (l.v243.wrapping_add(4294967295_i64));
            l.v240 = (0_i64 as u64);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v232 = ((l.v241 as i64) as i128);
            l.v233 = ((l.v242 as i64) as i128);
            l.v234 = (0_i64 as i128);
            return Some(137);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v247 = (0_i64 as i32);
            return Some(131);
        }
        144 => {
            l.result2 = (l.v247 as i64);
            return Some(145);
        }
        145 => {
            l._ret = l.result2;
            return None;
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v251 = (l.a1.wrapping_add(12_i64));
            return Some(if (0_i64 == 0_i64) { 148 } else { 172 });
        }
        148 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v264 = (l.a1.wrapping_add(16_i64));
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v265 = (l.a1.wrapping_add(24_i64));
            // function_c47330((int64_t *)&v144, *v264, *v265, a1);
            return Some(if ((l.v206 as i64) != 2_i64) { 149 } else { 165 });
        }
        149 => {
            l.mem = vec![0u8; (160_i64 as usize).min(65536)];
            return Some(if l.mem.is_empty() { 150 } else { 152 });
        }
        150 => {
            panic!("allocation failed");
            panic!("slice index out of bounds");
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v266 = (l.mem.len() as i64);
            l.v267 = (0_i64 as i128);
            // field: Material::emissive ([f32; 4] @ +16) | *(int128_t *)(v266 + 16) = (int128_t)__asm_movdqu_102(__asm_movdqu(0));
            // *(int128_t *)mem = (int128_t)__asm_movdqu_102(v267);
            l.v80 = (4_i64 as i128);
            // function_c47330((int64_t *)&v145, *v264, *v265, v268);
            l.v269 = (l.v80 as i64);
            return Some(if ((l.v206 as i64) != 2_i64) { 153 } else { 159 });
        }
        153 => {
            l.v270 = l.v269;
            l.v271 = 0_i64;
            l.v272 = 1_i64;
            return Some(154);
        }
        154 => {
            return Some(if true { 155 } else { 158 });
        }
        155 => {
            l.v273 = l.v272;
            return Some(if (l.v273 == l.v270) { 156 } else { 157 });
        }
        156 => {
            // function_1b97a0((int64_t *)&v80, v273, 1, 8, 40, v268);
            return Some(157);
        }
        157 => {
            l.v274 = (0_i64 as i128);
            // *(int128_t *)(v271 + v266 + 56) = (int128_t)__asm_movdqu_102(__asm_movdqu(0));
            l.v275 = 0_i64;
            // v271 += 40;
            // *(int128_t *)(v271 + v266) = (int128_t)v275;
            // function_c47330((int64_t *)&v145, *v264, *v265, v266);
            l.v270 = (l.v80 as i64);
            l.v272 = (l.v273.wrapping_add(1_i64));
            return Some(154);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v260 = (1_i64 as i8);
            l.v262 = l.v266;
            l.v258 = l.v266;
            l.v256 = l.v269;
            l.v252 = 1_i64;
            l.v261 = (1_i64 as i8);
            l.v263 = l.v266;
            l.v259 = l.v266;
            l.v257 = l.v269;
            l.v253 = 1_i64;
            return Some(if (l.v1 != 0_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c45df0_part4(l: &mut LocalsC45DF0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(189);
        }
        161 => {
            return Some(164);
        }
        162 => {
            return Some(203);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(171);
        }
        165 => {
            l.v258 = 8_i64;
            l.v256 = 0_i64;
            l.v252 = 0_i64;
            l.v259 = 8_i64;
            l.v257 = 0_i64;
            l.v253 = 0_i64;
            return Some(if (l.v1 == 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(203);
        }
        167 => {
            return Some(170);
        }
        168 => {
            return Some(189);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(178);
        }
        172 => {
            l.v254 = l.v2;
            l.v255 = l.v2;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v1.wrapping_rem(_d) } }) != 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(179);
        }
        174 => {
            return Some(177);
        }
        175 => {
            return Some(183);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v276 = l.v255;
            // *v276 = 0;
            return Some(if (0_i64 == 2_i64) { 180 } else { 181 });
        }
        180 => {
            // syscall(SYS_getegid32);
            return Some(181);
        }
        181 => {
            return Some(209);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v255 = l.v254;
            return Some(if (0_i64 != 0_i64) { 184 } else { 187 });
        }
        184 => {
            l.v255 = l.v308;
            return Some(if (0_i64 == 0_i64) { 185 } else { 186 });
        }
        185 => {
            // *(char *)(v308 + 4) = 1;
            l.v255 = l.v308;
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(179);
        }
        188 => {
            return Some(189);
        }
        189 => {
            // *v3 = 0;
            return Some(if (0_i64 == 2_i64) { 190 } else { 196 });
        }
        190 => {
            // syscall(SYS_getegid32);
            return Some(if (l.v257 != -1_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(217);
        }
        192 => {
            return Some(195);
        }
        193 => {
            return Some(275);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(202);
        }
        196 => {
            return Some(if (l.v257 == -1_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(275);
        }
        198 => {
            return Some(201);
        }
        199 => {
            return Some(217);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c45df0_part5(l: &mut LocalsC45DF0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v261 = ((l.v260 as i64) as i8);
            l.v263 = l.v262;
            l.v259 = l.v258;
            l.v257 = l.v256;
            l.v253 = l.v252;
            return Some(if (0_i64 != 0_i64) { 204 } else { 207 });
        }
        204 => {
            l.v261 = ((l.v260 as i64) as i8);
            l.v263 = l.v262;
            l.v259 = l.v258;
            l.v257 = l.v256;
            l.v253 = l.v252;
            return Some(if (0_i64 == 0_i64) { 205 } else { 206 });
        }
        205 => {
            // *v251 = 1;
            l.v261 = ((l.v260 as i64) as i8);
            l.v263 = l.v262;
            l.v259 = l.v258;
            l.v257 = l.v256;
            l.v253 = l.v252;
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(189);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v194 = ((l.v277 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 210 } else { 215 });
        }
        210 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v278 = (l.a1.wrapping_add(32_i64));
            l.v279 = (0_i64 as i128);
            // *(int64_t *)v278 = 0;
            l.v194 = ((l.v277 as i64) as i128);
            return Some(if (0_i64 == 1_i64) { 211 } else { 214 });
        }
        211 => {
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v280 = (l.a1.wrapping_add(48_i64));
            return Some(if (0_i64 >= 3_i64) { 212 } else { 213 });
        }
        212 => {
            l.v281 = 0_i64;
            // function_b68380();
            l.v80 = (0_i64 as i128);
            l.v144 = (l.v280 as i128);
            l.v145 = (0_i64 as i128);
            return Some(213);
        }
        213 => {
            // *(int32_t *)v280 = 0;
            l.v194 = ((l.v277 as i64) as i128);
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(110);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v154 = 0_i64;
            l.v159 = l.v259;
            return Some(if (l.v253 != 0_i64) { 218 } else { 257 });
        }
        218 => {
            l.v162 = (0_i64 as i128);
            l.v285 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v263.wrapping_rem(_d) } }) as u64);
            l.v286 = ((l.v285 as i64) ^ 9102791416354202809_i64);
            l.v163 = ((l.v285 as i64).wrapping_add(4294967293_i64));
            l.v287 = 0_i64;
            l.v288 = 0_i64;
            l.v289 = 0_i64;
            l.v290 = 0_i64;
            l.v291 = 0_i64;
            l.v292 = 0_i64;
            l.v293 = 0_i64;
            l.v294 = 0_i64;
            l.v295 = 0_i64;
            l.v296 = 0_i64;
            l.v297 = 0_i64;
            l.v83 = (l.v201 as i64);
            l.v81 = 0_i64;
            l.v85 = (l.v206 as i64);
            l.v87 = (l.v206 as i64);
            l.v102 = 0_i64;
            l.v37 = (0_i64 as i16);
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v41 = (l.a1.wrapping_add(128_i64));
            l.v282 = (l.a1.wrapping_add(136_i64));
            // field: Material::grad2 ([f32; 4] @ +160)
            l.v58 = (l.a1.wrapping_add(160_i64));
            l.v283 = (l.a1.wrapping_add(168_i64));
            // field: Material::cp (Vec<vec4<f32> @ +192)
            l.v79 = (l.a1.wrapping_add(192_i64));
            l.v284 = (l.a1.wrapping_add(200_i64));
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v150 = (l.a1.wrapping_add(48_i64));
            l.v143 = l.v259;
            return Some(219);
        }
        219 => {
            return Some(if true { 220 } else { 256 });
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v152 = (l.v143.wrapping_add(40_i64));
            l.v155 = (0_i64 as i128);
            // __asm_movups_95(v146, __asm_movups(*(int128_t *)(v143 + 9)));
            l.v156 = 0_i64;
            // unsigned char v157 = *(char *)(v143 + 25);
            l.v158 = ((l.v151 as i64) as i128);
            l.v159 = l.v152;
            return Some(if (0_i64 == 2_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(256);
        }
        223 => {
            return Some(224);
        }
        224 => {
            // __asm_movups_95(v146, __asm_movups(v146));
            l.v160 = (0_i64 as i128);
            l.v80 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 225 } else { 226 });
        }
        225 => {
            // function_b68290();
            l.v161 = 0_i64;
            l.v144 = ((l.v162 as i64) as i128);
            l.v145 = (0_i64 as i128);
            return Some(226);
        }
        226 => {
            return Some(if (l.v163 < 10_i64) { 227 } else { 229 });
        }
        227 => {
            l.v164 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v165 = 0_i64;
            l.v166 = 0_i64;
            l.v167 = 0_i64;
            l.v168 = 0_i64;
            l.v89 = 0_i64;
            l.v169 = 0_i64;
            // field: Material::wave ([f32; 4] @ +112)
            l.v28 = 0_i64;
            l.v29 = 0_i64;
            l.v170 = (0_i64 as i128);
            l.v171 = (l.v28.wrapping_sub(28_i64));
            l.v172 = (0_i64 as i128);
            l.v173 = 0_i64;
            l.v174 = ((l.v172 as i64) as i128);
            l.v175 = 0_i64;
            l.v176 = (0_i64 as i128);
            l.v177 = (0_i64 as i128);
            l.v178 = (0_i64 as i32);
            l.v179 = ((l.v174 as i64) as i128);
            l.v180 = ((l.v176 as i64) as i128);
            return Some(if ((l.v178 as i64) != 0_i64) { 230 } else { 240 });
        }
        230 => {
            l.v181 = 0_i64;
            l.v182 = 0_i64;
            l.v183 = 0_i64;
            l.v184 = 0_i64;
            l.v24 = ((l.v174 as i64) as i128);
            l.v26 = l.v183;
            return Some(if (l.v184 != 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(24);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v188 = (l.v178 as i64);
            l.v185 = (l.v188.wrapping_add(4294967295_i64));
            l.v186 = (0_i64 as u64);
            l.v187 = (0_i64 as i128);
            l.v179 = ((l.v187 as i64) as i128);
            l.v180 = (0_i64 as i128);
            return Some(234);
        }
        234 => {
            return Some(if ((l.v186 as i64) != 0_i64) { 235 } else { 239 });
        }
        235 => {
            l.v188 = 0_i64;
            l.v189 = 0_i64;
            l.v190 = 0_i64;
            l.v24 = ((l.v187 as i64) as i128);
            l.v26 = l.v189;
            return Some(if (l.v190 != 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(24);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v185 = (l.v188.wrapping_add(4294967295_i64));
            l.v186 = (0_i64 as u64);
            l.v187 = (0_i64 as i128);
            l.v179 = ((l.v187 as i64) as i128);
            l.v180 = (0_i64 as i128);
            return Some(234);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c45df0_part6(l: &mut LocalsC45DF0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(if (0_i64 == 0_i64) { 242 } else { 254 });
        }
        242 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v191 = (l.v173.wrapping_add(16_i64));
            l.v173 = l.v191;
            l.v174 = ((l.v179 as i64) as i128);
            l.v175 = 0_i64;
            l.v176 = (0_i64 as i128);
            l.v177 = (0_i64 as i128);
            l.v178 = (0_i64 as i32);
            l.v179 = ((l.v174 as i64) as i128);
            l.v180 = ((l.v176 as i64) as i128);
            return Some(if ((l.v178 as i64) != 0_i64) { 243 } else { 253 });
        }
        243 => {
            l.v181 = 0_i64;
            l.v182 = 0_i64;
            l.v183 = 0_i64;
            l.v184 = 0_i64;
            l.v24 = ((l.v174 as i64) as i128);
            l.v26 = l.v183;
            return Some(if (l.v184 != 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(24);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v188 = (l.v178 as i64);
            l.v185 = (l.v188.wrapping_add(4294967295_i64));
            l.v186 = (0_i64 as u64);
            l.v187 = (0_i64 as i128);
            l.v179 = ((l.v187 as i64) as i128);
            l.v180 = (0_i64 as i128);
            return Some(247);
        }
        247 => {
            return Some(if ((l.v186 as i64) != 0_i64) { 248 } else { 252 });
        }
        248 => {
            l.v188 = 0_i64;
            l.v189 = 0_i64;
            l.v190 = 0_i64;
            l.v24 = ((l.v187 as i64) as i128);
            l.v26 = l.v189;
            return Some(if (l.v190 != 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(24);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v185 = (l.v188.wrapping_add(4294967295_i64));
            l.v186 = (0_i64 as u64);
            l.v187 = (0_i64 as i128);
            l.v179 = ((l.v187 as i64) as i128);
            l.v180 = (0_i64 as i128);
            return Some(247);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(241);
        }
        254 => {
            return Some(42);
        }
        255 => {
            return Some(219);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v153 = ((l.v158 as i64) as i128);
            return Some(if (l.v154 != l.v159) { 258 } else { 270 });
        }
        258 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v298 = (l.v159.wrapping_add(32_i64));
            l.v299 = 0_i64;
            l.v300 = l.v298;
            l.v301 = 0_i64;
            return Some(if (l.v301 != 0_i64) { 259 } else { 262 });
        }
        259 => {
            l.v302 = l.v301;
            l.v303 = 0_i64;
            // *v302 = v303;
            return Some(if (l.v303 == 0_i64) { 260 } else { 261 });
        }
        260 => {
            // function_119d430(*v300);
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            // v299--;
            // v298 += 40;
            l.v153 = ((l.v158 as i64) as i128);
            return Some(263);
        }
        263 => {
            return Some(if (l.v299 != 0_i64) { 264 } else { 269 });
        }
        264 => {
            l.v300 = l.v298;
            l.v301 = 0_i64;
            return Some(if (l.v301 != 0_i64) { 265 } else { 268 });
        }
        265 => {
            l.v302 = l.v301;
            l.v303 = 0_i64;
            // *v302 = v303;
            return Some(if (l.v303 == 0_i64) { 266 } else { 267 });
        }
        266 => {
            // function_119d430(*v300);
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            // v299--;
            // v298 += 40;
            l.v153 = ((l.v158 as i64) as i128);
            return Some(263);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v277 = ((l.v153 as i64) as i128);
            return Some(if (l.v257 != 0_i64) { 272 } else { 273 });
        }
        272 => {
            // free((int64_t *)v259);
            l.v277 = ((l.v153 as i64) as i128);
            return Some(273);
        }
        273 => {
            return Some(209);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v254 = l.v259;
            l.v255 = l.v259;
            return Some(if (l.v253 == 0_i64) { 276 } else { 278 });
        }
        276 => {
            return Some(183);
        }
        277 => {
            return Some(280);
        }
        278 => {
            return Some(179);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xc45df0 | source=crates/kr-render/src/gpu.rs:1643 | blocks=280..307
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c45df0_part7(l: &mut LocalsC45DF0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            // *(char *)v15 = v22;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v11 + 16) = v22;
            l.v304 = (l.a1.wrapping_add(136_i64));
            // *v304 = *v304 - 1;
            l.result2 = l.v8;
            return Some(145);
        }
        282 => {
            return Some(283);
        }
        283 => {
            // *(char *)v34 = v40;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v30 + 16) = v40;
            // *v282 = *v282 - 1;
            return Some(42);
        }
        284 => {
            return Some(285);
        }
        285 => {
            // *(char *)v52 = v57;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v48 + 16) = v57;
            // *v283 = *v283 - 1;
            return Some(69);
        }
        286 => {
            return Some(287);
        }
        287 => {
            // *(char *)v73 = v78;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v69 + 16) = v78;
            // *v284 = *v284 - 1;
            l.v141 = ((l.v62 as i64) as i128);
            return Some(if (0_i64 == 2_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(96);
        }
        289 => {
            return Some(304);
        }
        290 => {
            l.v306 = (0_i64 as i128);
            l.v307 = 0_i64;
            return Some(if (l.v263 < 9_i64) { 291 } else { 297 });
        }
        291 => {
            l.v141 = ((l.v62 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(96);
        }
        293 => {
            return Some(296);
        }
        294 => {
            // function_b68380();
            l.v305 = 0_i64;
            return Some(305);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(303);
        }
        297 => {
            l.v141 = ((l.v62 as i64) as i128);
            return Some(if (0_i64 < 3_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(96);
        }
        299 => {
            return Some(302);
        }
        300 => {
            // function_b68380();
            l.v305 = 0_i64;
            return Some(305);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v161 = l.v305;
            l.v144 = ((l.v162 as i64) as i128);
            l.v145 = (0_i64 as i128);
            l.v141 = ((l.v62 as i64) as i128);
            return Some(96);
        }
        306 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc45df0 | size=5434B | source=crates/kr-render/src/gpu.rs:1643
// attributed_module=kr_render::gpu | attr_crate=kr-render | attr_source=crates/kr-render/src/gpu.rs:1643 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c45df0(a1: i64, a2: i64, a3: i64, a4: i8, a5: i16) -> i64 {
    let mut l = LocalsC45DF0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        mem: Vec::new(),
        result: 0_i64,
        result2: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_i128,
        v12: 0_i128,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i32,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i128,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_u64,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i128,
        v14: 0_i32,
        v140: 0_i32,
        v141: 0_i128,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i128,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0_i64,
        v155: 0_i128,
        v156: 0_i64,
        v158: 0_i128,
        v159: 0_i64,
        v16: 0_i32,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i128,
        v163: 0_i64,
        v164: 0_i32,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i16,
        v170: 0_i128,
        v171: 0_i64,
        v172: 0_i128,
        v173: 0_i64,
        v174: 0_i128,
        v175: 0_i64,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i32,
        v179: 0_i128,
        v18: 0_i16,
        v180: 0_i128,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i64,
        v197: 0_i128,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i16,
        v200: 0_i128,
        v201: 0_i32,
        v202: 0_u32,
        v203: 0_u32,
        v204: 0_i32,
        v205: 0_i64,
        v206: 0_i8,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i32,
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
        v22: 0_i8,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i128,
        v224: 0_i128,
        v225: 0_i128,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i128,
        v231: 0_i32,
        v232: 0_i128,
        v233: 0_i128,
        v234: 0_i128,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i128,
        v240: 0_u64,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i128,
        v247: 0_i32,
        v248: 0_i64,
        v249: 0_i128,
        v25: 0_i128,
        v250: 0_i128,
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
        v260: 0_i8,
        v261: 0_i8,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i128,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i128,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i128,
        v278: 0_i64,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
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
        v306: 0_i128,
        v307: 0_i64,
        v308: 0_i64,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i32,
        v34: 0_i64,
        v35: 0_i32,
        v36: 0_i16,
        v37: 0_i16,
        v38: 0_i16,
        v39: 0_i32,
        v4: 0_i32,
        v40: 0_i8,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i128,
        v5: 0_i128,
        v50: 0_i128,
        v51: 0_i32,
        v52: 0_i64,
        v53: 0_i32,
        v54: 0_i16,
        v55: 0_i16,
        v56: 0_i32,
        v57: 0_i8,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i128,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i128,
        v71: 0_i128,
        v72: 0_i32,
        v73: 0_i64,
        v74: 0_i32,
        v75: 0_i16,
        v76: 0_i16,
        v77: 0_i32,
        v78: 0_i8,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i128,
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
        v91: 0_i128,
        v92: 0_i64,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i128,
        v96: 0_i64,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_i32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c45df0_part0(&mut l, _pc),
            1 => sub_c45df0_part1(&mut l, _pc),
            2 => sub_c45df0_part2(&mut l, _pc),
            3 => sub_c45df0_part3(&mut l, _pc),
            4 => sub_c45df0_part4(&mut l, _pc),
            5 => sub_c45df0_part5(&mut l, _pc),
            6 => sub_c45df0_part6(&mut l, _pc),
            7 => sub_c45df0_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

#[inline]
unsafe fn gpu_match_mask_eq(ctrl: *const u8, needle: u8) -> u32 {
    let mut mask = 0u32;
    for lane in 0..16usize {
        if ctrl.add(lane).read() == needle {
            mask |= 1u32 << lane;
        }
    }
    mask
}

#[inline]
fn gpu_hash_desc_key(seed0: u64, seed1: u64, key: *const u8) -> u64 {
    unsafe {
        let tag = (key as *const u32).read_unaligned() as u64;
        let flag = key.add(12).read() as u64;
        let mut h = seed0 ^ seed1.rotate_left(17) ^ tag.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        if tag == 76 {
            let f1 = (key.add(4) as *const u32).read_unaligned() as u64;
            let f2 = (key.add(8) as *const u32).read_unaligned() as u64;
            h ^= f1.wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ f2.wrapping_mul(0x94D0_49BB_1331_11EB);
        }
        h ^= flag.wrapping_mul(0x517C_C1B7_2722_0A95);
        h ^= h >> 30;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 27;
        h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^ (h >> 31)
    }
}

// evidence=native-neighbor | addr=0xc36c00 | size=366B | source=crates/kr-render/src/gpu.rs:? | panic_locs=0
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c36c00(a1: *const u64, a2: *const u8) -> *mut u8 {
    use self::gpu_hash_desc_key as sub_b9f870;

    if a1.add(3).read_unaligned() == 0 {
        return core::ptr::null_mut();
    }
    let mut v4 = sub_b9f870(a1.add(4).read_unaligned(), a1.add(5).read_unaligned(), a2);
    let ctrl_base = a1.read_unaligned() as *const u8;
    let bucket_mask = a1.add(1).read_unaligned() as usize;
    let h2 = (v4 >> 57) as u8;
    let tag = (a2 as *const u32).read_unaligned();
    let flag = a2.add(12).read();
    let mut matched: *mut u8 = core::ptr::null_mut();

    if tag == 76 {
        let f1 = (a2.add(4) as *const u32).read_unaligned();
        let f2 = (a2.add(8) as *const u32).read_unaligned();
        let mut stride: u64 = 0;
        'outer76: loop {
            let pos = (v4 as usize) & bucket_mask;
            let grp = ctrl_base.add(pos);
            let mut eq = gpu_match_mask_eq(grp, h2);
            while eq != 0 {
                let bit = eq.trailing_zeros() as usize;
                let idx = (pos + bit) & bucket_mask;
                let entry = ctrl_base.sub(24 * (idx + 1));
                if (entry as *const u32).read_unaligned() == 76
                    && (entry.add(4) as *const u32).read_unaligned() == f1
                    && (entry.add(8) as *const u32).read_unaligned() == f2
                    && entry.add(12).read() == flag
                {
                    matched = entry.add(24) as *mut u8;
                    break 'outer76;
                }
                eq &= eq - 1;
            }
            if gpu_match_mask_eq(grp, 0xFF) != 0 {
                break;
            }
            stride = stride.wrapping_add(16);
            v4 = (pos as u64).wrapping_add(stride);
        }
    } else {
        let mut stride: u64 = 0;
        'outer: loop {
            let pos = (v4 as usize) & bucket_mask;
            let grp = ctrl_base.add(pos);
            let mut eq = gpu_match_mask_eq(grp, h2);
            while eq != 0 {
                let bit = eq.trailing_zeros() as usize;
                let idx = (pos + bit) & bucket_mask;
                let entry = ctrl_base.sub(24 * (idx + 1));
                if (entry as *const u32).read_unaligned() == tag && entry.add(12).read() == flag {
                    matched = entry.add(24) as *mut u8;
                    break 'outer;
                }
                eq &= eq - 1;
            }
            if gpu_match_mask_eq(grp, 0xFF) != 0 {
                break;
            }
            stride = stride.wrapping_add(16);
            v4 = (pos as u64).wrapping_add(stride);
        }
    }

    if matched.is_null() {
        core::ptr::null_mut()
    } else {
        matched.sub(8)
    }
}

// evidence=native-neighbor | addr=0xc44290 | size=1326B | source=crates/kr-render/src/gpu.rs:? | panic_locs=0
pub fn sub_c44290() {
    todo!()
}

// evidence=native-neighbor | addr=0xc447c0 | size=1033B | source=crates/kr-render/src/gpu.rs:? | panic_locs=0
pub fn sub_c447c0() {
    todo!()
}

// evidence=native-neighbor | addr=0xc44bd0 | size=382B | source=crates/kr-render/src/gpu.rs:? | panic_locs=0
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c44bd0(a1: *const u8, a2: usize) -> *const u8 {
    if a2 == 0 {
        return a1;
    }
    let slice = core::slice::from_raw_parts(a1, a2);
    let mut offset = 0usize;
    while offset < a2 {
        let start = offset;
        let b0 = slice[offset] as u32;
        let cp = if (b0 & 0x80) == 0 {
            offset += 1;
            b0
        } else if b0 <= 0xDF {
            let b1 = if offset + 1 < a2 { slice[offset + 1] as u32 } else { 0 };
            offset += 2;
            ((b0 & 0x1F) << 6) | (b1 & 0x3F)
        } else if b0 < 0xF0 {
            let b1 = if offset + 1 < a2 { slice[offset + 1] as u32 } else { 0 };
            let b2 = if offset + 2 < a2 { slice[offset + 2] as u32 } else { 0 };
            offset += 3;
            ((b0 & 0x0F) << 12) | ((b1 & 0x3F) << 6) | (b2 & 0x3F)
        } else {
            let b1 = if offset + 1 < a2 { slice[offset + 1] as u32 } else { 0 };
            let b2 = if offset + 2 < a2 { slice[offset + 2] as u32 } else { 0 };
            let b3 = if offset + 3 < a2 { slice[offset + 3] as u32 } else { 0 };
            offset += 4;
            ((b0 & 0x07) << 18) | ((b1 & 0x3F) << 12) | ((b2 & 0x3F) << 6) | (b3 & 0x3F)
        };
        let is_ws = match char::from_u32(cp) {
            Some(ch) => ch.is_whitespace(),
            None => false,
        };
        if !is_ws {
            return a1.add(start);
        }
        if offset > a2 {
            return a1.add(a2);
        }
    }
    a1.add(a2)
}

#[cfg(test)]
mod gpu_lift_tests {
    use super::*;

    #[test]
    fn gpu_trim_start_whitespace_ascii_and_unicode() {
        let s = " \t\n\r\u{00A0}\u{1680}\u{2003}\u{3000}krunk";
        let out = unsafe { sub_c44bd0(s.as_ptr(), s.len()) };
        let offset = (out as usize) - (s.as_ptr() as usize);
        assert_eq!(&s[offset..], "krunk");

        let empty = "";
        assert_eq!(unsafe { sub_c44bd0(empty.as_ptr(), 0) }, empty.as_ptr());

        let all_ws = "  \t\u{2000}\u{3000}";
        let out_ws = unsafe { sub_c44bd0(all_ws.as_ptr(), all_ws.len()) };
        assert_eq!((out_ws as usize) - (all_ws.as_ptr() as usize), all_ws.len());
    }

    #[test]
    fn gpu_desc_table_find_matches_tag_76_and_general() {
        // Layout: 16 entries * 24 bytes = 384 bytes (48 u64s), followed by 32 ctrl bytes (4 u64s).
        let mut backing = [0u64; 52];
        let base = backing.as_mut_ptr() as *mut u8;
        let ctrl = unsafe { base.add(384) };
        unsafe {
            core::ptr::write_bytes(ctrl, 0xFF, 32);
        }
        let seed0 = 0x1234_5678_9ABC_DEF0u64;
        let seed1 = 0xFEDC_BA98_7654_3210u64;

        let mut key76 = [0u8; 16];
        key76[0..4].copy_from_slice(&76u32.to_le_bytes());
        key76[4..8].copy_from_slice(&11u32.to_le_bytes());
        key76[8..12].copy_from_slice(&22u32.to_le_bytes());
        key76[12] = 3;

        let h76 = gpu_hash_desc_key(seed0, seed1, key76.as_ptr());
        let idx76 = (h76 as usize) & 15;
        let h2_76 = (h76 >> 57) as u8;
        unsafe {
            ctrl.add(idx76).write(h2_76);
            ctrl.add(16 + ((idx76.wrapping_sub(16)) & 15)).write(h2_76);
            let slot = ctrl.sub(24 * (idx76 + 1));
            core::ptr::copy_nonoverlapping(key76.as_ptr(), slot, 16);
            (slot.add(16) as *mut u64).write_unaligned(0xCAFE_BABEu64);
        }

        let mut key_other = [0u8; 16];
        key_other[0..4].copy_from_slice(&42u32.to_le_bytes());
        key_other[12] = 1;
        let h_other = gpu_hash_desc_key(seed0, seed1, key_other.as_ptr());
        let mut idx_other = (h_other as usize) & 15;
        if idx_other == idx76 {
            idx_other = (idx_other + 1) & 15;
        }
        let h2_other = (h_other >> 57) as u8;
        unsafe {
            ctrl.add(idx_other).write(h2_other);
            let slot = ctrl.sub(24 * (idx_other + 1));
            (slot as *mut u32).write_unaligned(42u32);
            slot.add(12).write(1u8);
            (slot.add(16) as *mut u64).write_unaligned(0xDEAD_BEEFu64);
        }

        let table: [u64; 6] = [ctrl as u64, 15, 0, 2, seed0, seed1];
        unsafe {
            let p76 = sub_c36c00(table.as_ptr(), key76.as_ptr());
            assert!(!p76.is_null());
            assert_eq!((p76 as *const u64).read_unaligned(), 0xCAFE_BABEu64);

            let p_other = sub_c36c00(table.as_ptr(), key_other.as_ptr());
            assert!(!p_other.is_null());
            assert_eq!((p_other as *const u64).read_unaligned(), 0xDEAD_BEEFu64);

            let mut miss = key76;
            miss[8..12].copy_from_slice(&99u32.to_le_bytes());
            assert!(sub_c36c00(table.as_ptr(), miss.as_ptr()).is_null());
        }
    }
}

// evidence=native-neighbor | addr=0xc44d50 | size=4254B | source=crates/kr-render/src/gpu.rs:? | panic_locs=0
pub fn sub_c44d50() {
    todo!()
}
