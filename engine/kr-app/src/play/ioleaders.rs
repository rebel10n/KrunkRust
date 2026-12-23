// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/ioleaders.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=1221 | chunks=31
#[allow(dead_code)]
struct Locals6F7D10 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: u64,
    a5: u64,
    dest: i64,
    n: i64,
    ptr: i64,
    si128: i128,
    src: i64,
    v10: i64,
    v100: i64,
    v101: u64,
    v102: u64,
    v103: i128,
    v104: u64,
    v105: u64,
    v106: i64,
    v107: i64,
    v108: i128,
    v109: f64,
    v11: i64,
    v110: i64,
    v111: f64,
    v112: i64,
    v113: i32,
    v114: u64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: u64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: f64,
    v128: u64,
    v129: i64,
    v13: u64,
    v130: i64,
    v131: f64,
    v132: f64,
    v133: i64,
    v134: i64,
    v135: u64,
    v136: i64,
    v137: i64,
    v138: u64,
    v139: i128,
    v14: i32,
    v140: u64,
    v141: u64,
    v142: u64,
    v143: i64,
    v144: i64,
    v145: i128,
    v146: f64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: f64,
    v154: i64,
    v155: i64,
    v156: f64,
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
    v166: i64,
    v167: i64,
    v168: i32,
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
    v178: i32,
    v179: i64,
    v18: f64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: u64,
    v184: i64,
    v185: i64,
    v187: i64,
    v188: i64,
    v189: f64,
    v19: i64,
    v190: i64,
    v191: f64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: f64,
    v197: f64,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i32,
    v203: i64,
    v204: i64,
    v205: u64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i8,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: u64,
    v215: i64,
    v216: i64,
    v217: f64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: u32,
    v225: i64,
    v226: i32,
    v227: i32,
    v228: bool,
    v229: i64,
    v23: i64,
    v230: u32,
    v231: u64,
    v232: i64,
    v233: i128,
    v234: u64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i32,
    v241: i32,
    v242: i32,
    v243: u8,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: u64,
    v251: i64,
    v252: i64,
    v253: u64,
    v254: u64,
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
    v266: u64,
    v267: i64,
    v268: i64,
    v269: u64,
    v27: i64,
    v270: i8,
    v271: u64,
    v272: f64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: u64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: u64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: u64,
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
    v299: u64,
    v30: i64,
    v300: i128,
    v301: i64,
    v302: i64,
    v303: u64,
    v304: u64,
    v305: u64,
    v306: i64,
    v307: i64,
    v308: i128,
    v309: f64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: f64,
    v317: i64,
    v318: f64,
    v319: i64,
    v32: u64,
    v320: i64,
    v321: u64,
    v322: i64,
    v323: u64,
    v324: i64,
    v325: i32,
    v326: i64,
    v327: f64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i32,
    v335: i64,
    v336: i8,
    v337: u64,
    v338: i8,
    v339: i8,
    v34: i64,
    v340: u32,
    v341: u32,
    v342: u32,
    v343: i8,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: u64,
    v35: i8,
    v350: i64,
    v352: i64,
    v353: i64,
    v354: u64,
    v355: u64,
    v356: i128,
    v357: i128,
    v358: u64,
    v359: u64,
    v36: i64,
    v360: u64,
    v361: i64,
    v362: u32,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: u64,
    v37: i32,
    v370: i64,
    v371: u64,
    v372: i64,
    v373: i64,
    v374: u64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i32,
    v379: u64,
    v38: i64,
    v380: i64,
    v381: u64,
    v382: i64,
    v383: i64,
    v384: u64,
    v385: i64,
    v386: i64,
    v387: bool,
    v388: i64,
    v389: u64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v397: i32,
    v398: i32,
    v399: f64,
    v40: i64,
    v400: u8,
    v401: f64,
    v402: i64,
    v403: bool,
    v404: u8,
    v405: u64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: f64,
    v411: i16,
    v412: i8,
    v413: i64,
    v415: i128,
    v416: i64,
    v417: i128,
    v418: i64,
    v419: i32,
    v420: i64,
    v421: i64,
    v422: u64,
    v423: u64,
    v424: i64,
    v425: i32,
    v426: i32,
    v427: i64,
    v428: u64,
    v429: u64,
    v43: i64,
    v430: i64,
    v432: i64,
    v433: i64,
    v434: u64,
    v435: i32,
    v436: i32,
    v437: i64,
    v438: i64,
    v439: u64,
    v44: i8,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: f64,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: u64,
    v455: i64,
    v456: i32,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i128,
    v464: i64,
    v465: i64,
    v467: i64,
    v468: u64,
    v469: i64,
    v47: i64,
    v470: u32,
    v471: i64,
    v472: i64,
    v473: i32,
    v474: i128,
    v475: i8,
    v476: i64,
    v477: i128,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i128,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i32,
    v485: i64,
    v486: i32,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i32,
    v494: i128,
    v495: i64,
    v496: i64,
    v497: u64,
    v498: i64,
    v499: i64,
    v50: i64,
    v500: i32,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i32,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: i64,
    v510: i32,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i32,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: i64,
    v52: u64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i64,
    v524: i64,
    v53: i64,
    v54: u32,
    v55: i64,
    v56: i64,
    v57: u8,
    v58: i8,
    v59: i64,
    v6: u64,
    v60: i64,
    v61: i32,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v75: i64,
    v76: f64,
    v77: i64,
    v78: i64,
    v79: u32,
    v8: i64,
    v80: f64,
    v81: i64,
    v82: i64,
    v83: i8,
    v84: f64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: f64,
    v9: i32,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i8,
    v94: i8,
    v95: f64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: u64,
    _ret: i64,
}

// split-helper 1/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part0(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63f3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v434 = ((l.a5 as i64) as u64);
            l.v405 = ((l.a4 as i64) as u64);
            l.v6 = ((l.a2 as i64) as u64);
            let _ = sub_63f3d0(&[l.v524, ((l.a2 as i64).wrapping_add(12448_i64))]);
            l.v402 = l.v524;
            let _ = sub_6f7570(&[l.v512, l.a3, 0_i64, 4_i64]);
            return Some(if ((l.v512.wrapping_add(0_i64)) != 7_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = sub_6fe390(&[0_i64]);
            let _ = (l.a1, -1_i64);
            return Some(1219);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v8 = l.v513;
            return Some(if (l.v513 != -1_i64) { 4 } else { 8 });
        }
        4 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(191);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v9 = ((l.v515 as i64) as i32);
            l.v10 = l.v514;
            return Some(if (l.v514 != 0_i64) { 9 } else { 19 });
        }
        9 => {
            return Some(if (l.v514 == (0_i64.wrapping_add(1_i64))) { 10 } else { 14 });
        }
        10 => {
            l.v11 = malloc(&[16_i64]);
            return Some(if (l.v11 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(294);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v12 = l.v11;
            let _ = ((l.v11.wrapping_add(1_i64)), 1_i64);
            l.v10 = (l.v11.wrapping_add(2_i64));
            l.v514 = l.v10;
            let _ = (l.v12, 2_i64);
            return Some(18);
        }
        14 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 15 } else { 17 });
        }
        15 => {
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
            l.v471 = l.v8;
            let _ = ((l.v408.wrapping_add(0_i64)), l.v10);
            l.v472 = l.v10;
            let _ = ((((l.v407.wrapping_add(0_i64)) as u32) as i64), (l.v9 as i64));
            l.v473 = ((l.v9 as i64) as i32);
            let _ = sub_6f7570(&[l.v507, l.v471, 0_i64, 4_i64]);
            return Some(if ((l.v507.wrapping_add(0_i64)) == 7_i64) { 20 } else { 83 });
        }
        20 => {
            l.v13 = (l.v508 as u64);
            return Some(if (l.v508 != -1_i64) { 21 } else { 25 });
        }
        21 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(191);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v14 = ((l.v510 as i64) as i32);
            l.v15 = l.v509;
            return Some(if (l.v509 != 0_i64) { 26 } else { 36 });
        }
        26 => {
            return Some(if (l.v509 == (0_i64.wrapping_add(1_i64))) { 27 } else { 31 });
        }
        27 => {
            l.v16 = malloc(&[16_i64]);
            return Some(if (l.v16 == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(294);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v17 = l.v16;
            let _ = ((l.v16.wrapping_add(1_i64)), 1_i64);
            l.v15 = (l.v16.wrapping_add(2_i64));
            l.v509 = l.v15;
            let _ = (l.v17, 2_i64);
            return Some(35);
        }
        31 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(191);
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
            let _ = ((l.v483.wrapping_add(0_i64)), (l.v13 as i64));
            let _ = ((l.v483.wrapping_add(1_i64)), l.v15);
            l.v484 = ((l.v14 as i64) as i32);
            let _ = sub_6f7570(&[(l.v475 as i64), l.v483, 0_i64, 11_i64]);
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = sub_62cab0(&[l.src]);
            l.v451 = l.a3;
            l.v430 = l.a1;
            return Some(if (((l.v475 as i64) == 7_i64) && (sub_6fe610(&[l.v402, (l.v475 as i64)]) != 0_i64)) { 37 } else { 82 });
        }
        37 => {
            l.v422 = ((l.v6 as i64) as u64);
            let _ = sub_6f7570(&[l.src, (l.v476.wrapping_add(7_i64)), 0_i64, 6_i64]);
            return Some(match (((l.src.wrapping_add(0_i64)) as u8) as i64) {
                0_i64 => 39, /* unrecovered variant at 0x6f7d10 */
                1_i64 => 41, /* unrecovered variant at 0x6f7d10 */
                3_i64 => 43, /* unrecovered variant at 0x6f7d10 */
                4_i64 => 45, /* unrecovered variant at 0x6f7d10 */
                6_i64 => 47, /* unrecovered variant at 0x6f7d10 */
                _ => 51, /* unrecovered default arm at 0x6f7d10 */
            });
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(53);
        }
        _ => None,
    }
}

// split-helper 2/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part1(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let SBYTE1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_662810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v18 = (SBYTE1(&[(l.src.wrapping_add(0_i64))]) as f64);
            return Some(56);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v18 = ((((l.src.wrapping_add(1_i64)) as i32) as i64) as f64);
            return Some(56);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v18 = ((l.src.wrapping_add(1_i64)) as f64);
            return Some(56);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v45 = (sub_631a50(&[l.dest, (l.src.wrapping_add(1_i64))]) as f64);
            l.v46 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = sub_a05bb0(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v45 as i64)]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            l.v401 = ((l.v18 as i64) as f64);
            let _ = free(&[l.v46]);
            l.v18 = ((l.v401 as i64) as f64);
            return Some(49);
        }
        49 => {
            return Some(56);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v44 = (sub_13d0980(&[l.src, l.v402]) as i8);
            l.v18 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v44 as i64) == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v18 = (0_i64 as f64);
            return Some(54);
        }
        54 => {
            return Some(56);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = (l.v47, 0_i64);
            return Some(if ((l.v18 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 57 } else { 58 });
        }
        57 => {
            l.v47 = (l.v18 as i64);
            return Some(58);
        }
        58 => {
            l.v48 = 0_i64;
            let _ = sub_62cab0(&[l.src]);
            return Some(if (l.v47 > 0_i64) { 59 } else { 60 });
        }
        59 => {
            l.v48 = l.v47;
            return Some(60);
        }
        60 => {
            return Some(if (l.v47 > 384307168202282325_i64) { 61 } else { 62 });
        }
        61 => {
            let _ = sub_16c9a0(&[l.v50, l.v51, l.v49]);
            return Some(62);
        }
        62 => {
            l.v52 = ((24_i64.wrapping_mul(l.v48)) as u64);
            l.v416 = l.v8;
            l.v409 = (l.v13 as i64);
            return Some(if ((24_i64.wrapping_mul(l.v48)) != 0_i64) { 63 } else { 70 });
        }
        63 => {
            l.v460 = l.v48;
            l.v20 = malloc(&[(24_i64.wrapping_mul(l.v48))]);
            l.v6 = ((l.v422 as i64) as u64);
            return Some(if (l.v20 == 0_i64) { 64 } else { 66 });
        }
        64 => {
            let _ = sub_16c973(&[8_i64, (l.v52 as i64)]);
            return Some(65);
        }
        65 => {
            let _ = sub_172658(&[(l.v13 as i64), (l.v52 as i64), 0_i64]);
            return Some(66);
        }
        66 => {
            return Some(if (l.v47 > 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(72);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(80);
        }
        70 => {
            l.v20 = 0_i64;
            l.v460 = 0_i64;
            l.v6 = ((l.v422 as i64) as u64);
            return Some(if (l.v47 > 0_i64) { 71 } else { 79 });
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v401 = (l.v47 as f64);
            l.v53 = (l.v476.wrapping_add(7_i64));
            l.v54 = (DWORD2(&[(l.v477 as i64)]) as u32);
            l.v55 = 0_i64;
            l.v413 = l.v20;
            return Some(73);
        }
        73 => {
            let _ = sub_662810(&[l.src, l.v53, (l.v54 as i64), l.v55]);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = qmemcpy(&[l.n, (l.src.wrapping_add(1_i64)), 40_i64]);
            let _ = sub_62cab0(&[l.dest]);
            return Some(76);
        }
        75 => {
            let _ = qmemcpy(&[l.n, l.dest, 40_i64]);
            let _ = sub_62d220(&[l.src]);
            return Some(76);
        }
        76 => {
            l.v55 = (l.v55 as i64).wrapping_add(1_i64) as i64;
            let _ = sub_6fe830(&[l.src, l.v402, l.n]);
            let _ = sub_62cab0(&[l.n]);
            let _ = qmemcpy(&[l.v20, l.src, 24_i64]);
            l.v20 = (l.v20 as i64).wrapping_add(3_i64);
            return Some(if ((l.v401 as i64) != l.v55) { 73 } else { 77 });
        }
        77 => {
            l.v8 = l.v416;
            l.v13 = (l.v409 as u64);
            l.v20 = l.v413;
            let _ = (l.v22, (l.v401 as i64));
            l.v6 = ((l.v422 as i64) as u64);
            return Some(90);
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

// split-helper 3/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part2(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = (l.v22, ((0.0_f64).to_bits() as i64));
            l.v8 = l.v416;
            l.v13 = (l.v409 as u64);
            return Some(90);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(84);
        }
        83 => {
            let _ = ((l.v483.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            l.v477 = ((l.src.wrapping_add(2_i64)) as i128);
            l.v478 = (l.src.wrapping_add(4_i64));
            l.v475 = (0_i64 as i8);
            let _ = (l.v476, (l.src.wrapping_add(1_i64)));
            let _ = ((l.v476.wrapping_add(8_i64)), ((l.src.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((l.v476.wrapping_add(12_i64)), ((l.src.wrapping_add(1_i64)).wrapping_add(5_i64)));
            let _ = ((l.v476.wrapping_add(14_i64)), (((((l.src.wrapping_add(1_i64)) as u64) >> 8) as u8) as i64));
            l.v13 = (0_i64 as u64);
            l.v451 = l.a3;
            l.v430 = l.a1;
            return Some(84);
        }
        84 => {
            l.v19 = malloc(&[24_i64]);
            return Some(if (l.v19 == 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(86);
        }
        86 => {
            l.v20 = l.v19;
            l.v21 = malloc(&[5_i64]);
            return Some(if (l.v21 == 0_i64) { 87 } else { 89 });
        }
        87 => {
            let _ = sub_16c973(&[1_i64, 5_i64]);
            return Some(88);
        }
        88 => {
            let _ = sub_172658(&[l.v155, 3_i64, 0_i64]);
            return Some(89);
        }
        89 => {
            let _ = ((l.v21.wrapping_add(4_i64)), 101_i64);
            let _ = (l.v21, 1919902579_i64);
            let _ = (l.v20, 0_i64);
            let _ = ((l.v20.wrapping_add(1_i64)), l.v21);
            let _ = ((l.v20.wrapping_add(2_i64)), 0_i64);
            l.v460 = 1_i64;
            l.v22 = 1_i64;
            return Some(90);
        }
        90 => {
            let _ = sub_6f7570(&[l.ptr, l.v471, 0_i64, 18_i64]);
            l.v401 = (l.v22 as f64);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 8_i64) { 91 } else { 154 });
        }
        91 => {
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 41_i64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_220730(&[0_i64]);
            return Some(93);
        }
        93 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 94 } else { 101 });
        }
        94 => {
            l.v378 = (sub_220540(&[l.v23]) as i32);
            return Some(if (0_i64 != 0_i64) { 95 } else { 100 });
        }
        95 => {
            return Some(if ((l.v378 as i64) == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(106);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(103);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v413 = l.v20;
            l.v409 = (l.v13 as i64);
            l.v416 = l.v8;
            l.v378 = ((((((l.v378 as i64) >> 8) << 8) | ((((l.v378 as i64) ^ 1_i64) as u8) as i64))) as i32);
            l.v405 = ((((((l.v405 as i64) >> 32) << 32) | (((l.v378 as i64) as u32) as i64))) as u64);
            return Some(112);
        }
        101 => {
            return Some(if (0_i64 != 0_i64) { 102 } else { 111 });
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v23]) == 0_i64)) { 104 } else { 105 });
        }
        104 => {
            let _ = (0_i64, 1_i64);
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) != 2_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(134);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(142);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v413 = l.v20;
            l.v409 = (l.v13 as i64);
            l.v416 = l.v8;
            l.v405 = ((((((l.v405 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(112);
        }
        112 => {
            l.v29 = 0_i64;
            l.v30 = 0_i64;
            l.v31 = (l.n.wrapping_add(0_i64));
            l.v32 = ((l.n.wrapping_add(1_i64)) as u64);
            l.v33 = (16_i64.wrapping_mul(0_i64));
            return Some(if (0_i64 != 0_i64) { 113 } else { 120 });
        }
        113 => {
            l.v34 = 0_i64;
            return Some(114);
        }
        114 => {
            return Some(if (((l.v29.wrapping_add((l.v34.wrapping_add(8_i64)))) != (l.v32 as i64)) || (bcmp(&[(l.v29.wrapping_add(l.v34)), l.v31, (l.v32 as i64)]) != 0_i64)) { 115 } else { 119 });
        }
        115 => {
            l.v34 = (l.v34 as i64).wrapping_add(16_i64);
            return Some(if (l.v33 == l.v34) { 116 } else { 118 });
        }
        116 => {
            return Some(121);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(114);
        }
        119 => {
            return Some(130);
        }
        _ => None,
    }
}

// split-helper 4/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part3(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16f4262 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(if (l.v30 == 0_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = sub_16f4262(&[0_i64]);
            l.v29 = 0_i64;
            return Some(123);
        }
        123 => {
            let _ = ((l.v29.wrapping_add(l.v33)), l.v31);
            let _ = ((l.v29.wrapping_add((l.v33.wrapping_add(8_i64)))), (l.v32 as i64));
            let _ = (0_i64, (l.v30.wrapping_add(1_i64)));
            return Some(if (0_i64 >= 2_i64) { 124 } else { 129 });
        }
        124 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.n);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(6_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.src.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), (0_i64.wrapping_add(3_i64)));
            l.v442 = 0_i64;
            l.v443 = l.dest;
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(5_i64)), (0_i64.wrapping_add(3_i64)));
            l.v441 = 566935683073_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = (0_i64, 0_i64);
            return Some(126);
        }
        126 => {
            l.v43 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 127 } else { 128 });
        }
        127 => {
            l.v43 = 0_i64;
            return Some(128);
        }
        128 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v43, l.src]); 0_i64 });
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if (((l.v405 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v23]) == 0_i64))) { 131 } else { 132 });
        }
        131 => {
            let _ = (0_i64, 1_i64);
            return Some(132);
        }
        132 => {
            l.v8 = l.v416;
            l.v13 = (l.v409 as u64);
            l.v20 = l.v413;
            let _ = (l.v22, (l.v401 as i64));
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) != 2_i64) { 133 } else { 141 });
        }
        133 => {
            return Some(134);
        }
        134 => {
            let _ = (l.v430, -1_i64);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 8_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(144);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v28 = l.ptr;
            return Some(139);
        }
        139 => {
            let _ = sub_62cab0(&[l.v28]);
            return Some(144);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            let _ = (l.v430, -1_i64);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 8_i64) { 143 } else { 152 });
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(if (l.v22 != ((0.0_f64).to_bits() as i64)) { 145 } else { 150 });
        }
        145 => {
            l.v67 = (l.v20.wrapping_add(1_i64));
            return Some(146);
        }
        146 => {
            return Some(if ((l.v67.wrapping_sub(1_i64)) != 0_i64) { 147 } else { 148 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v67 = (l.v67 as i64).wrapping_add(3_i64);
            l.v22 = (l.v22 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v22 != ((0.0_f64).to_bits() as i64)) { 146 } else { 149 });
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(1206);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(138);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v422 = ((l.v6 as i64) as u64);
            l.v24 = (l.ptr.wrapping_add(1_i64));
            return Some(if (l.v8 != -1_i64) { 155 } else { 159 });
        }
        155 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(191);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v25 = (l.v408.wrapping_add(0_i64));
            return Some(if ((l.v408.wrapping_add(0_i64)) != 0_i64) { 160 } else { 170 });
        }
        _ => None,
    }
}

// split-helper 5/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part4(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6d2860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fea10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v408.wrapping_add(0_i64)) == (0_i64.wrapping_add(1_i64))) { 161 } else { 165 });
        }
        161 => {
            l.v26 = malloc(&[16_i64]);
            return Some(if (l.v26 == 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(294);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v27 = l.v26;
            let _ = ((l.v26.wrapping_add(1_i64)), 1_i64);
            l.v25 = (l.v26.wrapping_add(2_i64));
            l.v472 = l.v25;
            let _ = (l.v27, 2_i64);
            return Some(169);
        }
        165 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(191);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v8);
            let _ = ((l.src.wrapping_add(1_i64)), l.v25);
            let _ = ((((l.src.wrapping_add(2_i64)) as u32) as i64), (l.v407.wrapping_add(0_i64)));
            let _ = sub_6d2860(&[l.dest, (l.ptr.wrapping_add(1_i64)), l.src]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 171 } else { 178 });
        }
        171 => {
            let _ = ((l.src.wrapping_add(8_i64)), ((l.dest.wrapping_add(4_i64)).wrapping_add(0_i64)));
            let _ = ((l.src.wrapping_add(6_i64)), _mm_loadu_si128(&[(l.dest.wrapping_add(3_i64))]));
            let _ = qmemcpy(&[l.src, l.dest, 48_i64]);
            let _ = sub_6fea10(&[0_i64, 24_i64, l.src]);
            return Some(172);
        }
        172 => {
            let _ = (l.v430, -1_i64);
            let _ = sub_13cdfd0(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(if (l.v24 != -1_i64) { 173 } else { 176 });
        }
        173 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 174 } else { 175 });
        }
        174 => {
            let _ = free(&[l.v24]);
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(144);
        }
        177 => {
            return Some(178);
        }
        178 => {
            let _ = qmemcpy(&[l.v420, (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(2_i64)), 38_i64]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)) == -1_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(172);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v409 = (l.v13 as i64);
            let _ = qmemcpy(&[(l.n.wrapping_add(2_i64)), l.v420, 38_i64]);
            let _ = ((((l.n.wrapping_add(0_i64)) as u16) as i64), ((l.dest.wrapping_add(0_i64)).wrapping_add(4_i64)));
            l.v35 = (sub_6fe610(&[l.v402, l.n]) as i8);
            let _ = sub_62cab0(&[l.n]);
            let _ = sub_13cdfd0(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(if (l.v24 != -1_i64) { 182 } else { 185 });
        }
        182 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = free(&[l.v24]);
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v400 = (((l.v35 as i64) ^ 1_i64) as u8);
            let _ = sub_6f7570(&[l.v502, l.v451, 0_i64, 6_i64]);
            return Some(if (((l.v502.wrapping_add(0_i64)) != 7_i64) || (sub_6fe610(&[l.v402, l.v502]) == 0_i64)) { 186 } else { 188 });
        }
        186 => {
            let _ = ((l.v485.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.v501.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            l.v450 = 0_i64;
            l.v13 = (l.v409 as u64);
            return Some(205);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v36 = l.v503;
            l.v13 = (l.v409 as u64);
            return Some(if (l.v503 != -1_i64) { 189 } else { 193 });
        }
        189 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(191);
        }
        191 => {
            let _ = BUG(&[]);
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v37 = ((l.v505 as i64) as i32);
            l.v38 = l.v504;
            return Some(if (l.v504 != 0_i64) { 194 } else { 204 });
        }
        194 => {
            return Some(if (l.v504 == (0_i64.wrapping_add(1_i64))) { 195 } else { 199 });
        }
        195 => {
            l.v39 = l.v36;
            l.v40 = malloc(&[16_i64]);
            return Some(if (l.v40 == 0_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(294);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v41 = l.v40;
            let _ = ((l.v40.wrapping_add(1_i64)), 1_i64);
            l.v38 = (l.v40.wrapping_add(2_i64));
            l.v504 = l.v38;
            let _ = (l.v41, 2_i64);
            l.v36 = l.v39;
            return Some(203);
        }
        199 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part5(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(191);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v450 = l.v36;
            let _ = ((l.v485.wrapping_add(0_i64)), l.v36);
            let _ = ((l.v485.wrapping_add(1_i64)), l.v38);
            l.v486 = ((l.v37 as i64) as i32);
            let _ = sub_6f7570(&[l.src, l.v485, 0_i64, 3_i64]);
            let _ = qmemcpy(&[l.v501, l.src, 40_i64]);
            return Some(205);
        }
        205 => {
            l.v56 = l.v451;
            let _ = sub_6f7570(&[l.v523, l.v451, 0_i64, 4_i64]);
            let _ = sub_6f7570(&[l.v517, l.v56, 0_i64, 8_i64]);
            return Some(if ((l.v517.wrapping_add(0_i64)) == 7_i64) { 206 } else { 210 });
        }
        206 => {
            let _ = sub_6f7570(&[l.dest, l.v518, 0_i64, 3_i64]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) == 7_i64) { 207 } else { 208 });
        }
        207 => {
            let _ = sub_6f7570(&[l.src, ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64, 10_i64]);
            l.v426 = (sub_6fe610(&[l.v402, l.src]) as i32);
            let _ = sub_62cab0(&[l.src]);
            return Some(209);
        }
        208 => {
            l.v426 = (0_i64 as i32);
            return Some(209);
        }
        209 => {
            let _ = sub_62cab0(&[l.dest]);
            return Some(211);
        }
        210 => {
            l.v426 = (0_i64 as i32);
            return Some(211);
        }
        211 => {
            return Some(if ((l.v13 as i64) != 0_i64) { 212 } else { 216 });
        }
        212 => {
            let _ = sub_6f7570(&[l.src, l.v483, 0_i64, 9_i64]);
            l.v57 = (sub_6fe610(&[l.v402, l.src]) as u8);
            let _ = sub_62cab0(&[l.src]);
            l.v404 = ((l.v57 as i64) as u8);
            let _ = sub_6f7570(&[l.src, l.v483, 0_i64, 5_i64]);
            l.v58 = (sub_6fe610(&[l.v402, l.src]) as i8);
            let _ = sub_62cab0(&[l.src]);
            return Some(if ((l.v58 as i64) != 0_i64) { 213 } else { 214 });
        }
        213 => {
            l.v425 = (((l.v404 as i64) ^ 1_i64) as i32);
            return Some(215);
        }
        214 => {
            l.v425 = (0_i64 as i32);
            return Some(215);
        }
        215 => {
            return Some(217);
        }
        216 => {
            l.v404 = (0_i64 as u8);
            l.v425 = (0_i64 as i32);
            return Some(217);
        }
        217 => {
            let _ = sub_6f7570(&[l.v519, l.v471, 0_i64, 7_i64]);
            let _ = (l.v22, (l.v401 as i64));
            return Some(if ((l.v519.wrapping_add(0_i64)) != 7_i64) { 218 } else { 278 });
        }
        218 => {
            let _ = ((l.v490.wrapping_add(0_i64)), -1_i64);
            return Some(219);
        }
        219 => {
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 32_i64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 220 } else { 221 });
        }
        220 => {
            let _ = sub_220730(&[0_i64]);
            return Some(221);
        }
        221 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 222 } else { 229 });
        }
        222 => {
            l.v413 = l.v20;
            l.v416 = l.v8;
            l.v405 = ((((((l.v405 as i64) >> 32) << 32) | ((sub_220540(&[l.v59]) as u32) as i64))) as u64);
            return Some(if (0_i64 != 0_i64) { 223 } else { 228 });
        }
        223 => {
            l.v8 = l.v416;
            l.v13 = (l.v409 as u64);
            l.v20 = l.v413;
            let _ = (l.v22, (l.v401 as i64));
            return Some(if ((l.v405 as i64) == 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(234);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(231);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v397 = ((l.v405 as i64) as i32);
            l.v397 = ((((((l.v397 as i64) >> 8) << 8) | ((((l.v405 as i64) ^ 1_i64) as u8) as i64))) as i32);
            l.v405 = ((((((l.v405 as i64) >> 32) << 32) | (((l.v397 as i64) as u32) as i64))) as u64);
            return Some(253);
        }
        229 => {
            return Some(if (0_i64 != 0_i64) { 230 } else { 252 });
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v59]) == 0_i64)) { 232 } else { 233 });
        }
        232 => {
            let _ = (0_i64, 1_i64);
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) != 2_i64) { 235 } else { 249 });
        }
        235 => {
            return Some(236);
        }
        236 => {
            let _ = (l.v430, -1_i64);
            return Some(237);
        }
        237 => {
            return Some(if ((l.v490.wrapping_add(0_i64)) != -1_i64) { 238 } else { 239 });
        }
        238 => {
            let _ = sub_62cab0(&[l.v490]);
            return Some(239);
        }
        239 => {
            let _ = sub_62cab0(&[l.v519]);
            let _ = sub_62cab0(&[l.v517]);
            let _ = sub_62cab0(&[l.v523]);
            return Some(if ((((l.v501.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part6(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16f4262 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = sub_62cab0(&[l.v501]);
            return Some(241);
        }
        241 => {
            return Some(if (l.v450 != 0_i64) { 242 } else { 247 });
        }
        242 => {
            let _ = sub_13cdfd0(&[l.v485]);
            l.v66 = l.v450;
            return Some(if (l.v450 != -1_i64) { 243 } else { 246 });
        }
        243 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 244 } else { 245 });
        }
        244 => {
            let _ = free(&[l.v66]);
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v28 = l.v502;
            return Some(139);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(236);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v413 = l.v20;
            l.v416 = l.v8;
            l.v405 = ((((((l.v405 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(253);
        }
        253 => {
            l.v68 = 0_i64;
            l.v69 = 0_i64;
            l.v70 = (l.n.wrapping_add(0_i64));
            l.v71 = ((l.n.wrapping_add(1_i64)) as u64);
            l.v72 = (16_i64.wrapping_mul(0_i64));
            return Some(if (0_i64 != 0_i64) { 254 } else { 261 });
        }
        254 => {
            l.v73 = 0_i64;
            return Some(255);
        }
        255 => {
            return Some(if (((l.v68.wrapping_add((l.v73.wrapping_add(8_i64)))) != (l.v71 as i64)) || (bcmp(&[(l.v68.wrapping_add(l.v73)), l.v70, (l.v71 as i64)]) != 0_i64)) { 256 } else { 260 });
        }
        256 => {
            l.v73 = (l.v73 as i64).wrapping_add(16_i64);
            return Some(if (l.v72 == l.v73) { 257 } else { 259 });
        }
        257 => {
            return Some(262);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(255);
        }
        260 => {
            return Some(271);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if (l.v69 == 0_i64) { 263 } else { 264 });
        }
        263 => {
            let _ = sub_16f4262(&[0_i64]);
            l.v68 = 0_i64;
            return Some(264);
        }
        264 => {
            let _ = ((l.v68.wrapping_add(l.v72)), l.v70);
            let _ = ((l.v68.wrapping_add((l.v72.wrapping_add(8_i64)))), (l.v71 as i64));
            let _ = (0_i64, (l.v69.wrapping_add(1_i64)));
            return Some(if (0_i64 >= 2_i64) { 265 } else { 270 });
        }
        265 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.n);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(6_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.src.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), (0_i64.wrapping_add(3_i64)));
            l.v442 = 0_i64;
            l.v443 = l.dest;
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(5_i64)), (0_i64.wrapping_add(3_i64)));
            l.v441 = 566935683073_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 266 } else { 267 });
        }
        266 => {
            let _ = (0_i64, 0_i64);
            return Some(267);
        }
        267 => {
            l.v75 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 268 } else { 269 });
        }
        268 => {
            l.v75 = 0_i64;
            return Some(269);
        }
        269 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v75, l.src]); 0_i64 });
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(if (((l.v405 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v59]) == 0_i64))) { 272 } else { 273 });
        }
        272 => {
            let _ = (0_i64, 1_i64);
            return Some(273);
        }
        273 => {
            l.v8 = l.v416;
            l.v13 = (l.v409 as u64);
            l.v20 = l.v413;
            let _ = (l.v22, (l.v401 as i64));
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) != 2_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(236);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(250);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = sub_6f7570(&[l.v490, l.v520, 0_i64, 4_i64]);
            return Some(if ((l.v490.wrapping_add(0_i64)) != 7_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(219);
        }
        _ => None,
    }
}

// split-helper 8/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part7(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_662810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v60 = l.v491;
            return Some(if (l.v491 != -1_i64) { 282 } else { 286 });
        }
        282 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(191);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v61 = ((l.v493 as i64) as i32);
            l.v62 = l.v492;
            let _ = ((((l.v407.wrapping_add(0_i64)) as u32) as i64), (l.v493 as i64));
            l.v416 = l.v8;
            return Some(if (l.v492 == 0_i64) { 287 } else { 289 });
        }
        287 => {
            return Some(299);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(if (l.v492 == (0_i64.wrapping_add(1_i64))) { 290 } else { 295 });
        }
        290 => {
            l.v63 = l.v60;
            l.v64 = malloc(&[16_i64]);
            return Some(if (l.v64 != 0_i64) { 291 } else { 293 });
        }
        291 => {
            l.v65 = l.v64;
            let _ = ((l.v64.wrapping_add(1_i64)), 1_i64);
            l.v62 = (l.v64.wrapping_add(2_i64));
            l.v492 = l.v62;
            let _ = (l.v65, 2_i64);
            l.v60 = l.v63;
            l.v61 = ((l.v407.wrapping_add(0_i64)) as i32);
            return Some(299);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            let _ = sub_16c986(&[8_i64, 16_i64]);
            return Some(295);
        }
        295 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(191);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            let _ = ((l.v499.wrapping_add(1_i64)), l.v62);
            l.v500 = ((l.v61 as i64) as i32);
            l.v459 = l.v60;
            let _ = ((l.v499.wrapping_add(0_i64)), l.v60);
            let _ = sub_6f7570(&[l.src, l.v499, 0_i64, 6_i64]);
            l.v76 = (sub_6f7690(&[l.v402, l.src]) as f64);
            l.v77 = (l.v76 as i64);
            return Some(if ((l.v76 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 300 } else { 301 });
        }
        300 => {
            l.v77 = 9223372036854775807_i64;
            return Some(301);
        }
        301 => {
            let _ = sub_62cab0(&[l.src]);
            l.v403 = (1_i64 != 0_i64);
            l.v413 = l.v20;
            return Some(if (l.v77 <= 0_i64) { 302 } else { 303 });
        }
        302 => {
            l.v421 = 0_i64;
            l.v86 = 0_i64;
            return Some(396);
        }
        303 => {
            l.v421 = 0_i64;
            l.v78 = 0_i64;
            l.v79 = ((l.v407.wrapping_add(0_i64)) as u32);
            return Some(304);
        }
        304 => {
            l.v81 = (l.v78.wrapping_add(1_i64));
            let _ = sub_662810(&[l.src, l.v459, (l.v79 as i64), l.v78]);
            return Some(if (((!(((l.src.wrapping_add(0_i64)) as u8) as i64)) | ((((l.src.wrapping_add(1_i64)) as u8) as i64) ^ 7_i64)) != 0_i64) { 305 } else { 311 });
        }
        305 => {
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 306 } else { 309 });
        }
        306 => {
            return Some(if ((((l.src.wrapping_add(1_i64)) as u8) as i64) != 7_i64) { 307 } else { 308 });
        }
        307 => {
            let _ = sub_62cab0(&[(l.src.wrapping_add(1_i64))]);
            return Some(308);
        }
        308 => {
            return Some(310);
        }
        309 => {
            let _ = sub_62d220(&[l.src]);
            return Some(310);
        }
        310 => {
            return Some(394);
        }
        311 => {
            l.v82 = (l.src.wrapping_add(2_i64));
            let _ = (l.ptr, (l.src.wrapping_add(3_i64)));
            let _ = sub_6f7570(&[l.dest, (l.src.wrapping_add(2_i64)), 0_i64, 3_i64]);
            l.v80 = (0_i64 as f64);
            return Some(match ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) {
                0_i64 => 313, /* unrecovered variant at 0x6f7d10 */
                1_i64 => 315, /* unrecovered variant at 0x6f7d10 */
                3_i64 => 317, /* unrecovered variant at 0x6f7d10 */
                4_i64 => 319, /* unrecovered variant at 0x6f7d10 */
                6_i64 => 321, /* unrecovered variant at 0x6f7d10 */
                _ => 325, /* unrecovered default arm at 0x6f7d10 */
            });
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(329);
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v80 = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) as f64);
            return Some(329);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v80 = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)) as f64);
            return Some(329);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v80 = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) as f64);
            return Some(329);
        }
        _ => None,
    }
}

// split-helper 9/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part8(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let SBYTE1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_639460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_662810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v84 = (sub_631a50(&[l.n, ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]) as f64);
            l.v85 = (l.n.wrapping_add(1_i64));
            let _ = sub_a05bb0(&[(l.n.wrapping_add(1_i64)), (l.n.wrapping_add(2_i64)), (l.v84 as i64)]);
            return Some(if ((l.n.wrapping_add(0_i64)) != 0_i64) { 322 } else { 323 });
        }
        322 => {
            let _ = ((l.v408.wrapping_add(0_i64)), (l.v80 as i64));
            let _ = free(&[l.v85]);
            l.v80 = (l.v408 as f64);
            return Some(323);
        }
        323 => {
            l.v79 = ((l.v407.wrapping_add(0_i64)) as u32);
            return Some(329);
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v83 = (sub_13d0980(&[l.dest, l.v402]) as i8);
            l.v80 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v83 as i64) == 0_i64) { 326 } else { 327 });
        }
        326 => {
            l.v80 = (0_i64 as f64);
            return Some(327);
        }
        327 => {
            return Some(329);
        }
        328 => {
            return Some(329);
        }
        329 => {
            let _ = ((l.v408.wrapping_add(0_i64)), (l.v80 as i64));
            let _ = sub_62cab0(&[l.dest]);
            return Some(if (l.v82 != 0_i64) { 330 } else { 393 });
        }
        330 => {
            l.v494 = (l.ptr as i128);
            l.v87 = malloc(&[128_i64]);
            return Some(if (l.v87 == 0_i64) { 331 } else { 334 });
        }
        331 => {
            return Some(332);
        }
        332 => {
            let _ = sub_16c973(&[8_i64, 128_i64]);
            return Some(333);
        }
        333 => {
            l.v399 = (sub_16c973(&[8_i64, (l.v434 as i64)]) as f64);
            let _ = sub_172823(&[(l.v399 as i64)]);
            return Some(334);
        }
        334 => {
            let _ = (l.v87, (l.v408.wrapping_add(0_i64)));
            let _ = ((l.v87.wrapping_add(1_i64)), l.v82);
            let _ = ((l.v87.wrapping_add(1_i64)), (l.v494 as i64));
            let _ = ((l.v462.wrapping_add(0_i64)), 0_i64);
            l.v429 = (l.v87 as u64);
            let _ = ((l.v462.wrapping_add(1_i64)), l.v87);
            let _ = ((l.v463 as i64), 1_i64);
            l.v421 = 1_i64;
            return Some(if (l.v81 >= l.v77) { 335 } else { 338 });
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v86 = (l.v462.wrapping_add(1_i64));
            l.v403 = ((if ((l.v462.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(397);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v421 = 1_i64;
            l.v88 = l.src;
            return Some(339);
        }
        339 => {
            return Some(if (2_i64 != 0_i64) { 340 } else { 392 });
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(if true { 342 } else { 381 });
        }
        342 => {
            l.v91 = l.v88;
            l.v92 = 0_i64;
            let _ = sub_662810(&[l.n, l.v459, (l.v79 as i64), l.v92]);
            return Some(if (((!(((l.n.wrapping_add(0_i64)) as u8) as i64)) | ((((l.n.wrapping_add(1_i64)) as u8) as i64) ^ 7_i64)) != 0_i64) { 343 } else { 345 });
        }
        343 => {
            return Some(381);
        }
        344 => {
            return Some(345);
        }
        345 => {
            let _ = ((l.v408.wrapping_add(0_i64)), (l.n.wrapping_add(2_i64)));
            let _ = (l.v516, (l.n.wrapping_add(3_i64)));
            let _ = sub_639460(&[l.dest, (l.n.wrapping_add(2_i64)), 0_i64, 3_i64]);
            l.v93 = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(if ((((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) && (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)) != 0_i64)) { 346 } else { 347 });
        }
        346 => {
            let _ = qmemcpy(&[l.v420, ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64]);
            return Some(354);
        }
        347 => {
            let _ = sub_6490f0(&[l.v91, (l.n.wrapping_add(2_i64)), 0_i64, 3_i64]);
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 348 } else { 349 });
        }
        348 => {
            let _ = qmemcpy(&[l.v420, (l.src.wrapping_add(1_i64)), 0_i64]);
            let _ = sub_62cab0(&[l.ptr]);
            return Some(350);
        }
        349 => {
            let _ = qmemcpy(&[(l.v420.wrapping_add(2_i64)), l.v432, 24_i64]);
            let _ = qmemcpy(&[l.v420, l.ptr, 16_i64]);
            let _ = sub_62d220(&[l.v91]);
            return Some(350);
        }
        350 => {
            return Some(if ((l.v93 as i64) == -1_i64) { 351 } else { 352 });
        }
        351 => {
            let _ = sub_62cab0(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(353);
        }
        352 => {
            let _ = sub_62d220(&[l.dest]);
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v79 = ((l.v407.wrapping_add(0_i64)) as u32);
            l.v89 = (0_i64 as f64);
            return Some(match (((l.v420.wrapping_add(0_i64)) as u8) as i64) {
                0_i64 => 356, /* unrecovered variant at 0x6f7d10 */
                1_i64 => 358, /* unrecovered variant at 0x6f7d10 */
                3_i64 => 360, /* unrecovered variant at 0x6f7d10 */
                4_i64 => 362, /* unrecovered variant at 0x6f7d10 */
                6_i64 => 364, /* unrecovered variant at 0x6f7d10 */
                _ => 368, /* unrecovered default arm at 0x6f7d10 */
            });
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(372);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v89 = (SBYTE1(&[(l.v420.wrapping_add(0_i64))]) as f64);
            return Some(372);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part9(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v89 = ((((l.v420.wrapping_add(1_i64)) as i32) as i64) as f64);
            return Some(372);
        }
        361 => {
            return Some(362);
        }
        362 => {
            l.v89 = ((l.v420.wrapping_add(1_i64)) as f64);
            return Some(372);
        }
        363 => {
            return Some(364);
        }
        364 => {
            l.v95 = (sub_631a50(&[l.v91, (l.v420.wrapping_add(1_i64))]) as f64);
            l.v96 = (l.src.wrapping_add(1_i64));
            let _ = sub_a05bb0(&[(l.src.wrapping_add(1_i64)), (l.src.wrapping_add(2_i64)), (l.v95 as i64)]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 365 } else { 366 });
        }
        365 => {
            l.v410 = ((l.v89 as i64) as f64);
            let _ = free(&[l.v96]);
            l.v89 = ((l.v410 as i64) as f64);
            return Some(366);
        }
        366 => {
            l.v79 = ((l.v407.wrapping_add(0_i64)) as u32);
            return Some(372);
        }
        367 => {
            return Some(368);
        }
        368 => {
            l.v94 = (sub_13d0980(&[l.v420, l.v402]) as i8);
            l.v89 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v94 as i64) == 0_i64) { 369 } else { 370 });
        }
        369 => {
            l.v89 = (0_i64 as f64);
            return Some(370);
        }
        370 => {
            return Some(372);
        }
        371 => {
            return Some(372);
        }
        372 => {
            l.v410 = ((l.v89 as i64) as f64);
            let _ = sub_62cab0(&[l.v420]);
            l.v90 = (l.v408.wrapping_add(0_i64));
            l.v88 = l.v91;
            return Some(if ((l.v408.wrapping_add(0_i64)) == 0_i64) { 373 } else { 375 });
        }
        373 => {
            return Some(387);
        }
        374 => {
            return Some(375);
        }
        375 => {
            l.v480 = (l.v516 as i128);
            l.v97 = l.v421;
            return Some(if (l.v421 == (l.v462.wrapping_add(0_i64))) { 376 } else { 377 });
        }
        376 => {
            let _ = sub_18ae00(&[l.v462, l.v421, 1_i64, 8_i64, 32_i64]);
            l.v90 = (l.v408.wrapping_add(0_i64));
            l.v88 = l.v91;
            l.v429 = ((l.v462.wrapping_add(1_i64)) as u64);
            return Some(377);
        }
        377 => {
            l.v98 = (32_i64.wrapping_mul(l.v97));
            l.v99 = ((l.v429 as i64) as u64);
            let _ = (((l.v429 as i64).wrapping_add(l.v98)), (l.v410 as i64));
            let _ = (((l.v99 as i64).wrapping_add((l.v98.wrapping_add(8_i64)))), l.v90);
            let _ = (((l.v99 as i64).wrapping_add((l.v98.wrapping_add(16_i64)))), (l.v480 as i64));
            l.v421 = (l.v97.wrapping_add(1_i64));
            let _ = ((l.v463 as i64), (l.v97.wrapping_add(1_i64)));
            l.v79 = ((l.v407.wrapping_add(0_i64)) as u32);
            return Some(if (l.v81 >= l.v77) { 378 } else { 380 });
        }
        378 => {
            return Some(336);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(341);
        }
        381 => {
            return Some(if ((((l.n.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 382 } else { 385 });
        }
        382 => {
            return Some(if ((((l.n.wrapping_add(1_i64)) as u8) as i64) != 7_i64) { 383 } else { 384 });
        }
        383 => {
            let _ = sub_62cab0(&[(l.n.wrapping_add(1_i64))]);
            return Some(384);
        }
        384 => {
            l.v88 = l.v91;
            return Some(386);
        }
        385 => {
            let _ = sub_62d220(&[l.n]);
            l.v88 = l.v91;
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(if (l.v77 == l.v81) { 388 } else { 390 });
        }
        388 => {
            return Some(336);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(339);
        }
        391 => {
            return Some(339);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(394);
        }
        394 => {
            l.v78 = l.v81;
            return Some(if (l.v77 != l.v81) { 304 } else { 395 });
        }
        395 => {
            l.v86 = 0_i64;
            return Some(396);
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v467 = 0_i64;
            l.v468 = (8_i64 as u64);
            l.v469 = 0_i64;
            let _ = (l.v22, (l.v401 as i64));
            l.v458 = l.v86;
            return Some(if ((l.v434 as i64) != 0_i64) { 398 } else { 453 });
        }
        398 => {
            l.v100 = ((l.v401 as i64).wrapping_add(1_i64));
            let _ = ((l.v407.wrapping_add(0_i64)), (l.v86.wrapping_sub(32_i64)));
            let _ = ((l.v410 as i64), (32_i64.wrapping_mul(l.v421)));
            l.v428 = (8_i64 as u64);
            let _ = ((l.v408.wrapping_add(0_i64)), 0_i64);
            l.v429 = (-9223372036854775808_i64 as u64);
            l.v101 = (0_i64 as u64);
            l.v424 = ((l.v401 as i64).wrapping_add(1_i64));
            return Some(399);
        }
        399 => {
            l.v102 = (((l.v429 as i64) ^ ((l.v405 as i64).wrapping_add((40_i64.wrapping_mul((l.v101 as i64)))))) as u64);
            return Some(if ((l.v102 as i64) >= 10_i64) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part10(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v102 = (5_i64 as u64);
            return Some(401);
        }
        401 => {
            l.v103 = (0_i64 as i128);
            l.v104 = (((l.v405 as i64).wrapping_add((40_i64.wrapping_mul((l.v101 as i64))))) as u64);
            return Some(match (l.v102 as i64) {
                0_i64 => 403, /* unrecovered variant at 0x6f7d10 */
                _ => 421, /* unrecovered default arm at 0x6f7d10 */
            });
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v103 = (0_i64 as i128);
            return Some(423);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v103 = (0_i64 as i128);
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), ((l.v104 as i64).wrapping_add(8_i64)));
            return Some(423);
        }
        406 => {
            return Some(407);
        }
        407 => {
            l.v105 = (((l.v104 as i64).wrapping_add(16_i64)) as u64);
            return Some(if (((l.v104 as i64).wrapping_add(8_i64)) != 0_i64) { 408 } else { 409 });
        }
        408 => {
            l.v103 = (0_i64 as i128);
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), (l.v105 as i64));
            return Some(410);
        }
        409 => {
            l.v108 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v105 as i64), 0_i64]), 0_i64]) as i128);
            l.v103 = (_mm_unpackhi_pd(&[(l.v108 as i64), (l.v108 as i64)]) as i128);
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), (((l.v103 as i64).wrapping_add(0_i64)).wrapping_add(((l.v108 as i64).wrapping_add(0_i64)))));
            return Some(410);
        }
        410 => {
            return Some(423);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v103 = (((l.v104 as i64).wrapping_add(8_i64)) as i128);
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), (l.v103 as i64));
            return Some(423);
        }
        413 => {
            return Some(414);
        }
        414 => {
            l.v103 = (((l.v104 as i64).wrapping_add(8_i64)) as i128);
            return Some(423);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(if (((l.v405 as i64).wrapping_add((40_i64.wrapping_mul((l.v101 as i64))))) == -1_i64) { 417 } else { 418 });
        }
        417 => {
            l.v106 = ((l.v104 as i64).wrapping_add(16_i64));
            l.v107 = ((l.v104 as i64).wrapping_add(24_i64));
            return Some(419);
        }
        418 => {
            l.v106 = 1_i64;
            l.v107 = 0_i64;
            return Some(419);
        }
        419 => {
            let _ = sub_a05bb0(&[l.v106, l.v107, 0_i64]);
            return Some(423);
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(423);
        }
        422 => {
            return Some(423);
        }
        423 => {
            l.v109 = ((l.v410 as i64) as f64);
            l.v110 = (l.v407.wrapping_add(0_i64));
            return Some(424);
        }
        424 => {
            return Some(if ((l.v109 as i64) == ((0.0_f64).to_bits() as i64)) { 425 } else { 427 });
        }
        425 => {
            return Some(451);
        }
        426 => {
            return Some(427);
        }
        427 => {
            l.v111 = ((l.v110.wrapping_add(4_i64)) as f64);
            l.v110 = (l.v110 as i64).wrapping_add(32_i64);
            let _ = ((l.v109 as i64), 32_i64);
            return Some(if ((l.v111 as i64) != ((l.v103 as i64).wrapping_add(0_i64))) { 424 } else { 428 });
        }
        428 => {
            l.v112 = (l.v110.wrapping_add(1_i64));
            return Some(if (l.v112 != -1_i64) { 429 } else { 433 });
        }
        429 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 430 } else { 432 });
        }
        430 => {
            return Some(191);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            l.v113 = ((l.v110.wrapping_add(6_i64)) as i32);
            l.v114 = ((l.v110.wrapping_add(2_i64)) as u64);
            l.v474 = ((l.v103 as i64) as i128);
            return Some(if ((l.v114 as i64) != 0_i64) { 434 } else { 444 });
        }
        434 => {
            return Some(if ((l.v114 as i64) == 1_i64) { 435 } else { 439 });
        }
        435 => {
            l.v115 = malloc(&[16_i64]);
            return Some(if (l.v115 == 0_i64) { 436 } else { 438 });
        }
        436 => {
            return Some(294);
        }
        437 => {
            return Some(438);
        }
        438 => {
            l.v116 = l.v115;
            let _ = ((l.v115.wrapping_add(1_i64)), 1_i64);
            l.v114 = ((l.v115.wrapping_add(2_i64)) as u64);
            let _ = ((l.v110.wrapping_add(2_i64)), (l.v114 as i64));
            let _ = (l.v116, 2_i64);
            return Some(443);
        }
        439 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part11(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63f3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fed00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ff7b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ffab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a65300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(191);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            let _ = ((l.n.wrapping_add(0_i64)), l.v112);
            let _ = ((l.n.wrapping_add(1_i64)), (l.v114 as i64));
            let _ = ((((l.n.wrapping_add(2_i64)) as u32) as i64), (l.v113 as i64));
            let _ = sub_6f7570(&[l.src, l.n, 0_i64, 4_i64]);
            let _ = sub_6f7570(&[(l.src.wrapping_add(5_i64)), l.n, 0_i64, 5_i64]);
            let _ = sub_6f7570(&[l.v442, l.n, 0_i64, 4_i64]);
            let _ = sub_6f7570(&[l.v444, l.n, 0_i64, 12_i64]);
            let _ = sub_6f7570(&[l.v445, l.n, 0_i64, 8_i64]);
            let _ = sub_6f7570(&[l.v446, l.n, 0_i64, 8_i64]);
            let _ = sub_6f7570(&[l.v447, l.n, 0_i64, 10_i64]);
            let _ = sub_6f7570(&[l.v448, l.n, 0_i64, 10_i64]);
            let _ = sub_6f7570(&[l.v449, l.n, 0_i64, 10_i64]);
            let _ = memcpy(&[l.dest, l.src, 360_i64]);
            l.v117 = (l.v408.wrapping_add(0_i64));
            return Some(if ((l.v408.wrapping_add(0_i64)) == l.v467) { 445 } else { 446 });
        }
        445 => {
            let _ = sub_18d240(&[l.v467]);
            l.v428 = ((l.v468 as i64) as u64);
            l.v117 = (l.v408.wrapping_add(0_i64));
            return Some(446);
        }
        446 => {
            l.v118 = (376_i64.wrapping_mul(l.v117));
            l.v119 = ((l.v428 as i64) as u64);
            let _ = (((l.v428 as i64).wrapping_add((376_i64.wrapping_mul(l.v117)))), (l.v101 as i64));
            l.v120 = l.v117;
            let _ = memcpy(&[((l.v119 as i64).wrapping_add(((376_i64.wrapping_mul(l.v117)).wrapping_add(8_i64)))), l.dest, 360_i64]);
            let _ = (((l.v119 as i64).wrapping_add((l.v118.wrapping_add(368_i64)))), ((l.v474 as i64).wrapping_add(0_i64)));
            let _ = ((l.v408.wrapping_add(0_i64)), (l.v120.wrapping_add(1_i64)));
            l.v469 = (l.v120.wrapping_add(1_i64));
            let _ = sub_13cdfd0(&[l.n]);
            return Some(if (l.v112 != -1_i64) { 447 } else { 450 });
        }
        447 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 448 } else { 449 });
        }
        448 => {
            let _ = free(&[l.v112]);
            return Some(449);
        }
        449 => {
            return Some(450);
        }
        450 => {
            l.v100 = l.v424;
            return Some(451);
        }
        451 => {
            l.v101 = ((l.v101 as i64).wrapping_add(l.v100) as u64);
            return Some(if ((l.v101 as i64) < (l.v434 as i64)) { 399 } else { 452 });
        }
        452 => {
            l.v121 = (l.v468 as i64);
            l.v13 = (l.v409 as u64);
            let _ = (l.v22, (l.v401 as i64));
            l.v122 = (l.v408.wrapping_add(0_i64));
            return Some(454);
        }
        453 => {
            l.v121 = 8_i64;
            l.v122 = 0_i64;
            return Some(454);
        }
        454 => {
            let _ = sub_6f7570(&[l.v516, l.v471, 0_i64, 6_i64]);
            let _ = ((l.v511.wrapping_add(0_i64)), l.v516);
            let _ = ((l.v511.wrapping_add(1_i64)), l.v402);
            let _ = ((l.v494 as i64), l.v501);
            let _ = (((l.v494 as i64).wrapping_add(1_i64)), l.v402);
            l.v495 = (l.v404 as i64);
            l.v496 = l.v523;
            let _ = ((l.v506.wrapping_add(0_i64)), (l.v400 as i64));
            let _ = ((l.v506.wrapping_add(1_i64)), l.v402);
            let _ = ((l.v506.wrapping_add(2_i64)), l.v511);
            let _ = ((l.v433.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v433.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v433.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v461.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v461.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v461.wrapping_add(2_i64)), 0_i64);
            l.v436 = (1_i64 as i32);
            return Some(if (l.v122 == 0_i64) { 455 } else { 457 });
        }
        455 => {
            let _ = ((l.v461.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v407.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v125 = 0_i64;
            return Some(560);
        }
        456 => {
            return Some(457);
        }
        457 => {
            l.v123 = (376_i64.wrapping_mul(l.v122));
            l.v124 = (l.v121.wrapping_add(48_i64));
            let _ = ((l.v407.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v125 = 0_i64;
            l.v126 = 0_i64;
            l.v428 = (-9223372036854775808_i64 as u64);
            l.v127 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(458);
        }
        458 => {
            l.v410 = ((l.v127 as i64) as f64);
            l.v429 = (l.v123 as u64);
            let _ = ((l.src.wrapping_add(0_i64)), (l.v436 as i64));
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v457, 0_i64, l.src]);
            return Some(if (sub_6fed00(&[l.v506, (l.v124.wrapping_sub(40_i64)), 0_i64, l.v457]) == 0_i64) { 459 } else { 463 });
        }
        459 => {
            let _ = (l.v430, -1_i64);
            return Some(if ((l.v457.wrapping_add(0_i64)) != 0_i64) { 460 } else { 461 });
        }
        460 => {
            let _ = free(&[(l.v457.wrapping_add(1_i64))]);
            return Some(461);
        }
        461 => {
            let _ = (l.v22, (l.v401 as i64));
            l.v13 = (l.v409 as u64);
            return Some(628);
        }
        462 => {
            return Some(463);
        }
        463 => {
            let _ = (((l.v474 as i64).wrapping_add(0_i64)), (l.v124.wrapping_sub(40_i64)));
            let _ = ((l.v420.wrapping_add(0_i64)), sub_6ff7b0(&[(l.v494 as i64), (l.v124.wrapping_sub(40_i64))]));
            let _ = ((l.v420.wrapping_add(1_i64)), (l.v128 as i64));
            let _ = ((l.v408.wrapping_add(0_i64)), l.v124);
            let _ = sub_63f3d0(&[l.src, l.v124]);
            return Some(if (((l.v426 as i64) != 0_i64) && ((sub_6fe610(&[l.v402, l.src]) != 0_i64) && ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 6_i64))) { 464 } else { 467 });
        }
        464 => {
            let _ = sub_6fe830(&[l.dest, l.v402, l.src]);
            l.v129 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = sub_a65300(&[l.n, ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            l.v130 = (l.v407.wrapping_add(0_i64));
            l.v131 = ((l.v410 as i64) as f64);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 465 } else { 466 });
        }
        465 => {
            let _ = free(&[l.v129]);
            return Some(466);
        }
        466 => {
            return Some(468);
        }
        467 => {
            let _ = sub_6fe830(&[l.n, l.v402, l.src]);
            l.v130 = (l.v407.wrapping_add(0_i64));
            l.v131 = ((l.v410 as i64) as f64);
            return Some(468);
        }
        468 => {
            l.v132 = (((l.v474 as i64).wrapping_add(0_i64)) as f64);
            let _ = sub_62cab0(&[l.src]);
            let _ = sub_6ffab0(&[l.dest, (l.v400 as i64), l.v402, (l.v132 as i64)]);
            let _ = ((l.src.wrapping_add(0_i64)), l.v420);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), l.n);
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(4_i64)), l.dest);
            let _ = ((l.src.wrapping_add(5_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, l.src]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 469 } else { 470 });
        }
        469 => {
            let _ = free(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(470);
        }
        470 => {
            return Some(if ((l.n.wrapping_add(0_i64)) != 0_i64) { 471 } else { 472 });
        }
        471 => {
            let _ = free(&[(l.n.wrapping_add(1_i64))]);
            return Some(472);
        }
        472 => {
            l.v133 = (l.ptr.wrapping_add(0_i64));
            l.v134 = (l.ptr.wrapping_add(1_i64));
            l.v135 = ((l.v432.wrapping_add(0_i64)) as u64);
            l.v136 = (l.v457.wrapping_add(2_i64));
            return Some(if ((l.v432.wrapping_add(0_i64)) > ((l.v457.wrapping_add(0_i64)).wrapping_sub((l.v457.wrapping_add(2_i64))))) { 473 } else { 474 });
        }
        473 => {
            let _ = sub_18ae00(&[l.v457, (l.v457.wrapping_add(2_i64)), (l.v432.wrapping_add(0_i64)), 1_i64, 1_i64]);
            l.v136 = (l.v457.wrapping_add(2_i64));
            return Some(478);
        }
        474 => {
            return Some(if ((l.v432.wrapping_add(0_i64)) == 0_i64) { 475 } else { 477 });
        }
        475 => {
            return Some(479);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(478);
        }
        478 => {
            let _ = memcpy(&[(l.v136.wrapping_add((l.v457.wrapping_add(1_i64)))), l.v134, (l.v135 as i64)]);
            return Some(479);
        }
        479 => {
            l.v137 = (l.v136.wrapping_add((l.v135 as i64)));
            let _ = ((l.v457.wrapping_add(2_i64)), l.v137);
            return Some(if (l.v133 != 0_i64) { 480 } else { 481 });
        }
        _ => None,
    }
}

// split-helper 13/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part12(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let log = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pow = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53cb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = free(&[l.v134]);
            return Some(481);
        }
        481 => {
            l.v138 = ((((l.v408.wrapping_add(0_i64)).wrapping_sub(6_i64)).wrapping_add(1_i64)) as u64);
            l.v139 = (0_i64 as i128);
            return Some(if ((l.v138 as i64) < (l.v434 as i64)) { 482 } else { 507 });
        }
        482 => {
            l.v140 = (((l.v405 as i64).wrapping_add((40_i64.wrapping_mul((l.v138 as i64))))) as u64);
            l.v141 = (((l.v428 as i64) ^ (l.v140 as i64)) as u64);
            return Some(if ((l.v141 as i64) >= 10_i64) { 483 } else { 484 });
        }
        483 => {
            l.v141 = (5_i64 as u64);
            return Some(484);
        }
        484 => {
            l.v139 = (0_i64 as i128);
            return Some(match (l.v141 as i64) {
                0_i64 => 486, /* unrecovered variant at 0x6f7d10 */
                _ => 504, /* unrecovered default arm at 0x6f7d10 */
            });
        }
        485 => {
            return Some(486);
        }
        486 => {
            l.v139 = (0_i64 as i128);
            return Some(506);
        }
        487 => {
            return Some(488);
        }
        488 => {
            l.v139 = (0_i64 as i128);
            let _ = (((l.v139 as i64).wrapping_add(0_i64)), ((l.v140 as i64).wrapping_add(8_i64)));
            return Some(506);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v142 = (((l.v140 as i64).wrapping_add(16_i64)) as u64);
            return Some(if (((l.v140 as i64).wrapping_add(8_i64)) != 0_i64) { 491 } else { 492 });
        }
        491 => {
            l.v139 = (0_i64 as i128);
            let _ = (((l.v139 as i64).wrapping_add(0_i64)), (l.v142 as i64));
            return Some(493);
        }
        492 => {
            l.v145 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v142 as i64), 0_i64]), 0_i64]) as i128);
            l.v139 = (_mm_unpackhi_pd(&[(l.v145 as i64), (l.v145 as i64)]) as i128);
            let _ = (((l.v139 as i64).wrapping_add(0_i64)), (((l.v139 as i64).wrapping_add(0_i64)).wrapping_add(((l.v145 as i64).wrapping_add(0_i64)))));
            return Some(493);
        }
        493 => {
            return Some(506);
        }
        494 => {
            return Some(495);
        }
        495 => {
            l.v139 = (((l.v140 as i64).wrapping_add(8_i64)) as i128);
            let _ = (((l.v139 as i64).wrapping_add(0_i64)), (l.v139 as i64));
            return Some(506);
        }
        496 => {
            return Some(497);
        }
        497 => {
            l.v139 = (((l.v140 as i64).wrapping_add(8_i64)) as i128);
            return Some(506);
        }
        498 => {
            return Some(499);
        }
        499 => {
            return Some(if ((l.v140 as i64) == -1_i64) { 500 } else { 501 });
        }
        500 => {
            l.v143 = ((l.v140 as i64).wrapping_add(16_i64));
            l.v144 = ((l.v140 as i64).wrapping_add(24_i64));
            return Some(502);
        }
        501 => {
            l.v143 = 1_i64;
            l.v144 = 0_i64;
            return Some(502);
        }
        502 => {
            let _ = (((l.v139 as i64).wrapping_add(0_i64)), sub_a05bb0(&[l.v143, l.v144, 0_i64]));
            return Some(506);
        }
        503 => {
            return Some(504);
        }
        504 => {
            return Some(506);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(if (((l.v139 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 508 } else { 509 });
        }
        508 => {
            l.v139 = (0_i64 as i128);
            return Some(509);
        }
        509 => {
            let _ = (l.v407, (l.v139 as i64));
            l.v146 = (log(&[fabs(&[((l.v139 as i64).wrapping_add(0_i64))])]) as f64);
            l.v153 = (sub_1fa22b0(&[l.v149, l.v150, l.v147, l.v148, l.v151, l.v152, ({ let _d = ((6.907755278982137_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v146 as i64).wrapping_div(_d) } })]) as f64);
            return Some(if (((l.v153 as i64) < ((1.0_f64).to_bits() as i64)) || ((l.v153 as i64) > ((3.0_f64).to_bits() as i64))) { 510 } else { 511 });
        }
        510 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.src.wrapping_add(2_i64)), 0_i64);
            let _ = sub_a07480(&[l.src, l.v407]);
            let _ = qmemcpy(&[l.n, l.src, 24_i64]);
            return Some(521);
        }
        511 => {
            l.v154 = 0_i64;
            return Some(if ((l.v153 as i64) >= ((0.0_f64).to_bits() as i64)) { 512 } else { 513 });
        }
        512 => {
            l.v154 = (l.v153 as i64);
            return Some(513);
        }
        513 => {
            return Some(if ((l.v153 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 514 } else { 515 });
        }
        514 => {
            l.v154 = -1_i64;
            return Some(515);
        }
        515 => {
            let _ = ((l.src.wrapping_add(0_i64)), 468151435371_i64);
            let _ = ((((l.src.wrapping_add(1_i64)) as u32) as i64), 98_i64);
            l.v155 = (l.v154.wrapping_sub(1_i64));
            return Some(if ((l.v154.wrapping_sub(1_i64)) > 2_i64) { 516 } else { 518 });
        }
        516 => {
            return Some(88);
        }
        517 => {
            return Some(518);
        }
        518 => {
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), ((l.v439 as i64).wrapping_add((l.v154.wrapping_add(1_i64)))));
            l.v156 = (pow(&[((1000.0_f64).to_bits() as i64), (l.v153 as i64)]) as f64);
            let _ = sub_a53cb0(&[l.dest, 2_i64, ({ let _d = (l.v156 as i64); if _d == 0 { 0_i64 } else { l.v407.wrapping_div(_d) } })]);
            let _ = ((l.src.wrapping_add(0_i64)), l.dest);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), l.ptr);
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.n, 0_i64, l.src]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 519 } else { 520 });
        }
        519 => {
            let _ = free(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part13(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.n);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, l.dest]);
            return Some(if ((l.n.wrapping_add(0_i64)) != 0_i64) { 522 } else { 523 });
        }
        522 => {
            let _ = free(&[(l.n.wrapping_add(1_i64))]);
            return Some(523);
        }
        523 => {
            l.v157 = (l.src.wrapping_add(0_i64));
            l.v158 = (l.src.wrapping_add(1_i64));
            l.v159 = ((l.src.wrapping_add(2_i64)) as u64);
            return Some(if ((l.src.wrapping_add(2_i64)) > ((l.v457.wrapping_add(0_i64)).wrapping_sub(l.v137))) { 524 } else { 525 });
        }
        524 => {
            let _ = sub_18ae00(&[l.v457, l.v137, (l.src.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v137 = (l.v457.wrapping_add(2_i64));
            return Some(529);
        }
        525 => {
            return Some(if ((l.src.wrapping_add(2_i64)) == 0_i64) { 526 } else { 528 });
        }
        526 => {
            return Some(530);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(529);
        }
        529 => {
            let _ = memcpy(&[(l.v137.wrapping_add((l.v457.wrapping_add(1_i64)))), l.v158, (l.v159 as i64)]);
            return Some(530);
        }
        530 => {
            l.v160 = (l.v137.wrapping_add((l.v159 as i64)));
            let _ = ((l.v457.wrapping_add(2_i64)), l.v160);
            return Some(if (l.v157 != 0_i64) { 531 } else { 532 });
        }
        531 => {
            let _ = free(&[l.v158]);
            return Some(532);
        }
        532 => {
            l.v13 = (l.v409 as u64);
            return Some(if (((l.v433.wrapping_add(0_i64)).wrapping_sub((l.v131 as i64))) <= 23_i64) { 533 } else { 534 });
        }
        533 => {
            let _ = sub_18ae00(&[l.v433, (l.v131 as i64), 24_i64, 1_i64, 1_i64]);
            l.v130 = (l.v433.wrapping_add(1_i64));
            l.v131 = ((l.v433.wrapping_add(2_i64)) as f64);
            return Some(534);
        }
        534 => {
            let _ = qmemcpy(&[(l.v130.wrapping_add((l.v131 as i64))), ("<div class='leaderItem'>".as_ptr() as i64), 24_i64]);
            l.v161 = ((l.v131 as i64).wrapping_add(24_i64));
            let _ = ((l.v433.wrapping_add(2_i64)), l.v161);
            l.v162 = (l.v457.wrapping_add(1_i64));
            l.v163 = (l.v433.wrapping_add(0_i64));
            return Some(if (l.v160 > ((l.v433.wrapping_add(0_i64)).wrapping_sub(l.v161))) { 535 } else { 536 });
        }
        535 => {
            l.v169 = (l.v457.wrapping_add(1_i64));
            let _ = sub_18ae00(&[l.v433, l.v161, l.v160, 1_i64, 1_i64]);
            l.v162 = l.v169;
            l.v163 = (l.v433.wrapping_add(0_i64));
            l.v161 = (l.v433.wrapping_add(2_i64));
            return Some(540);
        }
        536 => {
            return Some(if (l.v160 == 0_i64) { 537 } else { 539 });
        }
        537 => {
            return Some(541);
        }
        538 => {
            return Some(539);
        }
        539 => {
            return Some(540);
        }
        540 => {
            let _ = memcpy(&[(l.v161.wrapping_add((l.v433.wrapping_add(1_i64)))), l.v162, l.v160]);
            return Some(541);
        }
        541 => {
            l.v164 = (l.v160.wrapping_add(l.v161));
            let _ = ((l.v433.wrapping_add(2_i64)), l.v164);
            return Some(if ((l.v163.wrapping_sub(l.v164)) <= 5_i64) { 542 } else { 543 });
        }
        542 => {
            let _ = sub_18ae00(&[l.v433, l.v164, 6_i64, 1_i64, 1_i64]);
            l.v164 = (l.v433.wrapping_add(2_i64));
            return Some(543);
        }
        543 => {
            l.v165 = (l.v408.wrapping_add(0_i64));
            l.v166 = (l.v433.wrapping_add(1_i64));
            let _ = ((l.v164.wrapping_add(((l.v433.wrapping_add(1_i64)).wrapping_add(4_i64)))), 15990_i64);
            let _ = ((l.v407.wrapping_add(0_i64)), l.v166);
            let _ = ((l.v164.wrapping_add(l.v166)), 1768173372_i64);
            let _ = ((l.v127 as i64), (l.v164.wrapping_add(6_i64)));
            let _ = ((l.v433.wrapping_add(2_i64)), (l.v127 as i64));
            l.v167 = (l.v461.wrapping_add(2_i64));
            return Some(if ((l.v461.wrapping_add(2_i64)) == (l.v461.wrapping_add(0_i64))) { 544 } else { 545 });
        }
        544 => {
            let _ = sub_224400(&[l.v461]);
            return Some(545);
        }
        545 => {
            l.v125 = (l.v461.wrapping_add(1_i64));
            let _ = qmemcpy(&[((l.v461.wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul(l.v167)))), l.v457, 24_i64]);
            l.v126 = (l.v167.wrapping_add(1_i64));
            let _ = ((l.v461.wrapping_add(2_i64)), l.v126);
            l.v168 = (((l.v436 as i64).wrapping_add(1_i64)) as i32);
            l.v436 = ((l.v168 as i64) as i32);
            return Some(if ((l.v168 as i64) > 10_i64) { 546 } else { 548 });
        }
        546 => {
            return Some(675);
        }
        547 => {
            return Some(548);
        }
        548 => {
            l.v124 = (l.v165.wrapping_add(376_i64));
            l.v123 = ((l.v429 as i64).wrapping_sub(376_i64));
            return Some(if ((l.v429 as i64) != 376_i64) { 458 } else { 549 });
        }
        549 => {
            return Some(if ((l.v168 as i64) > 1_i64) { 550 } else { 552 });
        }
        550 => {
            return Some(675);
        }
        551 => {
            return Some(552);
        }
        552 => {
            let _ = ((l.v461.wrapping_add(2_i64)), 0_i64);
            return Some(if (l.v126 != 0_i64) { 553 } else { 558 });
        }
        553 => {
            l.v176 = (l.v125.wrapping_add(1_i64));
            let _ = (l.v22, (l.v401 as i64));
            return Some(554);
        }
        554 => {
            return Some(if ((l.v176.wrapping_sub(1_i64)) != 0_i64) { 555 } else { 556 });
        }
        555 => {
            return Some(556);
        }
        556 => {
            l.v176 = (l.v176 as i64).wrapping_add(3_i64);
            l.v126 = (l.v126 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v126 != 0_i64) { 554 } else { 557 });
        }
        557 => {
            return Some(559);
        }
        558 => {
            let _ = (l.v22, (l.v401 as i64));
            return Some(559);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part14(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62e830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            let _ = sub_6f7570(&[l.ptr, l.v451, 0_i64, 4_i64]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 7_i64) { 561 } else { 564 });
        }
        561 => {
            let _ = sub_6fe390(&[0_i64]);
            let _ = (l.v430, -1_i64);
            return Some(562);
        }
        562 => {
            l.v126 = 0_i64;
            return Some(627);
        }
        563 => {
            return Some(564);
        }
        564 => {
            let _ = sub_62e830(&[l.src, (l.ptr.wrapping_add(1_i64)), 0_i64, 1_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 565 } else { 567 });
        }
        565 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_653e60(&[l.src]);
            return Some(569);
        }
        566 => {
            return Some(567);
        }
        567 => {
            let _ = qmemcpy(&[l.dest, (l.src.wrapping_add(1_i64)), 24_i64]);
            l.v177 = (l.src.wrapping_add(1_i64));
            return Some(if ((l.src.wrapping_add(1_i64)) == 0_i64) { 568 } else { 660 });
        }
        568 => {
            return Some(569);
        }
        569 => {
            let _ = ((l.v420.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v420.wrapping_add(1_i64)), 17_i64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 570 } else { 574 });
        }
        570 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 571 } else { 573 });
        }
        571 => {
            return Some(576);
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(589);
        }
        574 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 575 } else { 588 });
        }
        575 => {
            return Some(576);
        }
        576 => {
            return Some(if (0_i64 != 0_i64) { 577 } else { 586 });
        }
        577 => {
            return Some(578);
        }
        578 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v170]) == 0_i64)) { 579 } else { 580 });
        }
        579 => {
            let _ = (0_i64, 1_i64);
            return Some(580);
        }
        580 => {
            return Some(581);
        }
        581 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) != 2_i64) { 582 } else { 584 });
        }
        582 => {
            return Some(618);
        }
        583 => {
            return Some(584);
        }
        584 => {
            return Some(655);
        }
        585 => {
            return Some(586);
        }
        586 => {
            l.v405 = ((((((l.v405 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(596);
        }
        587 => {
            return Some(588);
        }
        588 => {
            return Some(589);
        }
        589 => {
            l.v405 = ((((((l.v405 as i64) >> 32) << 32) | ((sub_220540(&[l.v170]) as u32) as i64))) as u64);
            return Some(if (0_i64 != 0_i64) { 590 } else { 595 });
        }
        590 => {
            l.v13 = (l.v409 as u64);
            let _ = (l.v22, (l.v401 as i64));
            return Some(if ((l.v405 as i64) == 0_i64) { 591 } else { 593 });
        }
        591 => {
            return Some(581);
        }
        592 => {
            return Some(593);
        }
        593 => {
            return Some(578);
        }
        594 => {
            return Some(595);
        }
        595 => {
            l.v398 = ((l.v405 as i64) as i32);
            l.v398 = ((((((l.v398 as i64) >> 8) << 8) | ((((l.v405 as i64) ^ 1_i64) as u8) as i64))) as i32);
            l.v405 = ((((((l.v405 as i64) >> 32) << 32) | (((l.v398 as i64) as u32) as i64))) as u64);
            return Some(596);
        }
        596 => {
            l.v180 = 0_i64;
            l.v181 = 0_i64;
            l.v182 = (l.v420.wrapping_add(0_i64));
            l.v183 = ((l.v420.wrapping_add(1_i64)) as u64);
            l.v184 = (16_i64.wrapping_mul(0_i64));
            return Some(if (0_i64 != 0_i64) { 597 } else { 604 });
        }
        597 => {
            l.v185 = 0_i64;
            return Some(598);
        }
        598 => {
            return Some(if (((l.v180.wrapping_add((l.v185.wrapping_add(8_i64)))) != (l.v183 as i64)) || (bcmp(&[(l.v180.wrapping_add(l.v185)), l.v182, (l.v183 as i64)]) != 0_i64)) { 599 } else { 603 });
        }
        599 => {
            l.v185 = (l.v185 as i64).wrapping_add(16_i64);
            return Some(if (l.v184 == l.v185) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part15(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16f4262 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ffce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(605);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(598);
        }
        603 => {
            return Some(614);
        }
        604 => {
            return Some(605);
        }
        605 => {
            return Some(if (l.v181 == 0_i64) { 606 } else { 607 });
        }
        606 => {
            let _ = sub_16f4262(&[0_i64]);
            l.v180 = 0_i64;
            return Some(607);
        }
        607 => {
            let _ = ((l.v180.wrapping_add(l.v184)), l.v182);
            let _ = ((l.v180.wrapping_add((l.v184.wrapping_add(8_i64)))), (l.v183 as i64));
            let _ = (0_i64, (l.v181.wrapping_add(1_i64)));
            return Some(if (0_i64 >= 2_i64) { 608 } else { 613 });
        }
        608 => {
            let _ = ((l.n.wrapping_add(0_i64)), l.v420);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(6_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.src.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), (0_i64.wrapping_add(3_i64)));
            l.v442 = 0_i64;
            l.v443 = l.n;
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(5_i64)), (0_i64.wrapping_add(3_i64)));
            l.v441 = 566935683073_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 609 } else { 610 });
        }
        609 => {
            let _ = (0_i64, 0_i64);
            return Some(610);
        }
        610 => {
            l.v187 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 611 } else { 612 });
        }
        611 => {
            l.v187 = 0_i64;
            return Some(612);
        }
        612 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v187, l.src]); 0_i64 });
            return Some(613);
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(if (((l.v405 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v170]) == 0_i64))) { 615 } else { 616 });
        }
        615 => {
            let _ = (0_i64, 1_i64);
            return Some(616);
        }
        616 => {
            l.v13 = (l.v409 as u64);
            let _ = (l.v22, (l.v401 as i64));
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) != 2_i64) { 617 } else { 654 });
        }
        617 => {
            return Some(618);
        }
        618 => {
            l.v171 = ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 619 } else { 625 });
        }
        619 => {
            return Some(620);
        }
        620 => {
            let _ = sub_13cdfd0(&[l.dest]);
            return Some(if (l.v171 != -1_i64) { 621 } else { 624 });
        }
        621 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 622 } else { 623 });
        }
        622 => {
            let _ = free(&[l.v171]);
            return Some(623);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(626);
        }
        626 => {
            let _ = (l.v430, -1_i64);
            l.v125 = (l.v461.wrapping_add(1_i64));
            l.v126 = (l.v461.wrapping_add(2_i64));
            return Some(627);
        }
        627 => {
            let _ = sub_62cab0(&[l.ptr]);
            return Some(628);
        }
        628 => {
            return Some(if (l.v126 != 0_i64) { 629 } else { 634 });
        }
        629 => {
            l.v172 = (l.v125.wrapping_add(1_i64));
            return Some(630);
        }
        630 => {
            return Some(if ((l.v172.wrapping_sub(1_i64)) != 0_i64) { 631 } else { 632 });
        }
        631 => {
            return Some(632);
        }
        632 => {
            l.v172 = (l.v172 as i64).wrapping_add(3_i64);
            l.v126 = (l.v126 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v126 != 0_i64) { 630 } else { 633 });
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(if ((l.v461.wrapping_add(0_i64)) != 0_i64) { 635 } else { 636 });
        }
        635 => {
            let _ = free(&[l.v125]);
            return Some(636);
        }
        636 => {
            l.v8 = l.v416;
            l.v20 = l.v413;
            return Some(if ((l.v433.wrapping_add(0_i64)) != 0_i64) { 637 } else { 638 });
        }
        637 => {
            let _ = free(&[(l.v407.wrapping_add(0_i64))]);
            return Some(638);
        }
        638 => {
            let _ = sub_62cab0(&[l.v516]);
            let _ = sub_6ffce0(&[l.v467]);
            return Some(if (l.v421 != 0_i64) { 639 } else { 646 });
        }
        639 => {
            l.v173 = (l.v458.wrapping_add(8_i64));
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part16(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62e830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ba9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fea10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7004f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            let _ = sub_13cdfd0(&[l.v173]);
            l.v174 = l.v173;
            return Some(if (l.v173 != -1_i64) { 641 } else { 644 });
        }
        641 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 642 } else { 643 });
        }
        642 => {
            let _ = free(&[l.v174]);
            return Some(643);
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v173 = (l.v173 as i64).wrapping_add(4_i64);
            l.v421 = (l.v421 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v421 != 0_i64) { 640 } else { 645 });
        }
        645 => {
            return Some(646);
        }
        646 => {
            return Some(if (!((l.v403 as i64) != 0_i64)) { 647 } else { 648 });
        }
        647 => {
            let _ = free(&[l.v458]);
            return Some(648);
        }
        648 => {
            let _ = sub_13cdfd0(&[l.v499]);
            l.v175 = l.v459;
            return Some(if (l.v459 != -1_i64) { 649 } else { 652 });
        }
        649 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 650 } else { 651 });
        }
        650 => {
            let _ = free(&[l.v175]);
            return Some(651);
        }
        651 => {
            return Some(652);
        }
        652 => {
            return Some(237);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(655);
        }
        655 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            l.v171 = ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 656 } else { 658 });
        }
        656 => {
            return Some(620);
        }
        657 => {
            return Some(658);
        }
        658 => {
            return Some(626);
        }
        659 => {
            return Some(660);
        }
        660 => {
            let _ = (((l.v480 as i64).wrapping_add(1_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (l.v481, ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = ((l.v480 as i64), (l.src.wrapping_add(1_i64)));
            l.v126 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(1_i64)) != -1_i64) { 661 } else { 665 });
        }
        661 => {
            l.v387 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 662 } else { 664 });
        }
        662 => {
            return Some(191);
        }
        663 => {
            return Some(664);
        }
        664 => {
            return Some(665);
        }
        665 => {
            l.v178 = ((l.v432.wrapping_add(1_i64)) as i32);
            l.v179 = sub_6ba9e0(&[l.v432]);
            let _ = ((l.src.wrapping_add(0_i64)), l.v126);
            let _ = ((l.src.wrapping_add(1_i64)), l.v179);
            let _ = ((((l.src.wrapping_add(2_i64)) as u32) as i64), (l.v178 as i64));
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(4_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = sub_7004f0(&[l.dest, l.v177, (l.v481.wrapping_add(0_i64)), l.src]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 666 } else { 668 });
        }
        666 => {
            let _ = ((l.src.wrapping_add(8_i64)), ((l.dest.wrapping_add(4_i64)).wrapping_add(0_i64)));
            let _ = ((l.src.wrapping_add(6_i64)), _mm_loadu_si128(&[(l.dest.wrapping_add(3_i64))]));
            let _ = qmemcpy(&[l.src, l.dest, 48_i64]);
            let _ = sub_6fea10(&[0_i64, 12_i64, l.src]);
            let _ = (l.v22, (l.v401 as i64));
            return Some(670);
        }
        667 => {
            return Some(668);
        }
        668 => {
            let _ = qmemcpy(&[l.v420, (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(2_i64)), 38_i64]);
            let _ = (l.v22, (l.v401 as i64));
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)) == -1_i64) { 669 } else { 672 });
        }
        669 => {
            return Some(670);
        }
        670 => {
            let _ = (l.v430, -1_i64);
            let _ = sub_653b00(&[(l.v480 as i64)]);
            return Some(562);
        }
        671 => {
            return Some(672);
        }
        672 => {
            let _ = qmemcpy(&[(l.n.wrapping_add(2_i64)), l.v420, 38_i64]);
            let _ = ((((l.n.wrapping_add(0_i64)) as u16) as i64), ((l.dest.wrapping_add(0_i64)).wrapping_add(4_i64)));
            let _ = sub_6fe830(&[l.v462, l.v402, l.n]);
            return Some(if ((l.v433.wrapping_add(0_i64)) != 0_i64) { 673 } else { 674 });
        }
        673 => {
            let _ = free(&[(l.v407.wrapping_add(0_i64))]);
            return Some(674);
        }
        674 => {
            let _ = ((l.v433.wrapping_add(2_i64)), (l.v463 as i64));
            let _ = (l.v433, l.v462);
            let _ = sub_62cab0(&[l.n]);
            let _ = sub_653b00(&[(l.v480 as i64)]);
            let _ = sub_62cab0(&[l.ptr]);
            return Some(675);
        }
        675 => {
            l.v188 = l.v451;
            let _ = sub_62e830(&[l.src, l.v451, 0_i64, 11_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 676 } else { 677 });
        }
        676 => {
            let _ = qmemcpy(&[l.v479, (l.src.wrapping_add(1_i64)), 24_i64]);
            return Some(678);
        }
        677 => {
            let _ = ((l.v479.wrapping_add(0_i64)), 0_i64);
            let _ = sub_62d220(&[l.src]);
            return Some(678);
        }
        678 => {
            l.v189 = ((l.v401 as i64) as f64);
            let _ = sub_62e830(&[l.src, l.v188, 0_i64, 13_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 679 } else { 680 });
        }
        679 => {
            let _ = qmemcpy(&[l.v465, (l.src.wrapping_add(1_i64)), 24_i64]);
            return Some(681);
        }
        _ => None,
    }
}

// split-helper 18/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part17(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            let _ = ((l.v465.wrapping_add(0_i64)), 0_i64);
            let _ = sub_62d220(&[l.src]);
            return Some(681);
        }
        681 => {
            l.v437 = 0_i64;
            l.v438 = 0_i64;
            l.v439 = (0_i64 as u64);
            l.v452 = 0_i64;
            l.v453 = 0_i64;
            l.v454 = (0_i64 as u64);
            return Some(if (l.v469 == 0_i64) { 682 } else { 685 });
        }
        682 => {
            return Some(683);
        }
        683 => {
            l.v269 = (1_i64 as u64);
            l.v405 = (0_i64 as u64);
            l.v354 = (0_i64 as u64);
            return Some(1139);
        }
        684 => {
            return Some(685);
        }
        685 => {
            l.v190 = (l.v468 as i64);
            l.v497 = (((l.v468 as i64).wrapping_add((376_i64.wrapping_mul(l.v469)))) as u64);
            let _ = (((l.v474 as i64).wrapping_add(0_i64)), (24_i64.wrapping_mul((l.v189 as i64))));
            l.v429 = (((l.v189 as i64).wrapping_neg()) as u64);
            return Some(686);
        }
        686 => {
            return Some(if (2_i64 != 0_i64) { 687 } else { 1093 });
        }
        687 => {
            l.v410 = (l.v190 as f64);
            l.v423 = ((l.v190.wrapping_add(1_i64)) as u64);
            l.v191 = (((0.0_f64).to_bits() as i64) as f64);
            l.v192 = l.v413;
            l.v193 = l.dest;
            return Some(if ((((l.v425 as i64) != 0_i64) && (({ l.v191 = ((sub_6f7690(&[l.v402, (l.v423 as i64)]).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64); (l.v191 as i64) }) < ((0.0_f64).to_bits() as i64))) || (({ let _ = ({ let _ = (l.v408.wrapping_add(0_i64)); (l.v191 as i64) }); ({ let _ = sub_1fa2550(&[(l.v191 as i64)]); ({ let _ = ({ l.v191 = (l.v408 as f64); (l.v191 as i64) }); (l.v408 >= ((4294967295.0_f64).to_bits() as i64)) }) }) }) || ((l.v408.wrapping_sub((l.v196 as i64))) != ((0.0_f64).to_bits() as i64)))) { 688 } else { 708 });
        }
        688 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.src.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v408.wrapping_add(0_i64)), (l.v191 as i64));
            let _ = sub_a07480(&[l.src, (l.v191 as i64)]);
            l.v198 = (l.src.wrapping_add(1_i64));
            l.v428 = ((l.src.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v439 as i64) == 0_i64) { 689 } else { 691 });
        }
        689 => {
            l.v427 = (l.src.wrapping_add(0_i64));
            l.v191 = (l.v408 as f64);
            return Some(719);
        }
        690 => {
            return Some(691);
        }
        691 => {
            l.v199 = l.v438;
            l.v201 = (24_i64.wrapping_mul((l.v439 as i64)));
            return Some(if ((l.src.wrapping_add(0_i64)) == -1_i64) { 692 } else { 694 });
        }
        692 => {
            l.v200 = (l.v438.wrapping_add(l.v201));
            l.v191 = (l.v408 as f64);
            return Some(710);
        }
        693 => {
            return Some(694);
        }
        694 => {
            l.v427 = (l.src.wrapping_add(0_i64));
            l.v126 = 0_i64;
            l.v13 = (0_i64 as u64);
            l.v191 = (l.v408 as f64);
            l.v424 = (l.src.wrapping_add(1_i64));
            return Some(695);
        }
        695 => {
            return Some(if true { 696 } else { 705 });
        }
        696 => {
            return Some(if (((l.v126.wrapping_add(l.v199)) != -1_i64) && ((l.v126.wrapping_add((l.v199.wrapping_add(16_i64)))) == (l.v428 as i64))) { 697 } else { 701 });
        }
        697 => {
            l.v202 = (bcmp(&[(l.v126.wrapping_add((l.v199.wrapping_add(8_i64)))), l.v198, (l.v428 as i64)]) as i32);
            l.v191 = (l.v408 as f64);
            l.v198 = l.v424;
            return Some(if ((l.v202 as i64) == 0_i64) { 698 } else { 700 });
        }
        698 => {
            return Some(705);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(701);
        }
        701 => {
            l.v13 = (l.v13 as i64).wrapping_add(1_i64) as u64;
            l.v126 = (l.v126 as i64).wrapping_add(24_i64);
            return Some(if (l.v201 == l.v126) { 702 } else { 704 });
        }
        702 => {
            l.v193 = l.dest;
            return Some(719);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(695);
        }
        705 => {
            return Some(706);
        }
        706 => {
            l.v126 = (((((l.v126 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v52 = ((l.v454 as i64) as u64);
            return Some(849);
        }
        707 => {
            return Some(708);
        }
        708 => {
            l.v197 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), l.v408])]) as f64);
            l.v198 = ((l.v197 as i64) | (l.v424 & -4294967296_i64));
            return Some(if ((l.v439 as i64) != 0_i64) { 709 } else { 718 });
        }
        709 => {
            l.v199 = l.v438;
            l.v200 = (l.v438.wrapping_add((24_i64.wrapping_mul((l.v439 as i64)))));
            return Some(710);
        }
        710 => {
            l.v13 = (0_i64 as u64);
            return Some(711);
        }
        711 => {
            return Some(if ((l.v199 != -1_i64) || ((l.v199.wrapping_add(2_i64)) != l.v198)) { 712 } else { 716 });
        }
        712 => {
            l.v199 = (l.v199 as i64).wrapping_add(24_i64);
            l.v13 = (l.v13 as i64).wrapping_add(1_i64) as u64;
            return Some(if (l.v199 == l.v200) { 713 } else { 715 });
        }
        713 => {
            l.v427 = -1_i64;
            l.v193 = l.dest;
            return Some(719);
        }
        714 => {
            return Some(715);
        }
        715 => {
            return Some(711);
        }
        716 => {
            l.v424 = l.v198;
            l.v427 = -1_i64;
            return Some(706);
        }
        717 => {
            return Some(718);
        }
        718 => {
            l.v427 = -1_i64;
            return Some(719);
        }
        719 => {
            let _ = ((l.v417 as i64), 0_i64);
            let _ = (((l.v417 as i64).wrapping_add(1_i64)), 1_i64);
            l.v418 = 0_i64;
            l.v424 = l.v198;
            return Some(if ((l.v425 as i64) == 0_i64) { 720 } else { 722 });
        }
        _ => None,
    }
}

// split-helper 19/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part18(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1177a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12fc8e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v206 = l.v192;
            l.v207 = 1_i64;
            l.v208 = 0_i64;
            l.v209 = 0_i64;
            return Some(772);
        }
        721 => {
            return Some(722);
        }
        722 => {
            let _ = ((l.v408.wrapping_add(0_i64)), (l.v191 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.src.wrapping_add(2_i64)), 0_i64);
            let _ = (l.v407, ((l.v191 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            let _ = sub_a07480(&[l.src, ((l.v191 as i64).wrapping_add(((1.0_f64).to_bits() as i64)))]);
            let _ = qmemcpy(&[l.dest, l.src, 24_i64]);
            let _ = ((l.n.wrapping_add(0_i64)), l.dest);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, l.n]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 723 } else { 724 });
        }
        723 => {
            let _ = free(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(724);
        }
        724 => {
            l.v203 = (l.src.wrapping_add(0_i64));
            l.v204 = (l.src.wrapping_add(1_i64));
            l.v205 = ((l.v422 as i64) as u64);
            return Some(if (sub_12fc8e0(&[(l.v422 as i64), (l.src.wrapping_add(1_i64)), (l.src.wrapping_add(2_i64))]) == 1_i64) { 725 } else { 727 });
        }
        725 => {
            let _ = sub_1177a70(&[l.v462, (l.v205 as i64)]);
            return Some(742);
        }
        726 => {
            return Some(727);
        }
        727 => {
            let _ = sub_6f7570(&[l.ptr, l.v451, 0_i64, 6_i64]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 7_i64) { 728 } else { 736 });
        }
        728 => {
            let _ = sub_6f7570(&[l.n, (l.ptr.wrapping_add(1_i64)), 0_i64, 9_i64]);
            l.v210 = ((l.n.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.n.wrapping_add(0_i64)) as u8) as i64) != 7_i64) { 729 } else { 731 });
        }
        729 => {
            return Some(737);
        }
        730 => {
            return Some(731);
        }
        731 => {
            let _ = sub_6fff20(&[l.src, (l.n.wrapping_add(1_i64)), l.v408]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 732 } else { 734 });
        }
        732 => {
            let _ = sub_62d220(&[l.src]);
            l.v210 = (7_i64 as i8);
            return Some(737);
        }
        733 => {
            return Some(734);
        }
        734 => {
            let _ = qmemcpy(&[l.dest, (l.src.wrapping_add(1_i64)), 40_i64]);
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = sub_62cab0(&[l.src]);
            let _ = sub_6fe830(&[l.v462, l.v402, l.dest]);
            return Some(735);
        }
        735 => {
            let _ = sub_62cab0(&[l.n]);
            return Some(741);
        }
        736 => {
            let _ = ((((l.n.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            l.v210 = (-1_i64 as i8);
            return Some(737);
        }
        737 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), (l.src.wrapping_add(2_i64)));
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.src.wrapping_add(4_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.src.wrapping_add(1_i64)));
            let _ = ((((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)), ((l.src.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((((l.dest.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)), ((l.src.wrapping_add(1_i64)).wrapping_add(5_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(15_i64)), (((((l.src.wrapping_add(1_i64)) as u64) >> 8) as u8) as i64));
            let _ = sub_6fe830(&[l.v462, l.v402, l.dest]);
            return Some(if ((l.v210 as i64) != -1_i64) { 738 } else { 740 });
        }
        738 => {
            return Some(735);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(741);
        }
        741 => {
            let _ = sub_62cab0(&[l.ptr]);
            let _ = sub_62cab0(&[l.dest]);
            l.v189 = ((l.v401 as i64) as f64);
            return Some(742);
        }
        742 => {
            return Some(if (l.v203 != 0_i64) { 743 } else { 744 });
        }
        743 => {
            let _ = free(&[l.v204]);
            return Some(744);
        }
        744 => {
            let _ = sub_6f7570(&[l.n, l.v471, 0_i64, 10_i64]);
            return Some(if ((((l.n.wrapping_add(0_i64)) as u8) as i64) == 7_i64) { 745 } else { 749 });
        }
        745 => {
            let _ = sub_6fff20(&[l.src, (l.n.wrapping_add(1_i64)), l.v407]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 746 } else { 748 });
        }
        746 => {
            let _ = sub_62d220(&[l.src]);
            return Some(750);
        }
        747 => {
            return Some(748);
        }
        748 => {
            let _ = qmemcpy(&[l.dest, (l.src.wrapping_add(1_i64)), 40_i64]);
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = sub_62cab0(&[l.src]);
            return Some(751);
        }
        749 => {
            return Some(750);
        }
        750 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), (l.src.wrapping_add(2_i64)));
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.src.wrapping_add(4_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.src.wrapping_add(1_i64)));
            let _ = ((((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)), ((l.src.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((((l.dest.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)), ((l.src.wrapping_add(1_i64)).wrapping_add(5_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(15_i64)), (((((l.src.wrapping_add(1_i64)) as u64) >> 8) as u8) as i64));
            return Some(751);
        }
        751 => {
            return Some(if (sub_6fe610(&[l.v402, l.dest]) != 0_i64) { 752 } else { 754 });
        }
        752 => {
            let _ = sub_6fe830(&[l.v420, l.v402, l.dest]);
            return Some(758);
        }
        753 => {
            return Some(754);
        }
        754 => {
            l.v211 = malloc(&[1_i64]);
            return Some(if (l.v211 == 0_i64) { 755 } else { 757 });
        }
        755 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            return Some(332);
        }
        756 => {
            return Some(757);
        }
        757 => {
            let _ = (l.v211, 48_i64);
            let _ = ((l.v420.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v420.wrapping_add(1_i64)), l.v211);
            let _ = ((l.v420.wrapping_add(2_i64)), 1_i64);
            return Some(758);
        }
        758 => {
            l.v206 = l.v192;
            let _ = ((l.src.wrapping_add(0_i64)), l.v462);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), l.v420);
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, l.src]);
            l.v212 = (l.ptr.wrapping_add(0_i64));
            l.v213 = (l.ptr.wrapping_add(1_i64));
            l.v214 = ((l.v432.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v432.wrapping_add(0_i64)) != 0_i64) { 759 } else { 763 });
        }
        759 => {
            l.v345 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_18ae00(&[(l.v417 as i64), 0_i64, (l.v432.wrapping_add(0_i64)), 1_i64, 1_i64]);
            l.v207 = ((l.v417 as i64).wrapping_add(1_i64));
            l.v346 = l.v418;
            let _ = memcpy(&[(l.v418.wrapping_add(((l.v417 as i64).wrapping_add(1_i64)))), l.v345, (l.v214 as i64)]);
            l.v213 = l.v345;
            l.v189 = ((l.v401 as i64) as f64);
            l.v209 = (l.v346.wrapping_add((l.v214 as i64)));
            l.v418 = l.v209;
            return Some(if (l.v212 != 0_i64) { 760 } else { 762 });
        }
        _ => None,
    }
}

// split-helper 20/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part19(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            let _ = free(&[l.v213]);
            return Some(762);
        }
        762 => {
            return Some(767);
        }
        763 => {
            l.v207 = 1_i64;
            l.v209 = 0_i64;
            l.v418 = 0_i64;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 764 } else { 766 });
        }
        764 => {
            return Some(761);
        }
        765 => {
            return Some(766);
        }
        766 => {
            return Some(767);
        }
        767 => {
            l.v193 = l.dest;
            return Some(if ((l.v420.wrapping_add(0_i64)) != 0_i64) { 768 } else { 769 });
        }
        768 => {
            let _ = free(&[(l.v420.wrapping_add(1_i64))]);
            return Some(769);
        }
        769 => {
            let _ = sub_62cab0(&[l.dest]);
            let _ = sub_62cab0(&[l.n]);
            return Some(if ((l.v462.wrapping_add(0_i64)) != 0_i64) { 770 } else { 771 });
        }
        770 => {
            let _ = free(&[(l.v462.wrapping_add(1_i64))]);
            return Some(771);
        }
        771 => {
            l.v208 = (l.v417 as i64);
            return Some(772);
        }
        772 => {
            return Some(if ((l.v208.wrapping_sub(l.v209)) <= 30_i64) { 773 } else { 774 });
        }
        773 => {
            let _ = sub_18ae00(&[(l.v417 as i64), l.v209, 31_i64, 1_i64, 1_i64]);
            l.v209 = l.v418;
            l.v207 = ((l.v417 as i64).wrapping_add(1_i64));
            l.v208 = (l.v417 as i64);
            return Some(774);
        }
        774 => {
            let _ = qmemcpy(&[(l.v209.wrapping_add(l.v207)), ("<table id='ingameTable'><thead>".as_ptr() as i64), 31_i64]);
            l.v215 = (l.v209.wrapping_add(31_i64));
            l.v418 = l.v215;
            return Some(if ((l.v208.wrapping_sub(l.v215)) <= 16_i64) { 775 } else { 776 });
        }
        775 => {
            let _ = sub_18ae00(&[(l.v417 as i64), l.v215, 17_i64, 1_i64, 1_i64]);
            l.v207 = ((l.v417 as i64).wrapping_add(1_i64));
            l.v215 = l.v418;
            return Some(776);
        }
        776 => {
            l.v216 = (l.v215.wrapping_add(17_i64));
            l.v217 = (((0.00000004554920690037335_f64).to_bits() as i64) as f64);
            let _ = qmemcpy(&[(l.v215.wrapping_add(l.v207)), ("<tr><th>Name</th>".as_ptr() as i64), 17_i64]);
            l.v418 = (l.v215.wrapping_add(17_i64));
            return Some(if ((l.v189 as i64) != ((0.0_f64).to_bits() as i64)) { 777 } else { 837 });
        }
        777 => {
            l.v218 = 0_i64;
            l.v219 = l.v206;
            return Some(778);
        }
        778 => {
            return Some(if true { 779 } else { 799 });
        }
        779 => {
            l.v220 = l.v219;
            l.v221 = (l.v218.wrapping_add((l.v219.wrapping_add(16_i64))));
            let _ = ((l.v408.wrapping_add(0_i64)), l.v216);
            let _ = ((l.v407.wrapping_add(0_i64)), l.v218);
            return Some(if (l.v221 != 0_i64) { 780 } else { 782 });
        }
        780 => {
            return Some(799);
        }
        781 => {
            return Some(782);
        }
        782 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.src.wrapping_add(2_i64)), 0_i64);
            l.v219 = l.v220;
            return Some(783);
        }
        783 => {
            let _ = ((l.n.wrapping_add(0_i64)), l.src);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v193, 0_i64, l.n]);
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 784 } else { 785 });
        }
        784 => {
            let _ = free(&[(l.src.wrapping_add(1_i64))]);
            return Some(785);
        }
        785 => {
            l.v233 = ((l.dest.wrapping_add(0_i64)) as i128);
            l.v234 = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)) as u64);
            l.v235 = (l.v408.wrapping_add(0_i64));
            return Some(if (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)) > ((l.v417 as i64).wrapping_sub((l.v408.wrapping_add(0_i64))))) { 786 } else { 789 });
        }
        786 => {
            let _ = sub_18ae00(&[(l.v417 as i64), (l.v408.wrapping_add(0_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), 1_i64, 1_i64]);
            l.v235 = l.v418;
            return Some(787);
        }
        787 => {
            l.v236 = l.v193;
            l.v237 = l.v219;
            l.v238 = l.v235;
            let _ = memcpy(&[(l.v235.wrapping_add(((l.v417 as i64).wrapping_add(1_i64)))), ((l.v233 as i64).wrapping_add(1_i64)), (l.v234 as i64)]);
            l.v235 = l.v238;
            l.v219 = l.v237;
            l.v193 = l.v236;
            return Some(793);
        }
        788 => {
            return Some(789);
        }
        789 => {
            return Some(if (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) { 790 } else { 792 });
        }
        790 => {
            return Some(787);
        }
        791 => {
            return Some(792);
        }
        792 => {
            return Some(793);
        }
        793 => {
            l.v216 = (l.v235.wrapping_add((l.v234 as i64)));
            l.v418 = l.v216;
            return Some(if (((l.v233 as i64).wrapping_add(0_i64)) != 0_i64) { 794 } else { 795 });
        }
        794 => {
            l.v239 = l.v216;
            let _ = free(&[((l.v233 as i64).wrapping_add(1_i64))]);
            l.v216 = l.v239;
            return Some(795);
        }
        795 => {
            l.v218 = ((l.v407.wrapping_add(0_i64)).wrapping_add(24_i64));
            return Some(if (((l.v474 as i64).wrapping_add(0_i64)) == ((l.v407.wrapping_add(0_i64)).wrapping_add(24_i64))) { 796 } else { 798 });
        }
        796 => {
            return Some(838);
        }
        797 => {
            return Some(798);
        }
        798 => {
            return Some(778);
        }
        799 => {
            l.v222 = (l.v218.wrapping_add((l.v220.wrapping_add(8_i64))));
            l.v223 = (l.v222.wrapping_add(l.v221));
            l.v224 = (l.v222 as u32);
            return Some(if (((l.v224 as i64) & 128_i64) == 0_i64) { 800 } else { 802 });
        }
        _ => None,
    }
}

// split-helper 21/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part20(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3530b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2bb00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v225 = (l.v222.wrapping_add(1_i64));
            return Some(833);
        }
        801 => {
            return Some(802);
        }
        802 => {
            l.v240 = (((l.v224 as i64) & 31_i64) as i32);
            l.v241 = (((l.v222.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v224 as i64) <= 223_i64) { 803 } else { 807 });
        }
        803 => {
            l.v225 = (l.v222.wrapping_add(2_i64));
            l.v224 = (((l.v241 as i64) | ((l.v240 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(if ((l.v224 as i64) >= 181_i64) { 804 } else { 806 });
        }
        804 => {
            return Some(814);
        }
        805 => {
            return Some(806);
        }
        806 => {
            return Some(832);
        }
        807 => {
            l.v242 = ((((l.v241 as i64).wrapping_shl((6_i64 as u32))) | ((l.v222.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v224 as i64) < 240_i64) { 808 } else { 812 });
        }
        808 => {
            l.v225 = (l.v222.wrapping_add(3_i64));
            l.v224 = ((((l.v240 as i64).wrapping_shl((12_i64 as u32))) | (l.v242 as i64)) as u32);
            return Some(if ((l.v224 as i64) >= 181_i64) { 809 } else { 811 });
        }
        809 => {
            return Some(814);
        }
        810 => {
            return Some(811);
        }
        811 => {
            return Some(831);
        }
        812 => {
            l.v243 = ((l.v222.wrapping_add(3_i64)) as u8);
            l.v225 = (l.v222.wrapping_add(4_i64));
            l.v224 = (((((l.v240 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v242 as i64).wrapping_shl((6_i64 as u32))) | ((l.v243 as i64) & 63_i64))) as u32);
            return Some(if ((l.v224 as i64) >= 181_i64) { 813 } else { 830 });
        }
        813 => {
            return Some(814);
        }
        814 => {
            let _ = sub_3530b0(&[l.n, (l.v224 as i64), 0_i64, (l.v217 as i64), (l.v197 as i64), (l.v191 as i64)]);
            l.v227 = (0_i64 as i32);
            return Some(if ((((l.n.wrapping_add(0_i64)) as u32) as i64) != -1_i64) { 815 } else { 827 });
        }
        815 => {
            l.v227 = ((l.n.wrapping_add(1_i64)) as i32);
            l.v224 = ((l.n.wrapping_add(0_i64)) as u32);
            l.v230 = (((((l.n.wrapping_add(0_i64)) as u64) >> 32) as i64) as u32);
            l.v228 = ((if ((((l.n.wrapping_add(1_i64)) as u32) as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v229 = (2_i64.wrapping_sub((if (((((l.n.wrapping_add(0_i64)) as u64) >> 32) as i64) == 0_i64) { 1_i64 } else { 0_i64 })));
            return Some(816);
        }
        816 => {
            return Some(if (!((l.v228 as i64) != 0_i64)) { 817 } else { 818 });
        }
        817 => {
            l.v229 = (0_i64.wrapping_add(3_i64));
            return Some(818);
        }
        818 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), l.v229);
            let _ = ((l.src.wrapping_add(2_i64)), __PAIR64__(&[(l.v230 as i64), (l.v224 as i64)]));
            let _ = ((((l.src.wrapping_add(3_i64)) as u32) as i64), (l.v227 as i64));
            l.v193 = l.dest;
            let _ = sub_a2bb00(&[l.dest, l.src, (l.v217 as i64), (l.v197 as i64), (l.v191 as i64)]);
            l.v231 = ((l.v223.wrapping_sub(l.v225)) as u64);
            l.v232 = ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if ((l.v223.wrapping_sub(l.v225)) > (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_sub(((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64))))) { 819 } else { 821 });
        }
        819 => {
            let _ = sub_19a930(&[l.dest, ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v223.wrapping_sub(l.v225)), 1_i64, 1_i64]);
            l.v232 = ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v219 = l.v413;
            return Some(820);
        }
        820 => {
            let _ = memcpy(&[(l.v232.wrapping_add(((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)))), l.v225, (l.v231 as i64)]);
            return Some(825);
        }
        821 => {
            l.v387 = ((if (l.v223 == l.v225) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v219 = l.v413;
            return Some(if (!((l.v387 as i64) != 0_i64)) { 822 } else { 824 });
        }
        822 => {
            return Some(820);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(825);
        }
        825 => {
            let _ = (l.src, (l.dest.wrapping_add(0_i64)));
            let _ = ((l.src.wrapping_add(2_i64)), ((l.v231 as i64).wrapping_add(l.v232)));
            return Some(783);
        }
        826 => {
            return Some(827);
        }
        827 => {
            return Some(828);
        }
        828 => {
            l.v228 = (1_i64 != 0_i64);
            l.v229 = (0_i64.wrapping_add(1_i64));
            l.v230 = (0_i64 as u32);
            return Some(816);
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(831);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(833);
        }
        833 => {
            l.v226 = (((l.v224 as i64) & 95_i64) as i32);
            return Some(if (((l.v224 as i64).wrapping_sub(97_i64)) >= 26_i64) { 834 } else { 835 });
        }
        834 => {
            l.v226 = ((l.v224 as i64) as i32);
            return Some(835);
        }
        835 => {
            l.v227 = (0_i64 as i32);
            l.v224 = ((l.v226 as i64) as u32);
            return Some(828);
        }
        836 => {
            return Some(837);
        }
        837 => {
            return Some(838);
        }
        838 => {
            l.v244 = (l.v417 as i64);
            return Some(if (((l.v417 as i64).wrapping_sub(l.v216)) <= 4_i64) { 839 } else { 840 });
        }
        839 => {
            let _ = sub_18ae00(&[(l.v417 as i64), l.v216, 5_i64, 1_i64, 1_i64]);
            l.v244 = (l.v417 as i64);
            l.v216 = l.v418;
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part21(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18cd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63f3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_662ca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fea10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fed00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_700280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            l.v245 = l.v427;
            l.v246 = ((l.v417 as i64).wrapping_add(1_i64));
            let _ = ((l.v216.wrapping_add((((l.v417 as i64).wrapping_add(1_i64)).wrapping_add(4_i64)))), 62_i64);
            let _ = ((l.v216.wrapping_add(l.v246)), 1920216892_i64);
            l.v247 = (l.v216.wrapping_add(5_i64));
            l.v418 = l.v247;
            return Some(if ((l.v244.wrapping_sub(l.v247)) <= 31_i64) { 841 } else { 842 });
        }
        841 => {
            let _ = sub_18ae00(&[(l.v417 as i64), l.v247, 32_i64, 1_i64, 1_i64]);
            l.v247 = l.v418;
            l.v246 = ((l.v417 as i64).wrapping_add(1_i64));
            l.v244 = (l.v417 as i64);
            return Some(842);
        }
        842 => {
            let _ = qmemcpy(&[(l.v247.wrapping_add(l.v246)), ("<tr height='10px;'></tr></thead>".as_ptr() as i64), 32_i64]);
            l.v248 = (l.v247.wrapping_add(32_i64));
            l.v418 = l.v248;
            return Some(if ((l.v244.wrapping_sub(l.v248)) <= 6_i64) { 843 } else { 844 });
        }
        843 => {
            let _ = sub_18ae00(&[(l.v417 as i64), l.v248, 7_i64, 1_i64, 1_i64]);
            l.v246 = ((l.v417 as i64).wrapping_add(1_i64));
            l.v248 = l.v418;
            return Some(844);
        }
        844 => {
            let _ = ((l.v248.wrapping_add((l.v246.wrapping_add(3_i64)))), 1048142959_i64);
            let _ = ((l.v248.wrapping_add(l.v246)), 1868723260_i64);
            l.v249 = (l.v248.wrapping_add(7_i64));
            l.v418 = l.v249;
            l.v250 = ((l.v439 as i64) as u64);
            return Some(if ((l.v439 as i64) == l.v437) { 845 } else { 846 });
        }
        845 => {
            let _ = sub_18cd60(&[l.v437]);
            return Some(846);
        }
        846 => {
            l.v251 = l.v438;
            l.v252 = (3_i64.wrapping_mul((l.v250 as i64)));
            let _ = ((l.v438.wrapping_add(l.v252)), l.v245);
            let _ = ((l.v251.wrapping_add((l.v252.wrapping_add(1_i64)))), l.v424);
            l.v253 = ((l.v428 as i64) as u64);
            let _ = ((l.v251.wrapping_add((l.v252.wrapping_add(2_i64)))), (l.v428 as i64));
            l.v439 = (((l.v250 as i64).wrapping_add(1_i64)) as u64);
            l.v254 = ((l.v454 as i64) as u64);
            return Some(if ((l.v454 as i64) == l.v452) { 847 } else { 848 });
        }
        847 => {
            let _ = sub_18d1d0(&[l.v452, l.v249, (l.v253 as i64), l.v252, l.v194, l.v195]);
            return Some(848);
        }
        848 => {
            l.v255 = l.v453;
            l.v256 = (32_i64.wrapping_mul((l.v254 as i64)));
            let _ = ((l.v453.wrapping_add((l.v256.wrapping_add(16_i64)))), l.v418);
            let _ = ((l.v255.wrapping_add(l.v256)), (l.v417 as i64));
            let _ = ((l.v255.wrapping_add((l.v256.wrapping_add(24_i64)))), 1_i64);
            l.v52 = (((l.v254 as i64).wrapping_add(1_i64)) as u64);
            l.v454 = ((l.v52 as i64) as u64);
            l.v13 = (((l.v439 as i64).wrapping_sub(1_i64)) as u64);
            l.v126 = (((((l.v126 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(849);
        }
        849 => {
            return Some(if ((l.v13 as i64) >= (l.v52 as i64)) { 850 } else { 852 });
        }
        850 => {
            return Some(65);
        }
        851 => {
            return Some(852);
        }
        852 => {
            l.v257 = l.v453;
            l.v258 = (8_i64.wrapping_mul((l.v13 as i64)));
            let _ = qmemcpy(&[l.v406, (l.v453.wrapping_add((32_i64.wrapping_mul((l.v13 as i64))))), 24_i64]);
            let _ = ((l.v453.wrapping_add((l.v258.wrapping_mul(4_i64)))), 0_i64);
            let _ = ((l.v257.wrapping_add((l.v258.wrapping_add(2_i64)))), 1_i64);
            let _ = ((l.v257.wrapping_add((l.v258.wrapping_add(4_i64)))), 0_i64);
            l.v456 = ((l.v257.wrapping_add(((8_i64.wrapping_mul((l.v13 as i64))).wrapping_add(6_i64)))) as i32);
            l.v259 = (l.v406.wrapping_add(0_i64));
            l.v260 = (l.v406.wrapping_add(2_i64));
            l.v498 = (32_i64.wrapping_mul((l.v13 as i64)));
            return Some(if (((l.v406.wrapping_add(0_i64)).wrapping_sub((l.v406.wrapping_add(2_i64)))) <= 0_i64) { 853 } else { 854 });
        }
        853 => {
            let _ = sub_18ae00(&[l.v406, (l.v406.wrapping_add(2_i64)), 8_i64, 1_i64, 1_i64]);
            l.v259 = (l.v406.wrapping_add(0_i64));
            l.v260 = (l.v406.wrapping_add(2_i64));
            return Some(854);
        }
        854 => {
            l.v261 = (l.v406.wrapping_add(1_i64));
            let _ = (((l.v406.wrapping_add(1_i64)).wrapping_add(l.v260)), 4495846130117145660_i64);
            l.v262 = (l.v260.wrapping_add(8_i64));
            let _ = ((l.v406.wrapping_add(2_i64)), l.v262);
            l.v435 = (l.v126 as i32);
            return Some(if ((l.v259.wrapping_sub(l.v262)) <= 26_i64) { 855 } else { 856 });
        }
        855 => {
            let _ = sub_18ae00(&[l.v406, l.v262, 27_i64, 1_i64, 1_i64]);
            l.v262 = (l.v406.wrapping_add(2_i64));
            l.v259 = (l.v406.wrapping_add(0_i64));
            l.v261 = (l.v406.wrapping_add(1_i64));
            return Some(856);
        }
        856 => {
            let _ = qmemcpy(&[(l.v262.wrapping_add(l.v261)), ("<div class='newLeaderItem'>".as_ptr() as i64), 27_i64]);
            l.v263 = (l.v262.wrapping_add(27_i64));
            let _ = ((l.v406.wrapping_add(2_i64)), l.v263);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v456 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, l.dest]);
            l.v264 = (l.src.wrapping_add(0_i64));
            l.v265 = (l.src.wrapping_add(1_i64));
            l.v266 = ((l.src.wrapping_add(2_i64)) as u64);
            return Some(if ((l.src.wrapping_add(2_i64)) > (l.v259.wrapping_sub(l.v263))) { 857 } else { 859 });
        }
        857 => {
            l.v344 = (l.src.wrapping_add(0_i64));
            let _ = sub_18ae00(&[l.v406, l.v263, (l.src.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v264 = l.v344;
            l.v261 = (l.v406.wrapping_add(1_i64));
            l.v263 = (l.v406.wrapping_add(2_i64));
            l.v189 = ((l.v401 as i64) as f64);
            return Some(858);
        }
        858 => {
            l.v267 = (l.v261.wrapping_add(l.v263));
            l.v268 = l.v264;
            let _ = memcpy(&[l.v267, l.v265, (l.v266 as i64)]);
            l.v264 = l.v268;
            return Some(863);
        }
        859 => {
            l.v189 = ((l.v401 as i64) as f64);
            return Some(if ((l.src.wrapping_add(2_i64)) != 0_i64) { 860 } else { 862 });
        }
        860 => {
            return Some(858);
        }
        861 => {
            return Some(862);
        }
        862 => {
            return Some(863);
        }
        863 => {
            let _ = ((l.v406.wrapping_add(2_i64)), (l.v263.wrapping_add((l.v266 as i64))));
            return Some(if (l.v264 != 0_i64) { 864 } else { 865 });
        }
        864 => {
            let _ = free(&[l.v265]);
            return Some(865);
        }
        865 => {
            l.v269 = ((l.v423 as i64) as u64);
            l.v270 = (sub_6fed00(&[l.v506, (l.v423 as i64), 0_i64, l.v406]) as i8);
            l.v271 = ((l.v422 as i64) as u64);
            l.v272 = ((l.v410 as i64) as f64);
            return Some(if ((l.v270 as i64) == 0_i64) { 866 } else { 868 });
        }
        866 => {
            return Some(916);
        }
        867 => {
            return Some(868);
        }
        868 => {
            l.v273 = sub_63f3d0(&[l.v462, ((l.v410 as i64).wrapping_add(288_i64))]);
            l.v273 = (((((l.v273 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v419 = (l.v273 as i32);
            return Some(if (((l.v400 as i64) != 0_i64) && (sub_6fe610(&[l.v402, l.v462]) != 0_i64)) { 869 } else { 894 });
        }
        869 => {
            return Some(if ((l.v479.wrapping_add(0_i64)) == 0_i64) { 870 } else { 872 });
        }
        870 => {
            let _ = sub_700280(&[0_i64, 22_i64]);
            return Some(914);
        }
        871 => {
            return Some(872);
        }
        872 => {
            l.v441 = l.v464;
            let _ = ((l.src.wrapping_add(7_i64)), (l.v463 as i64));
            let _ = ((l.src.wrapping_add(5_i64)), l.v462);
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = sub_662ca0(&[l.dest, l.v479, l.src]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 873 } else { 875 });
        }
        873 => {
            let _ = qmemcpy(&[l.src, l.dest, 0_i64]);
            let _ = sub_6fea10(&[0_i64, 17_i64, l.src]);
            return Some(916);
        }
        874 => {
            return Some(875);
        }
        875 => {
            let _ = (l.ptr, (l.dest.wrapping_add(10_i64)));
            let _ = qmemcpy(&[l.v432, (((l.dest.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_add(2_i64)), 22_i64]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)) == -1_i64) { 876 } else { 878 });
        }
        876 => {
            return Some(916);
        }
        877 => {
            return Some(878);
        }
        878 => {
            let _ = qmemcpy(&[((l.n.wrapping_add(2_i64)).wrapping_add(2_i64)), l.v432, 22_i64]);
            let _ = ((l.n.wrapping_add(2_i64)), l.ptr);
            let _ = ((((l.n.wrapping_add(0_i64)) as u16) as i64), ((l.dest.wrapping_add(0_i64)).wrapping_add(4_i64)));
            let _ = sub_6fe830(&[l.v420, l.v402, l.n]);
            let _ = sub_62cab0(&[l.n]);
            l.v274 = (l.v406.wrapping_add(0_i64));
            l.v275 = (l.v406.wrapping_add(2_i64));
            return Some(if (((l.v406.wrapping_add(0_i64)).wrapping_sub((l.v406.wrapping_add(2_i64)))) <= (0_i64.wrapping_add(4_i64))) { 879 } else { 880 });
        }
        879 => {
            let _ = sub_18ae00(&[l.v406, (l.v406.wrapping_add(2_i64)), 29_i64, 1_i64, 1_i64]);
            l.v274 = (l.v406.wrapping_add(0_i64));
            l.v275 = (l.v406.wrapping_add(2_i64));
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part22(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1336e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63f3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fea10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_700280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            l.v276 = (l.v406.wrapping_add(1_i64));
            let _ = (((l.v406.wrapping_add(1_i64)).wrapping_add((l.v275.wrapping_add(13_i64)))), (0_i64.wrapping_add(13_i64)));
            let _ = ((l.v275.wrapping_add(l.v276)), 0_i64);
            l.v277 = (l.v275.wrapping_add(29_i64));
            let _ = ((l.v406.wrapping_add(2_i64)), l.v277);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v420);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, l.dest]);
            l.v278 = (l.src.wrapping_add(0_i64));
            l.v279 = (l.src.wrapping_add(1_i64));
            l.v280 = ((l.src.wrapping_add(2_i64)) as u64);
            return Some(if ((l.src.wrapping_add(2_i64)) > (l.v274.wrapping_sub(l.v277))) { 881 } else { 883 });
        }
        881 => {
            l.v347 = l.v277;
            l.v348 = (l.src.wrapping_add(0_i64));
            let _ = sub_18ae00(&[l.v406, l.v347, (l.src.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v278 = l.v348;
            l.v276 = (l.v406.wrapping_add(1_i64));
            l.v277 = (l.v406.wrapping_add(2_i64));
            l.v189 = ((l.v401 as i64) as f64);
            return Some(882);
        }
        882 => {
            l.v281 = l.v279;
            let _ = ((l.v408.wrapping_add(0_i64)), l.v279);
            l.v282 = l.v278;
            let _ = memcpy(&[(l.v277.wrapping_add(l.v276)), l.v281, (l.v280 as i64)]);
            l.v278 = l.v282;
            l.v279 = (l.v408.wrapping_add(0_i64));
            return Some(887);
        }
        883 => {
            l.v189 = ((l.v401 as i64) as f64);
            return Some(if ((l.src.wrapping_add(2_i64)) != 0_i64) { 884 } else { 886 });
        }
        884 => {
            return Some(882);
        }
        885 => {
            return Some(886);
        }
        886 => {
            return Some(887);
        }
        887 => {
            l.v283 = (l.v277.wrapping_add((l.v280 as i64)));
            let _ = ((l.v406.wrapping_add(2_i64)), l.v283);
            return Some(if (l.v278 != 0_i64) { 888 } else { 889 });
        }
        888 => {
            let _ = free(&[l.v279]);
            return Some(889);
        }
        889 => {
            return Some(if (((l.v406.wrapping_add(0_i64)).wrapping_sub(l.v283)) <= 0_i64) { 890 } else { 891 });
        }
        890 => {
            let _ = sub_18ae00(&[l.v406, l.v283, 6_i64, 1_i64, 1_i64]);
            l.v276 = (l.v406.wrapping_add(1_i64));
            l.v283 = (l.v406.wrapping_add(2_i64));
            return Some(891);
        }
        891 => {
            let _ = ((l.v283.wrapping_add((l.v276.wrapping_add(4_i64)))), 15990_i64);
            let _ = ((l.v283.wrapping_add(l.v276)), 1768173372_i64);
            let _ = ((l.v406.wrapping_add(2_i64)), (l.v283.wrapping_add(6_i64)));
            return Some(if ((l.v420.wrapping_add(0_i64)) != 0_i64) { 892 } else { 893 });
        }
        892 => {
            let _ = free(&[(l.v420.wrapping_add(1_i64))]);
            return Some(893);
        }
        893 => {
            l.v419 = (0_i64 as i32);
            l.v271 = ((l.v422 as i64) as u64);
            l.v272 = ((l.v410 as i64) as f64);
            l.v269 = ((l.v423 as i64) as u64);
            return Some(894);
        }
        894 => {
            l.v284 = sub_63f3d0(&[l.v482, ((l.v272 as i64).wrapping_add(328_i64))]);
            return Some(if (((l.v400 as i64) != 1_i64) || (((l.v482.wrapping_add(0_i64)) == 0_i64) || (({ let _ = ({ let _ = ((l.v284 as u32) as i64); sub_13d0980(&[l.v482, l.v402]) }); (l.v284 != 0_i64) }) || (sub_6f7690(&[l.v402, l.v482]) < ((0.0_f64).to_bits() as i64))))) { 895 } else { 897 });
        }
        895 => {
            l.v487 = 0_i64;
            l.v488 = (0_i64.wrapping_add(1_i64));
            l.v489 = 0_i64;
            l.v284 = (((((l.v284 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v423 = ((((((l.v423 as i64) >> 32) << 32) | ((l.v284 as u32) as i64))) as u64);
            return Some(990);
        }
        896 => {
            return Some(897);
        }
        897 => {
            let _ = ((l.v432.wrapping_add(3_i64)), l.v465);
            let _ = (l.ptr, l.v482);
            let _ = qmemcpy(&[l.v432, (l.v482.wrapping_add(16_i64)), 24_i64]);
            let _ = ((l.v432.wrapping_add(4_i64)), (l.v400 as i64));
            l.v328 = __readfsqword(&[4294966816_i64]);
            let _ = __writefsqword(&[4294966816_i64, (l.v271 as i64)]);
            let _ = sub_13369f0(&[]);
            l.v331 = (l.v465.wrapping_add(0_i64));
            return Some(if ((l.v465.wrapping_add(0_i64)) == 0_i64) { 898 } else { 900 });
        }
        898 => {
            let _ = sub_700280(&[0_i64, 24_i64]);
            let _ = sub_62cab0(&[l.ptr]);
            let _ = sub_1336e80(&[(l.v271 as i64)]);
            let _ = __writefsqword(&[4294966816_i64, l.v328]);
            return Some(912);
        }
        899 => {
            return Some(900);
        }
        900 => {
            l.v269 = ((l.v400 as i64) as u64);
            let _ = ((l.v521.wrapping_add(0_i64)), 0_i64);
            let _ = qmemcpy(&[l.v522, l.v482, 40_i64]);
            let _ = ((l.v522.wrapping_add(40_i64)), (l.v400 as i64));
            return Some(if (((l.v465.wrapping_add(0_i64)) == -1_i64) || ((l.v465.wrapping_add(0_i64)) == 0_i64)) { 901 } else { 902 });
        }
        901 => {
            let _ = sub_172730(&[0_i64, 25_i64, 0_i64, l.v522, l.v329, l.v330]);
            return Some(902);
        }
        902 => {
            l.v332 = ((l.v465.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = ((l.v465.wrapping_add(0_i64)), l.v332);
            return Some(if (l.v332 == 0_i64) { 903 } else { 905 });
        }
        903 => {
            return Some(191);
        }
        904 => {
            return Some(905);
        }
        905 => {
            let _ = ((l.v408.wrapping_add(0_i64)), l.v328);
            return Some(if (((l.v331.wrapping_add(2_i64)).wrapping_add(635_i64)) != 0_i64) { 906 } else { 907 });
        }
        906 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 81_i64, 0_i64]);
            return Some(907);
        }
        907 => {
            l.v455 = l.v331;
            l.v333 = (l.v331.wrapping_add(3_i64));
            let _ = ((((l.v407.wrapping_add(0_i64)) as u32) as i64), sub_1e47030(&[l.v333]));
            return Some(if (sub_1e46ef0(&[l.v333, 2_i64]) == 0_i64) { 908 } else { 951 });
        }
        908 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 7_i64);
            let _ = sub_13eb950(&[l.v333, (((l.v407.wrapping_add(0_i64)) as u32) as i64), 0_i64]);
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 909 } else { 910 });
        }
        909 => {
            let _ = sub_13ccd50(&[l.v455]);
            return Some(910);
        }
        910 => {
            let _ = sub_62cab0(&[l.v521]);
            let _ = sub_62cab0(&[l.v522]);
            l.v337 = ((l.v422 as i64) as u64);
            return Some(911);
        }
        911 => {
            let _ = qmemcpy(&[l.src, l.dest, 0_i64]);
            l.v379 = ((l.v337 as i64) as u64);
            let _ = sub_6fea10(&[0_i64, 19_i64, l.src]);
            let _ = sub_1336e80(&[(l.v379 as i64)]);
            let _ = __writefsqword(&[4294966816_i64, (l.v408.wrapping_add(0_i64))]);
            return Some(912);
        }
        912 => {
            return Some(if ((l.v419 as i64) != 0_i64) { 913 } else { 915 });
        }
        913 => {
            return Some(914);
        }
        914 => {
            let _ = sub_62cab0(&[l.v462]);
            return Some(915);
        }
        915 => {
            return Some(916);
        }
        916 => {
            return Some(if ((l.v406.wrapping_add(0_i64)) != 0_i64) { 917 } else { 918 });
        }
        917 => {
            let _ = free(&[(l.v406.wrapping_add(1_i64))]);
            return Some(918);
        }
        918 => {
            l.v13 = (l.v409 as u64);
            return Some(if (((if ((l.v427.wrapping_sub(1_i64)) < -2_i64) { 1_i64 } else { 0_i64 }) & (l.v435 as i64)) != 0_i64) { 919 } else { 920 });
        }
        919 => {
            let _ = free(&[l.v424]);
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part23(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d1770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e48f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            l.v380 = l.v453;
            l.v381 = ((l.v454 as i64) as u64);
            return Some(if ((l.v454 as i64) != 0_i64) { 921 } else { 926 });
        }
        921 => {
            l.v382 = (l.v453.wrapping_add(8_i64));
            return Some(922);
        }
        922 => {
            return Some(if ((l.v382.wrapping_sub(1_i64)) != 0_i64) { 923 } else { 924 });
        }
        923 => {
            return Some(924);
        }
        924 => {
            l.v382 = (l.v382 as i64).wrapping_add(4_i64);
            l.v381 = (l.v381 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v381 as i64) != 0_i64) { 922 } else { 925 });
        }
        925 => {
            return Some(926);
        }
        926 => {
            return Some(if (l.v452 != 0_i64) { 927 } else { 928 });
        }
        927 => {
            let _ = free(&[l.v380]);
            return Some(928);
        }
        928 => {
            l.v383 = l.v438;
            l.v384 = ((l.v439 as i64) as u64);
            return Some(if ((l.v439 as i64) != 0_i64) { 929 } else { 934 });
        }
        929 => {
            l.v385 = (l.v438.wrapping_add(8_i64));
            return Some(930);
        }
        930 => {
            return Some(if ((l.v385.wrapping_sub(1_i64)) > 0_i64) { 931 } else { 932 });
        }
        931 => {
            return Some(932);
        }
        932 => {
            l.v385 = (l.v385 as i64).wrapping_add(3_i64);
            l.v384 = (l.v384 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v384 as i64) != 0_i64) { 930 } else { 933 });
        }
        933 => {
            return Some(934);
        }
        934 => {
            return Some(if (l.v437 != 0_i64) { 935 } else { 936 });
        }
        935 => {
            let _ = free(&[l.v383]);
            return Some(936);
        }
        936 => {
            return Some(if ((l.v465.wrapping_add(0_i64)) != 0_i64) { 937 } else { 942 });
        }
        937 => {
            let _ = sub_13cdfd0(&[l.v465]);
            l.v386 = (l.v465.wrapping_add(0_i64));
            return Some(if ((l.v465.wrapping_add(0_i64)) != -1_i64) { 938 } else { 941 });
        }
        938 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 939 } else { 940 });
        }
        939 => {
            let _ = free(&[l.v386]);
            return Some(940);
        }
        940 => {
            return Some(941);
        }
        941 => {
            return Some(942);
        }
        942 => {
            l.v377 = (l.v479.wrapping_add(0_i64));
            l.v354 = (-1_i64 as u64);
            return Some(if ((l.v479.wrapping_add(0_i64)) != 0_i64) { 943 } else { 949 });
        }
        943 => {
            let _ = sub_13cdfd0(&[l.v479]);
            return Some(if (l.v377 != -1_i64) { 944 } else { 948 });
        }
        944 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v354 = (-1_i64 as u64);
            return Some(if ((l.v387 as i64) != 0_i64) { 945 } else { 947 });
        }
        945 => {
            return Some(1165);
        }
        946 => {
            return Some(947);
        }
        947 => {
            return Some(948);
        }
        948 => {
            return Some(949);
        }
        949 => {
            return Some(1169);
        }
        950 => {
            return Some(951);
        }
        951 => {
            let _ = sub_1e48f20(&[((l.v331.wrapping_add(2_i64)).wrapping_add(552_i64)), (l.v331.wrapping_add(3_i64)), 1_i64]);
            l.v334 = (sub_1e47030(&[l.v333]) as i32);
            l.v335 = (l.v331.wrapping_add(2_i64));
            return Some(if ((l.v335.wrapping_add(464_i64)) != (l.v465.wrapping_add(0_i64))) { 952 } else { 953 });
        }
        952 => {
            let _ = sub_1724b0(&[0_i64, 131_i64, 0_i64]);
            return Some(953);
        }
        953 => {
            let _ = sub_1e48f20(&[(l.v335.wrapping_add(552_i64)), (l.v331.wrapping_add(3_i64)), (((l.v465.wrapping_add(2_i64)) as u32) as i64)]);
            return Some(if (sub_1e46ef0(&[(l.v331.wrapping_add(3_i64)), 3_i64]) == 0_i64) { 954 } else { 956 });
        }
        954 => {
            let _ = sub_62cab0(&[l.v482]);
            let _ = sub_62cab0(&[l.v521]);
            l.v336 = (7_i64 as i8);
            return Some(976);
        }
        955 => {
            return Some(956);
        }
        956 => {
            l.v470 = ((l.v334 as i64) as u32);
            let _ = sub_13d1770(&[l.src, (l.v331.wrapping_add(2_i64)), l.v521]);
            let _ = sub_62cab0(&[l.v521]);
            l.v336 = ((l.src.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 957 } else { 959 });
        }
        957 => {
            l.v412 = ((((((l.src.wrapping_add(0_i64)) as u64) >> 24) as u8) as i64) as i8);
            l.v411 = ((l.src.wrapping_add(1_i64)) as i16);
            l.v334 = (((((l.src.wrapping_add(0_i64)) as u64) >> 32) as i64) as i32);
            let _ = qmemcpy(&[l.n, (l.src.wrapping_add(1_i64)), 0_i64]);
            l.v415 = ((l.src.wrapping_add(7_i64)) as i128);
            let _ = sub_62cab0(&[l.v482]);
            return Some(976);
        }
        958 => {
            return Some(959);
        }
        959 => {
            let _ = sub_13d1770(&[l.src, (l.v331.wrapping_add(2_i64)), l.v482]);
            let _ = sub_62cab0(&[l.v482]);
            l.v336 = ((l.src.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 960 } else { 975 });
        }
        _ => None,
    }
}

// split-helper 25/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part24(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1336e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce4c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e47030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e4a0c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63f3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ff7b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ffab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a65300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            let _ = sub_1e49860(&[(l.v331.wrapping_add(3_i64)), (l.v269 as i64)]);
            l.v340 = ((l.v470 as i64) as u32);
            l.v341 = (sub_1e4a0c0(&[l.v333, 3_i64, 4294967295_i64, (l.v470 as i64)]) as u32);
            l.v189 = ((l.v401 as i64) as f64);
            l.v269 = ((l.v423 as i64) as u64);
            return Some(if ((l.v341 as i64) != 0_i64) { 961 } else { 963 });
        }
        961 => {
            let _ = sub_13ce4c0(&[l.dest, l.v333, (l.v341 as i64)]);
            return Some(977);
        }
        962 => {
            return Some(963);
        }
        963 => {
            l.v342 = (((l.v340 as i64).wrapping_sub(sub_1e47030(&[l.v333]))) as u32);
            return Some(if ((l.v342 as i64) != 0_i64) { 964 } else { 968 });
        }
        964 => {
            let _ = sub_13d0f20(&[l.src, (l.v331.wrapping_add(2_i64)), (l.v342 as i64), 0_i64]);
            l.v343 = ((l.src.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 965 } else { 966 });
        }
        965 => {
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(1_i64)), (l.src.wrapping_add(5_i64)));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(8_i64)), (l.src.wrapping_add(3_i64)));
            let _ = ((l.dest.wrapping_add(8_i64)), (l.src.wrapping_add(1_i64)));
            return Some(967);
        }
        966 => {
            let _ = (((l.dest.wrapping_add(4_i64)).wrapping_add(0_i64)), (l.src.wrapping_add(8_i64)));
            let _ = ((l.dest.wrapping_add(3_i64)), (l.src.wrapping_add(6_i64)));
            let _ = ((l.dest.wrapping_add(2_i64)), (l.src.wrapping_add(4_i64)));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(1_i64)), ((l.src.wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = ((l.dest.wrapping_add(1_i64)), (l.src.wrapping_add(1_i64)));
            return Some(967);
        }
        967 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.src.wrapping_add(0_i64)));
            return Some(969);
        }
        968 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            l.v343 = (-1_i64 as i8);
            return Some(969);
        }
        969 => {
            let _ = sub_13eb950(&[l.v333, (((l.v407.wrapping_add(0_i64)) as u32) as i64), 0_i64]);
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 970 } else { 971 });
        }
        970 => {
            let _ = sub_13ccd50(&[l.v455]);
            return Some(971);
        }
        971 => {
            l.v189 = ((l.v401 as i64) as f64);
            l.v337 = ((l.v422 as i64) as u64);
            l.v272 = ((l.v410 as i64) as f64);
            l.v269 = ((l.v423 as i64) as u64);
            return Some(if ((l.v343 as i64) != -1_i64) { 972 } else { 974 });
        }
        972 => {
            return Some(911);
        }
        973 => {
            return Some(974);
        }
        974 => {
            return Some(983);
        }
        975 => {
            l.v412 = ((((((l.src.wrapping_add(0_i64)) as u64) >> 24) as u8) as i64) as i8);
            l.v411 = ((l.src.wrapping_add(1_i64)) as i16);
            l.v334 = (((((l.src.wrapping_add(0_i64)) as u64) >> 32) as i64) as i32);
            let _ = qmemcpy(&[l.n, (l.src.wrapping_add(1_i64)), 0_i64]);
            l.v415 = ((l.src.wrapping_add(7_i64)) as i128);
            return Some(976);
        }
        976 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v336 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(3_i64)), (l.v412 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v411 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v334 as i64));
            let _ = (((l.dest.wrapping_add(3_i64)).wrapping_add(8_i64)), _mm_load_si128(&[(l.v415 as i64)]));
            let _ = qmemcpy(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), l.n, 48_i64]);
            l.v189 = ((l.v401 as i64) as f64);
            l.v269 = ((l.v423 as i64) as u64);
            return Some(977);
        }
        977 => {
            let _ = sub_13eb950(&[l.v333, (((l.v407.wrapping_add(0_i64)) as u32) as i64), 0_i64]);
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 978 } else { 979 });
        }
        978 => {
            let _ = sub_13ccd50(&[l.v455]);
            return Some(979);
        }
        979 => {
            l.v337 = ((l.v422 as i64) as u64);
            l.v272 = ((l.v410 as i64) as f64);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 980 } else { 982 });
        }
        980 => {
            return Some(911);
        }
        981 => {
            return Some(982);
        }
        982 => {
            return Some(983);
        }
        983 => {
            l.v338 = (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)) as i8);
            l.v339 = (((l.dest.wrapping_add(0_i64)).wrapping_add(9_i64)) as i8);
            l.v480 = ((l.dest.wrapping_add(10_i64)) as i128);
            let _ = qmemcpy(&[l.v481, (((l.dest.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_add(2_i64)), 22_i64]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)) == -1_i64) { 984 } else { 989 });
        }
        984 => {
            let _ = sub_1336e80(&[(l.v337 as i64)]);
            let _ = __writefsqword(&[4294966816_i64, (l.v408.wrapping_add(0_i64))]);
            l.v189 = ((l.v401 as i64) as f64);
            return Some(if ((l.v419 as i64) != 0_i64) { 985 } else { 987 });
        }
        985 => {
            return Some(914);
        }
        986 => {
            return Some(987);
        }
        987 => {
            return Some(916);
        }
        988 => {
            return Some(989);
        }
        989 => {
            let _ = qmemcpy(&[((l.v420.wrapping_add(2_i64)).wrapping_add(2_i64)), l.v481, 22_i64]);
            let _ = ((l.v420.wrapping_add(2_i64)), (l.v480 as i64));
            let _ = sub_1336e80(&[(l.v337 as i64)]);
            let _ = __writefsqword(&[4294966816_i64, (l.v408.wrapping_add(0_i64))]);
            let _ = ((((l.v420.wrapping_add(0_i64)) as u8) as i64), (l.v338 as i64));
            let _ = ((((((l.v420.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), (l.v339 as i64));
            let _ = sub_6fe830(&[l.v487, l.v402, l.v420]);
            let _ = sub_62cab0(&[l.v420]);
            l.v423 = ((((((l.v423 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v189 = ((l.v401 as i64) as f64);
            return Some(990);
        }
        990 => {
            let _ = ((l.v420.wrapping_add(0_i64)), sub_6ff7b0(&[(l.v494 as i64), (l.v269 as i64)]));
            let _ = ((l.v420.wrapping_add(1_i64)), (l.v285 as i64));
            let _ = sub_63f3d0(&[l.src, ((l.v272 as i64).wrapping_add(48_i64))]);
            return Some(if (((l.v426 as i64) != 0_i64) && ((sub_6fe610(&[l.v402, l.src]) != 0_i64) && ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 6_i64))) { 991 } else { 994 });
        }
        991 => {
            let _ = sub_6fe830(&[l.dest, l.v402, l.src]);
            l.v286 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = sub_a65300(&[l.n, ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 992 } else { 993 });
        }
        992 => {
            let _ = free(&[l.v286]);
            return Some(993);
        }
        993 => {
            return Some(995);
        }
        994 => {
            let _ = sub_6fe830(&[l.n, l.v402, l.src]);
            return Some(995);
        }
        995 => {
            let _ = sub_62cab0(&[l.src]);
            let _ = sub_6ffab0(&[l.dest, (l.v400 as i64), l.v402, (l.v269 as i64)]);
            let _ = ((l.src.wrapping_add(0_i64)), l.v420);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), l.n);
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(4_i64)), l.dest);
            let _ = ((l.src.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(6_i64)), l.v487);
            let _ = ((l.src.wrapping_add(7_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, l.src]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 996 } else { 997 });
        }
        996 => {
            let _ = free(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(997);
        }
        997 => {
            return Some(if ((l.n.wrapping_add(0_i64)) != 0_i64) { 998 } else { 999 });
        }
        998 => {
            let _ = free(&[(l.n.wrapping_add(1_i64))]);
            return Some(999);
        }
        999 => {
            l.v287 = (l.ptr.wrapping_add(0_i64));
            l.v288 = (l.ptr.wrapping_add(1_i64));
            l.v289 = ((l.v432.wrapping_add(0_i64)) as u64);
            l.v290 = (l.v406.wrapping_add(2_i64));
            return Some(if ((l.v432.wrapping_add(0_i64)) > ((l.v406.wrapping_add(0_i64)).wrapping_sub((l.v406.wrapping_add(2_i64))))) { 1000 } else { 1002 });
        }
        _ => None,
    }
}

// split-helper 26/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part25(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            let _ = sub_18ae00(&[l.v406, (l.v406.wrapping_add(2_i64)), (l.v432.wrapping_add(0_i64)), 1_i64, 1_i64]);
            l.v290 = (l.v406.wrapping_add(2_i64));
            return Some(1001);
        }
        1001 => {
            let _ = memcpy(&[(l.v290.wrapping_add((l.v406.wrapping_add(1_i64)))), l.v288, (l.v289 as i64)]);
            return Some(1006);
        }
        1002 => {
            return Some(if ((l.v432.wrapping_add(0_i64)) != 0_i64) { 1003 } else { 1005 });
        }
        1003 => {
            return Some(1001);
        }
        1004 => {
            return Some(1005);
        }
        1005 => {
            return Some(1006);
        }
        1006 => {
            l.v291 = (l.v290.wrapping_add((l.v289 as i64)));
            let _ = ((l.v406.wrapping_add(2_i64)), l.v291);
            return Some(if (l.v287 != 0_i64) { 1007 } else { 1008 });
        }
        1007 => {
            let _ = free(&[l.v288]);
            return Some(1008);
        }
        1008 => {
            l.v292 = (l.v406.wrapping_add(0_i64));
            return Some(if (((l.v406.wrapping_add(0_i64)).wrapping_sub(l.v291)) <= 0_i64) { 1009 } else { 1010 });
        }
        1009 => {
            let _ = sub_18ae00(&[l.v406, l.v291, 6_i64, 1_i64, 1_i64]);
            l.v292 = (l.v406.wrapping_add(0_i64));
            l.v291 = (l.v406.wrapping_add(2_i64));
            return Some(1010);
        }
        1010 => {
            l.v293 = (l.v406.wrapping_add(1_i64));
            let _ = (((l.v406.wrapping_add(1_i64)).wrapping_add((l.v291.wrapping_add(4_i64)))), 15990_i64);
            let _ = ((l.v407.wrapping_add(0_i64)), l.v293);
            let _ = ((l.v291.wrapping_add(l.v293)), 1768173372_i64);
            l.v294 = (l.v291.wrapping_add(6_i64));
            let _ = ((l.v406.wrapping_add(2_i64)), l.v294);
            return Some(if ((l.v292.wrapping_sub(l.v294)) <= 4_i64) { 1011 } else { 1012 });
        }
        1011 => {
            let _ = sub_18ae00(&[l.v406, l.v294, 5_i64, 1_i64, 1_i64]);
            let _ = ((l.v407.wrapping_add(0_i64)), (l.v406.wrapping_add(1_i64)));
            l.v294 = (l.v406.wrapping_add(2_i64));
            return Some(1012);
        }
        1012 => {
            l.v295 = (l.v294.wrapping_add(5_i64));
            l.v296 = (l.v407.wrapping_add(0_i64));
            let _ = (((l.v407.wrapping_add(0_i64)).wrapping_add((l.v294.wrapping_add(4_i64)))), 62_i64);
            let _ = ((l.v294.wrapping_add(l.v296)), 1685335868_i64);
            let _ = ((l.v406.wrapping_add(2_i64)), (l.v294.wrapping_add(5_i64)));
            return Some(if ((l.v189 as i64) != ((0.0_f64).to_bits() as i64)) { 1013 } else { 1073 });
        }
        1013 => {
            l.v297 = 1_i64;
            return Some(1014);
        }
        1014 => {
            return Some(if true { 1015 } else { 1070 });
        }
        1015 => {
            l.v299 = ((l.v297.wrapping_add((l.v410 as i64))) as u64);
            l.v300 = (0_i64 as i128);
            return Some(if ((l.v299 as i64) < (l.v434 as i64)) { 1016 } else { 1041 });
        }
        1016 => {
            l.v301 = (5_i64.wrapping_mul((l.v299 as i64)));
            l.v302 = ((l.v405 as i64).wrapping_add((40_i64.wrapping_mul((l.v299 as i64)))));
            l.v303 = ((l.v302 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v302 ^ -9223372036854775808_i64) >= 10_i64) { 1017 } else { 1018 });
        }
        1017 => {
            l.v303 = (5_i64 as u64);
            return Some(1018);
        }
        1018 => {
            l.v300 = (0_i64 as i128);
            l.v304 = (((l.v405 as i64).wrapping_add((8_i64.wrapping_mul(l.v301)))) as u64);
            return Some(match (l.v303 as i64) {
                0_i64 => 1020, /* unrecovered variant at 0x6f7d10 */
                _ => 1038, /* unrecovered default arm at 0x6f7d10 */
            });
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            l.v300 = (0_i64 as i128);
            return Some(1040);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            l.v300 = (0_i64 as i128);
            let _ = (((l.v300 as i64).wrapping_add(0_i64)), ((l.v304 as i64).wrapping_add(8_i64)));
            return Some(1040);
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            l.v305 = (((l.v304 as i64).wrapping_add(16_i64)) as u64);
            return Some(if (((l.v304 as i64).wrapping_add(8_i64)) != 0_i64) { 1025 } else { 1026 });
        }
        1025 => {
            l.v300 = (0_i64 as i128);
            let _ = (((l.v300 as i64).wrapping_add(0_i64)), (l.v305 as i64));
            return Some(1027);
        }
        1026 => {
            l.v308 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v305 as i64), 0_i64]), 0_i64]) as i128);
            l.v300 = (_mm_unpackhi_pd(&[(l.v308 as i64), (l.v308 as i64)]) as i128);
            let _ = (((l.v300 as i64).wrapping_add(0_i64)), (((l.v300 as i64).wrapping_add(0_i64)).wrapping_add(((l.v308 as i64).wrapping_add(0_i64)))));
            return Some(1027);
        }
        1027 => {
            return Some(1040);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            l.v300 = (((l.v304 as i64).wrapping_add(8_i64)) as i128);
            let _ = (((l.v300 as i64).wrapping_add(0_i64)), (l.v300 as i64));
            return Some(1040);
        }
        1030 => {
            return Some(1031);
        }
        1031 => {
            l.v300 = (((l.v304 as i64).wrapping_add(8_i64)) as i128);
            return Some(1040);
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            return Some(if (l.v302 == -1_i64) { 1034 } else { 1035 });
        }
        1034 => {
            l.v306 = ((l.v304 as i64).wrapping_add(16_i64));
            l.v307 = ((l.v304 as i64).wrapping_add(24_i64));
            return Some(1036);
        }
        1035 => {
            l.v306 = 1_i64;
            l.v307 = 0_i64;
            return Some(1036);
        }
        1036 => {
            let _ = (((l.v300 as i64).wrapping_add(0_i64)), sub_a05bb0(&[l.v306, l.v307, 0_i64]));
            return Some(1040);
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            return Some(1040);
        }
        1039 => {
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part26(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let log = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pow = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53cb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            return Some(1041);
        }
        1041 => {
            return Some(if (((l.v300 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 1042 } else { 1043 });
        }
        1042 => {
            l.v300 = (0_i64 as i128);
            return Some(1043);
        }
        1043 => {
            let _ = (l.v408, (l.v300 as i64));
            l.v309 = (log(&[fabs(&[((l.v300 as i64).wrapping_add(0_i64))])]) as f64);
            l.v316 = (sub_1fa22b0(&[l.v312, l.v313, l.v310, l.v311, l.v314, l.v315, ({ let _d = ((6.907755278982137_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v309 as i64).wrapping_div(_d) } })]) as f64);
            return Some(if (((l.v316 as i64) < ((1.0_f64).to_bits() as i64)) || ((l.v316 as i64) > ((3.0_f64).to_bits() as i64))) { 1044 } else { 1045 });
        }
        1044 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.src.wrapping_add(2_i64)), 0_i64);
            let _ = sub_a07480(&[l.src, l.v408]);
            let _ = qmemcpy(&[l.n, l.src, 24_i64]);
            return Some(1055);
        }
        1045 => {
            l.v317 = 0_i64;
            return Some(if ((l.v316 as i64) >= ((0.0_f64).to_bits() as i64)) { 1046 } else { 1047 });
        }
        1046 => {
            l.v317 = (l.v316 as i64);
            return Some(1047);
        }
        1047 => {
            return Some(if ((l.v316 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 1048 } else { 1049 });
        }
        1048 => {
            l.v317 = -1_i64;
            return Some(1049);
        }
        1049 => {
            let _ = ((l.src.wrapping_add(0_i64)), 468151435371_i64);
            let _ = ((((l.src.wrapping_add(1_i64)) as u32) as i64), 98_i64);
            l.v155 = (l.v317.wrapping_sub(1_i64));
            return Some(if ((l.v317.wrapping_sub(1_i64)) > 2_i64) { 1050 } else { 1052 });
        }
        1050 => {
            return Some(88);
        }
        1051 => {
            return Some(1052);
        }
        1052 => {
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), ((l.v439 as i64).wrapping_add((l.v317.wrapping_add(1_i64)))));
            l.v318 = (pow(&[((1000.0_f64).to_bits() as i64), (l.v316 as i64)]) as f64);
            let _ = sub_a53cb0(&[l.dest, 2_i64, ({ let _d = (l.v318 as i64); if _d == 0 { 0_i64 } else { l.v408.wrapping_div(_d) } })]);
            let _ = ((l.src.wrapping_add(0_i64)), l.dest);
            let _ = ((l.src.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(2_i64)), l.ptr);
            let _ = ((l.src.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.n, 0_i64, l.src]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1053 } else { 1054 });
        }
        1053 => {
            let _ = free(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(1054);
        }
        1054 => {
            return Some(1055);
        }
        1055 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.n);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, l.dest]);
            return Some(if ((l.n.wrapping_add(0_i64)) != 0_i64) { 1056 } else { 1057 });
        }
        1056 => {
            let _ = free(&[(l.n.wrapping_add(1_i64))]);
            return Some(1057);
        }
        1057 => {
            l.v319 = (l.src.wrapping_add(0_i64));
            l.v320 = (l.src.wrapping_add(1_i64));
            l.v321 = ((l.src.wrapping_add(2_i64)) as u64);
            return Some(if ((l.src.wrapping_add(2_i64)) > ((l.v406.wrapping_add(0_i64)).wrapping_sub(l.v295))) { 1058 } else { 1060 });
        }
        1058 => {
            return Some(1070);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            return Some(if ((l.src.wrapping_add(2_i64)) != 0_i64) { 1061 } else { 1063 });
        }
        1061 => {
            return Some(1071);
        }
        1062 => {
            return Some(1063);
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            l.v295 = (l.v295 as i64).wrapping_add((l.v321 as i64));
            let _ = ((l.v406.wrapping_add(2_i64)), l.v295);
            return Some(if (l.v319 != 0_i64) { 1065 } else { 1066 });
        }
        1065 => {
            let _ = free(&[l.v320]);
            return Some(1066);
        }
        1066 => {
            l.v298 = (l.v297.wrapping_add(((l.v429 as i64).wrapping_add(1_i64))));
            l.v297 = (l.v297 as i64).wrapping_add(1_i64) as i64;
            l.v189 = ((l.v401 as i64) as f64);
            return Some(if (l.v298 == 1_i64) { 1067 } else { 1069 });
        }
        1067 => {
            return Some(1074);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            return Some(1014);
        }
        1070 => {
            let _ = sub_18ae00(&[l.v406, l.v295, (l.src.wrapping_add(2_i64)), 1_i64, 1_i64]);
            let _ = ((l.v407.wrapping_add(0_i64)), (l.v406.wrapping_add(1_i64)));
            l.v295 = (l.v406.wrapping_add(2_i64));
            return Some(1071);
        }
        1071 => {
            let _ = memcpy(&[((l.v407.wrapping_add(0_i64)).wrapping_add(l.v295)), l.v320, (l.v321 as i64)]);
            return Some(1064);
        }
        1072 => {
            return Some(1073);
        }
        1073 => {
            return Some(1074);
        }
        1074 => {
            return Some(if (((l.v406.wrapping_add(0_i64)).wrapping_sub(l.v295)) <= 0_i64) { 1075 } else { 1076 });
        }
        1075 => {
            let _ = sub_18ae00(&[l.v406, l.v295, 5_i64, 1_i64, 1_i64]);
            l.v295 = (l.v406.wrapping_add(2_i64));
            return Some(1076);
        }
        1076 => {
            l.v126 = (((((l.v126 as i64) >> 32) << 32) | (((l.v435 as i64) as u32) as i64)));
            l.v322 = (l.v406.wrapping_add(1_i64));
            let _ = (((l.v406.wrapping_add(1_i64)).wrapping_add((l.v295.wrapping_add(4_i64)))), 62_i64);
            let _ = ((l.v295.wrapping_add(l.v322)), 1920216892_i64);
            let _ = ((l.v406.wrapping_add(2_i64)), (l.v295.wrapping_add(5_i64)));
            l.v323 = ((l.v454 as i64) as u64);
            return Some(if ((l.v13 as i64) >= (l.v454 as i64)) { 1077 } else { 1078 });
        }
        1077 => {
            let _ = sub_172658(&[(l.v13 as i64), (l.v454 as i64), 0_i64]);
            return Some(1078);
        }
        1078 => {
            l.v324 = l.v453;
            l.v325 = ((l.v456 as i64) as i32);
            l.v326 = (l.v453.wrapping_add(l.v498));
            return Some(if ((l.v453.wrapping_add(l.v498)) != 0_i64) { 1079 } else { 1080 });
        }
        1079 => {
            let _ = free(&[(l.v326.wrapping_add(1_i64))]);
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part27(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5c2ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ffda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            let _ = qmemcpy(&[l.v326, l.v406, 24_i64]);
            let _ = ((l.v326.wrapping_add(6_i64)), ((l.v325 as i64).wrapping_add(1_i64)));
            return Some(if (l.v487 != 0_i64) { 1081 } else { 1082 });
        }
        1081 => {
            let _ = free(&[l.v488]);
            return Some(1082);
        }
        1082 => {
            l.v327 = ((l.v410 as i64) as f64);
            return Some(if ((l.v423 as i64) != 0_i64) { 1083 } else { 1084 });
        }
        1083 => {
            let _ = sub_62cab0(&[l.v482]);
            return Some(1084);
        }
        1084 => {
            return Some(if ((l.v419 as i64) != 0_i64) { 1085 } else { 1086 });
        }
        1085 => {
            let _ = sub_62cab0(&[l.v462]);
            return Some(1086);
        }
        1086 => {
            return Some(if (((if ((l.v427.wrapping_sub(1_i64)) < -2_i64) { 1_i64 } else { 0_i64 }) & l.v126) != 0_i64) { 1087 } else { 1088 });
        }
        1087 => {
            let _ = free(&[l.v424]);
            return Some(1088);
        }
        1088 => {
            l.v190 = ((l.v327 as i64).wrapping_add(376_i64));
            return Some(if (l.v190 != (l.v497 as i64)) { 1089 } else { 1091 });
        }
        1089 => {
            return Some(686);
        }
        1090 => {
            return Some(1091);
        }
        1091 => {
            return Some(1093);
        }
        1092 => {
            return Some(686);
        }
        1093 => {
            l.v349 = ((l.v439 as i64) as u64);
            return Some(if ((l.v439 as i64) == 0_i64) { 1094 } else { 1096 });
        }
        1094 => {
            return Some(683);
        }
        1095 => {
            return Some(1096);
        }
        1096 => {
            l.v434 = ((8_i64.wrapping_mul((l.v439 as i64))) as u64);
            l.v350 = sub_308640(&[(8_i64.wrapping_mul((l.v439 as i64))), 8_i64]);
            return Some(if (l.v350 == 0_i64) { 1097 } else { 1099 });
        }
        1097 => {
            return Some(333);
        }
        1098 => {
            return Some(1099);
        }
        1099 => {
            l.v352 = l.v350;
            return Some(if ((l.v349 as i64) >= 4_i64) { 1100 } else { 1107 });
        }
        1100 => {
            l.v353 = ((l.v349 as i64) & 576460752303423484_i64);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v355 = (0_i64 as u64);
            l.v356 = (_mm_load_si128(&[0_i64]) as i128);
            l.v357 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(1101);
        }
        1101 => {
            let _ = ((l.v352.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v355 as i64).wrapping_div(_d) } }))), (l.si128 as i64));
            let _ = ((l.v352.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v355 as i64).wrapping_div(_d) } }).wrapping_add(2_i64)))), _mm_add_epi64(&[(l.si128 as i64), (l.v356 as i64)]));
            l.si128 = (_mm_add_epi64(&[(l.si128 as i64), (l.v357 as i64)]) as i128);
            l.v355 = ((l.v355 as i64).wrapping_add(32_i64) as u64);
            return Some(if (((8_i64.wrapping_mul((l.v349 as i64))) & -32_i64) != (l.v355 as i64)) { 1101 } else { 1102 });
        }
        1102 => {
            return Some(if ((l.v349 as i64) != l.v353) { 1103 } else { 1105 });
        }
        1103 => {
            return Some(1109);
        }
        1104 => {
            return Some(1105);
        }
        1105 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v437);
            let _ = ((l.src.wrapping_add(0_i64)), l.dest);
            return Some(1112);
        }
        1106 => {
            return Some(1107);
        }
        1107 => {
            l.v353 = 0_i64;
            return Some(1108);
        }
        1108 => {
            return Some(1109);
        }
        1109 => {
            let _ = ((l.v352.wrapping_add(l.v353)), l.v353);
            l.v353 = (l.v353 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v349 as i64) != l.v353) { 1108 } else { 1110 });
        }
        1110 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v437);
            let _ = ((l.src.wrapping_add(0_i64)), l.dest);
            return Some(if ((l.v349 as i64) != 1_i64) { 1111 } else { 1116 });
        }
        1111 => {
            return Some(1112);
        }
        1112 => {
            return Some(if ((l.v349 as i64) >= 21_i64) { 1113 } else { 1114 });
        }
        1113 => {
            let _ = sub_5c2ef0(&[l.v352, (l.v349 as i64), l.src, (l.si128 as i64)]);
            return Some(1115);
        }
        1114 => {
            let _ = sub_6ffda0(&[l.v352, (l.v349 as i64), l.dest, (l.si128 as i64)]);
            return Some(1115);
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            l.v405 = ((l.v323 as i64) as u64);
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.n.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v407.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v358 = (0_i64 as u64);
            l.v359 = (0_i64 as u64);
            let _ = ((l.v408.wrapping_add(0_i64)), l.v352);
            return Some(1117);
        }
        1117 => {
            l.v360 = ((l.v352.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v359 as i64).wrapping_div(_d) } }))) as u64);
            return Some(if ((l.v360 as i64) >= (l.v405 as i64)) { 1118 } else { 1119 });
        }
        1118 => {
            let _ = sub_172658(&[(l.v360 as i64), (l.v405 as i64), 0_i64]);
            return Some(1119);
        }
        1119 => {
            l.v361 = (32_i64.wrapping_mul((l.v360 as i64)));
            let _ = qmemcpy(&[l.src, (l.v324.wrapping_add(l.v361)), 24_i64]);
            l.v362 = ((l.v324.wrapping_add((l.v361.wrapping_add(24_i64)))) as u32);
            let _ = ((l.v324.wrapping_add(l.v361)), 0_i64);
            let _ = ((l.v324.wrapping_add((l.v361.wrapping_add(8_i64)))), 1_i64);
            let _ = ((l.v324.wrapping_add((l.v361.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v324.wrapping_add((l.v361.wrapping_add(24_i64)))), 0_i64);
            let _ = qmemcpy(&[l.dest, l.src, 24_i64]);
            return Some(if ((l.v362 as i64) >= 2_i64) { 1120 } else { 1123 });
        }
        _ => None,
    }
}

// split-helper 29/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part28(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            l.v366 = ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if ((((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_sub(((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)))) <= 0_i64) { 1121 } else { 1122 });
        }
        1121 => {
            let _ = sub_18ae00(&[l.dest, ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), 16_i64, 1_i64, 1_i64]);
            l.v366 = ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(1122);
        }
        1122 => {
            let _ = ((((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(l.v366)), _mm_loadu_si128(&[0_i64]));
            l.v365 = (l.v366.wrapping_add(16_i64));
            return Some(1126);
        }
        1123 => {
            l.v363 = ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if ((((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_sub(((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)))) <= 0_i64) { 1124 } else { 1125 });
        }
        1124 => {
            let _ = sub_18ae00(&[l.dest, ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), 48_i64, 1_i64, 1_i64]);
            l.v363 = ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(1125);
        }
        1125 => {
            l.v364 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = ((((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v363.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v364.wrapping_add((l.v363.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v364.wrapping_add(l.v363)), _mm_loadu_si128(&[0_i64]));
            l.v365 = (l.v363.wrapping_add(48_i64));
            return Some(1126);
        }
        1126 => {
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v365);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.dest);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.src, 0_i64, l.ptr]);
            l.v367 = (l.src.wrapping_add(0_i64));
            l.v368 = (l.src.wrapping_add(1_i64));
            l.v369 = ((l.src.wrapping_add(2_i64)) as u64);
            return Some(if ((l.src.wrapping_add(2_i64)) > ((l.n.wrapping_add(0_i64)).wrapping_sub((l.v358 as i64)))) { 1127 } else { 1128 });
        }
        1127 => {
            let _ = sub_18ae00(&[l.n, (l.v358 as i64), (l.src.wrapping_add(2_i64)), 1_i64, 1_i64]);
            let _ = ((l.v407.wrapping_add(0_i64)), (l.n.wrapping_add(1_i64)));
            l.v358 = ((l.n.wrapping_add(2_i64)) as u64);
            return Some(1132);
        }
        1128 => {
            return Some(if ((l.src.wrapping_add(2_i64)) == 0_i64) { 1129 } else { 1131 });
        }
        1129 => {
            return Some(1133);
        }
        1130 => {
            return Some(1131);
        }
        1131 => {
            return Some(1132);
        }
        1132 => {
            let _ = memcpy(&[((l.v407.wrapping_add(0_i64)).wrapping_add((l.v358 as i64))), l.v368, (l.v369 as i64)]);
            return Some(1133);
        }
        1133 => {
            l.v358 = ((l.v358 as i64).wrapping_add((l.v369 as i64)) as u64);
            let _ = ((l.n.wrapping_add(2_i64)), (l.v358 as i64));
            return Some(if (l.v367 != 0_i64) { 1134 } else { 1135 });
        }
        1134 => {
            let _ = free(&[l.v368]);
            return Some(1135);
        }
        1135 => {
            l.v352 = (l.v408.wrapping_add(0_i64));
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1136 } else { 1137 });
        }
        1136 => {
            let _ = free(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(1137);
        }
        1137 => {
            l.v359 = ((l.v359 as i64).wrapping_add(8_i64) as u64);
            return Some(if ((l.v434 as i64) != (l.v359 as i64)) { 1117 } else { 1138 });
        }
        1138 => {
            l.v405 = ((l.v358 as i64) as u64);
            let _ = free(&[l.v352]);
            l.v354 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v269 = ((l.n.wrapping_add(1_i64)) as u64);
            return Some(1139);
        }
        1139 => {
            l.v370 = l.v453;
            l.v371 = ((l.v454 as i64) as u64);
            return Some(if ((l.v454 as i64) != 0_i64) { 1140 } else { 1145 });
        }
        1140 => {
            l.v372 = (l.v453.wrapping_add(8_i64));
            return Some(1141);
        }
        1141 => {
            return Some(if ((l.v372.wrapping_sub(1_i64)) != 0_i64) { 1142 } else { 1143 });
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            l.v372 = (l.v372 as i64).wrapping_add(4_i64);
            l.v371 = (l.v371 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v371 as i64) != 0_i64) { 1141 } else { 1144 });
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            return Some(if (l.v452 != 0_i64) { 1146 } else { 1147 });
        }
        1146 => {
            let _ = free(&[l.v370]);
            return Some(1147);
        }
        1147 => {
            l.v373 = l.v438;
            l.v374 = ((l.v439 as i64) as u64);
            return Some(if ((l.v439 as i64) != 0_i64) { 1148 } else { 1153 });
        }
        1148 => {
            l.v375 = (l.v438.wrapping_add(8_i64));
            return Some(1149);
        }
        1149 => {
            return Some(if ((l.v375.wrapping_sub(1_i64)) > 0_i64) { 1150 } else { 1151 });
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            l.v375 = (l.v375 as i64).wrapping_add(3_i64);
            l.v374 = (l.v374 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v374 as i64) != 0_i64) { 1149 } else { 1152 });
        }
        1152 => {
            return Some(1153);
        }
        1153 => {
            return Some(if (l.v437 != 0_i64) { 1154 } else { 1155 });
        }
        1154 => {
            let _ = free(&[l.v373]);
            return Some(1155);
        }
        1155 => {
            l.v13 = (l.v409 as u64);
            l.v189 = ((l.v401 as i64) as f64);
            return Some(if ((l.v465.wrapping_add(0_i64)) != 0_i64) { 1156 } else { 1161 });
        }
        1156 => {
            let _ = sub_13cdfd0(&[l.v465]);
            l.v376 = (l.v465.wrapping_add(0_i64));
            return Some(if ((l.v465.wrapping_add(0_i64)) != -1_i64) { 1157 } else { 1160 });
        }
        1157 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 1158 } else { 1159 });
        }
        1158 => {
            let _ = free(&[l.v376]);
            return Some(1159);
        }
        1159 => {
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part29(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ffce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1161);
        }
        1161 => {
            l.v377 = (l.v479.wrapping_add(0_i64));
            return Some(if ((l.v479.wrapping_add(0_i64)) != 0_i64) { 1162 } else { 1168 });
        }
        1162 => {
            let _ = sub_13cdfd0(&[l.v479]);
            return Some(if (l.v377 != -1_i64) { 1163 } else { 1167 });
        }
        1163 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 1164 } else { 1166 });
        }
        1164 => {
            return Some(1165);
        }
        1165 => {
            let _ = free(&[l.v377]);
            return Some(1166);
        }
        1166 => {
            return Some(1167);
        }
        1167 => {
            return Some(1168);
        }
        1168 => {
            return Some(1169);
        }
        1169 => {
            l.v387 = ((if ((l.v354 as i64) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v354 as i64) == -1_i64) { 1170 } else { 1171 });
        }
        1170 => {
            l.v354 = (0_i64 as u64);
            return Some(1171);
        }
        1171 => {
            l.v388 = 1_i64;
            return Some(if (!((l.v387 as i64) != 0_i64)) { 1172 } else { 1173 });
        }
        1172 => {
            l.v388 = (l.v269 as i64);
            return Some(1173);
        }
        1173 => {
            l.v389 = ((l.v405 as i64) as u64);
            return Some(if ((l.v387 as i64) != 0_i64) { 1174 } else { 1175 });
        }
        1174 => {
            l.v389 = (0_i64 as u64);
            return Some(1175);
        }
        1175 => {
            let _ = qmemcpy(&[l.src, l.v433, 24_i64]);
            let _ = qmemcpy(&[(l.src.wrapping_add(3_i64)), l.v461, 24_i64]);
            l.v390 = l.v430;
            let _ = (l.v430, l.v433);
            let _ = ((l.v390.wrapping_add(2_i64)), (l.src.wrapping_add(4_i64)));
            let _ = ((l.v390.wrapping_add(2_i64)), (l.src.wrapping_add(2_i64)));
            let _ = ((l.v390.wrapping_add(3_i64)), (l.src.wrapping_add(3_i64)));
            let _ = ((l.v390.wrapping_add(6_i64)), (l.v354 as i64));
            let _ = ((l.v390.wrapping_add(7_i64)), l.v388);
            let _ = ((l.v390.wrapping_add(8_i64)), (l.v389 as i64));
            let _ = sub_62cab0(&[l.v516]);
            let _ = sub_6ffce0(&[l.v467]);
            l.v8 = l.v416;
            l.v20 = l.v413;
            return Some(if (l.v421 != 0_i64) { 1176 } else { 1183 });
        }
        1176 => {
            l.v391 = (l.v458.wrapping_add(8_i64));
            return Some(1177);
        }
        1177 => {
            let _ = sub_13cdfd0(&[l.v391]);
            l.v392 = l.v391;
            return Some(if (l.v391 != -1_i64) { 1178 } else { 1181 });
        }
        1178 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 1179 } else { 1180 });
        }
        1179 => {
            let _ = free(&[l.v392]);
            return Some(1180);
        }
        1180 => {
            return Some(1181);
        }
        1181 => {
            l.v391 = (l.v391 as i64).wrapping_add(4_i64);
            l.v421 = (l.v421 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v421 != 0_i64) { 1177 } else { 1182 });
        }
        1182 => {
            return Some(1183);
        }
        1183 => {
            return Some(if (!((l.v403 as i64) != 0_i64)) { 1184 } else { 1185 });
        }
        1184 => {
            let _ = free(&[l.v458]);
            return Some(1185);
        }
        1185 => {
            let _ = sub_13cdfd0(&[l.v499]);
            l.v393 = l.v459;
            return Some(if (l.v459 != -1_i64) { 1186 } else { 1189 });
        }
        1186 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 1187 } else { 1188 });
        }
        1187 => {
            let _ = free(&[l.v393]);
            return Some(1188);
        }
        1188 => {
            return Some(1189);
        }
        1189 => {
            return Some(if ((l.v490.wrapping_add(0_i64)) != -1_i64) { 1190 } else { 1191 });
        }
        1190 => {
            let _ = sub_62cab0(&[l.v490]);
            return Some(1191);
        }
        1191 => {
            let _ = sub_62cab0(&[l.v519]);
            let _ = sub_62cab0(&[l.v517]);
            let _ = sub_62cab0(&[l.v523]);
            return Some(if ((((l.v501.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 1192 } else { 1193 });
        }
        1192 => {
            let _ = sub_62cab0(&[l.v501]);
            return Some(1193);
        }
        1193 => {
            return Some(if (l.v450 != 0_i64) { 1194 } else { 1199 });
        }
        1194 => {
            let _ = sub_13cdfd0(&[l.v485]);
            l.v394 = l.v450;
            return Some(if (l.v450 != -1_i64) { 1195 } else { 1198 });
        }
        1195 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 1196 } else { 1197 });
        }
        1196 => {
            let _ = free(&[l.v394]);
            return Some(1197);
        }
        1197 => {
            return Some(1198);
        }
        1198 => {
            return Some(1199);
        }
        1199 => {
            let _ = sub_62cab0(&[l.v502]);
            return Some(if ((l.v189 as i64) != ((0.0_f64).to_bits() as i64)) { 1200 } else { 1205 });
        }
        _ => None,
    }
}

// split-helper 31/31 | addr=0x6f7d10 | source=crates/kr-app/src/play/ioleaders.rs:22 | blocks=1200..1221
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f7d10_part30(l: &mut Locals6F7D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            l.v395 = (l.v20.wrapping_add(1_i64));
            return Some(1201);
        }
        1201 => {
            return Some(if ((l.v395.wrapping_sub(1_i64)) != 0_i64) { 1202 } else { 1203 });
        }
        1202 => {
            return Some(1203);
        }
        1203 => {
            l.v395 = (l.v395 as i64).wrapping_add(3_i64);
            let _ = (((l.v189 as i64).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v189 as i64) != ((0.0_f64).to_bits() as i64)) { 1201 } else { 1204 });
        }
        1204 => {
            return Some(1205);
        }
        1205 => {
            return Some(1206);
        }
        1206 => {
            return Some(if (l.v460 != 0_i64) { 1207 } else { 1208 });
        }
        1207 => {
            let _ = free(&[l.v20]);
            return Some(1208);
        }
        1208 => {
            let _ = sub_62cab0(&[(l.v475 as i64)]);
            return Some(if ((l.v13 as i64) != 0_i64) { 1209 } else { 1214 });
        }
        1209 => {
            let _ = sub_13cdfd0(&[l.v483]);
            return Some(if ((l.v13 as i64) != -1_i64) { 1210 } else { 1213 });
        }
        1210 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 1211 } else { 1212 });
        }
        1211 => {
            let _ = free(&[(l.v13 as i64)]);
            return Some(1212);
        }
        1212 => {
            return Some(1213);
        }
        1213 => {
            return Some(1214);
        }
        1214 => {
            let _ = sub_62cab0(&[l.v507]);
            let _ = sub_13cdfd0(&[l.v471]);
            return Some(if (l.v8 != -1_i64) { 1215 } else { 1218 });
        }
        1215 => {
            l.v387 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v387 as i64) != 0_i64) { 1216 } else { 1217 });
        }
        1216 => {
            let _ = free(&[l.v8]);
            return Some(1217);
        }
        1217 => {
            return Some(1218);
        }
        1218 => {
            return Some(1219);
        }
        1219 => {
            let _ = sub_62cab0(&[l.v512]);
            l._ret = sub_62cab0(&[l.v524]);
            return None;
        }
        1220 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6f7d10 | size=24793B | source=crates/kr-app/src/play/ioleaders.rs:22
// attributed_module=kr_app::play::ioleaders | attr_crate=kr-app | attr_source=crates/kr-app/src/play/ioleaders.rs:22 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6f7d10(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: u64, mut a5: u64) -> i64 {
    let mut l = Locals6F7D10 {
        a1,
        a2,
        a3,
        a4,
        a5,
        dest: 0_i64,
        n: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_u64,
        v103: 0_i128,
        v104: 0_u64,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i128,
        v109: 0.0_f64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0.0_f64,
        v112: 0_i64,
        v113: 0_i32,
        v114: 0_u64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0.0_f64,
        v128: 0_u64,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0.0_f64,
        v132: 0.0_f64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_u64,
        v139: 0_i128,
        v14: 0_i32,
        v140: 0_u64,
        v141: 0_u64,
        v142: 0_u64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i128,
        v146: 0.0_f64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0.0_f64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0.0_f64,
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
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i32,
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
        v178: 0_i32,
        v179: 0_i64,
        v18: 0.0_f64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_u64,
        v184: 0_i64,
        v185: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0.0_f64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0.0_f64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0.0_f64,
        v197: 0.0_f64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i32,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_u64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i8,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0.0_f64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_u32,
        v225: 0_i64,
        v226: 0_i32,
        v227: 0_i32,
        v228: false,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_u32,
        v231: 0_u64,
        v232: 0_i64,
        v233: 0_i128,
        v234: 0_u64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i32,
        v241: 0_i32,
        v242: 0_i32,
        v243: 0_u8,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_u64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_u64,
        v254: 0_u64,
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
        v266: 0_u64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_u64,
        v27: 0_i64,
        v270: 0_i8,
        v271: 0_u64,
        v272: 0.0_f64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_u64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_u64,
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
        v299: 0_u64,
        v30: 0_i64,
        v300: 0_i128,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_u64,
        v304: 0_u64,
        v305: 0_u64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i128,
        v309: 0.0_f64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0.0_f64,
        v317: 0_i64,
        v318: 0.0_f64,
        v319: 0_i64,
        v32: 0_u64,
        v320: 0_i64,
        v321: 0_u64,
        v322: 0_i64,
        v323: 0_u64,
        v324: 0_i64,
        v325: 0_i32,
        v326: 0_i64,
        v327: 0.0_f64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i32,
        v335: 0_i64,
        v336: 0_i8,
        v337: 0_u64,
        v338: 0_i8,
        v339: 0_i8,
        v34: 0_i64,
        v340: 0_u32,
        v341: 0_u32,
        v342: 0_u32,
        v343: 0_i8,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_u64,
        v35: 0_i8,
        v350: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_u64,
        v355: 0_u64,
        v356: 0_i128,
        v357: 0_i128,
        v358: 0_u64,
        v359: 0_u64,
        v36: 0_i64,
        v360: 0_u64,
        v361: 0_i64,
        v362: 0_u32,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_u64,
        v37: 0_i32,
        v370: 0_i64,
        v371: 0_u64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_u64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i32,
        v379: 0_u64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_u64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_u64,
        v385: 0_i64,
        v386: 0_i64,
        v387: false,
        v388: 0_i64,
        v389: 0_u64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v397: 0_i32,
        v398: 0_i32,
        v399: 0.0_f64,
        v40: 0_i64,
        v400: 0_u8,
        v401: 0.0_f64,
        v402: 0_i64,
        v403: false,
        v404: 0_u8,
        v405: 0_u64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0.0_f64,
        v411: 0_i16,
        v412: 0_i8,
        v413: 0_i64,
        v415: 0_i128,
        v416: 0_i64,
        v417: 0_i128,
        v418: 0_i64,
        v419: 0_i32,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_u64,
        v423: 0_u64,
        v424: 0_i64,
        v425: 0_i32,
        v426: 0_i32,
        v427: 0_i64,
        v428: 0_u64,
        v429: 0_u64,
        v43: 0_i64,
        v430: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_u64,
        v435: 0_i32,
        v436: 0_i32,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_u64,
        v44: 0_i8,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0.0_f64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_u64,
        v455: 0_i64,
        v456: 0_i32,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i128,
        v464: 0_i64,
        v465: 0_i64,
        v467: 0_i64,
        v468: 0_u64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_u32,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i32,
        v474: 0_i128,
        v475: 0_i8,
        v476: 0_i64,
        v477: 0_i128,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i128,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i32,
        v485: 0_i64,
        v486: 0_i32,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i32,
        v494: 0_i128,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_u64,
        v498: 0_i64,
        v499: 0_i64,
        v50: 0_i64,
        v500: 0_i32,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i32,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i32,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i32,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_u64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0_i64,
        v53: 0_i64,
        v54: 0_u32,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u8,
        v58: 0_i8,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i32,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v75: 0_i64,
        v76: 0.0_f64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u32,
        v8: 0_i64,
        v80: 0.0_f64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i8,
        v84: 0.0_f64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0.0_f64,
        v9: 0_i32,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i8,
        v94: 0_i8,
        v95: 0.0_f64,
        v96: 0_i64,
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
            0 => sub_6f7d10_part0(&mut l, _pc),
            1 => sub_6f7d10_part1(&mut l, _pc),
            2 => sub_6f7d10_part2(&mut l, _pc),
            3 => sub_6f7d10_part3(&mut l, _pc),
            4 => sub_6f7d10_part4(&mut l, _pc),
            5 => sub_6f7d10_part5(&mut l, _pc),
            6 => sub_6f7d10_part6(&mut l, _pc),
            7 => sub_6f7d10_part7(&mut l, _pc),
            8 => sub_6f7d10_part8(&mut l, _pc),
            9 => sub_6f7d10_part9(&mut l, _pc),
            10 => sub_6f7d10_part10(&mut l, _pc),
            11 => sub_6f7d10_part11(&mut l, _pc),
            12 => sub_6f7d10_part12(&mut l, _pc),
            13 => sub_6f7d10_part13(&mut l, _pc),
            14 => sub_6f7d10_part14(&mut l, _pc),
            15 => sub_6f7d10_part15(&mut l, _pc),
            16 => sub_6f7d10_part16(&mut l, _pc),
            17 => sub_6f7d10_part17(&mut l, _pc),
            18 => sub_6f7d10_part18(&mut l, _pc),
            19 => sub_6f7d10_part19(&mut l, _pc),
            20 => sub_6f7d10_part20(&mut l, _pc),
            21 => sub_6f7d10_part21(&mut l, _pc),
            22 => sub_6f7d10_part22(&mut l, _pc),
            23 => sub_6f7d10_part23(&mut l, _pc),
            24 => sub_6f7d10_part24(&mut l, _pc),
            25 => sub_6f7d10_part25(&mut l, _pc),
            26 => sub_6f7d10_part26(&mut l, _pc),
            27 => sub_6f7d10_part27(&mut l, _pc),
            28 => sub_6f7d10_part28(&mut l, _pc),
            29 => sub_6f7d10_part29(&mut l, _pc),
            30 => sub_6f7d10_part30(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x6f4a60 | source=crates/kr-app/src/play/ioleaders.rs:317 | blocks=110 | chunks=3
#[allow(dead_code)]
struct Locals6F4A60 {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    v10: i64,
    v11: i64,
    v12: i8,
    v14: u64,
    v15: u32,
    v16: i8,
    v17: u32,
    v18: u64,
    v19: u64,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: i32,
    v26: i32,
    v27: u64,
    v28: i64,
    v29: u64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: u128,
    v35: i64,
    v36: i32,
    v37: bool,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i32,
    v43: u128,
    v44: i128,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v53: i64,
    v54: i64,
    v6: bool,
    v7: i32,
    v8: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x6f4a60 | source=crates/kr-app/src/play/ioleaders.rs:317 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f4a60_part0(l: &mut Locals6F4A60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63e050 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63ef20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = l.a1;
            l.v5 = (l.a1.wrapping_add(12624_i64));
            return Some(if (l.v5 == -1_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(8);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if (l.v5 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l._ret = l.v4;
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v6 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v6 as i64) != 0_i64)) { 7 } else { 109 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v7 = ((l.a1.wrapping_add(12640_i64)) as i32);
            l.v8 = (l.a1.wrapping_add(12632_i64));
            return Some(if (l.v8 == 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(18);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if (l.v8 == (0_i64.wrapping_add(1_i64))) { 12 } else { 16 });
        }
        12 => {
            l.v10 = malloc(&[16_i64]);
            return Some(if (l.v10 == 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_16c986(&[8_i64, 16_i64]);
            return Some(14);
        }
        14 => {
            l.v11 = l.v10;
            let _ = ((l.v10.wrapping_add(1_i64)), 1_i64);
            l.v8 = (l.v10.wrapping_add(2_i64));
            let _ = ((l.v4.wrapping_add(12632_i64)), l.v8);
            let _ = (l.v11, 2_i64);
            return Some(18);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v6 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v6 as i64) != 0_i64)) { 17 } else { 108 });
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = ((l.v41.wrapping_add(0_i64)), l.v5);
            let _ = ((l.v41.wrapping_add(1_i64)), l.v8);
            l.v42 = ((l.v7 as i64) as i32);
            let _ = sub_6490f0(&[l.v40, l.v41, 0_i64, 11_i64]);
            l.v12 = ((l.v40.wrapping_add(0_i64)) as i8);
            return Some(if (((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) || (((((l.v40.wrapping_add(1_i64)) as u8) as i64) != 8_i64) || (({ let _ = sub_62cab0(&[(l.v40.wrapping_add(1_i64))]); ({ let _ = sub_6490f0(&[l.v40, l.v41, 0_i64, 13_i64]); ({ let _ = ({ l.v12 = ((l.v40.wrapping_add(0_i64)) as i8); (l.v12 as i64) }); ((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) }) }) }) || ((((l.v40.wrapping_add(1_i64)) as u8) as i64) != 8_i64)))) { 19 } else { 33 });
        }
        19 => {
            return Some(if ((l.v12 as i64) == -1_i64) { 20 } else { 24 });
        }
        20 => {
            let _ = sub_62cab0(&[(l.v40.wrapping_add(1_i64))]);
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = sub_13cdfd0(&[l.v41]);
            return Some(if (l.v5 == -1_i64) { 21 } else { 23 });
        }
        21 => {
            l._ret = l.v4;
            return None;
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(28);
        }
        24 => {
            let _ = sub_62d220(&[l.v40]);
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = sub_13cdfd0(&[l.v41]);
            return Some(if (l.v5 == -1_i64) { 25 } else { 27 });
        }
        25 => {
            l._ret = l.v4;
            return None;
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v6 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v6 as i64) != 0_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = free(&[l.v5]);
            return Some(31);
        }
        31 => {
            l._ret = l.v4;
            return None;
        }
        32 => {
            return Some(33);
        }
        33 => {
            let _ = sub_62cab0(&[(l.v40.wrapping_add(1_i64))]);
            return Some(if (l.a3 != 0_i64) { 34 } else { 35 });
        }
        34 => {
            let _ = sub_613a90(&[(l.v43 as i64), l.a2]);
            let _ = ((l.v40.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_60a220(&[l.v40]);
            return Some(36);
        }
        35 => {
            let _ = ((l.v40.wrapping_add(0_i64)), -9223372036854775808_i64);
            l.v44 = ((l.v40.wrapping_add(2_i64)) as i128);
            l.v45 = (l.v40.wrapping_add(4_i64));
            l.v43 = (__PAIR128__(&[(l.v40.wrapping_add(1_i64)), -9223372036854775808_i64]) as u128);
            return Some(36);
        }
        36 => {
            let _ = sub_63e050(&[l.v40, l.v4, (l.v43 as i64)]);
            return Some(if (((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) || ({ let _ = qmemcpy(&[l.v54, (l.v40.wrapping_add(1_i64)), 40_i64]); ({ let _ = sub_63ef20(&[l.v40, l.v41, 0_i64, 14_i64, l.v54]); ((((l.v40.wrapping_add(0_i64)) as u8) as i64) != 255_i64) }) })) { 37 } else { 40 });
        }
        37 => {
            let _ = sub_62d220(&[l.v40]);
            return Some(38);
        }
        38 => {
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(43);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x6f4a60 | source=crates/kr-app/src/play/ioleaders.rs:317 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f4a60_part1(l: &mut Locals6F4A60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1188430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1281110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12fc8e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f7d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v14 = (((l.v43 as i64) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v43 as i64) != -9223372036854775808_i64) { 41 } else { 106 });
        }
        41 => {
            return Some(if ((l.v14 as i64) == 1_i64) { 42 } else { 48 });
        }
        42 => {
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | ((BYTE8(&[(l.v43 as i64)]) as u32) as i64)));
            l.v4 = (((((l.v4 as i64) >> 8) << 8) | (((BYTE8(&[(l.v43 as i64)]) ^ 1_i64) as u8) as i64)));
            return Some(43);
        }
        43 => {
            let _ = sub_60a220(&[(l.v43 as i64)]);
            let _ = sub_13cdfd0(&[l.v41]);
            return Some(if (l.v5 == -1_i64) { 44 } else { 46 });
        }
        44 => {
            l._ret = l.v4;
            return None;
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(29);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if ((l.v14 as i64) != 7_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(38);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = sub_6f7d10(&[l.v40, l.v4, l.v41, (l.v44 as i64), ((l.v44 as i64).wrapping_add(1_i64))]);
            return Some(if ((l.v40.wrapping_add(0_i64)) != -1_i64) { 52 } else { 105 });
        }
        52 => {
            let _ = qmemcpy(&[l.v47, (l.v40.wrapping_add(6_i64)), 24_i64]);
            let _ = qmemcpy(&[l.v46, l.v40, 0_i64]);
            return Some(if (sub_12fc8e0(&[l.v4, 0_i64, 15_i64]) != 1_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_6fddf0(&[]);
            return Some(54);
        }
        54 => {
            l.v16 = (1_i64 as i8);
            return Some(if (sub_12fc8e0(&[l.v4, 0_i64, 15_i64]) != 1_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(86);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v17 = ((l.v15 as i64) as u32);
            l.v18 = (((l.v15 as i64) & 16777215_i64) as u64);
            l.v19 = ((l.v4.wrapping_add(3088_i64)) as u64);
            return Some(if ((l.v19 as i64) > (l.v18 as i64)) { 58 } else { 104 });
        }
        58 => {
            l.v20 = (l.v4.wrapping_add(3080_i64));
            l.v50 = (((l.v15 as i64) & 16777215_i64) as u64);
            l.v21 = (l.v20.wrapping_add(((2184_i64.wrapping_mul((l.v18 as i64))).wrapping_add(1720_i64))));
            l.v49 = (2184_i64.wrapping_mul((l.v18 as i64)));
            let _ = sub_1281110(&[l.v51, l.v21, (l.v20.wrapping_add(((2184_i64.wrapping_mul((l.v18 as i64))).wrapping_add(1728_i64))))]);
            l.v22 = ((l.v46.wrapping_add(5_i64)) as u64);
            l.v37 = ((if ((l.v46.wrapping_add(5_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.v46.wrapping_add(5_i64)) == 0_i64) || ((l.v53 != (l.v46.wrapping_add(5_i64))) || (l.v53 != (l.v4.wrapping_add(7560_i64))))) { 59 } else { 61 });
        }
        59 => {
            return Some(77);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v23 = 1_i64;
            l.v24 = l.ptr;
            return Some(62);
        }
        62 => {
            l.v25 = ((l.ptr.wrapping_add((l.v23.wrapping_sub(1_i64)))) as i32);
            l.v26 = (((l.v4.wrapping_add(7552_i64)).wrapping_add(((4_i64.wrapping_mul(l.v23)).wrapping_sub(4_i64)))) as i32);
            return Some(if ((l.v25 as i64) != (l.v26 as i64)) { 63 } else { 65 });
        }
        63 => {
            return Some(66);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v6 = ((if ((l.v46.wrapping_add(5_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v6 as i64) != 0_i64)) { 62 } else { 66 });
        }
        66 => {
            return Some(if (((l.v25 as i64) == (l.v26 as i64)) && (((l.v4.wrapping_add(7536_i64)) == (l.v46.wrapping_add(5_i64))) && ({ let _ = ({ let _ = (l.v40.wrapping_add(0_i64)); l.ptr }); ({ let _ = ({ let _ = (l.v40.wrapping_add(1_i64)); (l.ptr.wrapping_add((4_i64.wrapping_mul((l.v46.wrapping_add(5_i64)))))) }); (sub_6fe070(&[l.v40, (l.v4.wrapping_add(3080_i64)), (l.v4.wrapping_add(3088_i64)), l.v23]) != 0_i64) }) }))) { 67 } else { 76 });
        }
        67 => {
            l.v38 = (l.v46.wrapping_add(4_i64));
            l.v48 = (24_i64.wrapping_mul((l.v22 as i64)));
            l.v27 = (0_i64 as u64);
            l.v28 = 0_i64;
            return Some(68);
        }
        68 => {
            l.v29 = ((l.v4.wrapping_add(7536_i64)) as u64);
            return Some(if ((l.v27 as i64) >= (l.v29 as i64)) { 69 } else { 70 });
        }
        69 => {
            let _ = sub_172658(&[(l.v27 as i64), (l.v29 as i64), 0_i64]);
            return Some(70);
        }
        70 => {
            l.v30 = (l.v4.wrapping_add(7528_i64));
            l.v31 = ((l.v30.wrapping_add((l.v28.wrapping_add(16_i64)))) as u64);
            l.v32 = (l.v38.wrapping_add((l.v28.wrapping_add(16_i64))));
            return Some(if (((l.v31 as i64) != l.v32) || (bcmp(&[(l.v30.wrapping_add((l.v28.wrapping_add(8_i64)))), (l.v38.wrapping_add((l.v28.wrapping_add(8_i64)))), (l.v31 as i64)]) != 0_i64)) { 71 } else { 74 });
        }
        71 => {
            return Some(if ((l.v27 as i64) >= (l.v22 as i64)) { 72 } else { 73 });
        }
        72 => {
            let _ = sub_172658(&[(l.v27 as i64), (l.v22 as i64), 0_i64]);
            return Some(73);
        }
        73 => {
            let _ = sub_1188430(&[l.v4, (l.v24.wrapping_add((l.v27 as i64))), (l.v38.wrapping_add((l.v28.wrapping_add(8_i64)))), l.v32]);
            return Some(74);
        }
        74 => {
            l.v28 = (l.v28 as i64).wrapping_add(24_i64);
            l.v27 = (l.v27 as i64).wrapping_add(1_i64) as u64;
            return Some(if (l.v48 != l.v28) { 68 } else { 75 });
        }
        75 => {
            return Some(78);
        }
        76 => {
            return Some(77);
        }
        77 => {
            let _ = sub_1188430(&[l.v4, (l.v17 as i64), (l.v46.wrapping_add(1_i64)), (l.v46.wrapping_add(2_i64))]);
            return Some(78);
        }
        78 => {
            return Some(if ((l.v22 as i64) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            l.v39 = 0_i64;
            l.v35 = 0_i64;
            l.v33 = 0_i64;
            l.v34 = (__PAIR128__(&[4_i64, 0_i64]) as u128);
            return Some(83);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x6f4a60 | source=crates/kr-app/src/play/ioleaders.rs:317 | blocks=80..110
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6f4a60_part2(l: &mut Locals6F4A60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1281110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12fc8e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_65ac80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6fe1f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v19 = ((l.v4.wrapping_add(3088_i64)) as u64);
            l.v18 = ((l.v50 as i64) as u64);
            return Some(if ((l.v19 as i64) > (l.v50 as i64)) { 82 } else { 103 });
        }
        82 => {
            l.v33 = (l.v46.wrapping_add(3_i64));
            l.v39 = (l.v46.wrapping_add(4_i64));
            let _ = sub_1281110(&[l.v40, ((l.v4.wrapping_add(3080_i64)).wrapping_add((l.v49.wrapping_add(1720_i64)))), ((l.v4.wrapping_add(3080_i64)).wrapping_add((l.v49.wrapping_add(1728_i64))))]);
            l.v34 = (l.v40 as u128);
            l.v35 = (l.v40.wrapping_add(2_i64));
            return Some(83);
        }
        83 => {
            let _ = sub_6fe170(&[(l.v4.wrapping_add(7520_i64))]);
            let _ = ((l.v4.wrapping_add(7520_i64)), l.v33);
            let _ = ((l.v4.wrapping_add(7528_i64)), l.v39);
            let _ = ((l.v4.wrapping_add(7536_i64)), (l.v22 as i64));
            let _ = ((l.v4.wrapping_add(7544_i64)), (l.v34 as i64));
            let _ = ((l.v4.wrapping_add(7560_i64)), l.v35);
            return Some(if (l.v51 != 0_i64) { 84 } else { 85 });
        }
        84 => {
            let _ = free(&[l.ptr]);
            return Some(85);
        }
        85 => {
            l.v16 = ((l.v37 as i64) as i8);
            return Some(86);
        }
        86 => {
            return Some(if ((sub_12fc8e0(&[l.v4, 0_i64, 19_i64]) & 1_i64) != 0_i64) { 87 } else { 94 });
        }
        87 => {
            let _ = ((l.v4.wrapping_add(6832_i64)), (l.v36 as i64));
            let _ = ((l.v4.wrapping_add(6836_i64)), 0_i64);
            return Some(if ((l.v4.wrapping_add(6680_i64)) > 0_i64) { 88 } else { 89 });
        }
        88 => {
            let _ = free(&[(l.v4.wrapping_add(6688_i64))]);
            return Some(89);
        }
        89 => {
            let _ = qmemcpy(&[(l.v4.wrapping_add(6680_i64)), l.v47, 24_i64]);
            let _ = sub_6fe1f0(&[l.v4]);
            return Some(if ((l.v46.wrapping_add(0_i64)) != 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = free(&[(l.v46.wrapping_add(1_i64))]);
            return Some(91);
        }
        91 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_65ac80(&[(l.v46.wrapping_add(3_i64))]);
            return Some(93);
        }
        93 => {
            return Some(101);
        }
        94 => {
            let _ = sub_6fe1f0(&[l.v4]);
            return Some(if ((l.v46.wrapping_add(0_i64)) != 0_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = free(&[(l.v46.wrapping_add(1_i64))]);
            return Some(96);
        }
        96 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 97 } else { 98 });
        }
        97 => {
            let _ = sub_65ac80(&[(l.v46.wrapping_add(3_i64))]);
            return Some(98);
        }
        98 => {
            return Some(if ((l.v47.wrapping_add(0_i64)) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = free(&[(l.v47.wrapping_add(1_i64))]);
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = sub_60a220(&[(l.v43 as i64)]);
            let _ = sub_653b00(&[l.v41]);
            l.v4 = (((((l.v4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l._ret = l.v4;
            return None;
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = sub_172658(&[(l.v18 as i64), (l.v19 as i64), 0_i64]);
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v4 = (((((l.v4 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(43);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = BUG(&[]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6f4a60 | size=1802B | source=crates/kr-app/src/play/ioleaders.rs:317
// attributed_module=kr_app::play::ioleaders | attr_crate=kr-app | attr_source=crates/kr-app/src/play/ioleaders.rs:210 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6f4a60(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = Locals6F4A60 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i8,
        v14: 0_u64,
        v15: 0_u32,
        v16: 0_i8,
        v17: 0_u32,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i32,
        v26: 0_i32,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u128,
        v35: 0_i64,
        v36: 0_i32,
        v37: false,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i32,
        v43: 0_u128,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v6: false,
        v7: 0_i32,
        v8: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6f4a60_part0(&mut l, _pc),
            1 => sub_6f4a60_part1(&mut l, _pc),
            2 => sub_6f4a60_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x5c3000 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=228 | chunks=6
#[allow(dead_code)]
struct Locals5C3000 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: u64,
    a5: i8,
    a6: i64,
    result: u64,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v11: u64,
    v12: u64,
    v13: u64,
    v14: u64,
    v15: u8,
    v17: i64,
    v18: u32,
    v19: u64,
    v20: u64,
    v21: u64,
    v22: u64,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: u32,
    v27: u64,
    v28: u64,
    v29: u32,
    v30: bool,
    v31: bool,
    v32: u64,
    v33: i64,
    v34: u64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: u32,
    v39: u64,
    v40: u32,
    v41: bool,
    v42: bool,
    v43: u32,
    v44: u64,
    v45: u32,
    v46: bool,
    v47: bool,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: u64,
    v55: i64,
    v56: i64,
    v57: u64,
    v58: u64,
    v59: u64,
    v60: u64,
    v61: u64,
    v62: u64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: i32,
    v70: u32,
    v71: u32,
    v72: i64,
    v73: i64,
    v74: bool,
    v75: bool,
    v76: i64,
    v77: i64,
    v78: u32,
    v79: u32,
    v8: u64,
    v80: bool,
    v81: bool,
    v82: i64,
    v83: u64,
    v85: u64,
    v87: u64,
    v88: u64,
    v89: bool,
    v9: i64,
    v90: u64,
    v93: u8,
    v95: u64,
    v96: u64,
    v97: u64,
    v98: i64,
    v99: i64,
    _ret: u64,
}

// split-helper 1/6 | addr=0x5c3000 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3000_part0(l: &mut Locals5C3000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse64 = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 } };
    match pc {
        0 => {
            l.v7 = (l.a3 as i32);
            return Some(if ((((l.a2 as i64) | ((l.a2 as i64).wrapping_add(4611686018427387903_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 1 } else { 2 });
        }
        1 => {
            l.v8 = (({ let _d = (l.a2 as i64); if _d == 0 { 0_i64 } else { ((l.a2 as i64).wrapping_add(4611686018427387903_i64)).wrapping_div(_d) } }) as u64);
            return Some(3);
        }
        2 => {
            l.v8 = (({ let _d = (l.a2 as i64); if _d == 0 { 0_i64 } else { ((l.a2 as i64).wrapping_sub(1_i64)).wrapping_div(_d) } }) as u64);
            return Some(3);
        }
        3 => {
            l.v95 = ((l.v8 as i64) as u64);
            return Some(if ((l.a2 as i64) >= 4097_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = _BitScanReverse64(&[(l.v10 as i64), ((l.a2 as i64) | 1_i64)]);
            l.v88 = ((((1_i64.wrapping_shl((((l.v10 as i64).wrapping_sub(((l.v10 as i64).wrapping_shr((1_i64 as u32))))) as u32))).wrapping_add(((l.a2 as i64).wrapping_shr((((l.v10 as i64).wrapping_sub(((l.v10 as i64).wrapping_shr((1_i64 as u32))))) as u32))))).wrapping_shr((1_i64 as u32))) as u64);
            return Some(8);
        }
        5 => {
            l.v9 = 64_i64;
            return Some(if (((l.a2 as i64).wrapping_sub(((l.a2 as i64).wrapping_shr((1_i64 as u32))))) < 64_i64) { 6 } else { 7 });
        }
        6 => {
            l.v9 = ((l.a2 as i64).wrapping_sub(((l.a2 as i64).wrapping_shr((1_i64 as u32)))));
            return Some(7);
        }
        7 => {
            l.v88 = (l.v9 as u64);
            return Some(8);
        }
        8 => {
            l.v99 = (l.a1.wrapping_add(16_i64));
            l.v98 = (l.a1.wrapping_sub(16_i64));
            l.v100 = (l.a1.wrapping_sub(8_i64));
            l.v11 = (1_i64 as u64);
            l.v12 = (0_i64 as u64);
            l.v13 = (0_i64 as u64);
            l.v85 = ((l.a4 as i64) as u64);
            l.v14 = ((l.a2 as i64) as u64);
            l.v87 = (0_i64 as u64);
            return Some(if ((l.a2 as i64) == 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(219);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v17 = (l.a1.wrapping_add((8_i64.wrapping_mul((l.v12 as i64)))));
            return Some(if ((l.v14 as i64) >= (l.v88 as i64)) { 13 } else { 108 });
        }
        13 => {
            return Some(if ((l.v14 as i64) < 2_i64) { 14 } else { 17 });
        }
        14 => {
            l.v20 = ((l.v14 as i64) as u64);
            return Some(15);
        }
        15 => {
            l.v19 = (((2_i64.wrapping_mul((l.v20 as i64))).wrapping_add(1_i64)) as u64);
            return Some(117);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v21 = ((l.v14 as i64) as u64);
            l.v22 = ((l.v17.wrapping_add(1_i64)) as u64);
            l.v23 = l.a6;
            l.v24 = ((l.v23.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v22 as i64) < (l.v24 as i64)) { 18 } else { 106 });
        }
        18 => {
            l.v25 = (l.v23.wrapping_add(8_i64));
            l.v26 = (1_i64 as u32);
            l.v27 = ((l.v17.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v25.wrapping_add((24_i64.wrapping_mul((l.v22 as i64))))) == -1_i64) { 19 } else { 20 });
        }
        19 => {
            l.v27 = ((l.v25.wrapping_add(((24_i64.wrapping_mul((l.v22 as i64))).wrapping_add(8_i64)))) as u64);
            l.v26 = (0_i64 as u32);
            return Some(20);
        }
        20 => {
            l.v28 = (l.v17 as u64);
            return Some(if (l.v17 >= (l.v24 as i64)) { 21 } else { 23 });
        }
        21 => {
            return Some(179);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v29 = (1_i64 as u32);
            return Some(if ((l.v25.wrapping_add((24_i64.wrapping_mul((l.v28 as i64))))) == -1_i64) { 24 } else { 25 });
        }
        24 => {
            l.v28 = ((l.v25.wrapping_add(((24_i64.wrapping_mul((l.v28 as i64))).wrapping_add(8_i64)))) as u64);
            l.v29 = (0_i64 as u32);
            return Some(25);
        }
        25 => {
            l.v30 = ((if ((l.v27 as i64) < (l.v28 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v31 = ((if ((l.v26 as i64) < (l.v29 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v26 as i64) == (l.v29 as i64)) { 26 } else { 27 });
        }
        26 => {
            l.v31 = ((l.v30 as i64) != 0_i64);
            return Some(27);
        }
        27 => {
            l.v32 = ((l.v13 as i64) as u64);
            return Some(if (!((l.v31 as i64) != 0_i64)) { 28 } else { 81 });
        }
        28 => {
            l.v20 = (2_i64 as u64);
            return Some(if ((l.v21 as i64) == 2_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(15);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v89 = ((l.v31 as i64) != 0_i64);
            return Some(32);
        }
        32 => {
            return Some(if true { 33 } else { 56 });
        }
        33 => {
            l.v28 = ((l.v17.wrapping_add((l.v20 as i64))) as u64);
            return Some(if ((l.v28 as i64) >= (l.v24 as i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(179);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v38 = (1_i64 as u32);
            l.v39 = ((l.v17.wrapping_add((l.v20 as i64))) as u64);
            return Some(if ((l.v25.wrapping_add((24_i64.wrapping_mul((l.v28 as i64))))) == -1_i64) { 37 } else { 38 });
        }
        37 => {
            l.v39 = ((l.v25.wrapping_add(((24_i64.wrapping_mul((l.v28 as i64))).wrapping_add(8_i64)))) as u64);
            l.v38 = (0_i64 as u32);
            return Some(38);
        }
        38 => {
            return Some(if ((l.v22 as i64) >= (l.v24 as i64)) { 39 } else { 41 });
        }
        39 => {
            return Some(107);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x5c3000 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3000_part1(l: &mut Locals5C3000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v40 = (1_i64 as u32);
            return Some(if ((l.v25.wrapping_add((24_i64.wrapping_mul((l.v22 as i64))))) == -1_i64) { 42 } else { 43 });
        }
        42 => {
            l.v22 = ((l.v25.wrapping_add(((24_i64.wrapping_mul((l.v22 as i64))).wrapping_add(8_i64)))) as u64);
            l.v40 = (0_i64 as u32);
            return Some(43);
        }
        43 => {
            l.v41 = ((if ((l.v39 as i64) < (l.v22 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v42 = ((if ((l.v38 as i64) < (l.v40 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v38 as i64) == (l.v40 as i64)) { 44 } else { 45 });
        }
        44 => {
            l.v42 = ((l.v41 as i64) != 0_i64);
            return Some(45);
        }
        45 => {
            return Some(if ((l.v42 as i64) != 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(56);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v20 = (l.v20 as i64).wrapping_add(1_i64) as u64;
            l.v22 = ((l.v28 as i64) as u64);
            l.v12 = ((l.v87 as i64) as u64);
            return Some(if ((l.v21 as i64) == (l.v20 as i64)) { 49 } else { 55 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v13 = ((l.v32 as i64) as u64);
            l.v20 = ((l.v21 as i64) as u64);
            l.v14 = ((l.v21 as i64) as u64);
            return Some(if ((l.v21 as i64) < (l.v88 as i64)) { 51 } else { 53 });
        }
        51 => {
            return Some(109);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(61);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(32);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v12 = ((l.v87 as i64) as u64);
            l.v13 = ((l.v32 as i64) as u64);
            l.v14 = ((l.v21 as i64) as u64);
            return Some(if ((l.v20 as i64) < (l.v88 as i64)) { 58 } else { 60 });
        }
        58 => {
            return Some(109);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if (!((l.v89 as i64) != 0_i64)) { 62 } else { 64 });
        }
        62 => {
            return Some(15);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v34 = (((l.v20 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if (((l.v20 as i64).wrapping_shr((1_i64 as u32))) == 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(15);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v33 = (l.v17.wrapping_add((l.v20 as i64)));
            return Some(if ((l.v34 as i64) >= 4_i64) { 68 } else { 75 });
        }
        68 => {
            l.v35 = (((l.v20 as i64).wrapping_shr((1_i64 as u32))) & 9223372036854775804_i64);
            l.v48 = (l.v99.wrapping_add((8_i64.wrapping_mul((l.v12 as i64)))));
            l.v49 = (l.v98.wrapping_add(((8_i64.wrapping_mul((l.v20 as i64))).wrapping_add((8_i64.wrapping_mul((l.v12 as i64)))))));
            l.v50 = 0_i64;
            return Some(69);
        }
        69 => {
            l.v51 = (_mm_loadu_si128(&[(l.v48.wrapping_sub(1_i64))]) as i128);
            l.v52 = (_mm_loadu_si128(&[l.v48]) as i128);
            l.v53 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v49.wrapping_add(((8_i64.wrapping_mul(l.v50)).wrapping_sub(16_i64))))]), 78_i64]) as i128);
            let _ = ((l.v48.wrapping_add(-1_i64)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v49.wrapping_add((8_i64.wrapping_mul(l.v50))))]), 78_i64]));
            let _ = (l.v48, (l.v53 as i64));
            let _ = ((l.v49.wrapping_add((8_i64.wrapping_mul(l.v50)))), _mm_shuffle_epi32(&[(l.v51 as i64), 78_i64]));
            let _ = ((l.v49.wrapping_add(((8_i64.wrapping_mul(l.v50)).wrapping_sub(16_i64)))), _mm_shuffle_epi32(&[(l.v52 as i64), 78_i64]));
            l.v50 = (l.v50 as i64).wrapping_sub(4_i64);
            l.v48 = (l.v48 as i64).wrapping_add(2_i64);
            return Some(if (((((l.v20 as i64).wrapping_shr((1_i64 as u32))) & 9223372036854775804_i64).wrapping_neg()) != l.v50) { 69 } else { 70 });
        }
        70 => {
            return Some(if ((l.v34 as i64) == l.v35) { 71 } else { 73 });
        }
        71 => {
            return Some(15);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(77);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v35 = 0_i64;
            return Some(77);
        }
        77 => {
            l.v36 = (l.v33.wrapping_add(((l.v35.wrapping_neg()).wrapping_sub(1_i64))));
            return Some(78);
        }
        78 => {
            l.v37 = ((l.v17.wrapping_add(l.v35)) as u64);
            let _ = ((l.v17.wrapping_add(l.v35)), l.v36);
            let _ = (l.v36, (l.v37 as i64));
            l.v35 = (l.v35 as i64).wrapping_add(1_i64) as i64;
            l.v36 = (l.v36 as i64).wrapping_sub(1_i64) as i64;
            return Some(if ((l.v34 as i64) != l.v35) { 78 } else { 79 });
        }
        79 => {
            return Some(15);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x5c3000 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3000_part2(l: &mut Locals5C3000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse64 = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5c3910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if ((l.v21 as i64) == 2_i64) { 82 } else { 84 });
        }
        82 => {
            l.v33 = (l.v17.wrapping_add(2_i64));
            l.v34 = (1_i64 as u64);
            l.v20 = (2_i64 as u64);
            return Some(76);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v89 = ((l.v31 as i64) != 0_i64);
            l.v20 = (2_i64 as u64);
            return Some(85);
        }
        85 => {
            return Some(if true { 86 } else { 105 });
        }
        86 => {
            l.v28 = ((l.v17.wrapping_add((l.v20 as i64))) as u64);
            return Some(if ((l.v28 as i64) >= (l.v24 as i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(179);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v43 = (1_i64 as u32);
            l.v44 = ((l.v17.wrapping_add((l.v20 as i64))) as u64);
            return Some(if ((l.v25.wrapping_add((24_i64.wrapping_mul((l.v28 as i64))))) == -1_i64) { 90 } else { 91 });
        }
        90 => {
            l.v44 = ((l.v25.wrapping_add(((24_i64.wrapping_mul((l.v28 as i64))).wrapping_add(8_i64)))) as u64);
            l.v43 = (0_i64 as u32);
            return Some(91);
        }
        91 => {
            return Some(if ((l.v22 as i64) >= (l.v24 as i64)) { 92 } else { 94 });
        }
        92 => {
            return Some(105);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v45 = (1_i64 as u32);
            return Some(if ((l.v25.wrapping_add((24_i64.wrapping_mul((l.v22 as i64))))) == -1_i64) { 95 } else { 96 });
        }
        95 => {
            l.v22 = ((l.v25.wrapping_add(((24_i64.wrapping_mul((l.v22 as i64))).wrapping_add(8_i64)))) as u64);
            l.v45 = (0_i64 as u32);
            return Some(96);
        }
        96 => {
            l.v46 = ((if ((l.v44 as i64) < (l.v22 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v47 = ((if ((l.v43 as i64) < (l.v45 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v43 as i64) == (l.v45 as i64)) { 97 } else { 98 });
        }
        97 => {
            l.v47 = ((l.v46 as i64) != 0_i64);
            return Some(98);
        }
        98 => {
            return Some(if (!((l.v47 as i64) != 0_i64)) { 99 } else { 101 });
        }
        99 => {
            return Some(57);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v20 = (l.v20 as i64).wrapping_add(1_i64) as u64;
            l.v22 = ((l.v28 as i64) as u64);
            l.v12 = ((l.v87 as i64) as u64);
            return Some(if ((l.v21 as i64) == (l.v20 as i64)) { 102 } else { 104 });
        }
        102 => {
            return Some(50);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(85);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = sub_172658(&[(l.v22 as i64), (l.v24 as i64), 0_i64]);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if ((l.a5 as i64) != 0_i64) { 110 } else { 114 });
        }
        110 => {
            l.v18 = ((l.v14 as i64) as u32);
            return Some(if ((l.v14 as i64) >= 32_i64) { 111 } else { 112 });
        }
        111 => {
            l.v18 = (32_i64 as u32);
            return Some(112);
        }
        112 => {
            let _ = sub_5c3910(&[l.v17, (l.v18 as i64), (l.v7 as i64), (l.v85 as i64), 0_i64, 0_i64, l.a6]);
            l.a4 = ((l.v85 as i64) as u64);
            l.v19 = (((2_i64.wrapping_mul((l.v18 as i64))).wrapping_add(1_i64)) as u64);
            return Some(118);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(if ((l.v14 as i64) >= (l.v88 as i64)) { 115 } else { 116 });
        }
        115 => {
            l.v14 = ((l.v88 as i64) as u64);
            return Some(116);
        }
        116 => {
            l.v19 = ((2_i64.wrapping_mul((l.v14 as i64))) as u64);
            return Some(117);
        }
        117 => {
            l.a4 = ((l.v85 as i64) as u64);
            return Some(118);
        }
        118 => {
            l.v97 = ((l.v19 as i64) as u64);
            l.result = ((((l.v95 as i64).wrapping_mul(((2_i64.wrapping_mul((l.v12 as i64))).wrapping_sub(((l.v11 as i64).wrapping_shr((1_i64 as u32))))))) ^ ((l.v95 as i64).wrapping_mul((((l.v19 as i64).wrapping_shr((1_i64 as u32))).wrapping_add((2_i64.wrapping_mul((l.v12 as i64)))))))) as u64);
            let _ = _BitScanReverse64(&[(l.v54 as i64), (l.result as i64)]);
            l.v15 = (((l.v54 as i64) ^ 63_i64) as u8);
            return Some(if ((l.v13 as i64) < 2_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(210);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x5c3000 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3000_part3(l: &mut Locals5C3000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse64 = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5c3910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v102 = (l.a1.wrapping_add((8_i64.wrapping_mul((l.v12 as i64)))));
            l.result = ((l.v100.wrapping_add((8_i64.wrapping_mul((l.v12 as i64))))) as u64);
            l.v101 = (l.result as i64);
            l.v93 = ((l.v15 as i64) as u8);
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(if true { 125 } else { 207 });
        }
        125 => {
            return Some(if ((l.v104.wrapping_add((l.v13 as i64))) < (l.v15 as i64)) { 126 } else { 128 });
        }
        126 => {
            return Some(210);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v13 = (l.v13 as i64).wrapping_sub(1_i64) as u64;
            l.result = ((l.v104.wrapping_add(((8_i64.wrapping_mul((l.v13 as i64))).wrapping_add(67_i64)))) as u64);
            l.v57 = (((l.result as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v58 = (((l.v11 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v59 = ((((l.v11 as i64).wrapping_shr((1_i64 as u32))).wrapping_add(((l.result as i64).wrapping_shr((1_i64 as u32))))) as u64);
            return Some(if (((l.v59 as i64) <= (l.a4 as i64)) && ((((l.v11 as i64) | (l.result as i64)) & 1_i64) == 0_i64)) { 129 } else { 131 });
        }
        129 => {
            return Some(207);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v90 = ((l.v13 as i64) as u64);
            l.v55 = (l.a1.wrapping_add((8_i64.wrapping_mul(((l.v12 as i64).wrapping_sub((l.v59 as i64)))))));
            return Some(if (((l.result as i64) & 1_i64) != 0_i64) { 132 } else { 136 });
        }
        132 => {
            return Some(if (((l.v11 as i64) & 1_i64) == 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(138);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(144);
        }
        136 => {
            let _ = _BitScanReverse64(&[(l.v60 as i64), ((l.v57 as i64) | 1_i64)]);
            l.result = (sub_5c3910(&[(l.a1.wrapping_add((8_i64.wrapping_mul(((l.v12 as i64).wrapping_sub((l.v59 as i64))))))), (l.v57 as i64), l.a3, (l.a4 as i64), ((2_i64.wrapping_mul(((l.v60 as i64) ^ 63_i64))) ^ 126_i64), 0_i64, l.a6]) as u64);
            l.v15 = ((l.v93 as i64) as u8);
            l.a4 = ((l.v85 as i64) as u64);
            return Some(if (((l.v11 as i64) & 1_i64) == 0_i64) { 137 } else { 143 });
        }
        137 => {
            return Some(138);
        }
        138 => {
            let _ = _BitScanReverse64(&[(l.v61 as i64), ((l.v58 as i64) | 1_i64)]);
            l.result = (sub_5c3910(&[(l.v55.wrapping_add((8_i64.wrapping_mul((l.v57 as i64))))), ({ let _ = ((l.v11 as i64).wrapping_shr((1_i64 as u32))); ({ let _ = l.a3; ({ let _ = (l.a4 as i64); ({ let _ = ((2_i64.wrapping_mul(((l.v61 as i64) ^ 63_i64))) ^ 126_i64); ({ let _ = 0_i64; l.a6 }) }) }) }) })]) as u64);
            l.v15 = ((l.v93 as i64) as u8);
            l.a4 = ((l.v85 as i64) as u64);
            return Some(if ((l.v58 as i64) == 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(203);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(148);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(if ((l.v58 as i64) == 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(203);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if ((l.v57 as i64) != 0_i64) { 149 } else { 202 });
        }
        149 => {
            l.v62 = ((l.v57 as i64) as u64);
            return Some(if ((l.v58 as i64) < (l.v57 as i64)) { 150 } else { 151 });
        }
        150 => {
            l.v62 = (((l.v11 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(151);
        }
        151 => {
            return Some(if ((l.a4 as i64) >= (l.v62 as i64)) { 152 } else { 201 });
        }
        152 => {
            l.v96 = ((((l.v11 as i64).wrapping_shr((1_i64 as u32))).wrapping_add((l.v57 as i64))) as u64);
            l.v103 = l.a6;
            l.v63 = (l.v55.wrapping_add((l.v57 as i64)));
            l.v64 = l.v55;
            return Some(if ((l.v57 as i64) > (l.v58 as i64)) { 153 } else { 154 });
        }
        153 => {
            l.v64 = (l.v55.wrapping_add((l.v57 as i64)));
            return Some(154);
        }
        154 => {
            let _ = memcpy(&[l.a3, l.v64, (8_i64.wrapping_mul((l.v62 as i64)))]);
            l.v65 = (l.a3.wrapping_add((8_i64.wrapping_mul((l.v62 as i64)))));
            l.v66 = l.v103;
            l.v24 = ((l.v103.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v57 as i64) <= (l.v58 as i64)) { 155 } else { 180 });
        }
        155 => {
            l.v56 = l.a3;
            l.v59 = ((l.v96 as i64) as u64);
            return Some(156);
        }
        156 => {
            return Some(if true { 157 } else { 178 });
        }
        157 => {
            l.v68 = (l.v63 as u64);
            return Some(if (l.v63 >= (l.v24 as i64)) { 158 } else { 160 });
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = sub_172658(&[(l.v68 as i64), (l.v24 as i64), 0_i64]);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x5c3000 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3000_part4(l: &mut Locals5C3000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        160 => {
            l.v77 = (l.v66.wrapping_add(8_i64));
            l.v78 = (1_i64 as u32);
            return Some(if ((l.v77.wrapping_add((24_i64.wrapping_mul((l.v68 as i64))))) == -1_i64) { 161 } else { 162 });
        }
        161 => {
            l.v68 = ((l.v77.wrapping_add(((24_i64.wrapping_mul((l.v68 as i64))).wrapping_add(8_i64)))) as u64);
            l.v78 = (0_i64 as u32);
            return Some(162);
        }
        162 => {
            l.v28 = (l.v56 as u64);
            return Some(if (l.v56 >= (l.v24 as i64)) { 163 } else { 165 });
        }
        163 => {
            return Some(178);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v79 = (1_i64 as u32);
            return Some(if ((l.v77.wrapping_add((24_i64.wrapping_mul((l.v28 as i64))))) == -1_i64) { 166 } else { 167 });
        }
        166 => {
            l.v28 = ((l.v77.wrapping_add(((24_i64.wrapping_mul((l.v28 as i64))).wrapping_add(8_i64)))) as u64);
            l.v79 = (0_i64 as u32);
            return Some(167);
        }
        167 => {
            l.v80 = ((if ((l.v68 as i64) < (l.v28 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v81 = ((if ((l.v78 as i64) < (l.v79 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v78 as i64) == (l.v79 as i64)) { 168 } else { 169 });
        }
        168 => {
            l.v81 = ((l.v80 as i64) != 0_i64);
            return Some(169);
        }
        169 => {
            l.v82 = l.v56;
            return Some(if ((l.v81 as i64) != 0_i64) { 170 } else { 171 });
        }
        170 => {
            l.v82 = l.v63;
            return Some(171);
        }
        171 => {
            let _ = (l.v55, l.v82);
            l.v56 = (l.v56 as i64).wrapping_add((8_i64.wrapping_mul((if (l.v81 as i64) == 0_i64 { 1_i64 } else { 0_i64 }))));
            l.v55 = (l.v55 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v56 != l.v65) { 172 } else { 176 });
        }
        172 => {
            l.v63 = (l.v63 as i64).wrapping_add((l.v81 as i64));
            return Some(if (l.v63 != l.v102) { 173 } else { 175 });
        }
        173 => {
            return Some(156);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(200);
        }
        177 => {
            return Some(156);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = sub_172658(&[(l.v28 as i64), (l.v24 as i64), 0_i64]);
            return Some(180);
        }
        180 => {
            l.v67 = l.v101;
            l.v59 = ((l.v96 as i64) as u64);
            return Some(181);
        }
        181 => {
            l.v68 = ((l.v65.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v68 as i64) >= (l.v24 as i64)) { 182 } else { 184 });
        }
        182 => {
            return Some(159);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v69 = (l.v66.wrapping_add(8_i64));
            l.v70 = (1_i64 as u32);
            return Some(if ((l.v69.wrapping_add((24_i64.wrapping_mul((l.v68 as i64))))) == -1_i64) { 185 } else { 186 });
        }
        185 => {
            l.v68 = ((l.v69.wrapping_add(((24_i64.wrapping_mul((l.v68 as i64))).wrapping_add(8_i64)))) as u64);
            l.v70 = (0_i64 as u32);
            return Some(186);
        }
        186 => {
            l.v22 = ((l.v63.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v22 as i64) >= (l.v24 as i64)) { 187 } else { 189 });
        }
        187 => {
            return Some(107);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v71 = (1_i64 as u32);
            return Some(if ((l.v69.wrapping_add((24_i64.wrapping_mul((l.v22 as i64))))) == -1_i64) { 190 } else { 191 });
        }
        190 => {
            l.v22 = ((l.v69.wrapping_add(((24_i64.wrapping_mul((l.v22 as i64))).wrapping_add(8_i64)))) as u64);
            l.v71 = (0_i64 as u32);
            return Some(191);
        }
        191 => {
            l.v72 = (l.v63.wrapping_sub(1_i64));
            l.v73 = (l.v65.wrapping_sub(8_i64));
            l.v74 = ((if ((l.v68 as i64) < (l.v22 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v75 = ((if ((l.v70 as i64) < (l.v71 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v70 as i64) == (l.v71 as i64)) { 192 } else { 193 });
        }
        192 => {
            l.v75 = ((l.v74 as i64) != 0_i64);
            return Some(193);
        }
        193 => {
            l.v76 = l.v73;
            return Some(if ((l.v75 as i64) != 0_i64) { 194 } else { 195 });
        }
        194 => {
            l.v76 = l.v72;
            return Some(195);
        }
        195 => {
            let _ = (l.v67, l.v76);
            l.v63 = (l.v72.wrapping_add((8_i64.wrapping_mul((if (l.v75 as i64) == 0_i64 { 1_i64 } else { 0_i64 })))));
            l.v65 = (l.v73.wrapping_add((8_i64.wrapping_mul((l.v75 as i64)))));
            return Some(if (l.v63 == l.v55) { 196 } else { 198 });
        }
        196 => {
            return Some(199);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v67 = (l.v67 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v65 != l.a3) { 181 } else { 199 });
        }
        199 => {
            l.v55 = l.v63;
            l.v56 = l.a3;
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x5c3000 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=200..228
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3000_part5(l: &mut Locals5C3000, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse64 = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5c3910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.result = (memcpy(&[l.v55, l.v56, (l.v65.wrapping_sub(l.v56))]) as u64);
            l.a4 = ((l.v85 as i64) as u64);
            l.v15 = ((l.v93 as i64) as u8);
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v11 = (((2_i64.wrapping_mul((l.v59 as i64))).wrapping_add(1_i64)) as u64);
            l.v12 = ((l.v87 as i64) as u64);
            l.v13 = ((l.v90 as i64) as u64);
            l.v7 = (l.a3 as i32);
            return Some(if ((l.v90 as i64) <= 1_i64) { 204 } else { 206 });
        }
        204 => {
            return Some(209);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(124);
        }
        207 => {
            l.v11 = ((2_i64.wrapping_mul((l.v59 as i64))) as u64);
            l.v7 = (l.a3 as i32);
            return Some(if ((l.v13 as i64) > 1_i64) { 123 } else { 208 });
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v13 = (1_i64 as u64);
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(if true { 212 } else { 223 });
        }
        212 => {
            let _ = ((l.v104.wrapping_add(((8_i64.wrapping_mul((l.v13 as i64))).wrapping_add(67_i64)))), (l.v11 as i64));
            let _ = ((l.v104.wrapping_add(((l.v13 as i64).wrapping_add(1_i64)))), (l.v15 as i64));
            return Some(if ((l.a2 as i64) <= (l.v12 as i64)) { 213 } else { 215 });
        }
        213 => {
            return Some(223);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v13 = (l.v13 as i64).wrapping_add(1_i64) as u64;
            l.v11 = ((l.v97 as i64) as u64);
            l.v12 = ((l.v12 as i64).wrapping_add(((l.v97 as i64).wrapping_shr((1_i64 as u32)))) as u64);
            l.v14 = (((l.a2 as i64).wrapping_sub((l.v12 as i64))) as u64);
            l.v87 = ((l.v12 as i64) as u64);
            return Some(if ((l.a2 as i64) > (l.v12 as i64)) { 216 } else { 218 });
        }
        216 => {
            return Some(12);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v15 = (0_i64 as u8);
            l.result = (1_i64 as u64);
            l.v97 = (1_i64 as u64);
            return Some(if ((l.v13 as i64) >= 2_i64) { 220 } else { 222 });
        }
        220 => {
            return Some(122);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(211);
        }
        223 => {
            return Some(if (((l.v11 as i64) & 1_i64) == 0_i64) { 224 } else { 226 });
        }
        224 => {
            let _ = _BitScanReverse64(&[(l.v83 as i64), ((l.a2 as i64) | 1_i64)]);
            l._ret = (sub_5c3910(&[l.a1, (l.a2 as i64), (l.v7 as i64), (l.a4 as i64), ((2_i64.wrapping_mul(((l.v83 as i64) ^ 63_i64))) ^ 126_i64), 0_i64, l.a6]) as u64);
            return None;
        }
        225 => {
            return Some(226);
        }
        226 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        227 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5c3000 | size=2313B | source=crates/kr-app/src/play/ioleaders.rs:448
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5c3000(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: u64, mut a5: i8, mut a6: i64) -> u64 {
    let mut l = Locals5C3000 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        result: 0_u64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v11: 0_u64,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_u8,
        v17: 0_i64,
        v18: 0_u32,
        v19: 0_u64,
        v20: 0_u64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_u32,
        v27: 0_u64,
        v28: 0_u64,
        v29: 0_u32,
        v30: false,
        v31: false,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_u32,
        v39: 0_u64,
        v40: 0_u32,
        v41: false,
        v42: false,
        v43: 0_u32,
        v44: 0_u64,
        v45: 0_u32,
        v46: false,
        v47: false,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0_u64,
        v60: 0_u64,
        v61: 0_u64,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_i32,
        v70: 0_u32,
        v71: 0_u32,
        v72: 0_i64,
        v73: 0_i64,
        v74: false,
        v75: false,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u32,
        v79: 0_u32,
        v8: 0_u64,
        v80: false,
        v81: false,
        v82: 0_i64,
        v83: 0_u64,
        v85: 0_u64,
        v87: 0_u64,
        v88: 0_u64,
        v89: false,
        v9: 0_i64,
        v90: 0_u64,
        v93: 0_u8,
        v95: 0_u64,
        v96: 0_u64,
        v97: 0_u64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5c3000_part0(&mut l, _pc),
            1 => sub_5c3000_part1(&mut l, _pc),
            2 => sub_5c3000_part2(&mut l, _pc),
            3 => sub_5c3000_part3(&mut l, _pc),
            4 => sub_5c3000_part4(&mut l, _pc),
            5 => sub_5c3000_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=439 | chunks=11
#[allow(dead_code)]
struct Locals5C3910 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: u64,
    a5: i32,
    a6: i64,
    a7: i64,
    dest: i64,
    desta: i64,
    i: u64,
    v10: i32,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: u64,
    v104: i64,
    v105: i64,
    v106: u64,
    v107: u64,
    v108: u64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: bool,
    v113: bool,
    v114: i64,
    v115: u32,
    v116: u64,
    v117: u32,
    v118: u64,
    v119: u32,
    v12: i64,
    v120: bool,
    v121: bool,
    v122: i64,
    v123: u64,
    v124: u32,
    v125: u64,
    v126: u32,
    v127: i64,
    v128: bool,
    v129: i64,
    v13: u64,
    v130: u64,
    v131: u32,
    v132: u64,
    v133: u32,
    v134: i64,
    v135: bool,
    v136: i64,
    v137: u64,
    v138: u32,
    v139: u64,
    v14: u64,
    v140: i64,
    v141: i64,
    v142: u64,
    v143: bool,
    v144: i64,
    v145: i64,
    v146: u64,
    v147: u64,
    v148: bool,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: u64,
    v152: u64,
    v153: u64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i128,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: u64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: u64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: u32,
    v170: i64,
    v171: i64,
    v172: u64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: u32,
    v177: u64,
    v178: u32,
    v179: u64,
    v18: u64,
    v180: bool,
    v181: bool,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: u32,
    v189: u64,
    v19: u64,
    v190: u32,
    v191: u64,
    v192: bool,
    v193: bool,
    v194: i64,
    v197: u32,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: u64,
    v201: u64,
    v202: u64,
    v203: i64,
    v205: i64,
    v206: i64,
    v207: u64,
    v208: i64,
    v209: i64,
    v21: u64,
    v210: u64,
    v211: i64,
    v212: i64,
    v215: u64,
    v216: u64,
    v217: i64,
    v219: i64,
    v22: u32,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: u64,
    v23: bool,
    v24: i8,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: u32,
    v29: u64,
    v30: bool,
    v31: i8,
    v32: i64,
    v33: u32,
    v34: u32,
    v35: bool,
    v36: i8,
    v37: u64,
    v38: u64,
    v39: i64,
    v40: u32,
    v41: u32,
    v42: u64,
    v43: bool,
    v44: bool,
    v45: i64,
    v46: i64,
    v48: bool,
    v49: u64,
    v50: u64,
    v51: u64,
    v52: u32,
    v53: u64,
    v54: u64,
    v55: bool,
    v56: bool,
    v57: i64,
    v58: i64,
    v59: u32,
    v60: u64,
    v61: u32,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: bool,
    v66: i64,
    v67: u32,
    v68: u64,
    v69: u32,
    v7: i64,
    v70: u64,
    v71: u64,
    v72: bool,
    v73: i64,
    v74: u32,
    v75: u64,
    v76: u32,
    v77: u64,
    v78: u64,
    v79: bool,
    v8: u64,
    v80: i64,
    v81: u32,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u32,
    v86: u64,
    v87: u32,
    v88: i64,
    v89: u64,
    v9: u64,
    v90: bool,
    v91: bool,
    v92: i64,
    v93: u64,
    v94: u64,
    v95: u64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i128,
}

// split-helper 1/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part0(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5c3000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5c4ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v7 = l.a3;
            l.v8 = ((l.a2 as i64) as u64);
            return Some(if ((l.a2 as i64) < 33_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(316);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v219 = (l.a3.wrapping_sub(16_i64));
            l.v220 = (l.a3.wrapping_sub(8_i64));
            return Some(4);
        }
        4 => {
            l.dest = l.a1;
            l.v222 = (l.a1.wrapping_add(2_i64));
            l.v9 = ((l.v8 as i64) as u64);
            l.v10 = ((l.a5 as i64) as i32);
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 201 });
        }
        6 => {
            return Some(if ((l.v10 as i64) == 0_i64) { 7 } else { 9 });
        }
        7 => {
            let _ = sub_5c3000(&[l.dest, (l.v9 as i64), l.v7, (l.a4 as i64), 1_i64, l.a7]);
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v11 = (l.dest.wrapping_add((32_i64.wrapping_mul(((l.v9 as i64).wrapping_shr((3_i64 as u32)))))));
            l.v12 = (l.dest.wrapping_add((56_i64.wrapping_mul(((l.v9 as i64).wrapping_shr((3_i64 as u32)))))));
            l.v202 = ((l.v9 as i64) as u64);
            return Some(if ((l.v9 as i64) >= 64_i64) { 10 } else { 12 });
        }
        10 => {
            l.v11 = sub_5c4ff0(&[l.dest, l.v11, l.v12, ({ let _ = ((l.v9 as i64).wrapping_shr((3_i64 as u32))); l.a7 })]);
            l.v32 = l.dest;
            l.v217 = l.a7;
            return Some(49);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v13 = (l.dest as u64);
            l.v217 = l.a7;
            l.v14 = ((l.a7.wrapping_add(16_i64)) as u64);
            return Some(if (l.dest >= (l.v14 as i64)) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_172658(&[(l.v13 as i64), (l.v14 as i64), 0_i64]);
            return Some(14);
        }
        14 => {
            l.v15 = (l.v217.wrapping_add(8_i64));
            l.v16 = (l.v15.wrapping_add((24_i64.wrapping_mul((l.v13 as i64)))));
            l.v17 = (1_i64 as u32);
            l.v18 = (l.dest as u64);
            return Some(if (l.v16 == -1_i64) { 15 } else { 16 });
        }
        15 => {
            l.v18 = ((l.v16.wrapping_add(8_i64)) as u64);
            l.v17 = (0_i64 as u32);
            return Some(16);
        }
        16 => {
            l.v19 = (l.v11 as u64);
            return Some(if (l.v11 >= (l.v14 as i64)) { 17 } else { 19 });
        }
        17 => {
            return Some(386);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v20 = (l.v15.wrapping_add((24_i64.wrapping_mul((l.v19 as i64)))));
            l.v197 = (1_i64 as u32);
            l.v21 = (l.v11 as u64);
            l.v22 = (1_i64 as u32);
            l.v205 = l.v20;
            return Some(if (l.v20 == -1_i64) { 20 } else { 21 });
        }
        20 => {
            l.v21 = ((l.v20.wrapping_add(2_i64)) as u64);
            l.v22 = (0_i64 as u32);
            return Some(21);
        }
        21 => {
            l.v23 = ((if ((l.v18 as i64) < (l.v21 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v24 = ((if ((l.v17 as i64) < (l.v22 as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v17 as i64) == (l.v22 as i64)) { 22 } else { 23 });
        }
        22 => {
            l.v24 = ((l.v23 as i64) as i8);
            return Some(23);
        }
        23 => {
            return Some(if (l.v16 == -1_i64) { 24 } else { 25 });
        }
        24 => {
            l.v13 = ((l.v16.wrapping_add(8_i64)) as u64);
            l.v197 = (0_i64 as u32);
            return Some(25);
        }
        25 => {
            l.v25 = (l.v12 as u64);
            return Some(if (l.v12 >= (l.v14 as i64)) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_172658(&[(l.v25 as i64), (l.v14 as i64), 0_i64]);
            return Some(27);
        }
        27 => {
            l.v26 = (l.v15.wrapping_add((24_i64.wrapping_mul((l.v25 as i64)))));
            l.v27 = l.v26;
            l.v28 = (1_i64 as u32);
            l.v29 = (l.v12 as u64);
            return Some(if (l.v26 == -1_i64) { 28 } else { 29 });
        }
        28 => {
            l.v29 = ((l.v26.wrapping_add(2_i64)) as u64);
            l.v28 = (0_i64 as u32);
            return Some(29);
        }
        29 => {
            l.v30 = ((if ((l.v13 as i64) < (l.v29 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v31 = ((if ((l.v197 as i64) < (l.v28 as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v197 as i64) == (l.v28 as i64)) { 30 } else { 31 });
        }
        30 => {
            l.v31 = ((l.v30 as i64) as i8);
            return Some(31);
        }
        31 => {
            return Some(if ((l.v24 as i64) == (l.v31 as i64)) { 32 } else { 48 });
        }
        32 => {
            l.v33 = (1_i64 as u32);
            l.v34 = (1_i64 as u32);
            l.v7 = l.a3;
            return Some(if (l.v205 == -1_i64) { 33 } else { 37 });
        }
        33 => {
            l.v19 = ((l.v15.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(8_i64)))) as u64);
            l.v34 = (0_i64 as u32);
            return Some(if (l.v27 != -1_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(39);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(46);
        }
        37 => {
            return Some(if (l.v27 != -1_i64) { 38 } else { 45 });
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v35 = ((if ((l.v19 as i64) < (l.v25 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v36 = ((if ((l.v34 as i64) < (l.v33 as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v34 as i64) == (l.v33 as i64)) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part1(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v36 = ((l.v35 as i64) as i8);
            return Some(41);
        }
        41 => {
            return Some(if ((l.v36 as i64) != (l.v24 as i64)) { 42 } else { 43 });
        }
        42 => {
            l.v11 = l.v12;
            return Some(43);
        }
        43 => {
            l.v32 = l.dest;
            return Some(49);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v25 = ((l.v26.wrapping_add(2_i64)) as u64);
            l.v33 = (0_i64 as u32);
            return Some(39);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v32 = l.dest;
            l.v11 = l.dest;
            l.v7 = l.a3;
            return Some(49);
        }
        49 => {
            l.a5 = (((l.v10 as i64).wrapping_sub(1_i64)) as i32);
            l.v221 = (l.v11.wrapping_sub(l.v32));
            l.v215 = (((l.v11.wrapping_sub(l.v32)).wrapping_shr((3_i64 as u32))) as u64);
            l.v37 = (l.v11 as u64);
            l.v223 = (l.v11 as u64);
            return Some(if (l.a6 != 0_i64) { 50 } else { 66 });
        }
        50 => {
            l.v38 = (l.a6 as u64);
            l.v14 = ((l.v217.wrapping_add(16_i64)) as u64);
            return Some(if (l.a6 >= (l.v14 as i64)) { 51 } else { 53 });
        }
        51 => {
            return Some(149);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v39 = (l.v217.wrapping_add(8_i64));
            l.v40 = (1_i64 as u32);
            return Some(if ((l.v39.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 54 } else { 55 });
        }
        54 => {
            l.v38 = ((l.v39.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v40 = (0_i64 as u32);
            return Some(55);
        }
        55 => {
            return Some(if ((l.v37 as i64) >= (l.v14 as i64)) { 56 } else { 58 });
        }
        56 => {
            return Some(147);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v41 = (1_i64 as u32);
            l.v42 = ((l.v37 as i64) as u64);
            return Some(if ((l.v39.wrapping_add((24_i64.wrapping_mul((l.v37 as i64))))) == -1_i64) { 59 } else { 60 });
        }
        59 => {
            l.v42 = ((l.v39.wrapping_add(((24_i64.wrapping_mul((l.v37 as i64))).wrapping_add(8_i64)))) as u64);
            l.v41 = (0_i64 as u32);
            return Some(60);
        }
        60 => {
            l.v43 = ((if ((l.v38 as i64) < (l.v42 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v44 = ((if ((l.v40 as i64) < (l.v41 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v40 as i64) == (l.v41 as i64)) { 61 } else { 62 });
        }
        61 => {
            l.v44 = ((l.v43 as i64) != 0_i64);
            return Some(62);
        }
        62 => {
            return Some(if (!((l.v44 as i64) != 0_i64)) { 63 } else { 65 });
        }
        63 => {
            return Some(201);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if ((l.a4 as i64) < (l.v202 as i64)) { 67 } else { 69 });
        }
        67 => {
            return Some(203);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v45 = (l.v7.wrapping_add((8_i64.wrapping_mul((l.v202 as i64)))));
            l.v8 = (0_i64 as u64);
            l.v46 = l.dest;
            l.i = ((l.v215 as i64) as u64);
            return Some(70);
        }
        70 => {
            return Some(if true { 71 } else { 180 });
        }
        71 => {
            l.v210 = ((l.i as i64) as u64);
            l.v48 = ((if ((l.i as i64) < 3_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v49 = (((l.i as i64).wrapping_sub(3_i64)) as u64);
            l.v50 = (0_i64 as u64);
            return Some(if (!((l.v48 as i64) != 0_i64)) { 73 } else { 74 });
        }
        72 => {
            l.i = ((l.v202 as i64) as u64);
            return Some(70);
        }
        73 => {
            l.v50 = ((l.v49 as i64) as u64);
            return Some(74);
        }
        74 => {
            l.v198 = (l.dest.wrapping_add((8_i64.wrapping_mul((l.v50 as i64)))));
            return Some(if (l.v46 < l.v198) { 75 } else { 142 });
        }
        75 => {
            l.v206 = l.v217;
            l.v14 = ((l.v217.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v37 as i64) >= (l.v14 as i64)) { 76 } else { 78 });
        }
        76 => {
            return Some(145);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v38 = (l.v46 as u64);
            return Some(if (l.v46 >= (l.v14 as i64)) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part2(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(149);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v58 = (l.v206.wrapping_add(8_i64));
            l.v59 = (1_i64 as u32);
            l.v60 = (l.v46 as u64);
            l.v61 = (1_i64 as u32);
            return Some(if ((l.v58.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 83 } else { 84 });
        }
        83 => {
            l.v60 = ((l.v58.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v61 = (0_i64 as u32);
            return Some(84);
        }
        84 => {
            l.v62 = (l.v58.wrapping_add((24_i64.wrapping_mul((l.v37 as i64)))));
            l.v63 = l.v62;
            l.v64 = ((l.v37 as i64) as u64);
            return Some(if (l.v62 == -1_i64) { 85 } else { 86 });
        }
        85 => {
            l.v64 = ((l.v62.wrapping_add(2_i64)) as u64);
            l.v59 = (0_i64 as u32);
            return Some(86);
        }
        86 => {
            l.v65 = ((if ((l.v61 as i64) < (l.v59 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v61 as i64) == (l.v59 as i64)) { 87 } else { 88 });
        }
        87 => {
            l.v65 = ((if ((l.v60 as i64) < (l.v64 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(88);
        }
        88 => {
            l.v66 = (l.v45.wrapping_sub(8_i64));
            return Some(if ((l.v65 as i64) != 0_i64) { 89 } else { 90 });
        }
        89 => {
            l.v66 = l.a3;
            return Some(90);
        }
        90 => {
            let _ = ((l.v66.wrapping_add((8_i64.wrapping_mul((l.v8 as i64))))), (l.v38 as i64));
            l.v38 = ((l.v46.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 91 } else { 93 });
        }
        91 => {
            return Some(149);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v67 = (1_i64 as u32);
            l.v68 = ((l.v46.wrapping_add(1_i64)) as u64);
            l.v69 = (1_i64 as u32);
            return Some(if ((l.v58.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 94 } else { 98 });
        }
        94 => {
            l.v68 = ((l.v58.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v69 = (0_i64 as u32);
            l.v70 = ((l.v37 as i64) as u64);
            return Some(if (l.v63 != -1_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(103);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(102);
        }
        98 => {
            l.v70 = ((l.v37 as i64) as u64);
            return Some(if (l.v63 != -1_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(103);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v70 = ((l.v62.wrapping_add(2_i64)) as u64);
            l.v67 = (0_i64 as u32);
            return Some(103);
        }
        103 => {
            l.v71 = (((l.v65 as i64).wrapping_add((l.v8 as i64))) as u64);
            l.v72 = ((if ((l.v69 as i64) < (l.v67 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v69 as i64) == (l.v67 as i64)) { 104 } else { 105 });
        }
        104 => {
            l.v72 = ((if ((l.v68 as i64) < (l.v70 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(105);
        }
        105 => {
            l.v73 = (l.v45.wrapping_sub(16_i64));
            return Some(if ((l.v72 as i64) != 0_i64) { 106 } else { 107 });
        }
        106 => {
            l.v73 = l.a3;
            return Some(107);
        }
        107 => {
            let _ = ((l.v73.wrapping_add((8_i64.wrapping_mul((l.v71 as i64))))), (l.v38 as i64));
            l.v38 = ((l.v46.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 108 } else { 110 });
        }
        108 => {
            return Some(149);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v74 = (1_i64 as u32);
            l.v75 = ((l.v46.wrapping_add(2_i64)) as u64);
            l.v76 = (1_i64 as u32);
            return Some(if ((l.v58.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 111 } else { 115 });
        }
        111 => {
            l.v75 = ((l.v58.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v76 = (0_i64 as u32);
            l.v77 = ((l.v37 as i64) as u64);
            return Some(if (l.v63 != -1_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(120);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(119);
        }
        115 => {
            l.v77 = ((l.v37 as i64) as u64);
            return Some(if (l.v63 != -1_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(120);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v77 = ((l.v62.wrapping_add(2_i64)) as u64);
            l.v74 = (0_i64 as u32);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part3(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        120 => {
            l.v78 = (((l.v72 as i64).wrapping_add((l.v71 as i64))) as u64);
            l.v79 = ((if ((l.v76 as i64) < (l.v74 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v76 as i64) == (l.v74 as i64)) { 121 } else { 122 });
        }
        121 => {
            l.v79 = ((if ((l.v75 as i64) < (l.v77 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(122);
        }
        122 => {
            l.v80 = (l.v45.wrapping_sub(24_i64));
            return Some(if ((l.v79 as i64) != 0_i64) { 123 } else { 124 });
        }
        123 => {
            l.v80 = l.a3;
            return Some(124);
        }
        124 => {
            let _ = ((l.v80.wrapping_add((8_i64.wrapping_mul((l.v78 as i64))))), (l.v38 as i64));
            l.v38 = ((l.v46.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 125 } else { 127 });
        }
        125 => {
            return Some(149);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v81 = (1_i64 as u32);
            l.v51 = ((l.v46.wrapping_add(3_i64)) as u64);
            l.v52 = (1_i64 as u32);
            return Some(if ((l.v58.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 128 } else { 132 });
        }
        128 => {
            l.v51 = ((l.v58.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v52 = (0_i64 as u32);
            l.v53 = ((l.v37 as i64) as u64);
            return Some(if (l.v63 == -1_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(134);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(136);
        }
        132 => {
            l.v53 = ((l.v37 as i64) as u64);
            return Some(if (l.v63 == -1_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v53 = ((l.v62.wrapping_add(2_i64)) as u64);
            l.v81 = (0_i64 as u32);
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v54 = (((l.v79 as i64).wrapping_add((l.v78 as i64))) as u64);
            l.v55 = ((if ((l.v51 as i64) < (l.v53 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v56 = ((if ((l.v52 as i64) < (l.v81 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v52 as i64) == (l.v81 as i64)) { 137 } else { 138 });
        }
        137 => {
            l.v56 = ((l.v55 as i64) != 0_i64);
            return Some(138);
        }
        138 => {
            l.v45 = (l.v45 as i64).wrapping_sub(32_i64);
            l.v57 = l.v45;
            l.v7 = l.a3;
            return Some(if ((l.v56 as i64) != 0_i64) { 139 } else { 140 });
        }
        139 => {
            l.v57 = l.a3;
            return Some(140);
        }
        140 => {
            let _ = ((l.v57.wrapping_add((8_i64.wrapping_mul((l.v54 as i64))))), (l.v38 as i64));
            l.v8 = (((l.v54 as i64).wrapping_add((l.v56 as i64))) as u64);
            l.v46 = (l.v46 as i64).wrapping_add(4_i64);
            return Some(if (l.v46 < l.v198) { 79 } else { 141 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v82 = (l.dest.wrapping_add((8_i64.wrapping_mul((l.v210 as i64)))));
            return Some(if (l.v46 < l.v82) { 143 } else { 176 });
        }
        143 => {
            l.v83 = l.v217;
            l.v14 = ((l.v217.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v37 as i64) >= (l.v14 as i64)) { 144 } else { 150 });
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v38 = (l.v46 as u64);
            return Some(if (l.v46 < (l.v14 as i64)) { 146 } else { 148 });
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = sub_172658(&[(l.v37 as i64), (l.v14 as i64), 0_i64]);
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            let _ = sub_172658(&[(l.v38 as i64), (l.v14 as i64), 0_i64]);
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(if (2_i64 != 0_i64) { 152 } else { 175 });
        }
        152 => {
            l.v38 = (l.v46 as u64);
            return Some(if (l.v46 >= (l.v14 as i64)) { 153 } else { 155 });
        }
        153 => {
            return Some(149);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v84 = (l.v83.wrapping_add(8_i64));
            l.v85 = (1_i64 as u32);
            l.v86 = (l.v46 as u64);
            l.v87 = (1_i64 as u32);
            return Some(if ((l.v84.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 156 } else { 160 });
        }
        156 => {
            l.v86 = ((l.v84.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v87 = (0_i64 as u32);
            l.v88 = (3_i64.wrapping_mul((l.v37 as i64)));
            l.v89 = ((l.v37 as i64) as u64);
            return Some(if ((l.v84.wrapping_add((24_i64.wrapping_mul((l.v37 as i64))))) == -1_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(164);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(165);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part4(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5c3910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v88 = (3_i64.wrapping_mul((l.v37 as i64)));
            l.v89 = ((l.v37 as i64) as u64);
            return Some(if ((l.v84.wrapping_add((24_i64.wrapping_mul((l.v37 as i64))))) != -1_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(166);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v89 = ((l.v84.wrapping_add(((8_i64.wrapping_mul(l.v88)).wrapping_add(8_i64)))) as u64);
            l.v85 = (0_i64 as u32);
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v90 = ((if ((l.v86 as i64) < (l.v89 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v91 = ((if ((l.v87 as i64) < (l.v85 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v87 as i64) == (l.v85 as i64)) { 167 } else { 168 });
        }
        167 => {
            l.v91 = ((l.v90 as i64) != 0_i64);
            return Some(168);
        }
        168 => {
            l.v45 = (l.v45 as i64).wrapping_sub(8_i64);
            l.v7 = l.a3;
            l.v92 = l.a3;
            return Some(if (!((l.v91 as i64) != 0_i64)) { 169 } else { 170 });
        }
        169 => {
            l.v92 = l.v45;
            return Some(170);
        }
        170 => {
            let _ = ((l.v92.wrapping_add((8_i64.wrapping_mul((l.v8 as i64))))), (l.v38 as i64));
            l.v8 = ((l.v8 as i64).wrapping_add((l.v91 as i64)) as u64);
            return Some(if (0_i64 >= l.v82) { 171 } else { 173 });
        }
        171 => {
            return Some(175);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(151);
        }
        174 => {
            return Some(151);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(if ((l.v210 as i64) == (l.v202 as i64)) { 177 } else { 179 });
        }
        177 => {
            return Some(180);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = ((l.v45.wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_sub(8_i64)))), l.v46);
            l.v45 = (l.v45 as i64).wrapping_sub(8_i64);
            l.v46 = (l.v46 as i64).wrapping_add(1_i64) as i64;
            return Some(70);
        }
        180 => {
            let _ = memcpy(&[l.dest, l.v7, (8_i64.wrapping_mul((l.v8 as i64)))]);
            l.v93 = (((l.v202 as i64).wrapping_sub((l.v8 as i64))) as u64);
            return Some(if ((l.v202 as i64) != (l.v8 as i64)) { 181 } else { 192 });
        }
        181 => {
            return Some(if ((l.v93 as i64) < 4_i64) { 182 } else { 184 });
        }
        182 => {
            l.v94 = (0_i64 as u64);
            l.v95 = ((l.v202 as i64) as u64);
            return Some(188);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v94 = (((l.v93 as i64) & -4_i64) as u64);
            l.v96 = (l.v222.wrapping_add((l.v8 as i64)));
            l.v97 = (l.v219.wrapping_add((8_i64.wrapping_mul((l.v202 as i64)))));
            l.v98 = 0_i64;
            return Some(185);
        }
        185 => {
            l.v99 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v97.wrapping_add(((8_i64.wrapping_mul(l.v98)).wrapping_sub(16_i64))))]), 78_i64]) as i128);
            let _ = ((l.v96.wrapping_add(-1_i64)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v97.wrapping_add((8_i64.wrapping_mul(l.v98))))]), 78_i64]));
            let _ = (l.v96, (l.v99 as i64));
            l.v98 = (l.v98 as i64).wrapping_sub(4_i64);
            l.v96 = (l.v96 as i64).wrapping_add(2_i64);
            return Some(if ((((l.v93 as i64) & -4_i64).wrapping_neg()) != l.v98) { 185 } else { 186 });
        }
        186 => {
            l.v95 = ((l.v202 as i64) as u64);
            return Some(if ((l.v93 as i64) != (l.v94 as i64)) { 187 } else { 191 });
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v100 = (((l.v94 as i64).wrapping_add((l.v8 as i64))) as u64);
            l.v101 = (l.v220.wrapping_add(((8_i64.wrapping_mul((l.v95 as i64))).wrapping_add((-8_i64.wrapping_mul((l.v94 as i64)))))));
            return Some(189);
        }
        189 => {
            let _ = ((l.dest.wrapping_add((8_i64.wrapping_mul(0_i64)))), l.v101);
            l.v101 = (l.v101 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v95 as i64) != (l.v100 as i64)) { 189 } else { 190 });
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(if ((l.v8 as i64) == 0_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(201);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(if ((l.v202 as i64) < (l.v8 as i64)) { 196 } else { 197 });
        }
        196 => {
            let _ = sub_1724b0(&[48790790_i64, 19_i64, 0_i64]);
            return Some(197);
        }
        197 => {
            l.v10 = ((l.a5 as i64) as i32);
            let _ = sub_5c3910(&[(l.dest.wrapping_add((8_i64.wrapping_mul((l.v8 as i64))))), (l.v93 as i64), l.v7, (l.a4 as i64), (l.a5 as i64), (l.v223 as i64), l.a7]);
            l.v9 = ((l.v8 as i64) as u64);
            return Some(if ((l.v8 as i64) < 33_i64) { 198 } else { 200 });
        }
        198 => {
            l.a1 = l.dest;
            return Some(316);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part5(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            return Some(5);
        }
        201 => {
            return Some(if ((l.a4 as i64) < (l.v202 as i64)) { 202 } else { 204 });
        }
        202 => {
            return Some(203);
        }
        203 => {
            let _ = BUG(&[]);
            return Some(204);
        }
        204 => {
            l.v102 = (l.v7.wrapping_add((8_i64.wrapping_mul((l.v202 as i64)))));
            l.v211 = l.a7;
            l.v103 = (0_i64 as u64);
            l.v104 = l.dest;
            l.v105 = l.dest;
            l.v106 = ((l.v215 as i64) as u64);
            return Some(205);
        }
        205 => {
            return Some(if (2_i64 != 0_i64) { 206 } else { 299 });
        }
        206 => {
            l.v107 = (0_i64 as u64);
            return Some(if ((l.v106 as i64) >= 3_i64) { 207 } else { 208 });
        }
        207 => {
            l.v107 = (((l.v106 as i64).wrapping_sub(3_i64)) as u64);
            return Some(208);
        }
        208 => {
            l.v207 = ((l.v104.wrapping_add((8_i64.wrapping_mul((l.v107 as i64))))) as u64);
            l.v216 = ((l.v106 as i64) as u64);
            return Some(if (l.v105 < (l.v207 as i64)) { 209 } else { 258 });
        }
        209 => {
            l.v108 = ((l.v221.wrapping_add(l.v104)) as u64);
            l.v14 = ((l.v211.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v108 as i64) >= (l.v14 as i64)) { 210 } else { 211 });
        }
        210 => {
            let _ = sub_172658(&[(l.v108 as i64), (l.v14 as i64), 0_i64]);
            return Some(211);
        }
        211 => {
            l.v109 = (l.v211.wrapping_add(8_i64));
            l.v199 = (l.v109.wrapping_add((24_i64.wrapping_mul((l.v108 as i64)))));
            l.v110 = l.v199;
            return Some(212);
        }
        212 => {
            l.v115 = (1_i64 as u32);
            l.v116 = ((l.v108 as i64) as u64);
            return Some(if (l.v110 == -1_i64) { 213 } else { 214 });
        }
        213 => {
            l.v116 = ((l.v199.wrapping_add(2_i64)) as u64);
            l.v115 = (0_i64 as u32);
            return Some(214);
        }
        214 => {
            l.v38 = (l.v105 as u64);
            return Some(if (l.v105 >= (l.v14 as i64)) { 215 } else { 217 });
        }
        215 => {
            return Some(149);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v117 = (1_i64 as u32);
            l.v118 = (l.v105 as u64);
            l.v119 = (1_i64 as u32);
            return Some(if ((l.v109.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 218 } else { 219 });
        }
        218 => {
            l.v118 = ((l.v109.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v119 = (0_i64 as u32);
            return Some(219);
        }
        219 => {
            l.v120 = ((if ((l.v116 as i64) >= (l.v118 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v121 = ((if ((l.v115 as i64) >= (l.v119 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v115 as i64) == (l.v119 as i64)) { 220 } else { 221 });
        }
        220 => {
            l.v121 = ((l.v120 as i64) != 0_i64);
            return Some(221);
        }
        221 => {
            l.v122 = (l.v102.wrapping_sub(8_i64));
            return Some(if ((l.v121 as i64) != 0_i64) { 222 } else { 223 });
        }
        222 => {
            l.v122 = l.a3;
            return Some(223);
        }
        223 => {
            let _ = ((l.v122.wrapping_add((8_i64.wrapping_mul((l.v103 as i64))))), (l.v38 as i64));
            l.v123 = ((l.v108 as i64) as u64);
            return Some(if (l.v110 == -1_i64) { 224 } else { 225 });
        }
        224 => {
            l.v123 = ((l.v199.wrapping_add(2_i64)) as u64);
            l.v117 = (0_i64 as u32);
            return Some(225);
        }
        225 => {
            l.v38 = ((l.v105.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 226 } else { 228 });
        }
        226 => {
            return Some(149);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v124 = (1_i64 as u32);
            l.v125 = ((l.v105.wrapping_add(1_i64)) as u64);
            l.v126 = (1_i64 as u32);
            return Some(if ((l.v109.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 229 } else { 230 });
        }
        229 => {
            l.v125 = ((l.v109.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v126 = (0_i64 as u32);
            return Some(230);
        }
        230 => {
            l.v127 = ((l.v121 as i64).wrapping_add((l.v103 as i64)));
            l.v128 = ((if ((l.v117 as i64) >= (l.v126 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v117 as i64) == (l.v126 as i64)) { 231 } else { 232 });
        }
        231 => {
            l.v128 = ((if ((l.v123 as i64) >= (l.v125 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(232);
        }
        232 => {
            l.v129 = (l.v102.wrapping_sub(16_i64));
            return Some(if ((l.v128 as i64) != 0_i64) { 233 } else { 234 });
        }
        233 => {
            l.v129 = l.a3;
            return Some(234);
        }
        234 => {
            let _ = ((l.v129.wrapping_add((8_i64.wrapping_mul(l.v127)))), (l.v38 as i64));
            l.v130 = ((l.v108 as i64) as u64);
            return Some(if (l.v110 == -1_i64) { 235 } else { 236 });
        }
        235 => {
            l.v130 = ((l.v199.wrapping_add(2_i64)) as u64);
            l.v124 = (0_i64 as u32);
            return Some(236);
        }
        236 => {
            l.v38 = ((l.v105.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 237 } else { 239 });
        }
        237 => {
            return Some(149);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v131 = (1_i64 as u32);
            l.v132 = ((l.v105.wrapping_add(2_i64)) as u64);
            l.v133 = (1_i64 as u32);
            return Some(if ((l.v109.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part6(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            l.v132 = ((l.v109.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v133 = (0_i64 as u32);
            return Some(241);
        }
        241 => {
            l.v134 = ((l.v128 as i64).wrapping_add(l.v127));
            l.v135 = ((if ((l.v124 as i64) >= (l.v133 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v124 as i64) == (l.v133 as i64)) { 242 } else { 243 });
        }
        242 => {
            l.v135 = ((if ((l.v130 as i64) >= (l.v132 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(243);
        }
        243 => {
            l.v136 = (l.v102.wrapping_sub(24_i64));
            l.v7 = l.a3;
            return Some(if ((l.v135 as i64) != 0_i64) { 244 } else { 245 });
        }
        244 => {
            l.v136 = l.a3;
            return Some(245);
        }
        245 => {
            let _ = ((l.v136.wrapping_add((8_i64.wrapping_mul(l.v134)))), (l.v38 as i64));
            l.v137 = ((l.v108 as i64) as u64);
            return Some(if (l.v110 == -1_i64) { 246 } else { 247 });
        }
        246 => {
            l.v137 = ((l.v199.wrapping_add(2_i64)) as u64);
            l.v131 = (0_i64 as u32);
            return Some(247);
        }
        247 => {
            l.v38 = ((l.v105.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 248 } else { 250 });
        }
        248 => {
            return Some(149);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v138 = (1_i64 as u32);
            l.v139 = ((l.v105.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v109.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 251 } else { 252 });
        }
        251 => {
            l.v139 = ((l.v109.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v138 = (0_i64 as u32);
            return Some(252);
        }
        252 => {
            l.v111 = ((l.v135 as i64).wrapping_add(l.v134));
            l.v112 = ((if ((l.v137 as i64) >= (l.v139 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v113 = ((if ((l.v131 as i64) >= (l.v138 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v131 as i64) == (l.v138 as i64)) { 253 } else { 254 });
        }
        253 => {
            l.v113 = ((l.v112 as i64) != 0_i64);
            return Some(254);
        }
        254 => {
            l.v102 = (l.v102 as i64).wrapping_sub(32_i64);
            l.v114 = l.v102;
            return Some(if ((l.v113 as i64) != 0_i64) { 255 } else { 256 });
        }
        255 => {
            l.v114 = l.a3;
            return Some(256);
        }
        256 => {
            let _ = ((l.v114.wrapping_add((8_i64.wrapping_mul(l.v111)))), (l.v38 as i64));
            l.v103 = ((l.v111.wrapping_add((l.v113 as i64))) as u64);
            l.v105 = (l.v105 as i64).wrapping_add(4_i64);
            return Some(if (l.v105 < (l.v207 as i64)) { 212 } else { 257 });
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v140 = (l.dest.wrapping_add((8_i64.wrapping_mul((l.v216 as i64)))));
            return Some(if (l.v105 < l.v140) { 259 } else { 293 });
        }
        259 => {
            l.v19 = ((l.v221.wrapping_add(l.dest)) as u64);
            l.v14 = ((l.v211.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v19 as i64) >= (l.v14 as i64)) { 260 } else { 262 });
        }
        260 => {
            return Some(386);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v141 = (l.v211.wrapping_add(8_i64));
            return Some(if ((l.v141.wrapping_add((24_i64.wrapping_mul((l.v19 as i64))))) == -1_i64) { 263 } else { 277 });
        }
        263 => {
            l.v147 = ((l.v141.wrapping_add(((24_i64.wrapping_mul((l.v19 as i64))).wrapping_add(8_i64)))) as u64);
            return Some(264);
        }
        264 => {
            return Some(if true { 265 } else { 276 });
        }
        265 => {
            l.v38 = (l.v105 as u64);
            return Some(if (l.v105 >= (l.v14 as i64)) { 266 } else { 268 });
        }
        266 => {
            return Some(276);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v150 = (l.v141.wrapping_add((24_i64.wrapping_mul((l.v38 as i64)))));
            l.v151 = (l.v105 as u64);
            return Some(if (l.v150 == -1_i64) { 269 } else { 270 });
        }
        269 => {
            l.v151 = ((l.v141.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            return Some(270);
        }
        270 => {
            l.v148 = ((if ((l.v150 == -1_i64) && ((l.v151 as i64) <= (l.v147 as i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v102 = (l.v102 as i64).wrapping_sub(8_i64);
            l.v149 = l.v102;
            return Some(if ((l.v148 as i64) != 0_i64) { 271 } else { 272 });
        }
        271 => {
            l.v149 = l.v7;
            return Some(272);
        }
        272 => {
            let _ = ((l.v149.wrapping_add((8_i64.wrapping_mul((l.v103 as i64))))), (l.v38 as i64));
            l.v103 = ((l.v103 as i64).wrapping_add((l.v148 as i64)) as u64);
            return Some(if (0_i64 >= l.v140) { 273 } else { 275 });
        }
        273 => {
            return Some(294);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(264);
        }
        276 => {
            return Some(291);
        }
        277 => {
            l.v142 = ((l.v103 as i64) as u64);
            return Some(278);
        }
        278 => {
            return Some(if true { 279 } else { 290 });
        }
        279 => {
            l.v38 = (l.v105 as u64);
            return Some(if (l.v105 >= (l.v14 as i64)) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part7(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(290);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v145 = (l.v141.wrapping_add((24_i64.wrapping_mul((l.v38 as i64)))));
            l.v146 = (l.v105 as u64);
            return Some(if (l.v145 == -1_i64) { 283 } else { 284 });
        }
        283 => {
            l.v146 = ((l.v141.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            return Some(284);
        }
        284 => {
            l.v143 = ((if ((l.v145 == -1_i64) || ((l.v19 as i64) >= (l.v146 as i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v102 = (l.v102 as i64).wrapping_sub(8_i64);
            l.v144 = l.v102;
            return Some(if ((l.v143 as i64) != 0_i64) { 285 } else { 286 });
        }
        285 => {
            l.v144 = l.v7;
            return Some(286);
        }
        286 => {
            let _ = ((l.v144.wrapping_add((8_i64.wrapping_mul((l.v142 as i64))))), (l.v38 as i64));
            l.v103 = (((l.v142 as i64).wrapping_add((l.v143 as i64))) as u64);
            l.v105 = (l.v105 as i64).wrapping_add(1_i64) as i64;
            l.v142 = ((l.v103 as i64) as u64);
            return Some(if (l.v105 >= l.v140) { 287 } else { 289 });
        }
        287 => {
            return Some(294);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(278);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(149);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if ((l.v216 as i64) != (l.v202 as i64)) { 295 } else { 297 });
        }
        295 => {
            l.v102 = (l.v102 as i64).wrapping_sub(8_i64);
            let _ = ((l.v7.wrapping_add((8_i64.wrapping_mul(0_i64)))), 0_i64);
            l.v106 = ((l.v202 as i64) as u64);
            l.v104 = l.dest;
            return Some(205);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(299);
        }
        298 => {
            return Some(205);
        }
        299 => {
            let _ = memcpy(&[l.dest, l.v7, (8_i64.wrapping_mul((l.v103 as i64)))]);
            l.v152 = ((l.v202 as i64) as u64);
            l.v8 = (((l.v202 as i64).wrapping_sub((l.v103 as i64))) as u64);
            return Some(if ((l.v202 as i64) == (l.v103 as i64)) { 300 } else { 302 });
        }
        300 => {
            return None;
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(if ((l.v8 as i64) < 4_i64) { 303 } else { 305 });
        }
        303 => {
            l.v153 = (0_i64 as u64);
            l.v154 = l.dest;
            return Some(309);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v153 = (((l.v8 as i64) & -4_i64) as u64);
            l.v154 = l.dest;
            l.v155 = (l.dest.wrapping_add(((8_i64.wrapping_mul((l.v103 as i64))).wrapping_add(16_i64))));
            l.v156 = (l.v219.wrapping_add((8_i64.wrapping_mul((l.v202 as i64)))));
            l.v157 = 0_i64;
            return Some(306);
        }
        306 => {
            l.v158 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v156.wrapping_add(((8_i64.wrapping_mul(l.v157)).wrapping_sub(16_i64))))]), 78_i64]) as i128);
            let _ = ((l.v155.wrapping_add(-1_i64)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v156.wrapping_add((8_i64.wrapping_mul(l.v157))))]), 78_i64]));
            let _ = (l.v155, (l.v158 as i64));
            l.v157 = (l.v157 as i64).wrapping_sub(4_i64);
            l.v155 = (l.v155 as i64).wrapping_add(2_i64);
            return Some(if ((((l.v8 as i64) & -4_i64).wrapping_neg()) != l.v157) { 306 } else { 307 });
        }
        307 => {
            l.v152 = ((l.v202 as i64) as u64);
            return Some(if ((l.v8 as i64) != (l.v153 as i64)) { 308 } else { 312 });
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v159 = ((l.v153 as i64).wrapping_add((l.v103 as i64)));
            l.v160 = (l.v220.wrapping_add(((8_i64.wrapping_mul((l.v152 as i64))).wrapping_add((-8_i64.wrapping_mul((l.v153 as i64)))))));
            return Some(310);
        }
        310 => {
            let _ = ((l.v154.wrapping_add(0_i64)), l.v160);
            l.v160 = (l.v160 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v152 as i64) != l.v159) { 310 } else { 311 });
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(if ((l.v152 as i64) < (l.v103 as i64)) { 313 } else { 314 });
        }
        313 => {
            let _ = sub_172550(&[(l.v103 as i64), (l.v152 as i64), (l.v152 as i64), 0_i64]);
            return Some(314);
        }
        314 => {
            l.a1 = (l.v154.wrapping_add((l.v103 as i64)));
            l.a6 = 0_i64;
            return Some(if ((l.v8 as i64) >= 33_i64) { 4 } else { 315 });
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(if ((l.v8 as i64) < 2_i64) { 317 } else { 319 });
        }
        317 => {
            return None;
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v161 = l.a7;
            l.v162 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v200 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.desta = l.a1;
            l.v203 = l.a7;
            return Some(if ((l.v8 as i64) <= 15_i64) { 320 } else { 331 });
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part8(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_5c4b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5c4dd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v168 = l.v7;
            l.v169 = (l.a1.wrapping_add((l.v162 as i64)));
            l.v170 = (l.v168.wrapping_add((8_i64.wrapping_mul((l.v162 as i64)))));
            return Some(if ((l.v8 as i64) <= 7_i64) { 321 } else { 325 });
        }
        321 => {
            let _ = (l.v168, l.a1);
            let _ = (l.v170, l.v169);
            l.v166 = (1_i64 as u64);
            l.v167 = l.a3;
            return Some(if ((l.v162 as i64) <= 1_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(388);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(329);
        }
        325 => {
            let _ = sub_5c4b00(&[l.a1, l.v168, l.v161]);
            let _ = sub_5c4b00(&[l.v169, l.v170, l.v161]);
            l.v162 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v166 = (4_i64 as u64);
            l.v167 = l.a3;
            return Some(if ((l.v200 as i64) <= 4_i64) { 326 } else { 328 });
        }
        326 => {
            return Some(388);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(333);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v163 = l.v7;
            l.v164 = (l.v7.wrapping_add((8_i64.wrapping_mul((l.v8 as i64)))));
            l.v165 = l.a1;
            let _ = sub_5c4b00(&[l.a1, l.v164, l.v161]);
            let _ = sub_5c4b00(&[(l.v165.wrapping_add(4_i64)), (l.v163.wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_add(32_i64)))), l.v161]);
            l.v166 = (8_i64 as u64);
            let _ = sub_5c4dd0(&[l.v164, 8_i64, l.v163, l.v161]);
            let _ = sub_5c4b00(&[(l.v165.wrapping_add((l.v200 as i64))), (l.v163.wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_add(64_i64)))), l.v161]);
            let _ = sub_5c4b00(&[(l.v165.wrapping_add(((l.v200 as i64).wrapping_add(4_i64)))), (l.v163.wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_add(96_i64)))), l.v161]);
            let _ = sub_5c4dd0(&[(l.v163.wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_add(64_i64)))), 8_i64, (l.v163.wrapping_add((8_i64.wrapping_mul((l.v200 as i64))))), l.v161]);
            l.v162 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v167 = l.a3;
            return Some(if ((l.v200 as i64) > 8_i64) { 332 } else { 387 });
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v208 = l.v203;
            l.v14 = ((l.v203.wrapping_add(16_i64)) as u64);
            l.v171 = (8_i64.wrapping_mul((l.v166 as i64)));
            l.v172 = ((l.v166 as i64) as u64);
            return Some(334);
        }
        334 => {
            return Some(if true { 335 } else { 385 });
        }
        335 => {
            l.v19 = ((l.desta.wrapping_add((l.v172 as i64))) as u64);
            let _ = ((l.v167.wrapping_add((8_i64.wrapping_mul((l.v172 as i64))))), (l.v19 as i64));
            return Some(if ((l.v19 as i64) >= (l.v14 as i64)) { 336 } else { 338 });
        }
        336 => {
            return Some(385);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v174 = (l.v208.wrapping_add(8_i64));
            l.v175 = (l.v174.wrapping_add((24_i64.wrapping_mul((l.v19 as i64)))));
            l.v176 = (1_i64 as u32);
            l.v177 = ((l.v19 as i64) as u64);
            return Some(if (l.v175 == -1_i64) { 339 } else { 340 });
        }
        339 => {
            l.v177 = ((l.v175.wrapping_add(8_i64)) as u64);
            l.v176 = (0_i64 as u32);
            return Some(340);
        }
        340 => {
            l.v38 = ((l.a3.wrapping_add(((8_i64.wrapping_mul((l.v172 as i64))).wrapping_sub(8_i64)))) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 341 } else { 343 });
        }
        341 => {
            return Some(149);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v178 = (1_i64 as u32);
            l.v179 = ((l.a3.wrapping_add(((8_i64.wrapping_mul((l.v172 as i64))).wrapping_sub(8_i64)))) as u64);
            return Some(if ((l.v174.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 344 } else { 345 });
        }
        344 => {
            l.v179 = ((l.v174.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v178 = (0_i64 as u32);
            return Some(345);
        }
        345 => {
            l.v180 = ((if ((l.v177 as i64) < (l.v179 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v181 = ((if ((l.v176 as i64) < (l.v178 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v176 as i64) == (l.v178 as i64)) { 346 } else { 347 });
        }
        346 => {
            l.v181 = ((l.v180 as i64) != 0_i64);
            return Some(347);
        }
        347 => {
            l.v167 = l.a3;
            return Some(if ((l.v181 as i64) != 0_i64) { 348 } else { 381 });
        }
        348 => {
            return Some(if (l.v175 == -1_i64) { 349 } else { 366 });
        }
        349 => {
            l.v182 = l.v171;
            return Some(350);
        }
        350 => {
            return Some(if true { 351 } else { 365 });
        }
        351 => {
            let _ = ((l.a3.wrapping_add(l.v182)), (l.v38 as i64));
            return Some(if (l.v182 == 8_i64) { 352 } else { 354 });
        }
        352 => {
            return Some(365);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v38 = ((l.a3.wrapping_add((l.v182.wrapping_sub(16_i64)))) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 355 } else { 357 });
        }
        355 => {
            return Some(149);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(if ((l.v174.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 358 } else { 363 });
        }
        358 => {
            l.v182 = (l.v182 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v174.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) <= (l.v175.wrapping_add(8_i64))) { 359 } else { 362 });
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part9(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        360 => {
            l.v173 = (l.a3.wrapping_add(l.v182));
            return Some(380);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(364);
        }
        363 => {
            l.v182 = (l.v182 as i64).wrapping_sub(8_i64);
            return Some(364);
        }
        364 => {
            return Some(350);
        }
        365 => {
            return Some(379);
        }
        366 => {
            l.v182 = l.v171;
            return Some(367);
        }
        367 => {
            return Some(if true { 368 } else { 378 });
        }
        368 => {
            let _ = ((l.a3.wrapping_add(l.v182)), (l.v38 as i64));
            return Some(if (l.v182 == 8_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(378);
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v38 = ((l.a3.wrapping_add((l.v182.wrapping_sub(16_i64)))) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 372 } else { 374 });
        }
        372 => {
            return Some(149);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v182 = (l.v182 as i64).wrapping_sub(8_i64);
            return Some(if (((l.v174.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) || ((l.v19 as i64) >= (l.v38 as i64))) { 375 } else { 377 });
        }
        375 => {
            return Some(360);
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(367);
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v173 = l.a3;
            return Some(380);
        }
        380 => {
            let _ = (l.v173, (l.v19 as i64));
            return Some(381);
        }
        381 => {
            l.v172 = (l.v172 as i64).wrapping_add(1_i64) as u64;
            l.v171 = (l.v171 as i64).wrapping_add(8_i64);
            l.v162 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if ((l.v172 as i64) == (l.v200 as i64)) { 382 } else { 384 });
        }
        382 => {
            return Some(388);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(334);
        }
        385 => {
            return Some(386);
        }
        386 => {
            let _ = sub_172658(&[(l.v19 as i64), (l.v14 as i64), 0_i64]);
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v201 = (((l.v8 as i64).wrapping_sub((l.v162 as i64))) as u64);
            return Some(if ((l.v166 as i64) < ((l.v8 as i64).wrapping_sub((l.v162 as i64)))) { 389 } else { 438 });
        }
        389 => {
            l.v209 = (l.desta.wrapping_add((l.v162 as i64)));
            l.v183 = (l.v167.wrapping_add((8_i64.wrapping_mul((l.v162 as i64)))));
            l.v212 = l.v203;
            l.v14 = ((l.v203.wrapping_add(16_i64)) as u64);
            l.v184 = (8_i64.wrapping_mul((l.v166 as i64)));
            return Some(390);
        }
        390 => {
            l.v19 = ((l.v209.wrapping_add((8_i64.wrapping_mul((l.v166 as i64))))) as u64);
            let _ = ((l.v183.wrapping_add((8_i64.wrapping_mul((l.v166 as i64))))), (l.v19 as i64));
            return Some(if ((l.v19 as i64) >= (l.v14 as i64)) { 391 } else { 393 });
        }
        391 => {
            return Some(386);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v186 = (l.v212.wrapping_add(8_i64));
            l.v187 = (l.v186.wrapping_add((24_i64.wrapping_mul((l.v19 as i64)))));
            l.v188 = (1_i64 as u32);
            l.v189 = ((l.v19 as i64) as u64);
            return Some(if (l.v187 == -1_i64) { 394 } else { 395 });
        }
        394 => {
            l.v189 = ((l.v187.wrapping_add(8_i64)) as u64);
            l.v188 = (0_i64 as u32);
            return Some(395);
        }
        395 => {
            l.v38 = ((l.v183.wrapping_add(((8_i64.wrapping_mul((l.v166 as i64))).wrapping_sub(8_i64)))) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 396 } else { 398 });
        }
        396 => {
            return Some(149);
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v190 = (1_i64 as u32);
            l.v191 = ((l.v183.wrapping_add(((8_i64.wrapping_mul((l.v166 as i64))).wrapping_sub(8_i64)))) as u64);
            return Some(if ((l.v186.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 399 } else { 400 });
        }
        399 => {
            l.v191 = ((l.v186.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) as u64);
            l.v190 = (0_i64 as u32);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0x5c3910 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=400..439
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c3910_part10(l: &mut Locals5C3910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_5c4dd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v192 = ((if ((l.v189 as i64) < (l.v191 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v193 = ((if ((l.v188 as i64) < (l.v190 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v188 as i64) == (l.v190 as i64)) { 401 } else { 402 });
        }
        401 => {
            l.v193 = ((l.v192 as i64) != 0_i64);
            return Some(402);
        }
        402 => {
            l.v167 = l.a3;
            return Some(if ((l.v193 as i64) != 0_i64) { 403 } else { 436 });
        }
        403 => {
            return Some(if (l.v187 == -1_i64) { 404 } else { 421 });
        }
        404 => {
            l.v194 = l.v184;
            return Some(405);
        }
        405 => {
            return Some(if true { 406 } else { 420 });
        }
        406 => {
            let _ = ((l.v183.wrapping_add(l.v194)), (l.v38 as i64));
            return Some(if (l.v194 == 8_i64) { 407 } else { 409 });
        }
        407 => {
            return Some(420);
        }
        408 => {
            return Some(409);
        }
        409 => {
            l.v38 = ((l.v183.wrapping_add((l.v194.wrapping_sub(16_i64)))) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 410 } else { 412 });
        }
        410 => {
            return Some(149);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(if ((l.v186.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) { 413 } else { 418 });
        }
        413 => {
            l.v194 = (l.v194 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v186.wrapping_add(((24_i64.wrapping_mul((l.v38 as i64))).wrapping_add(8_i64)))) <= (l.v187.wrapping_add(8_i64))) { 414 } else { 417 });
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v185 = (l.v183.wrapping_add(l.v194));
            return Some(435);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(419);
        }
        418 => {
            l.v194 = (l.v194 as i64).wrapping_sub(8_i64);
            return Some(419);
        }
        419 => {
            return Some(405);
        }
        420 => {
            return Some(434);
        }
        421 => {
            l.v194 = l.v184;
            return Some(422);
        }
        422 => {
            return Some(if true { 423 } else { 433 });
        }
        423 => {
            let _ = ((l.v183.wrapping_add(l.v194)), (l.v38 as i64));
            return Some(if (l.v194 == 8_i64) { 424 } else { 426 });
        }
        424 => {
            return Some(433);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v38 = ((l.v183.wrapping_add((l.v194.wrapping_sub(16_i64)))) as u64);
            return Some(if ((l.v38 as i64) >= (l.v14 as i64)) { 427 } else { 429 });
        }
        427 => {
            return Some(149);
        }
        428 => {
            return Some(429);
        }
        429 => {
            l.v194 = (l.v194 as i64).wrapping_sub(8_i64);
            return Some(if (((l.v186.wrapping_add((24_i64.wrapping_mul((l.v38 as i64))))) == -1_i64) || ((l.v19 as i64) >= (l.v38 as i64))) { 430 } else { 432 });
        }
        430 => {
            return Some(415);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(422);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v185 = l.v183;
            return Some(435);
        }
        435 => {
            let _ = (l.v185, (l.v19 as i64));
            return Some(436);
        }
        436 => {
            l.v166 = (l.v166 as i64).wrapping_add(1_i64) as u64;
            l.v184 = (l.v184 as i64).wrapping_add(8_i64);
            return Some(if ((l.v166 as i64) != (l.v201 as i64)) { 390 } else { 437 });
        }
        437 => {
            return Some(438);
        }
        438 => {
            let _ = sub_5c4dd0(&[l.v167, (l.v8 as i64), l.desta, l.v203]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5c3910 | size=4577B | source=crates/kr-app/src/play/ioleaders.rs:448
// attributed_module=kr_app::play::ioleaders | attr_crate=kr-app | attr_source=crates/kr-app/src/play/ioleaders.rs:448 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5c3910(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: u64, mut a5: i32, mut a6: i64, mut a7: i64) {
    let mut l = Locals5C3910 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        dest: 0_i64,
        desta: 0_i64,
        i: 0_u64,
        v10: 0_i32,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_u64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_u64,
        v107: 0_u64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: false,
        v113: false,
        v114: 0_i64,
        v115: 0_u32,
        v116: 0_u64,
        v117: 0_u32,
        v118: 0_u64,
        v119: 0_u32,
        v12: 0_i64,
        v120: false,
        v121: false,
        v122: 0_i64,
        v123: 0_u64,
        v124: 0_u32,
        v125: 0_u64,
        v126: 0_u32,
        v127: 0_i64,
        v128: false,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_u64,
        v131: 0_u32,
        v132: 0_u64,
        v133: 0_u32,
        v134: 0_i64,
        v135: false,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_u32,
        v139: 0_u64,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_u64,
        v143: false,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_u64,
        v148: false,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_u64,
        v152: 0_u64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i128,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_u64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_u32,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_u64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_u32,
        v177: 0_u64,
        v178: 0_u32,
        v179: 0_u64,
        v18: 0_u64,
        v180: false,
        v181: false,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_u32,
        v189: 0_u64,
        v19: 0_u64,
        v190: 0_u32,
        v191: 0_u64,
        v192: false,
        v193: false,
        v194: 0_i64,
        v197: 0_u32,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_u64,
        v201: 0_u64,
        v202: 0_u64,
        v203: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_u64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_u64,
        v210: 0_u64,
        v211: 0_i64,
        v212: 0_i64,
        v215: 0_u64,
        v216: 0_u64,
        v217: 0_i64,
        v219: 0_i64,
        v22: 0_u32,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_u64,
        v23: false,
        v24: 0_i8,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u32,
        v29: 0_u64,
        v30: false,
        v31: 0_i8,
        v32: 0_i64,
        v33: 0_u32,
        v34: 0_u32,
        v35: false,
        v36: 0_i8,
        v37: 0_u64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_u32,
        v41: 0_u32,
        v42: 0_u64,
        v43: false,
        v44: false,
        v45: 0_i64,
        v46: 0_i64,
        v48: false,
        v49: 0_u64,
        v50: 0_u64,
        v51: 0_u64,
        v52: 0_u32,
        v53: 0_u64,
        v54: 0_u64,
        v55: false,
        v56: false,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u32,
        v60: 0_u64,
        v61: 0_u32,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: false,
        v66: 0_i64,
        v67: 0_u32,
        v68: 0_u64,
        v69: 0_u32,
        v7: 0_i64,
        v70: 0_u64,
        v71: 0_u64,
        v72: false,
        v73: 0_i64,
        v74: 0_u32,
        v75: 0_u64,
        v76: 0_u32,
        v77: 0_u64,
        v78: 0_u64,
        v79: false,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_u32,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u32,
        v86: 0_u64,
        v87: 0_u32,
        v88: 0_i64,
        v89: 0_u64,
        v9: 0_u64,
        v90: false,
        v91: false,
        v92: 0_i64,
        v93: 0_u64,
        v94: 0_u64,
        v95: 0_u64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5c3910_part0(&mut l, _pc),
            1 => sub_5c3910_part1(&mut l, _pc),
            2 => sub_5c3910_part2(&mut l, _pc),
            3 => sub_5c3910_part3(&mut l, _pc),
            4 => sub_5c3910_part4(&mut l, _pc),
            5 => sub_5c3910_part5(&mut l, _pc),
            6 => sub_5c3910_part6(&mut l, _pc),
            7 => sub_5c3910_part7(&mut l, _pc),
            8 => sub_5c3910_part8(&mut l, _pc),
            9 => sub_5c3910_part9(&mut l, _pc),
            10 => sub_5c3910_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x5c4b00 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=75 | chunks=2
#[allow(dead_code)]
struct Locals5C4B00 {
    a1: i64,
    a2: i64,
    a3: i64,
    result: u64,
    v10: u32,
    v11: u32,
    v12: bool,
    v13: bool,
    v16: u32,
    v17: i64,
    v18: u32,
    v19: bool,
    v20: i64,
    v21: u32,
    v22: i64,
    v23: i64,
    v24: u32,
    v25: bool,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: u32,
    v3: u64,
    v30: u32,
    v31: bool,
    v32: bool,
    v33: i64,
    v4: u64,
    v5: u64,
    v6: i64,
    v7: u32,
    v8: u32,
    v9: bool,
    _ret: u64,
}

// split-helper 1/2 | addr=0x5c4b00 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c4b00_part0(l: &mut Locals5C4B00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            // _BOOL8 v14;
            // _BOOL8 v15;
            l.v3 = ((l.a1.wrapping_add(1_i64)) as u64);
            l.v4 = ((l.a3.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v3 as i64) >= (l.v4 as i64)) { 1 } else { 3 });
        }
        1 => {
            return Some(14);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v5 = (l.a1 as u64);
            l.v6 = (l.a3.wrapping_add(8_i64));
            l.v7 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v3 as i64))))) == -1_i64) { 4 } else { 5 });
        }
        4 => {
            l.v3 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v3 as i64))).wrapping_add(8_i64)))) as u64);
            l.v7 = (0_i64 as u32);
            return Some(5);
        }
        5 => {
            return Some(if ((l.v5 as i64) >= (l.v4 as i64)) { 6 } else { 8 });
        }
        6 => {
            return Some(19);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v8 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v5 as i64))))) == -1_i64) { 9 } else { 10 });
        }
        9 => {
            l.v5 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v5 as i64))).wrapping_add(8_i64)))) as u64);
            l.v8 = (0_i64 as u32);
            return Some(10);
        }
        10 => {
            l.v9 = ((if ((l.v7 as i64) < (l.v8 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v7 as i64) == (l.v8 as i64)) { 11 } else { 12 });
        }
        11 => {
            l.v9 = ((if ((l.v3 as i64) < (l.v5 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(12);
        }
        12 => {
            l.v3 = ((l.a1.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v3 as i64) >= (l.v4 as i64)) { 13 } else { 15 });
        }
        13 => {
            return Some(14);
        }
        14 => {
            let _ = sub_172658(&[(l.v3 as i64), (l.v4 as i64), 0_i64]);
            return Some(15);
        }
        15 => {
            l.v5 = ((l.a1.wrapping_add(2_i64)) as u64);
            l.v10 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v3 as i64))))) == -1_i64) { 16 } else { 17 });
        }
        16 => {
            l.v3 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v3 as i64))).wrapping_add(8_i64)))) as u64);
            l.v10 = (0_i64 as u32);
            return Some(17);
        }
        17 => {
            return Some(if ((l.v5 as i64) >= (l.v4 as i64)) { 18 } else { 20 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = sub_172658(&[(l.v5 as i64), (l.v4 as i64), 0_i64]);
            return Some(20);
        }
        20 => {
            l.v11 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v5 as i64))))) == -1_i64) { 21 } else { 22 });
        }
        21 => {
            l.v5 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v5 as i64))).wrapping_add(8_i64)))) as u64);
            l.v11 = (0_i64 as u32);
            return Some(22);
        }
        22 => {
            l.v12 = ((if ((l.v3 as i64) < (l.v5 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v13 = ((if ((l.v10 as i64) < (l.v11 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v10 as i64) == (l.v11 as i64)) { 23 } else { 24 });
        }
        23 => {
            l.v13 = ((l.v12 as i64) != 0_i64);
            return Some(24);
        }
        24 => {
            let _ = (0_i64, (l.v13 as i64));
            l.v3 = ((l.a1.wrapping_add(((l.v13 as i64).wrapping_add(2_i64)))) as u64);
            return Some(if ((l.v3 as i64) >= (l.v4 as i64)) { 25 } else { 27 });
        }
        25 => {
            return Some(14);
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = (0_i64, (l.v9 as i64));
            l.v5 = ((l.a1.wrapping_add((l.v9 as i64))) as u64);
            l.v16 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v3 as i64))))) == -1_i64) { 28 } else { 29 });
        }
        28 => {
            l.v3 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v3 as i64))).wrapping_add(8_i64)))) as u64);
            l.v16 = (0_i64 as u32);
            return Some(29);
        }
        29 => {
            return Some(if ((l.v5 as i64) >= (l.v4 as i64)) { 30 } else { 32 });
        }
        30 => {
            return Some(19);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v17 = (l.a1.wrapping_add((0_i64 ^ 3_i64)));
            l.v18 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v5 as i64))))) == -1_i64) { 33 } else { 34 });
        }
        33 => {
            l.v5 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v5 as i64))).wrapping_add(8_i64)))) as u64);
            l.v18 = (0_i64 as u32);
            return Some(34);
        }
        34 => {
            l.v19 = ((if ((l.v16 as i64) < (l.v18 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v16 as i64) == (l.v18 as i64)) { 35 } else { 36 });
        }
        35 => {
            l.v19 = ((if ((l.v3 as i64) < (l.v5 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(36);
        }
        36 => {
            l.v3 = (l.v17 as u64);
            return Some(if (l.v17 >= (l.v4 as i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(14);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v20 = (l.a1.wrapping_add((if (l.v9 as i64) == 0_i64 { 1_i64 } else { 0_i64 })));
            l.v5 = (l.v20 as u64);
            l.v21 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v3 as i64))))) == -1_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x5c4b00 | source=crates/kr-app/src/play/ioleaders.rs:448 | blocks=40..75
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c4b00_part1(l: &mut Locals5C4B00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            l.v3 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v3 as i64))).wrapping_add(8_i64)))) as u64);
            l.v21 = (0_i64 as u32);
            return Some(41);
        }
        41 => {
            return Some(if ((l.v5 as i64) >= (l.v4 as i64)) { 42 } else { 44 });
        }
        42 => {
            return Some(19);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v22 = (l.a1.wrapping_add(0_i64));
            l.v23 = (l.a1.wrapping_add((0_i64.wrapping_add(2_i64))));
            l.v24 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v5 as i64))))) == -1_i64) { 45 } else { 46 });
        }
        45 => {
            l.v5 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v5 as i64))).wrapping_add(8_i64)))) as u64);
            l.v24 = (0_i64 as u32);
            return Some(46);
        }
        46 => {
            l.v25 = ((if ((l.v21 as i64) < (l.v24 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v21 as i64) == (l.v24 as i64)) { 47 } else { 48 });
        }
        47 => {
            l.v25 = ((if ((l.v3 as i64) < (l.v5 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(48);
        }
        48 => {
            l.v26 = l.v20;
            return Some(if ((l.v25 as i64) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            l.v26 = l.v23;
            return Some(50);
        }
        50 => {
            return Some(if ((l.v19 as i64) != 0_i64) { 51 } else { 52 });
        }
        51 => {
            l.v26 = l.v22;
            return Some(52);
        }
        52 => {
            l.v27 = l.v23;
            return Some(if ((l.v19 as i64) != 0_i64) { 53 } else { 54 });
        }
        53 => {
            l.v27 = l.v20;
            return Some(54);
        }
        54 => {
            return Some(if ((l.v25 as i64) != 0_i64) { 55 } else { 56 });
        }
        55 => {
            l.v27 = l.v17;
            return Some(56);
        }
        56 => {
            l.v28 = (l.v27 as u64);
            return Some(if (l.v27 >= (l.v4 as i64)) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_172658(&[(l.v28 as i64), (l.v4 as i64), 0_i64]);
            return Some(58);
        }
        58 => {
            l.v3 = (l.v26 as u64);
            l.v29 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v28 as i64))))) == -1_i64) { 59 } else { 60 });
        }
        59 => {
            l.v28 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v28 as i64))).wrapping_add(8_i64)))) as u64);
            l.v29 = (0_i64 as u32);
            return Some(60);
        }
        60 => {
            return Some(if ((l.v3 as i64) >= (l.v4 as i64)) { 61 } else { 63 });
        }
        61 => {
            return Some(14);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v30 = (1_i64 as u32);
            return Some(if ((l.v6.wrapping_add((24_i64.wrapping_mul((l.v3 as i64))))) == -1_i64) { 64 } else { 65 });
        }
        64 => {
            l.v3 = ((l.v6.wrapping_add(((24_i64.wrapping_mul((l.v3 as i64))).wrapping_add(8_i64)))) as u64);
            l.v30 = (0_i64 as u32);
            return Some(65);
        }
        65 => {
            return Some(if ((l.v25 as i64) != 0_i64) { 66 } else { 67 });
        }
        66 => {
            l.v17 = l.v20;
            return Some(67);
        }
        67 => {
            return Some(if ((l.v19 as i64) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v22 = l.v23;
            return Some(69);
        }
        69 => {
            l.v31 = ((if ((l.v28 as i64) < (l.v3 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v32 = ((if ((l.v29 as i64) < (l.v30 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v29 as i64) == (l.v30 as i64)) { 70 } else { 71 });
        }
        70 => {
            l.v32 = ((l.v31 as i64) != 0_i64);
            return Some(71);
        }
        71 => {
            l.v33 = l.v26;
            return Some(if ((l.v32 as i64) != 0_i64) { 72 } else { 73 });
        }
        72 => {
            l.v33 = l.v27;
            l.v27 = l.v26;
            return Some(73);
        }
        73 => {
            let _ = (l.a2, l.v22);
            let _ = ((l.a2.wrapping_add(1_i64)), l.v33);
            let _ = ((l.a2.wrapping_add(2_i64)), l.v27);
            l.result = (l.v17 as u64);
            let _ = ((l.a2.wrapping_add(3_i64)), l.v17);
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        74 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5c4b00 | size=710B | source=crates/kr-app/src/play/ioleaders.rs:448
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5c4b00(mut a1: i64, mut a2: i64, mut a3: i64) -> u64 {
    let mut l = Locals5C4B00 {
        a1,
        a2,
        a3,
        result: 0_u64,
        v10: 0_u32,
        v11: 0_u32,
        v12: false,
        v13: false,
        v16: 0_u32,
        v17: 0_i64,
        v18: 0_u32,
        v19: false,
        v20: 0_i64,
        v21: 0_u32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u32,
        v25: false,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_u32,
        v3: 0_u64,
        v30: 0_u32,
        v31: false,
        v32: false,
        v33: 0_i64,
        v4: 0_u64,
        v5: 0_u64,
        v6: 0_i64,
        v7: 0_u32,
        v8: 0_u32,
        v9: false,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5c4b00_part0(&mut l, _pc),
            1 => sub_5c4b00_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x5c4dd0 | size=537B | source=crates/kr-app/src/play/ioleaders.rs:448
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5c4dd0(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: i64) -> bool {
    let mut result: bool = false;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: u32 = 0_u32;
    let mut v17: u64 = 0_u64;
    let mut v18: u32 = 0_u32;
    let mut v19: bool = false;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: u32 = 0_u32;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: u32 = 0_u32;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i8 = 0_i8;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: bool = false;
    let mut v9: bool = false;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // _BOOL8 v12;
                // _BOOL8 v29;
                v4 = (a1.wrapping_add(((a2 as i64).wrapping_sub(1_i64))));
                v5 = (a1.wrapping_add(((a2 as i64).wrapping_shr((1_i64 as u32)))));
                v6 = (v5.wrapping_sub(1_i64));
                v31 = ((a2 as i64) as i8);
                v32 = (a3.wrapping_add(((a2 as i64).wrapping_sub(1_i64))));
                v33 = (((a2 as i64).wrapping_shr((1_i64 as u32))).wrapping_neg());
                v7 = 0_i64;
                _pc = 1;
            }
            1 => {
                v13 = (v5 as u64);
                v14 = ((a4.wrapping_add(16_i64)) as u64);
                _pc = if (v5 >= (v14 as i64)) { 2 } else { 4 };
            }
            2 => {
                _pc = 17;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v15 = (a4.wrapping_add(8_i64));
                v16 = (1_i64 as u32);
                _pc = if ((v15.wrapping_add((24_i64.wrapping_mul((v13 as i64))))) == -1_i64) { 5 } else { 6 };
            }
            5 => {
                v13 = ((v15.wrapping_add(((24_i64.wrapping_mul((v13 as i64))).wrapping_add(8_i64)))) as u64);
                v16 = (0_i64 as u32);
                _pc = 6;
            }
            6 => {
                v17 = (a1 as u64);
                _pc = if (a1 >= (v14 as i64)) { 7 } else { 9 };
            }
            7 => {
                _pc = 8;
            }
            8 => {
                let _ = sub_172658(&[(v17 as i64), (v14 as i64), 0_i64]);
                _pc = 9;
            }
            9 => {
                v18 = (1_i64 as u32);
                _pc = if ((v15.wrapping_add((24_i64.wrapping_mul((v17 as i64))))) == -1_i64) { 10 } else { 11 };
            }
            10 => {
                v17 = ((v15.wrapping_add(((24_i64.wrapping_mul((v17 as i64))).wrapping_add(8_i64)))) as u64);
                v18 = (0_i64 as u32);
                _pc = 11;
            }
            11 => {
                v19 = ((if ((v16 as i64) < (v18 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v16 as i64) == (v18 as i64)) { 12 } else { 13 };
            }
            12 => {
                v19 = ((if ((v13 as i64) < (v17 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = 13;
            }
            13 => {
                v20 = a1;
                _pc = if ((v19 as i64) != 0_i64) { 14 } else { 15 };
            }
            14 => {
                v20 = v5;
                _pc = 15;
            }
            15 => {
                let _ = (a3, v20);
                v13 = (v4 as u64);
                v14 = ((a4.wrapping_add(16_i64)) as u64);
                _pc = if (v4 >= (v14 as i64)) { 16 } else { 18 };
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_172658(&[(v13 as i64), (v14 as i64), 0_i64]);
                _pc = 18;
            }
            18 => {
                v21 = (a4.wrapping_add(8_i64));
                v22 = (1_i64 as u32);
                _pc = if ((v21.wrapping_add((24_i64.wrapping_mul((v13 as i64))))) == -1_i64) { 19 } else { 20 };
            }
            19 => {
                v13 = ((v21.wrapping_add(((24_i64.wrapping_mul((v13 as i64))).wrapping_add(8_i64)))) as u64);
                v22 = (0_i64 as u32);
                _pc = 20;
            }
            20 => {
                v17 = (v6 as u64);
                _pc = if (v6 >= (v14 as i64)) { 21 } else { 23 };
            }
            21 => {
                _pc = 8;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                v23 = (v19 as i64);
                v24 = (if (v19 as i64) == 0_i64 { 1_i64 } else { 0_i64 });
                v25 = (1_i64 as u32);
                _pc = if ((v21.wrapping_add((24_i64.wrapping_mul((v17 as i64))))) == -1_i64) { 24 } else { 25 };
            }
            24 => {
                v17 = ((v21.wrapping_add(((24_i64.wrapping_mul((v17 as i64))).wrapping_add(8_i64)))) as u64);
                v25 = (0_i64 as u32);
                _pc = 25;
            }
            25 => {
                v5 = (v5 as i64).wrapping_add(v23);
                a1 = (a1 as i64).wrapping_add(v24);
                a3 = (a3 as i64).wrapping_add(1_i64) as i64;
                v8 = ((if ((v13 as i64) < (v17 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v9 = ((if ((v22 as i64) < (v25 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v22 as i64) == (v25 as i64)) { 26 } else { 27 };
            }
            26 => {
                v9 = ((v8 as i64) != 0_i64);
                _pc = 27;
            }
            27 => {
                v10 = v4;
                _pc = if ((v9 as i64) != 0_i64) { 28 } else { 29 };
            }
            28 => {
                v10 = v6;
                _pc = 29;
            }
            29 => {
                v11 = (v10 as u64);
                let _ = ((v32.wrapping_add((8_i64.wrapping_mul(v7)))), (v11 as i64));
                let _ = (0_i64, (v9 as i64));
                v4 = (v4.wrapping_add((0_i64.wrapping_sub(1_i64))));
                v6 = (v6.wrapping_sub((0_i64.wrapping_mul(8_i64))));
                v7 = (v7 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v33 != v7) { 1 } else { 30 };
            }
            30 => {
                v26 = (v6.wrapping_add(1_i64));
                v27 = (v4.wrapping_add(1_i64));
                _pc = if (((v31 as i64) & 1_i64) != 0_i64) { 31 } else { 37 };
            }
            31 => {
                let _ = (0_i64, (if (a1 >= v26) { 1_i64 } else { 0_i64 }));
                v30 = v5;
                _pc = if (a1 < v26) { 32 } else { 33 };
            }
            32 => {
                v30 = a1;
                _pc = 33;
            }
            33 => {
                v11 = (v30 as u64);
                let _ = (a3, (v11 as i64));
                a1 = (a1 as i64).wrapping_add((if (a1 < v26) { 1_i64 } else { 0_i64 }));
                result = ((if ((v5.wrapping_add(0_i64)) != v27) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if (a1 != v26) { 34 } else { 36 };
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = sub_172910(&[a1, (v11 as i64)]);
                _pc = 36;
            }
            36 => {
                _pc = 41;
            }
            37 => {
                result = ((if (v5 != v27) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if (a1 != v26) { 38 } else { 40 };
            }
            38 => {
                _pc = 35;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                _pc = if ((result as i64) != 0_i64) { 42 } else { 44 };
            }
            42 => {
                _pc = 35;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                return ((result as i64) != 0_i64);
            }
            45 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    false
}

// evidence=ida-playable | addr=0x5c4ff0 | size=502B | source=crates/kr-app/src/play/ioleaders.rs:448
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5c4ff0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: u64 = 0_u64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: u32 = 0_u32;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: u32 = 0_u32;
    let mut v25: u64 = 0_u64;
    let mut v26: u32 = 0_u32;
    let mut v27: i8 = 0_i8;
    let mut v28: i64 = 0_i64;
    let mut v29: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: u32 = 0_u32;
    let mut v34: u64 = 0_u64;
    let mut v35: bool = false;
    let mut v36: i8 = 0_i8;
    let mut v37: u32 = 0_u32;
    let mut v38: u32 = 0_u32;
    let mut v39: bool = false;
    let mut v40: i8 = 0_i8;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5c4ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a4 as i64) >= 8_i64) { 1 } else { 2 };
            }
            1 => {
                v7 = (((a4 as i64).wrapping_shr((3_i64 as u32))) as u64);
                v8 = (4_i64.wrapping_mul((v7 as i64)));
                v9 = a3;
                v10 = (7_i64.wrapping_mul((v7 as i64)));
                v11 = ((v7 as i64) as u64);
                v42 = sub_5c4ff0(&[a1, (a1.wrapping_add((4_i64.wrapping_mul((v7 as i64))))), (a1.wrapping_add((7_i64.wrapping_mul((v7 as i64))))), (v7 as i64), a5]);
                a2 = sub_5c4ff0(&[a2, (a2.wrapping_add(v8)), (a2.wrapping_add(v10)), (v11 as i64), a5]);
                v12 = sub_5c4ff0(&[v9, (v9.wrapping_add(v8)), (v9.wrapping_add(v10)), (v11 as i64), a5]);
                a1 = v42;
                a3 = v12;
                _pc = 2;
            }
            2 => {
                v13 = (a1 as u64);
                v14 = a5;
                v15 = ((v14.wrapping_add(16_i64)) as u64);
                _pc = if (a1 >= (v15 as i64)) { 3 } else { 4 };
            }
            3 => {
                let _ = sub_172658(&[a1, (v15 as i64), 0_i64]);
                _pc = 4;
            }
            4 => {
                v43 = a2;
                v16 = (a2 as u64);
                v17 = (v14.wrapping_add(8_i64));
                v18 = (v17.wrapping_add((24_i64.wrapping_mul((v13 as i64)))));
                v19 = (1_i64 as u32);
                v20 = (a1 as u64);
                _pc = if (v18 == -1_i64) { 5 } else { 6 };
            }
            5 => {
                v20 = ((v18.wrapping_add(8_i64)) as u64);
                v19 = (0_i64 as u32);
                _pc = 6;
            }
            6 => {
                _pc = if ((v16 as i64) >= (v15 as i64)) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_172658(&[a2, (v15 as i64), 0_i64]);
                _pc = 8;
            }
            8 => {
                v21 = a3;
                v22 = (v17.wrapping_add((24_i64.wrapping_mul((v16 as i64)))));
                v23 = v22;
                v24 = (1_i64 as u32);
                v25 = ((v16 as i64) as u64);
                v26 = (1_i64 as u32);
                _pc = if (v22 == -1_i64) { 9 } else { 10 };
            }
            9 => {
                v25 = ((v22.wrapping_add(2_i64)) as u64);
                v26 = (0_i64 as u32);
                _pc = 10;
            }
            10 => {
                v44 = (v17.wrapping_add((24_i64.wrapping_mul((v16 as i64)))));
                v27 = ((if ((v19 as i64) < (v26 as i64)) { 1_i64 } else { 0_i64 }) as i8);
                _pc = if ((v19 as i64) == (v26 as i64)) { 11 } else { 12 };
            }
            11 => {
                v27 = ((if ((v20 as i64) < (v25 as i64)) { 1_i64 } else { 0_i64 }) as i8);
                _pc = 12;
            }
            12 => {
                v28 = v21;
                v29 = (v21 as u64);
                _pc = if (v18 == -1_i64) { 13 } else { 14 };
            }
            13 => {
                v13 = ((v17.wrapping_add(((24_i64.wrapping_mul((v13 as i64))).wrapping_add(8_i64)))) as u64);
                v24 = (0_i64 as u32);
                _pc = 14;
            }
            14 => {
                v30 = v43;
                _pc = if ((v29 as i64) >= (v15 as i64)) { 15 } else { 16 };
            }
            15 => {
                let _ = sub_172658(&[(v29 as i64), (v15 as i64), 0_i64]);
                _pc = 16;
            }
            16 => {
                v31 = (v17.wrapping_add((24_i64.wrapping_mul((v29 as i64)))));
                v32 = v31;
                v33 = (1_i64 as u32);
                v34 = ((v29 as i64) as u64);
                _pc = if (v31 == -1_i64) { 17 } else { 18 };
            }
            17 => {
                v34 = ((v31.wrapping_add(2_i64)) as u64);
                v33 = (0_i64 as u32);
                _pc = 18;
            }
            18 => {
                v35 = ((if ((v13 as i64) < (v34 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v36 = ((if ((v24 as i64) < (v33 as i64)) { 1_i64 } else { 0_i64 }) as i8);
                _pc = if ((v24 as i64) == (v33 as i64)) { 19 } else { 20 };
            }
            19 => {
                v36 = ((v35 as i64) as i8);
                _pc = 20;
            }
            20 => {
                _pc = if ((v27 as i64) == (v36 as i64)) { 21 } else { 38 };
            }
            21 => {
                v37 = (1_i64 as u32);
                v38 = (1_i64 as u32);
                _pc = if (v23 == -1_i64) { 22 } else { 26 };
            }
            22 => {
                v16 = ((v44.wrapping_add(8_i64)) as u64);
                v38 = (0_i64 as u32);
                _pc = if (v32 != -1_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 28;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 36;
            }
            26 => {
                _pc = if (v32 != -1_i64) { 27 } else { 35 };
            }
            27 => {
                _pc = 28;
            }
            28 => {
                v39 = ((if ((v16 as i64) < (v29 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v40 = ((if ((v38 as i64) < (v37 as i64)) { 1_i64 } else { 0_i64 }) as i8);
                _pc = if ((v38 as i64) == (v37 as i64)) { 29 } else { 30 };
            }
            29 => {
                v40 = ((v39 as i64) as i8);
                _pc = 30;
            }
            30 => {
                _pc = if ((v40 as i64) != (v27 as i64)) { 31 } else { 33 };
            }
            31 => {
                return v28;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                return v30;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                v29 = ((v31.wrapping_add(2_i64)) as u64);
                v37 = (0_i64 as u32);
                _pc = 28;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                return a1;
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6ffda0 | size=373B | source=crates/kr-app/src/play/ioleaders.rs:448
// attributed_module=kr_app::play::ioleaders | attr_crate=kr-app | attr_source=crates/kr-app/src/play/ioleaders.rs:448 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6ffda0(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: u32 = 0_u32;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: u32 = 0_u32;
    let mut v16: u64 = 0_u64;
    let mut v17: bool = false;
    let mut v18: bool = false;
    let mut v19: i64 = 0_i64;
    let mut v20: bool = false;
    let mut v21: bool = false;
    let mut v22: i64 = 0_i64;
    let mut v23: u32 = 0_u32;
    let mut v24: u64 = 0_u64;
    let mut v25: u32 = 0_u32;
    let mut v26: u64 = 0_u64;
    let mut v3: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = (a1.wrapping_add(a2));
                result = (a1.wrapping_add(1_i64));
                v5 = 8_i64;
                v6 = a1;
                _pc = 1;
            }
            1 => {
                v8 = result;
                v9 = ((v6.wrapping_add(1_i64)) as u64);
                v10 = ((a3.wrapping_add(16_i64)) as u64);
                _pc = if ((v9 as i64) >= (v10 as i64)) { 2 } else { 4 };
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = sub_172658(&[(v9 as i64), (v10 as i64), 0_i64]);
                _pc = 4;
            }
            4 => {
                v11 = (a3.wrapping_add(8_i64));
                v12 = (1_i64 as u32);
                v13 = ((v6.wrapping_add(1_i64)) as u64);
                _pc = if ((v11.wrapping_add((24_i64.wrapping_mul((v9 as i64))))) == -1_i64) { 5 } else { 6 };
            }
            5 => {
                v13 = ((v11.wrapping_add(((24_i64.wrapping_mul((v9 as i64))).wrapping_add(8_i64)))) as u64);
                v12 = (0_i64 as u32);
                _pc = 6;
            }
            6 => {
                v14 = (v6 as u64);
                _pc = if ((v14 as i64) >= (v10 as i64)) { 7 } else { 9 };
            }
            7 => {
                _pc = 8;
            }
            8 => {
                let _ = sub_172658(&[(v14 as i64), (v10 as i64), 0_i64]);
                _pc = 9;
            }
            9 => {
                v15 = (1_i64 as u32);
                v16 = ((v14 as i64) as u64);
                _pc = if ((v11.wrapping_add((24_i64.wrapping_mul((v14 as i64))))) == -1_i64) { 10 } else { 11 };
            }
            10 => {
                v16 = ((v11.wrapping_add(((24_i64.wrapping_mul((v14 as i64))).wrapping_add(8_i64)))) as u64);
                v15 = (0_i64 as u32);
                _pc = 11;
            }
            11 => {
                v17 = ((if ((v13 as i64) < (v16 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v18 = ((if ((v12 as i64) < (v15 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v12 as i64) == (v15 as i64)) { 12 } else { 13 };
            }
            12 => {
                v18 = ((v17 as i64) != 0_i64);
                _pc = 13;
            }
            13 => {
                _pc = if ((v18 as i64) != 0_i64) { 14 } else { 33 };
            }
            14 => {
                v19 = v5;
                _pc = 15;
            }
            15 => {
                let _ = ((a1.wrapping_add(v19)), (v14 as i64));
                _pc = if (v19 == 8_i64) { 16 } else { 18 };
            }
            16 => {
                v7 = a1;
                _pc = 32;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v10 = ((a3.wrapping_add(16_i64)) as u64);
                _pc = if ((v9 as i64) >= (v10 as i64)) { 19 } else { 21 };
            }
            19 => {
                _pc = 3;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v22 = (a3.wrapping_add(8_i64));
                v23 = (1_i64 as u32);
                v24 = ((v9 as i64) as u64);
                _pc = if ((v22.wrapping_add((24_i64.wrapping_mul((v9 as i64))))) == -1_i64) { 22 } else { 23 };
            }
            22 => {
                v24 = ((v22.wrapping_add(((24_i64.wrapping_mul((v9 as i64))).wrapping_add(8_i64)))) as u64);
                v23 = (0_i64 as u32);
                _pc = 23;
            }
            23 => {
                v14 = ((a1.wrapping_add((v19.wrapping_sub(16_i64)))) as u64);
                _pc = if ((v14 as i64) >= (v10 as i64)) { 24 } else { 26 };
            }
            24 => {
                _pc = 8;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v25 = (1_i64 as u32);
                v26 = ((a1.wrapping_add((v19.wrapping_sub(16_i64)))) as u64);
                _pc = if ((v22.wrapping_add((24_i64.wrapping_mul((v14 as i64))))) == -1_i64) { 27 } else { 28 };
            }
            27 => {
                v26 = ((v22.wrapping_add(((24_i64.wrapping_mul((v14 as i64))).wrapping_add(8_i64)))) as u64);
                v25 = (0_i64 as u32);
                _pc = 28;
            }
            28 => {
                v20 = ((if ((v24 as i64) < (v26 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v21 = ((if ((v23 as i64) < (v25 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v23 as i64) == (v25 as i64)) { 29 } else { 30 };
            }
            29 => {
                v21 = ((v20 as i64) != 0_i64);
                _pc = 30;
            }
            30 => {
                v19 = (v19 as i64).wrapping_sub(8_i64);
                _pc = if ((v21 as i64) != 0_i64) { 15 } else { 31 };
            }
            31 => {
                v7 = (a1.wrapping_add(v19));
                _pc = 32;
            }
            32 => {
                let _ = (v7, (v9 as i64));
                _pc = 33;
            }
            33 => {
                result = (v8.wrapping_add(1_i64));
                v5 = (v5 as i64).wrapping_add(8_i64);
                v6 = v8;
                _pc = if ((v8.wrapping_add(1_i64)) != v3) { 1 } else { 34 };
            }
            34 => {
                return result;
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
