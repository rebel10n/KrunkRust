// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/gpu.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=1207 | chunks=31
#[allow(dead_code)]
struct Locals2E50D0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    dest: i64,
    i: i64,
    ii: i64,
    j: i64,
    jj: i64,
    k: i64,
    kk: i64,
    m: i64,
    mm: i64,
    n: i64,
    nn: i64,
    ptr: i64,
    s1: i64,
    si128: i128,
    size: u64,
    src: i64,
    v10: u64,
    v100: i64,
    v101: i64,
    v103: i64,
    v104: i8,
    v105: u64,
    v106: i64,
    v107: bool,
    v108: i8,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i8,
    v112: i128,
    v113: u64,
    v114: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u128,
    v121: i64,
    v122: i8,
    v123: u64,
    v124: u128,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i128,
    v129: i128,
    v13: i64,
    v131: i128,
    v133: i64,
    v134: i64,
    v135: u64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i8,
    v142: i64,
    v143: i64,
    v145: i128,
    v146: i128,
    v147: i8,
    v148: i32,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i128,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i8,
    v158: i64,
    v159: i128,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i128,
    v164: i128,
    v165: i64,
    v167: i64,
    v168: i64,
    v169: u64,
    v17: i64,
    v170: u128,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i128,
    v175: i128,
    v177: i128,
    v179: i64,
    v18: i32,
    v180: i64,
    v181: i64,
    v183: i64,
    v184: u64,
    v185: i64,
    v186: i64,
    v187: u64,
    v188: u128,
    v189: i64,
    v19: i32,
    v190: i64,
    v191: i64,
    v192: i128,
    v193: i128,
    v195: i128,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: u64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: u64,
    v208: i64,
    v21: u64,
    v210: u64,
    v211: u64,
    v212: u64,
    v213: i32,
    v214: i128,
    v215: i128,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: u64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: u64,
    v225: i64,
    v226: u64,
    v227: u128,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i128,
    v232: i128,
    v234: i128,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: u64,
    v245: i64,
    v246: i64,
    v247: u64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i32,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i8,
    v258: i64,
    v259: i64,
    v26: u64,
    v260: i64,
    v261: i64,
    v262: i32,
    v263: i32,
    v264: i32,
    v265: i32,
    v266: i64,
    v267: i64,
    v268: u32,
    v269: u64,
    v27: u64,
    v270: i32,
    v271: u8,
    v272: i64,
    v273: i64,
    v274: i128,
    v275: i8,
    v276: i8,
    v277: i32,
    v278: i64,
    v279: i128,
    v28: i64,
    v280: i64,
    v281: i128,
    v282: i128,
    v283: i128,
    v284: i8,
    v285: i32,
    v286: i64,
    v287: i64,
    v288: i8,
    v289: i64,
    v29: i64,
    v290: i128,
    v291: i128,
    v292: i128,
    v293: i128,
    v294: u64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i8,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v304: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: u64,
    v311: i64,
    v312: i64,
    v313: i32,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i32,
    v32: i64,
    v320: i32,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i32,
    v330: i64,
    v331: i8,
    v332: u128,
    v333: i64,
    v334: u64,
    v335: u64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: u32,
    v343: i32,
    v344: i32,
    v345: i8,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v354: i64,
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
    v365: i32,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: u64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: i128,
    v376: i64,
    v377: i8,
    v378: u64,
    v379: u64,
    v38: u64,
    v380: i64,
    v381: i64,
    v382: i8,
    v383: i64,
    v384: i8,
    v385: i64,
    v386: f64,
    v387: i32,
    v388: i8,
    v39: i64,
    v390: i64,
    v391: i8,
    v392: i128,
    v394: i64,
    v395: i32,
    v396: i64,
    v397: i32,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i64,
    v401: i64,
    v403: i32,
    v404: u32,
    v405: u32,
    v406: i128,
    v407: i64,
    v408: u64,
    v409: i64,
    v41: i64,
    v410: i128,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: u64,
    v415: i64,
    v416: u64,
    v417: i32,
    v418: i32,
    v419: i32,
    v42: i64,
    v420: i32,
    v421: i32,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: u64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: u64,
    v431: i8,
    v432: i64,
    v433: i64,
    v434: u64,
    v435: i64,
    v436: i64,
    v437: u64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: u64,
    v441: u64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i128,
    v446: i64,
    v447: i64,
    v448: u64,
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
    v464: i64,
    v465: i128,
    v466: i64,
    v467: i128,
    v468: i64,
    v469: i128,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: u8,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i32,
    v479: i32,
    v48: u64,
    v480: u64,
    v481: u64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v488: i128,
    v489: i128,
    v49: i64,
    v490: i64,
    v491: i64,
    v493: i128,
    v494: i128,
    v495: i128,
    v496: i128,
    v497: i128,
    v498: i64,
    v499: i128,
    v5: u64,
    v50: i64,
    v500: i128,
    v501: i64,
    v502: i32,
    v503: i64,
    v504: i128,
    v505: i128,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: u64,
    v51: i64,
    v510: i32,
    v511: i64,
    v512: i32,
    v513: i64,
    v514: i64,
    v515: i64,
    v516: i64,
    v517: i32,
    v518: i8,
    v519: i8,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i32,
    v524: i32,
    v525: i8,
    v526: i8,
    v527: u8,
    v528: i8,
    v529: i8,
    v53: u64,
    v530: i8,
    v531: i64,
    v532: i128,
    v533: i128,
    v534: i64,
    v535: i128,
    v536: i128,
    v537: i128,
    v538: i64,
    v539: i128,
    v54: i128,
    v540: i128,
    v541: i128,
    v542: i128,
    v543: i128,
    v544: i128,
    v545: i64,
    v546: i128,
    v547: i128,
    v548: i128,
    v549: i128,
    v55: i64,
    v550: i64,
    v551: i64,
    v552: i128,
    v553: i128,
    v554: i128,
    v555: i128,
    v556: i128,
    v557: i64,
    v558: i128,
    v559: i128,
    v56: i64,
    v560: i64,
    v561: i128,
    v562: i128,
    v563: i128,
    v564: i64,
    v565: i128,
    v566: i128,
    v567: i128,
    v568: i128,
    v569: i128,
    v57: i64,
    v570: i128,
    v571: i64,
    v572: i128,
    v573: i64,
    v574: i128,
    v575: i128,
    v576: i128,
    v577: i128,
    v578: i128,
    v579: i128,
    v58: i64,
    v580: i64,
    v581: i64,
    v582: i128,
    v584: i64,
    v585: i128,
    v586: i128,
    v587: i128,
    v588: i128,
    v589: i128,
    v59: i64,
    v590: i64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: i64,
    v596: i128,
    v597: i128,
    v598: i128,
    v599: i128,
    v6: u64,
    v60: bool,
    v600: i128,
    v601: i128,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i32,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i128,
    v79: i128,
    v8: i64,
    v80: i128,
    v81: i64,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i128,
    v88: i128,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: u64,
    v92: i128,
    v93: i64,
    v94: bool,
    v96: i64,
    v97: i64,
    v99: u64,
}

// split-helper 1/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part0(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7619e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78da20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v487;
            // __m256i v492;
            let _ = ((l.v571.wrapping_add(1_i64)), 0_i64);
            l.v472 = 0_i64;
            l.v443 = l.a4;
            l.v442 = l.a3;
            l.v412 = l.a2;
            l.v438 = l.a1;
            let _ = sub_7619e0(&[l.v545]);
            l.v5 = (((l.v546 as i64).wrapping_add(1_i64)) as u64);
            l.v6 = ((l.v546 as i64) as u64);
            let _ = sub_78da20(&[l.ptr, (l.v546 as i64), ((l.v546 as i64).wrapping_add(1_i64)), 0_i64]);
            l.v7 = ((l.ptr.wrapping_add(0_i64)) as u64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 1 } else { 2 });
        }
        1 => {
            l.v396 = -1_i64;
            return Some(12);
        }
        2 => {
            l.v8 = (l.ptr.wrapping_add(1_i64));
            l.v9 = sub_a05910(&[(l.ptr.wrapping_add(1_i64)), l.v464]);
            let _ = sub_30bae0(&[0_i64, l.v9]);
            return Some(if ((l.v7 as i64) != 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = free(&[l.v8]);
            return Some(4);
        }
        4 => {
            l.v396 = -1_i64;
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 5 } else { 11 });
        }
        5 => {
            l.s1 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 6 } else { 7 });
        }
        6 => {
            let _ = ((l.n.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v396 = (0_i64.wrapping_add(0_i64));
            return Some(10);
        }
        7 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = free(&[l.s1]);
            return Some(9);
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
            let _ = sub_78da20(&[0_i64, (l.v6 as i64), (l.v5 as i64), 0_i64]);
            l.v10 = ((0_i64.wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 13 } else { 15 });
        }
        13 => {
            l.v398 = -2_i64;
            return Some(73);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v11 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.v12 as i64), sub_a05910(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]));
            l.v4 = ((l.v12 as i64).wrapping_add(1_i64));
            return Some(if (((l.v12 as i64).wrapping_add(1_i64)) != 0_i64) { 16 } else { 68 });
        }
        16 => {
            l.v14 = (l.v12 as i64);
            l.v15 = (l.v12 as i64);
            return Some(if (((l.v12 as i64).wrapping_add(1_i64)) == 1_i64) { 17 } else { 21 });
        }
        17 => {
            l.v12 = ((((((l.v12 as i64) >> 32) << 32) | (((l.v12 as i64) as u32) as i64))) as u128);
            return Some(if (((l.v12 as i64) == 43_i64) || ((l.v12 as i64) == 45_i64)) { 18 } else { 20 });
        }
        18 => {
            return Some(60);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(22);
        }
        21 => {
            l.v12 = ((((((l.v12 as i64) >> 8) << 8) | (((l.v12 as i64) as u8) as i64))) as u128);
            return Some(22);
        }
        22 => {
            l.v47 = (if ((l.v12 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            l.v48 = ((((l.v12 as i64).wrapping_add(1_i64)).wrapping_sub(l.v47)) as u64);
            l.v49 = (l.v47.wrapping_add(l.v14));
            l.v50 = (l.v47.wrapping_neg());
            return Some(if ((l.v48 as i64) >= 17_i64) { 23 } else { 37 });
        }
        23 => {
            l.v51 = ((((l.v12 as i64).wrapping_add(1_i64)).wrapping_add(l.v50)).wrapping_neg());
            l.v7 = (0_i64 as u64);
            l.v13 = 10_i64;
            l.v52 = 0_i64;
            return Some(24);
        }
        24 => {
            return Some(if ((l.v52.wrapping_add(l.v51)) != 0_i64) { 25 } else { 34 });
        }
        25 => {
            l.v12 = ((10_i64.wrapping_mul((l.v7 as i64))) as u128);
            return Some(if (is_mul_ok(&[10_i64, (l.v7 as i64)]) != 0_i64) { 26 } else { 32 });
        }
        26 => {
            let _ = (((l.v12 as i64).wrapping_add(1_i64)), ((l.v49.wrapping_add(l.v52)).wrapping_sub(48_i64)));
            l.v7 = ((((l.v12 as i64).wrapping_add(1_i64)).wrapping_add((l.v12 as i64))) as u64);
            l.v12 = ((((((l.v12 as i64) >> 8) << 8) | (((if (((l.v12 as i64).wrapping_add(1_i64)) as u64).overflowing_add((l.v12 as i64) as u64).1 { 1_i64 } else { 0_i64 }) as u8) as i64))) as u128);
            return Some(if (DWORD2(&[(l.v12 as i64)]) <= 9_i64) { 27 } else { 31 });
        }
        27 => {
            l.v52 = (l.v52 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v12 as i64) == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(24);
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
            return Some(48);
        }
        33 => {
            return Some(24);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v17 = -1_i64;
            return Some(70);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if ((l.v48 as i64) != 0_i64) { 38 } else { 67 });
        }
        38 => {
            l.v51 = ((((l.v12 as i64).wrapping_add(1_i64)).wrapping_add(l.v50)).wrapping_neg());
            l.v7 = (0_i64 as u64);
            let _ = ((l.v12 as i64), 0_i64);
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 47 });
        }
        _ => None,
    }
}

// split-helper 2/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part1(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_2e9ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (((l.v12 as i64).wrapping_add(1_i64)), ((l.v49.wrapping_add((l.v12 as i64))).wrapping_sub(48_i64)));
            return Some(if (DWORD2(&[(l.v12 as i64)]) > 9_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(47);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v13 = (5_i64.wrapping_mul((l.v7 as i64)));
            l.v7 = ((DWORD2(&[(l.v12 as i64)]).wrapping_add((10_i64.wrapping_mul((l.v7 as i64))))) as u64);
            let _ = ((l.v12 as i64), ((l.v12 as i64).wrapping_add(1_i64)));
            return Some(if (((l.v12 as i64).wrapping_add(l.v51)) == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(35);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(39);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (l.v4 < 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(474);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if (l.v4 == 0_i64) { 52 } else { 59 });
        }
        52 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(0_i64)), l.v15);
            return Some(if (posix_memalign(&[l.ptr, 8_i64, 0_i64]) == 0_i64) { 53 } else { 57 });
        }
        53 => {
            l.v7 = ((l.ptr.wrapping_add(0_i64)) as u64);
            l.v16 = (l.src.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(62);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(65);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v15);
            l.v7 = (malloc(&[l.v4]) as u64);
            l.v16 = (l.src.wrapping_add(0_i64));
            return Some(if ((l.v7 as i64) != 0_i64) { 61 } else { 64 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = memcpy(&[(l.v7 as i64), l.v16, l.v4]);
            l.v17 = l.v4;
            return Some(70);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v386 = (sub_16c973(&[1_i64, l.v4]) as f64);
            let _ = sub_2e9ed0(&[(l.v386 as i64)]);
            return None;
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v7 = (0_i64 as u64);
            l.v17 = -1_i64;
            return Some(69);
        }
        68 => {
            l.v17 = -2_i64;
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v398 = l.v17;
            l.v407 = (l.v7 as i64);
            return Some(if ((l.v10 as i64) != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[l.v11]);
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if ((l.v5 as i64) != 0_i64) { 74 } else { 79 });
        }
        74 => {
            l.v10 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            l.v7 = (0_i64 as u64);
            return Some(75);
        }
        75 => {
            return Some(if (((l.v10 as i64).wrapping_sub(8_i64)) != 0_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = free(&[(l.v10 as i64)]);
            return Some(77);
        }
        77 => {
            l.v10 = ((l.v10 as i64).wrapping_add(24_i64) as u64);
            l.v5 = (l.v5 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v5 as i64) != 0_i64) { 75 } else { 78 });
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(if (l.v545 != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part2(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18d690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f8cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75fd70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[(l.v6 as i64)]);
            return Some(81);
        }
        81 => {
            l.v18 = (sub_5f8cc0(&[(l.v443.wrapping_add(2_i64)), (l.v443.wrapping_add(3_i64))]) as i32);
            l.v405 = (((if ((l.v18 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v18 as i64))) as u32);
            l.v404 = (((if ((l.v19 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v19 as i64))) as u32);
            l.v388 = ((l.v412.wrapping_add(85327_i64)) as i8);
            l.v403 = ((l.v412.wrapping_add(85320_i64)) as i32);
            l.v20 = malloc(&[10_i64]);
            return Some(if (l.v20 == 0_i64) { 82 } else { 85 });
        }
        82 => {
            let _ = sub_16c973(&[1_i64, 10_i64]);
            return Some(83);
        }
        83 => {
            let _ = sub_16c973(&[1_i64, (l.v6 as i64)]);
            return Some(923);
        }
        84 => {
            return Some(85);
        }
        85 => {
            let _ = qmemcpy(&[l.v20, ("no backend".as_ptr() as i64), 10_i64]);
            let _ = (((l.v582 as i64).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.v582 as i64).wrapping_add(1_i64)), l.v20);
            l.size = (10_i64 as u64);
            l.v581 = -2_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = sub_75fd70(&[l.v545, 0_i64]);
            l.v22 = ((l.v546 as i64).wrapping_add(1_i64));
            l.v23 = (l.v546 as i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v464, 0_i64);
            l.v24 = l.v398;
            let _ = ((l.src.wrapping_add(0_i64)), (l.v546 as i64));
            return Some(if ((l.v396 == -1_i64) && (l.v398 == -2_i64)) { 86 } else { 91 });
        }
        86 => {
            l.v25 = 0_i64;
            l.v394 = 0_i64;
            l.v26 = ((l.n.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v546 as i64).wrapping_add(1_i64)) != 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(107);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(154);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v27 = ((l.n.wrapping_add(0_i64)) as u64);
            return Some(if (l.v396 == -1_i64) { 92 } else { 97 });
        }
        92 => {
            l.v53 = (-1_i64 as u64);
            return Some(if (l.v398 >= -2_i64) { 93 } else { 96 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v54 = (l.v407 as i128);
            return Some(105);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(104);
        }
        97 => {
            l.v55 = malloc(&[(l.n.wrapping_add(0_i64))]);
            return Some(if (l.v55 == 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(894);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v5 = (l.v55 as u64);
            let _ = memcpy(&[l.v55, l.s1, (l.n.wrapping_add(0_i64))]);
            l.v53 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v24 = l.v398;
            return Some(if (l.v398 >= -2_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(94);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = sub_30da80(&[0_i64, l.v407, l.v4]);
            l.v24 = (0_i64.wrapping_add(0_i64));
            l.v54 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(105);
        }
        105 => {
            l.v392 = ((l.v54 as i64) as i128);
            let _ = sub_18d690(&[l.ptr]);
            l.v56 = (l.ptr.wrapping_add(1_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v53 as i64));
            let _ = ((l.v56.wrapping_add(1_i64)), (l.v5 as i64));
            l.v26 = ((l.v27 as i64) as u64);
            let _ = (((l.v56.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v27 as i64));
            let _ = (((l.v56.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v24);
            let _ = ((l.v56.wrapping_add(2_i64)), _mm_load_si128(&[(l.v392 as i64)]));
            l.v394 = l.v56;
            let _ = (((l.v56.wrapping_add(3_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = (l.v464, 1_i64);
            l.v25 = 1_i64;
            l.v23 = (l.src.wrapping_add(0_i64));
            return Some(if (l.v22 != 0_i64) { 106 } else { 153 });
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = (((l.v410 as i64).wrapping_add(0_i64)), l.v22);
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), (24_i64.wrapping_mul(l.v22)));
            return Some(if ((l.v396 != -1_i64) && (l.v398 == -2_i64)) { 108 } else { 133 });
        }
        108 => {
            l.v7 = (0_i64 as u64);
            let _ = ((l.n.wrapping_add(0_i64)), (l.v26 as i64));
            return Some(109);
        }
        109 => {
            return Some(if ((l.v23.wrapping_add((l.v7 as i64))) != -1_i64) { 110 } else { 128 });
        }
        110 => {
            l.v30 = (l.v23.wrapping_add(((l.v7 as i64).wrapping_add(8_i64))));
            l.v27 = ((l.v23.wrapping_add(((l.v7 as i64).wrapping_add(16_i64)))) as u64);
            return Some(if ((l.v26 as i64) != (l.v27 as i64)) { 111 } else { 113 });
        }
        111 => {
            return Some(115);
        }
        112 => {
            return Some(113);
        }
        113 => {
            let _ = ((l.v406 as i64), l.v4);
            l.v31 = ((l.v21 as i64) as u64);
            l.v32 = l.v25;
            l.v33 = (bcmp(&[l.s1, l.v30, (l.v26 as i64)]) as i32);
            l.v21 = ((l.v31 as i64) as u64);
            l.v4 = (l.v406 as i64);
            l.v23 = (l.src.wrapping_add(0_i64));
            l.v26 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v25 = l.v32;
            return Some(if ((l.v33 as i64) != 0_i64) { 114 } else { 123 });
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(if ((l.v27 as i64) != 0_i64) { 116 } else { 120 });
        }
        116 => {
            l.v34 = l.v25;
            l.v35 = malloc(&[(l.v27 as i64)]);
            return Some(if (l.v35 == 0_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(894);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v4 = l.v35;
            let _ = memcpy(&[l.v35, l.v30, (l.v27 as i64)]);
            l.v21 = ((l.v27 as i64) as u64);
            l.v25 = l.v34;
            l.v26 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v23 = (l.src.wrapping_add(0_i64));
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part3(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v4 = 1_i64;
            l.v21 = (0_i64 as u64);
            l.v27 = (0_i64 as u64);
            return Some(121);
        }
        121 => {
            return Some(129);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v7 = ((l.v7 as i64).wrapping_add(24_i64) as u64);
            return Some(if (((l.v392 as i64).wrapping_add(0_i64)) == (l.v7 as i64)) { 125 } else { 127 });
        }
        125 => {
            return Some(147);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(109);
        }
        128 => {
            l.v27 = (-1_i64 as u64);
            return Some(129);
        }
        129 => {
            return Some(if (l.v25 == (l.ptr.wrapping_add(0_i64))) { 130 } else { 131 });
        }
        130 => {
            l.v36 = l.v25;
            l.v37 = ((l.v21 as i64) as u64);
            let _ = sub_18d690(&[l.ptr]);
            l.v21 = ((l.v37 as i64) as u64);
            l.v23 = (l.src.wrapping_add(0_i64));
            l.v26 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v25 = l.v36;
            l.v394 = (l.ptr.wrapping_add(1_i64));
            return Some(131);
        }
        131 => {
            l.v28 = (56_i64.wrapping_mul(l.v25));
            l.v29 = l.v394;
            let _ = ((l.v394.wrapping_add(l.v28)), (l.v27 as i64));
            let _ = ((l.v29.wrapping_add((l.v28.wrapping_add(8_i64)))), l.v4);
            let _ = ((l.v29.wrapping_add((l.v28.wrapping_add(16_i64)))), (l.v21 as i64));
            let _ = ((l.v29.wrapping_add((l.v28.wrapping_add(24_i64)))), -2_i64);
            let _ = ((l.v29.wrapping_add((l.v28.wrapping_add(48_i64)))), 0_i64);
            let _ = (l.v464, 0_i64);
            return Some(124);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v27 = ((56_i64.wrapping_mul(l.v25)) as u64);
            l.v38 = (0_i64 as u64);
            return Some(134);
        }
        134 => {
            return Some(if ((l.v23.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v38 as i64).wrapping_div(_d) } }))) == -1_i64) { 135 } else { 136 });
        }
        135 => {
            l.v39 = -1_i64;
            return Some(143);
        }
        136 => {
            l.v5 = ((l.v23.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v38 as i64).wrapping_div(_d) } }).wrapping_add(2_i64)))) as u64);
            return Some(if ((l.v5 as i64) != 0_i64) { 137 } else { 141 });
        }
        137 => {
            l.v41 = l.v25;
            l.v7 = ((l.v23.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v38 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))) as u64);
            l.v42 = malloc(&[(l.v23.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v38 as i64).wrapping_div(_d) } }).wrapping_add(2_i64))))]);
            return Some(if (l.v42 == 0_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(893);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v22 = l.v42;
            let _ = memcpy(&[l.v42, (l.v7 as i64), (l.v5 as i64)]);
            l.v39 = (l.v5 as i64);
            l.v25 = l.v41;
            l.v23 = (l.src.wrapping_add(0_i64));
            return Some(142);
        }
        141 => {
            l.v22 = 1_i64;
            l.v5 = (0_i64 as u64);
            l.v39 = 0_i64;
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(if (l.v25 == (l.ptr.wrapping_add(0_i64))) { 144 } else { 145 });
        }
        144 => {
            l.v43 = l.v25;
            let _ = sub_18d690(&[l.ptr]);
            l.v23 = (l.src.wrapping_add(0_i64));
            l.v25 = l.v43;
            l.v394 = (l.ptr.wrapping_add(1_i64));
            return Some(145);
        }
        145 => {
            l.v40 = l.v394;
            let _ = ((l.v394.wrapping_add((l.v27 as i64))), l.v39);
            let _ = ((l.v40.wrapping_add(((l.v27 as i64).wrapping_add(8_i64)))), l.v22);
            let _ = ((l.v40.wrapping_add(((l.v27 as i64).wrapping_add(16_i64)))), (l.v5 as i64));
            let _ = ((l.v40.wrapping_add(((l.v27 as i64).wrapping_add(24_i64)))), -2_i64);
            let _ = ((l.v40.wrapping_add(((l.v27 as i64).wrapping_add(48_i64)))), 0_i64);
            let _ = (l.v464, 0_i64);
            l.v27 = ((l.v27 as i64).wrapping_add(56_i64) as u64);
            l.v38 = ((l.v38 as i64).wrapping_add(24_i64) as u64);
            return Some(if (((l.v392 as i64).wrapping_add(0_i64)) != (l.v38 as i64)) { 134 } else { 146 });
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v411 = (l.ptr.wrapping_add(0_i64));
            l.v394 = (l.ptr.wrapping_add(1_i64));
            l.v44 = (l.v23.wrapping_add(1_i64));
            l.v45 = ((l.v410 as i64).wrapping_add(0_i64));
            return Some(148);
        }
        148 => {
            return Some(if ((l.v44.wrapping_sub(1_i64)) > 0_i64) { 149 } else { 150 });
        }
        149 => {
            l.v46 = l.v25;
            l.v23 = (l.src.wrapping_add(0_i64));
            l.v25 = l.v46;
            return Some(150);
        }
        150 => {
            l.v44 = (l.v44 as i64).wrapping_add(3_i64);
            l.v45 = (l.v45 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v45 != 0_i64) { 148 } else { 151 });
        }
        151 => {
            return Some(155);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v411 = (l.ptr.wrapping_add(0_i64));
            return Some(155);
        }
        155 => {
            l.v390 = l.v25;
            return Some(if (l.v545 != 0_i64) { 156 } else { 157 });
        }
        156 => {
            let _ = free(&[l.v23]);
            l.v25 = l.v390;
            return Some(157);
        }
        157 => {
            l.v432 = -1_i64;
            return Some(if (l.v25 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(954);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part4(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1aac9d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_279400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2b1af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_599680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59b4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7385c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v57 = l.v394;
            l.v449 = (l.v394.wrapping_add((56_i64.wrapping_mul(l.v390))));
            l.v441 = ((__readfsqword(&[0_i64]).wrapping_sub(208_i64)) as u64);
            l.v447 = (l.v442.wrapping_add(4_i64));
            l.v446 = (l.v442.wrapping_add(13_i64));
            l.v408 = (0_i64 as u64);
            return Some(161);
        }
        161 => {
            let _ = sub_7385c0(&[l.v422, l.v57]);
            return Some(if (l.v57 == -1_i64) { 162 } else { 163 });
        }
        162 => {
            l.v59 = 0_i64;
            return Some(164);
        }
        163 => {
            l.v59 = (l.v57.wrapping_add(1_i64));
            l.v58 = (l.v57.wrapping_add(2_i64));
            return Some(164);
        }
        164 => {
            let _ = sub_599680(&[0_i64, l.v59, l.v58]);
            l.v60 = ((if (l.v442 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v399 = l.v57;
            return Some(if ((l.v60 as i64) != 0_i64) { 165 } else { 169 });
        }
        165 => {
            l.v63 = l.v446;
            return Some(if (_InterlockedIncrement64(&[l.v446]) <= 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(772);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v62 = l.v63;
            l.v61 = 0_i64;
            return Some(173);
        }
        169 => {
            l.v61 = 1_i64;
            l.v62 = l.v447;
            return Some(if (_InterlockedIncrement64(&[l.v447]) <= 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(772);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v64 = l.v62;
            l.v65 = malloc(&[16_i64]);
            return Some(if (l.v65 == 0_i64) { 174 } else { 175 });
        }
        174 => {
            let _ = sub_16c986(&[8_i64, 16_i64]);
            return Some(175);
        }
        175 => {
            l.v10 = (l.v65 as u64);
            let _ = (l.v65, l.v61);
            let _ = ((l.v65.wrapping_add(1_i64)), l.v64);
            l.v66 = ((l.v510 as i64) as i32);
            let _ = (l.src, (l.v509 as i64));
            let _ = memcpy(&[l.dest, 0_i64, 376_i64]);
            l.v67 = l.v507;
            return Some(if (l.v507 != 0_i64) { 176 } else { 181 });
        }
        176 => {
            l.v68 = l.v508;
            return Some(if (l.v508 != 0_i64) { 177 } else { 178 });
        }
        177 => {
            let _ = l.v507;
            return Some(178);
        }
        178 => {
            return Some(if ((l.v68.wrapping_add(1_i64)) != 0_i64) { 179 } else { 180 });
        }
        179 => {
            let _ = free(&[l.v67]);
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v69 = (l.v399.wrapping_add(3_i64));
            return Some(if (l.v69 == -1_i64) { 182 } else { 183 });
        }
        182 => {
            l.v70 = (l.v399.wrapping_add(4_i64));
            l.v6 = (-1_i64 as u64);
            l.v71 = ((l.v448 as i64) as u64);
            return Some(193);
        }
        183 => {
            return Some(if (l.v69 == -2_i64) { 184 } else { 186 });
        }
        184 => {
            l.v435 = -2_i64;
            return Some(194);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v6 = ((l.v399.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v6 as i64) != 0_i64) { 187 } else { 191 });
        }
        187 => {
            l.v72 = (l.v399.wrapping_add(4_i64));
            l.v73 = malloc(&[(l.v399.wrapping_add(5_i64))]);
            return Some(if (l.v73 == 0_i64) { 188 } else { 190 });
        }
        188 => {
            return Some(83);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v70 = l.v73;
            let _ = memcpy(&[l.v73, l.v72, (l.v6 as i64)]);
            l.v71 = ((l.v6 as i64) as u64);
            return Some(192);
        }
        191 => {
            l.v70 = (0_i64.wrapping_add(1_i64));
            l.v6 = (0_i64 as u64);
            l.v71 = (0_i64 as u64);
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v435 = (l.v6 as i64);
            l.v436 = l.v70;
            l.v448 = ((l.v71 as i64) as u64);
            l.v437 = ((l.v71 as i64) as u64);
            return Some(194);
        }
        194 => {
            let _ = memcpy(&[l.v591, l.dest, 0_i64]);
            l.v74 = 0_i64;
            let _ = memcpy(&[0_i64, l.dest, 376_i64]);
            l.v507 = (l.v10 as i64);
            l.v508 = 0_i64;
            let _ = _mm_storel_ps(&[(l.v509 as i64), l.src]);
            l.v510 = ((l.v66 as i64) as i32);
            l.v75 = sub_1aac9d0(&[0_i64]);
            l.v76 = _InterlockedIncrement64(&[l.v443]);
            return Some(if ((((if (l.v76 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v94 as i64)) | (if (l.v76 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(772);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v77 = l.v75;
            let _ = sub_279400(&[l.v531, l.v75]);
            l.v27 = (0_i64 as u64);
            return Some(if (l.v531 == 0_i64) { 198 } else { 202 });
        }
        198 => {
            l.v82 = (_mm_loadu_si128(&[(l.v533 as i64)]) as i128);
            l.v488 = (_mm_loadu_si128(&[l.v534]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v82 as i64));
            let _ = (0_i64, (l.v532 as i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v546 as i64), 0_i64, l.ptr]);
            l.v545 = -2_i64;
            let _ = sub_2b1af0(&[0_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v77]) == 0_i64) { 199 } else { 200 });
        }
        199 => {
            let _ = sub_59b4a0(&[l.v77]);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part5(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16b8a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aac0a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(838);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(if (l.v435 != -2_i64) { 203 } else { 502 });
        }
        203 => {
            l.v570 = ((l.v537 as i64) as i128);
            l.v569 = ((l.v536 as i64) as i128);
            l.v83 = (_mm_loadu_si128(&[l.v531]) as i128);
            l.v84 = (_mm_loadu_si128(&[((l.v532 as i64).wrapping_add(8_i64))]) as i128);
            l.v85 = (_mm_loadu_si128(&[((l.v533 as i64).wrapping_add(1_i64))]) as i128);
            l.v568 = ((l.v535 as i64) as i128);
            l.v567 = ((l.v85 as i64) as i128);
            l.v566 = ((l.v84 as i64) as i128);
            l.v565 = ((l.v83 as i64) as i128);
            let _ = ({ let _ = 0_i64; ({ let _ = (l.v561 as i64); 232_i64 }) });
            let _ = ((l.v500 as i64), l.v77);
            let _ = (((l.v500 as i64).wrapping_add(1_i64)), l.v435);
            l.v501 = __PAIR64__(&[(l.v404 as i64), (l.v405 as i64)]);
            l.v502 = ((l.v403 as i64) as i32);
            let _ = ((l.v503.wrapping_add(15_i64)), 0_i64);
            let _ = ((l.v503.wrapping_add(16_i64)), (l.v388 as i64));
            l.v86 = (l.v441 as i64);
            return Some(if (__readfsbyte(&[4294967104_i64]) != 1_i64) { 204 } else { 208 });
        }
        204 => {
            l.v86 = sub_16b8a0(&[(__readfsqword(&[0_i64]).wrapping_sub(208_i64))]);
            return Some(if (l.v86 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(206);
        }
        206 => {
            let _ = sub_225610(&[0_i64]);
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            let _ = ((l.v580.wrapping_add(0_i64)), l.v86);
            let _ = ((l.v580.wrapping_add(1_i64)), l.v86);
            let _ = ((l.v580.wrapping_add(2_i64)), 0_i64);
            return Some(match (l.v503.wrapping_add(15_i64)) {
                0_i64 => 210, /* unrecovered variant at 0x2e50d0 */
                1_i64 => 213, /* unrecovered variant at 0x2e50d0 */
                2_i64 => 215, /* unrecovered variant at 0x2e50d0 */
                3_i64 => 217, /* unrecovered variant at 0x2e50d0 */
                4_i64 => 499, /* unrecovered variant at 0x2e50d0 */
                _ => 501, /* unrecovered default arm at 0x2e50d0 */
            });
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            let _ = ((l.v503.wrapping_add(13_i64)), 257_i64);
            l.v87 = (_mm_loadu_si128(&[(l.v493 as i64)]) as i128);
            let _ = (0_i64, 0_i64);
            l.v488 = ((l.v87 as i64) as i128);
            l.v489 = ((l.v494 as i64) as i128);
            let _ = (l.v490, (l.v495 as i64));
            let _ = (l.v491, (l.v496 as i64));
            let _ = (l.v503, l.v501);
            let _ = ((l.v503.wrapping_add(12_i64)), (l.v503.wrapping_add(16_i64)));
            let _ = ((l.v503.wrapping_add(8_i64)), (l.v502 as i64));
            l.v497 = ((l.v500 as i64) as i128);
            let _ = sub_1aac0a0(&[l.ptr, ((l.v500 as i64).wrapping_add(16_i64))]);
            let _ = ((l.v506.wrapping_add(0_i64)), (l.v464.wrapping_add(16_i64)));
            l.v88 = (_mm_loadu_si128(&[l.ptr]) as i128);
            l.v505 = (_mm_loadu_si128(&[l.v464]) as i128);
            l.v504 = ((l.v88 as i64) as i128);
            return Some(218);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(215);
        }
        215 => {
            return Some(772);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(if (2_i64 != 0_i64) { 220 } else { 497 });
        }
        220 => {
            return Some(if ((((l.v506.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 221 } else { 491 });
        }
        221 => {
            return Some(if ((((l.v506.wrapping_add(0_i64)) as u8) as i64) != 3_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(896);
        }
        223 => {
            return Some(224);
        }
        224 => {
            let _ = ({ let _ = l.v571; ({ let _ = ((l.v505 as i64).wrapping_add(0_i64)); l.v580 }) });
            l.v89 = (l.v571.wrapping_add(0_i64));
            return Some(if ((l.v571.wrapping_add(0_i64)) != -1_i64) { 225 } else { 490 });
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v90 = (l.v571.wrapping_add(1_i64));
            l.v91 = (((l.v572 as i64).wrapping_add(0_i64)) as u64);
            l.v92 = ((l.v505 as i64) as i128);
            return Some(if (((l.v505 as i64).wrapping_add(1_i64)) != 0_i64) { 227 } else { 228 });
        }
        227 => {
            let _ = ((l.v505 as i64).wrapping_add(0_i64));
            return Some(228);
        }
        228 => {
            return Some(if ((((l.v92 as i64).wrapping_add(1_i64)).wrapping_add(8_i64)) != 0_i64) { 229 } else { 230 });
        }
        229 => {
            let _ = free(&[((l.v92 as i64).wrapping_add(0_i64))]);
            return Some(230);
        }
        230 => {
            l.v93 = 8_i64;
            return Some(if ((l.v91 as i64) != 0_i64) { 231 } else { 248 });
        }
        231 => {
            l.v7 = ((8_i64.wrapping_mul((l.v91 as i64))) as u64);
            let _ = ((l.v12 as i64), malloc(&[(8_i64.wrapping_mul((l.v91 as i64)))]));
            return Some(if ((l.v12 as i64) == 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(895);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v93 = (l.v12 as i64);
            l.v94 = (0_i64 != 0_i64);
            l.i = 0_i64;
            return Some(235);
        }
        235 => {
            return Some(if (l.i != (l.v91 as i64)) { 236 } else { 241 });
        }
        236 => {
            l.v96 = (l.v90.wrapping_add(l.i));
            l.v97 = _InterlockedIncrement64(&[l.v96]);
            return Some(if ((((if (l.v97 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v94 as i64)) | (if (l.v97 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 238 } else { 240 });
        }
        237 => {
            l.v94 = (__OFSUB__(&[(l.v91 as i64), l.i]) != 0_i64);
            return Some(235);
        }
        238 => {
            return Some(772);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part6(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aabe40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b06af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b196b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b21a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = ((l.v93.wrapping_add((8_i64.wrapping_mul(0_i64)))), l.v96);
            return Some(235);
        }
        241 => {
            l.j = 0_i64;
            return Some(242);
        }
        242 => {
            return Some(if (l.j != (l.v91 as i64)) { 243 } else { 247 });
        }
        243 => {
            return Some(if (_InterlockedDecrement64(&[(l.v90.wrapping_add(l.j))]) == 0_i64) { 245 } else { 246 });
        }
        244 => {
            l.j = (l.j as i64).wrapping_add(1_i64) as i64;
            return Some(242);
        }
        245 => {
            let _ = sub_1aabe40(&[(l.v90.wrapping_add(l.j))]);
            return Some(246);
        }
        246 => {
            return Some(242);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(if (l.v89 != 0_i64) { 249 } else { 250 });
        }
        249 => {
            let _ = free(&[l.v90]);
            return Some(250);
        }
        250 => {
            let _ = ((((l.v506.wrapping_add(0_i64)) as u8) as i64), 1_i64);
            return Some(if ((l.v91 as i64) != -1_i64) { 251 } else { 475 });
        }
        251 => {
            l.v498 = (l.v91 as i64);
            let _ = ((l.v499 as i64), l.v93);
            let _ = (((l.v499 as i64).wrapping_add(1_i64)), (l.v91 as i64));
            return Some(if ((l.v91 as i64) < 384307168202282326_i64) { 252 } else { 473 });
        }
        252 => {
            l.v7 = ((24_i64.wrapping_mul((l.v91 as i64))) as u64);
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            l.v99 = (0_i64 as u64);
            return Some(if ((24_i64.wrapping_mul((l.v91 as i64))) != 0_i64) { 253 } else { 257 });
        }
        253 => {
            l.v100 = malloc(&[(24_i64.wrapping_mul((l.v91 as i64)))]);
            l.v99 = ((l.v91 as i64) as u64);
            let _ = ((l.src.wrapping_add(0_i64)), l.v100);
            return Some(if (l.v100 == 0_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(895);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(if ((l.v91 as i64) == 0_i64) { 258 } else { 264 });
        }
        258 => {
            let _ = (((l.v504 as i64).wrapping_add(0_i64)), (l.v99 as i64));
            let _ = (((l.v504 as i64).wrapping_add(1_i64)), (l.src.wrapping_add(0_i64)));
            let _ = (((l.v505 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (((l.v497 as i64).wrapping_add(1_i64)) != -1_i64) { 259 } else { 262 });
        }
        259 => {
            let _ = sub_30bae0(&[l.ptr, (((l.v497 as i64).wrapping_add(1_i64)).wrapping_add(8_i64))]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 260 } else { 261 });
        }
        260 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(309);
        }
        263 => {
            return Some(264);
        }
        264 => {
            let _ = ((l.n.wrapping_add(0_i64)), (l.v99 as i64));
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), (24_i64.wrapping_mul((l.v91 as i64))));
            l.v101 = (l.src.wrapping_add(0_i64));
            l.k = 0_i64;
            return Some(265);
        }
        265 => {
            return Some(if (l.k != (l.v91 as i64)) { 266 } else { 278 });
        }
        266 => {
            l.v103 = sub_1b21a30(&[(((l.v93.wrapping_add((8_i64.wrapping_mul(l.k)))).wrapping_add(16_i64)).wrapping_add(136_i64)), ((l.v93.wrapping_add((8_i64.wrapping_mul(l.k)))).wrapping_add(24_i64))]);
            let _ = sub_1b196b0(&[l.ptr, (l.v103.wrapping_add(16_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v103]) == 0_i64) { 268 } else { 269 });
        }
        267 => {
            l.k = (l.k as i64).wrapping_add(1_i64) as i64;
            return Some(265);
        }
        268 => {
            let _ = sub_1b06af0(&[l.v103]);
            return Some(269);
        }
        269 => {
            return Some(if ((l.v464.wrapping_add(8_i64)) != 0_i64) { 270 } else { 271 });
        }
        270 => {
            let _ = free(&[(l.v464.wrapping_add(16_i64))]);
            return Some(271);
        }
        271 => {
            return Some(if (((l.v465 as i64).wrapping_add(1_i64)) != 0_i64) { 272 } else { 273 });
        }
        272 => {
            let _ = free(&[l.v466]);
            return Some(273);
        }
        273 => {
            return Some(if (((l.v467 as i64).wrapping_add(1_i64)) != 0_i64) { 274 } else { 275 });
        }
        274 => {
            let _ = free(&[l.v468]);
            return Some(275);
        }
        275 => {
            return Some(if (((l.v469 as i64).wrapping_add(1_i64)) > 0_i64) { 276 } else { 277 });
        }
        276 => {
            let _ = free(&[l.v470]);
            return Some(277);
        }
        277 => {
            let _ = (((l.v101.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v464);
            let _ = (l.v101, _mm_loadu_si128(&[l.ptr]));
            l.v101 = (l.v101.wrapping_add(24_i64));
            return Some(265);
        }
        278 => {
            let _ = (((l.v504 as i64).wrapping_add(0_i64)), (l.n.wrapping_add(0_i64)));
            let _ = (((l.v504 as i64).wrapping_add(1_i64)), (l.src.wrapping_add(0_i64)));
            let _ = (((l.v505 as i64).wrapping_add(0_i64)), (l.v91 as i64));
            return Some(if (((l.v497 as i64).wrapping_add(1_i64)) == -1_i64) { 279 } else { 284 });
        }
        279 => {
            l.v10 = ((((l.v497 as i64).wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(if ((l.v10 as i64) >= (l.v91 as i64)) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part7(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_603420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_604e40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(309);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(314);
        }
        283 => {
            return Some(284);
        }
        284 => {
            let _ = sub_30bae0(&[l.v571, (((l.v497 as i64).wrapping_add(1_i64)).wrapping_add(8_i64))]);
            let _ = ((l.n.wrapping_add(0_i64)), (l.v571.wrapping_add(1_i64)));
            l.v105 = (((l.v572 as i64).wrapping_add(0_i64)) as u64);
            l.v106 = 0_i64;
            l.v10 = (0_i64 as u64);
            return Some(285);
        }
        285 => {
            return Some(if true { 286 } else { 467 });
        }
        286 => {
            let _ = sub_30bae0(&[l.ptr, ((l.src.wrapping_add(0_i64)).wrapping_add((l.v106.wrapping_add(8_i64))))]);
            return Some(if (l.v464 == (l.v105 as i64)) { 287 } else { 289 });
        }
        287 => {
            return Some(467);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v107 = (0_i64 != 0_i64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(471);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v108 = (1_i64 as i8);
            return Some(if ((l.v107 as i64) != 0_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(305);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v10 = (l.v10 as i64).wrapping_add(1_i64) as u64;
            l.v106 = (l.v106 as i64).wrapping_add(24_i64);
            return Some(if (((l.v392 as i64).wrapping_add(0_i64)) == l.v106) { 297 } else { 466 });
        }
        297 => {
            l.v109 = 0_i64;
            l.v10 = (0_i64 as u64);
            return Some(298);
        }
        298 => {
            let _ = sub_30bae0(&[l.ptr, ((l.src.wrapping_add(0_i64)).wrapping_add((l.v109.wrapping_add(8_i64))))]);
            l.v110 = (l.ptr.wrapping_add(1_i64));
            l.v111 = (sub_603420(&[(l.n.wrapping_add(0_i64)), (l.v105 as i64), (l.ptr.wrapping_add(1_i64))]) as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = free(&[l.v110]);
            return Some(300);
        }
        300 => {
            return Some(if ((l.v111 as i64) != 0_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(305);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v10 = (l.v10 as i64).wrapping_add(1_i64) as u64;
            l.v109 = (l.v109 as i64).wrapping_add(24_i64);
            return Some(if (((l.v392 as i64).wrapping_add(0_i64)) != l.v109) { 298 } else { 304 });
        }
        304 => {
            l.v108 = (0_i64 as i8);
            return Some(305);
        }
        305 => {
            return Some(if ((l.v571.wrapping_add(0_i64)) != 0_i64) { 306 } else { 307 });
        }
        306 => {
            let _ = free(&[(l.n.wrapping_add(0_i64))]);
            return Some(307);
        }
        307 => {
            return Some(if ((l.v108 as i64) == 0_i64) { 308 } else { 313 });
        }
        308 => {
            return Some(309);
        }
        309 => {
            let _ = sub_604e40(&[l.v571, ((l.v497 as i64).wrapping_add(1_i64))]);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v571);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v464, (l.v504 as i64));
            let _ = ((l.v464.wrapping_add(8_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v558 as i64), 0_i64, l.ptr]);
            return Some(if ((l.v571.wrapping_add(0_i64)) != 0_i64) { 310 } else { 311 });
        }
        310 => {
            let _ = free(&[(l.v571.wrapping_add(1_i64))]);
            return Some(311);
        }
        311 => {
            l.v140 = ((l.v558 as i64).wrapping_add(1_i64));
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), ((l.v558 as i64).wrapping_add(0_i64)));
            let _ = ((l.src.wrapping_add(0_i64)), ((l.v559 as i64).wrapping_add(0_i64)));
            l.v141 = (0_i64 as i8);
            return Some(430);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v498);
            l.v112 = ((l.v499 as i64) as i128);
            l.v113 = (((l.v499 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v10 as i64) < ((l.v499 as i64).wrapping_add(1_i64))) { 315 } else { 316 });
        }
        315 => {
            l.v113 = ((l.v10 as i64) as u64);
            return Some(316);
        }
        316 => {
            l.v114 = (8_i64.wrapping_mul((l.v113 as i64)));
            return Some(if ((l.v113 as i64) != 0_i64) { 317 } else { 324 });
        }
        317 => {
            l.m = 0_i64;
            return Some(318);
        }
        318 => {
            return Some(if (l.m != (l.v113 as i64)) { 319 } else { 323 });
        }
        319 => {
            return Some(if (_InterlockedDecrement64(&[((l.v112 as i64).wrapping_add((8_i64.wrapping_mul(l.m))))]) == 0_i64) { 321 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part8(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aabe40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b167f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b21a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.m = (l.m as i64).wrapping_add(1_i64) as i64;
            return Some(318);
        }
        321 => {
            let _ = sub_1aabe40(&[((l.v112 as i64).wrapping_add((8_i64.wrapping_mul(l.m))))]);
            return Some(322);
        }
        322 => {
            return Some(318);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(if (((l.v112 as i64).wrapping_add(1_i64)) > (l.v10 as i64)) { 325 } else { 420 });
        }
        325 => {
            let _ = (((l.v505 as i64).wrapping_add(1_i64)), ((l.v112 as i64).wrapping_add((8_i64.wrapping_mul((l.v113 as i64))))));
            return Some(if ((8_i64.wrapping_mul(((l.v112 as i64).wrapping_add(1_i64)))) != (l.v114.wrapping_add(8_i64))) { 326 } else { 331 });
        }
        326 => {
            l.v135 = (((l.v113 as i64).wrapping_add(1_i64)) as u64);
            return Some(327);
        }
        327 => {
            return Some(if (_InterlockedDecrement64(&[((l.v112 as i64).wrapping_add((8_i64.wrapping_mul((l.v135 as i64)))))]) == 0_i64) { 328 } else { 329 });
        }
        328 => {
            let _ = sub_1aabe40(&[((l.v112 as i64).wrapping_add((8_i64.wrapping_mul((l.v135 as i64)))))]);
            return Some(329);
        }
        329 => {
            l.v135 = (l.v135 as i64).wrapping_add(1_i64) as u64;
            return Some(if (((l.v112 as i64).wrapping_add(1_i64)) != (l.v135 as i64)) { 327 } else { 330 });
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 332 } else { 333 });
        }
        332 => {
            let _ = free(&[(l.v112 as i64)]);
            return Some(333);
        }
        333 => {
            l.v116 = (((l.v505 as i64).wrapping_add(1_i64)).wrapping_add(16_i64));
            l.v117 = (((l.v505 as i64).wrapping_add(1_i64)).wrapping_add(24_i64));
            l.v118 = sub_1b167f0(&[(l.v116.wrapping_add(96_i64)), ((0_i64.wrapping_add(0_i64)).wrapping_add(24_i64))]);
            l.v119 = sub_1b21a30(&[(l.v116.wrapping_add(136_i64)), l.v117]);
            l.v121 = l.v119;
            l.v122 = (0_i64 as i8);
            return Some(if ((l.v118.wrapping_add(40_i64)) == 0_i64) { 334 } else { 336 });
        }
        334 => {
            return Some(410);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v123 = ((l.v119.wrapping_add(426_i64)) as u64);
            l.v124 = ((0_i64.wrapping_mul(((l.v123 as i64) ^ (l.v118.wrapping_add(48_i64))))) as u128);
            let _ = (((l.v124 as i64).wrapping_add(1_i64)), (l.v124 as i64));
            l.v125 = (l.v118.wrapping_add(16_i64));
            l.v126 = (l.v118.wrapping_add(24_i64));
            l.v127 = (((l.v124 as i64).wrapping_add(1_i64)) & l.v126);
            l.v128 = (_mm_cvtsi32_si128(&[(((l.v124 as i64).wrapping_add(1_i64)).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v129 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v128 as i64), (l.v128 as i64)]), 0_i64]), 68_i64]) as i128);
            l.ii = 0_i64;
            return Some(337);
        }
        337 => {
            return Some(if true { 338 } else { 347 });
        }
        338 => {
            l.v131 = (_mm_loadu_si128(&[(l.v125.wrapping_add(l.v127))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v131 as i64), (l.v129 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 340 } else { 342 });
        }
        339 => {
            l.ii = (l.ii as i64).wrapping_add(16_i64);
            return Some(337);
        }
        340 => {
            return Some(347);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v131 as i64), -1_i64])]) != 0_i64) { 344 } else { 346 });
        }
        344 => {
            l.v122 = (0_i64 as i8);
            return Some(410);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v134 = (l.ii.wrapping_add((l.v127.wrapping_add(16_i64))));
            l.v127 = (l.v126 & l.v134);
            return Some(337);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(if true { 349 } else { 356 });
        }
        349 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v133 = (-3_i64.wrapping_mul((l.v126 & (l.v127.wrapping_add(0_i64)))));
            return Some(if ((l.v123 as i64) == (l.v125.wrapping_add(((8_i64.wrapping_mul(l.v133)).wrapping_sub(24_i64))))) { 350 } else { 352 });
        }
        350 => {
            return Some(356);
        }
        351 => {
            return Some(352);
        }
        352 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(343);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(348);
        }
        356 => {
            let _ = ({ let _ = l.ptr; ({ let _ = (l.v121.wrapping_add(760_i64)); ({ let _ = (l.v125.wrapping_add(((8_i64.wrapping_mul(l.v133)).wrapping_sub(16_i64)))); (l.v125.wrapping_add(((8_i64.wrapping_mul(l.v133)).wrapping_sub(8_i64)))) }) }) });
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 357 } else { 361 });
        }
        357 => {
            l.v122 = (0_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[l.v121]) == 0_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(370);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part9(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1aabe40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b06af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b16930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_28ea80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2bed40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(414);
        }
        361 => {
            l.v136 = (l.v464.wrapping_add(8_i64));
            l.v137 = (l.v464.wrapping_add(16_i64));
            l.v138 = ((l.v465 as i64).wrapping_add(1_i64));
            let _ = ((l.src.wrapping_add(0_i64)), l.v466);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 362 } else { 363 });
        }
        362 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(363);
        }
        363 => {
            return Some(if (l.v136 != 0_i64) { 364 } else { 365 });
        }
        364 => {
            let _ = free(&[l.v137]);
            return Some(365);
        }
        365 => {
            l.v122 = (1_i64 as i8);
            return Some(if (l.v138 != 0_i64) { 366 } else { 409 });
        }
        366 => {
            let _ = free(&[(l.src.wrapping_add(0_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v121]) != 0_i64) { 367 } else { 369 });
        }
        367 => {
            return Some(415);
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            let _ = sub_1b06af0(&[l.v121]);
            return Some(if (_InterlockedDecrement64(&[l.v118]) != 0_i64) { 371 } else { 383 });
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(if ((l.v122 as i64) != 0_i64) { 373 } else { 375 });
        }
        373 => {
            return Some(388);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v139 = ((l.v505 as i64).wrapping_add(0_i64));
            return Some(if ((l.v10 as i64) < ((l.v505 as i64).wrapping_add(0_i64))) { 377 } else { 381 });
        }
        377 => {
            let _ = ((l.v571.wrapping_add(0_i64)), (((l.v504 as i64).wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul((l.v10 as i64))))));
            let _ = ((l.v571.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, l.v571]);
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), (l.ptr.wrapping_add(0_i64)));
            l.v140 = (l.ptr.wrapping_add(1_i64));
            let _ = ((l.src.wrapping_add(0_i64)), l.v464);
            l.v141 = (1_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[((l.v505 as i64).wrapping_add(1_i64))]) == 0_i64) { 378 } else { 379 });
        }
        378 => {
            let _ = sub_1aabe40(&[((l.v505 as i64).wrapping_add(1_i64))]);
            return Some(379);
        }
        379 => {
            return Some(430);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            let _ = sub_172658(&[(l.v10 as i64), l.v139, 0_i64]);
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            let _ = sub_1b16930(&[l.v118]);
            return Some(if ((l.v122 as i64) == 0_i64) { 385 } else { 387 });
        }
        385 => {
            return Some(376);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v142 = (l.v497 as i64);
            l.v143 = ((l.v505 as i64).wrapping_add(1_i64));
            let _ = ((l.v503.wrapping_add(13_i64)), 0_i64);
            l.v601 = (l.v491 as i128);
            l.v600 = (l.v490 as i128);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v145 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v146 = (_mm_load_si128(&[(l.v488 as i64)]) as i128);
            l.v599 = ((l.v489 as i64) as i128);
            l.v598 = ((l.v146 as i64) as i128);
            l.v597 = ((l.v145 as i64) as i128);
            l.v596 = ((l.si128 as i64) as i128);
            l.v147 = ((l.v503.wrapping_add(12_i64)) as i8);
            l.v148 = ((l.v503.wrapping_add(8_i64)) as i32);
            let _ = memcpy(&[l.v506, l.v593, 672_i64]);
            l.v520 = l.v142;
            l.v521 = l.v143;
            l.v522 = l.v503;
            l.v523 = ((l.v148 as i64) as i32);
            l.v529 = (0_i64 as i8);
            l.v530 = ((l.v147 as i64) as i8);
            return Some(389);
        }
        389 => {
            let _ = sub_2bed40(&[l.ptr, l.v506, l.v580]);
            l.v158 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -3_i64) { 390 } else { 392 });
        }
        390 => {
            l.v104 = (4_i64 as i8);
            return Some(477);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v157 = ((l.ptr.wrapping_add(1_i64)) as i8);
            let _ = ((l.v573.wrapping_add(0_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((l.v573.wrapping_add(3_i64)), ((((l.ptr.wrapping_add(1_i64)) as u64) >> 32) as i64));
            l.v140 = (l.v464.wrapping_add(8_i64));
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), l.v464);
            let _ = ((l.src.wrapping_add(0_i64)), (l.v464.wrapping_add(16_i64)));
            l.v159 = (_mm_loadu_si128(&[l.v466]) as i128);
            l.v558 = (_mm_loadu_si128(&[(l.v465 as i64)]) as i128);
            l.v559 = ((l.v159 as i64) as i128);
            l.v560 = ((l.v467 as i64).wrapping_add(1_i64));
            let _ = ({ let _ = l.v571; ({ let _ = l.v468; 976_i64 }) });
            let _ = sub_28ea80(&[l.v506]);
            l.v160 = ((l.v504 as i64).wrapping_add(1_i64));
            l.v161 = ((l.v505 as i64).wrapping_add(0_i64));
            return Some(if (((l.v505 as i64).wrapping_add(0_i64)) != 0_i64) { 393 } else { 398 });
        }
        393 => {
            l.v162 = (((l.v504 as i64).wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(394);
        }
        394 => {
            return Some(if ((l.v162.wrapping_sub(1_i64)) != 0_i64) { 395 } else { 396 });
        }
        395 => {
            return Some(396);
        }
        396 => {
            l.v162 = (l.v162 as i64).wrapping_add(3_i64);
            l.v161 = (l.v161 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v161 != 0_i64) { 394 } else { 397 });
        }
        397 => {
            return Some(398);
        }
        398 => {
            return Some(if (((l.v504 as i64).wrapping_add(0_i64)) != 0_i64) { 399 } else { 400 });
        }
        399 => {
            let _ = free(&[l.v160]);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part10(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aabe40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a00c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7b01b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if (l.v158 != -2_i64) { 401 } else { 403 });
        }
        401 => {
            let _ = (DWORD1(&[(l.v546 as i64)]), (l.v573.wrapping_add(3_i64)));
            let _ = (((l.v546 as i64).wrapping_add(1_i64)), (l.v573.wrapping_add(0_i64)));
            l.v550 = l.v560;
            l.v549 = (_mm_load_si128(&[(l.v559 as i64)]) as i128);
            l.v548 = ((l.v558 as i64) as i128);
            l.v74 = 0_i64;
            let _ = memcpy(&[l.v551, l.v571, 976_i64]);
            l.v545 = l.v158;
            l.v546 = ((((((l.v546 as i64) >> 8) << 8) | (((l.v157 as i64) as u8) as i64))) as i128);
            let _ = (((l.v546 as i64).wrapping_add(1_i64)), ((l.v392 as i64).wrapping_add(0_i64)));
            let _ = ((l.v547 as i64), l.v140);
            let _ = (((l.v547 as i64).wrapping_add(1_i64)), (l.src.wrapping_add(0_i64)));
            return Some(837);
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v74 = 0_i64;
            return Some(404);
        }
        404 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v573.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v573.wrapping_add(0_i64)));
            let _ = ((l.v490.wrapping_add(0_i64)), l.v560);
            l.v489 = (_mm_load_si128(&[(l.v559 as i64)]) as i128);
            l.v488 = ((l.v558 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v157 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v392 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v140);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.src.wrapping_add(0_i64)));
            return Some(405);
        }
        405 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v464, 0_i64);
            return Some(if (sub_7b01b0(&[0_i64, l.ptr]) != 0_i64) { 406 } else { 407 });
        }
        406 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v391 as i64), 0_i64, 0_i64]);
            return Some(407);
        }
        407 => {
            let _ = ((l.v547 as i64), l.v464);
            l.v546 = (l.ptr as i128);
            let _ = sub_2a00c0(&[0_i64]);
            l.v545 = -2_i64;
            return Some(837);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(if (_InterlockedDecrement64(&[l.v121]) == 0_i64) { 411 } else { 413 });
        }
        411 => {
            return Some(370);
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
            return Some(if (_InterlockedDecrement64(&[l.v118]) != 0_i64) { 416 } else { 418 });
        }
        416 => {
            return Some(372);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(384);
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v149 = malloc(&[16_i64]);
            return Some(if (l.v149 != 0_i64) { 421 } else { 462 });
        }
        421 => {
            l.v140 = l.v149;
            let _ = (l.v149, _mm_loadu_si128(&[0_i64]));
            return Some(if ((8_i64.wrapping_mul(((l.v112 as i64).wrapping_add(1_i64)))) != l.v114) { 422 } else { 427 });
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(if (_InterlockedDecrement64(&[((l.v112 as i64).wrapping_add((8_i64.wrapping_mul((l.v113 as i64)))))]) == 0_i64) { 424 } else { 425 });
        }
        424 => {
            let _ = sub_1aabe40(&[((l.v112 as i64).wrapping_add((8_i64.wrapping_mul((l.v113 as i64)))))]);
            return Some(425);
        }
        425 => {
            l.v113 = (l.v113 as i64).wrapping_add(1_i64) as u64;
            return Some(if (((l.v112 as i64).wrapping_add(1_i64)) != (l.v113 as i64)) { 423 } else { 426 });
        }
        426 => {
            return Some(427);
        }
        427 => {
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), 16_i64);
            l.v141 = (1_i64 as i8);
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 428 } else { 429 });
        }
        428 => {
            let _ = free(&[(l.v112 as i64)]);
            return Some(429);
        }
        429 => {
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            return Some(430);
        }
        430 => {
            l.v150 = ((l.v504 as i64).wrapping_add(1_i64));
            l.v151 = ((l.v505 as i64).wrapping_add(0_i64));
            return Some(if (((l.v505 as i64).wrapping_add(0_i64)) != 0_i64) { 431 } else { 436 });
        }
        431 => {
            l.v152 = (((l.v504 as i64).wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(432);
        }
        432 => {
            return Some(if ((l.v152.wrapping_sub(1_i64)) != 0_i64) { 433 } else { 434 });
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v152 = (l.v152 as i64).wrapping_add(3_i64);
            l.v151 = (l.v151 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v151 != 0_i64) { 432 } else { 435 });
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(if (((l.v504 as i64).wrapping_add(0_i64)) != 0_i64) { 437 } else { 438 });
        }
        437 => {
            let _ = free(&[l.v150]);
            return Some(438);
        }
        438 => {
            return Some(if ((l.v141 as i64) == 0_i64) { 439 } else { 448 });
        }
        439 => {
            l.v153 = ((l.v499 as i64) as i128);
            return Some(if (((l.v499 as i64).wrapping_add(1_i64)) != 0_i64) { 440 } else { 445 });
        }
        _ => None,
    }
}

// split-helper 12/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part11(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1846410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aabe40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aadcb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59b4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v154 = 0_i64;
            return Some(441);
        }
        441 => {
            return Some(if (_InterlockedDecrement64(&[((l.v153 as i64).wrapping_add((8_i64.wrapping_mul(l.v154))))]) == 0_i64) { 442 } else { 443 });
        }
        442 => {
            let _ = sub_1aabe40(&[((l.v153 as i64).wrapping_add((8_i64.wrapping_mul(l.v154))))]);
            return Some(443);
        }
        443 => {
            l.v154 = (l.v154 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v153 as i64).wrapping_add(1_i64)) != l.v154) { 441 } else { 444 });
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(if (l.v498 != 0_i64) { 446 } else { 447 });
        }
        446 => {
            let _ = free(&[(l.v153 as i64)]);
            return Some(447);
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(if (_InterlockedDecrement64(&[(0_i64.wrapping_add(0_i64))]) == 0_i64) { 449 } else { 450 });
        }
        449 => {
            let _ = sub_1aadcb0(&[(0_i64.wrapping_add(0_i64))]);
            return Some(450);
        }
        450 => {
            l.v74 = 0_i64;
            return Some(if (((l.v489 as i64).wrapping_add(1_i64)) > 0_i64) { 451 } else { 452 });
        }
        451 => {
            let _ = free(&[(l.v490.wrapping_add(0_i64))]);
            return Some(452);
        }
        452 => {
            l.v155 = (l.v491.wrapping_add(0_i64));
            return Some(if ((l.v491.wrapping_add(0_i64)) != 0_i64) { 453 } else { 458 });
        }
        453 => {
            l.v156 = (l.v491.wrapping_add(1_i64));
            return Some(if ((l.v491.wrapping_add(1_i64)) != 0_i64) { 454 } else { 455 });
        }
        454 => {
            let _ = (l.v491.wrapping_add(0_i64));
            return Some(455);
        }
        455 => {
            l.v60 = ((if ((l.v156.wrapping_add(1_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v74 = 0_i64;
            return Some(if (!((l.v60 as i64) != 0_i64)) { 456 } else { 457 });
        }
        456 => {
            let _ = free(&[l.v155]);
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            let _ = ((l.v503.wrapping_add(13_i64)), 0_i64);
            return Some(if (_InterlockedDecrement64(&[(l.v497 as i64)]) == 0_i64) { 459 } else { 460 });
        }
        459 => {
            let _ = sub_59b4a0(&[(l.v497 as i64)]);
            return Some(460);
        }
        460 => {
            l.v157 = (44_i64 as i8);
            return Some(404);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(463);
        }
        463 => {
            let _ = sub_16c973(&[1_i64, 16_i64]);
            return Some(464);
        }
        464 => {
            let _ = sub_16c973(&[1_i64, 8_i64]);
            return Some(382);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(285);
        }
        467 => {
            l.v107 = ((if (bcmp(&[(l.ptr.wrapping_add(1_i64)), (l.n.wrapping_add(0_i64)), (l.v105 as i64)]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 468 } else { 470 });
        }
        468 => {
            return Some(293);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(471);
        }
        471 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(293);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(474);
        }
        474 => {
            let _ = sub_16c9a0(&[l.v13, l.v51, ((l.v12 as i64).wrapping_add(1_i64))]);
            return Some(475);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v104 = (3_i64 as i8);
            return Some(477);
        }
        477 => {
            let _ = ((l.v503.wrapping_add(15_i64)), (l.v104 as i64));
            let _ = sub_1846410(&[]);
            return Some(match (l.v503.wrapping_add(15_i64)) {
                0_i64 => 479, /* unrecovered variant at 0x2e50d0 */
                1_i64 => 481, /* unrecovered variant at 0x2e50d0 */
                2_i64 => 483, /* unrecovered variant at 0x2e50d0 */
                3_i64 => 485, /* unrecovered variant at 0x2e50d0 */
                4_i64 => 487, /* unrecovered variant at 0x2e50d0 */
                _ => 489, /* unrecovered default arm at 0x2e50d0 */
            });
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(211);
        }
        _ => None,
    }
}

// split-helper 13/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part12(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE12 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16b8a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b167f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            return Some(214);
        }
        482 => {
            return Some(483);
        }
        483 => {
            return Some(772);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(219);
        }
        486 => {
            return Some(487);
        }
        487 => {
            return Some(389);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            return Some(495);
        }
        491 => {
            l.v505 = ((l.v504 as i64) as i128);
            let _ = ({ let _ = l.v571; ({ let _ = ((l.v504 as i64).wrapping_add(0_i64)); l.v580 }) });
            l.v89 = (l.v571.wrapping_add(0_i64));
            return Some(if ((l.v571.wrapping_add(0_i64)) != -1_i64) { 492 } else { 494 });
        }
        492 => {
            return Some(226);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(497);
        }
        496 => {
            return Some(219);
        }
        497 => {
            let _ = ((((l.v506.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            return Some(476);
        }
        498 => {
            return Some(499);
        }
        499 => {
            return Some(389);
        }
        500 => {
            return Some(501);
        }
        501 => {
            return Some(502);
        }
        502 => {
            l.v579 = ((l.v537 as i64) as i128);
            l.v578 = ((l.v536 as i64) as i128);
            l.v78 = (_mm_loadu_si128(&[l.v531]) as i128);
            l.v79 = (_mm_loadu_si128(&[((l.v532 as i64).wrapping_add(8_i64))]) as i128);
            l.v80 = (_mm_loadu_si128(&[((l.v533 as i64).wrapping_add(1_i64))]) as i128);
            l.v577 = ((l.v535 as i64) as i128);
            l.v576 = ((l.v80 as i64) as i128);
            l.v575 = ((l.v79 as i64) as i128);
            l.v574 = ((l.v78 as i64) as i128);
            let _ = ({ let _ = 0_i64; ({ let _ = l.v573; 200_i64 }) });
            let _ = (((l.v497 as i64).wrapping_add(1_i64)), l.v77);
            l.v498 = __PAIR64__(&[(l.v404 as i64), (l.v405 as i64)]);
            l.v499 = ((((((l.v499 as i64) >> 32) << 32) | (((l.v403 as i64) as u32) as i64))) as i128);
            let _ = ((((((l.v500 as i64) as u64) >> 24) as u8) as i64), 0_i64);
            let _ = ((((((l.v500 as i64) as u64) >> 32) as u8) as i64), (l.v388 as i64));
            l.v81 = (l.v441 as i64);
            return Some(if (__readfsbyte(&[4294967104_i64]) != 1_i64) { 503 } else { 507 });
        }
        503 => {
            l.v81 = sub_16b8a0(&[(__readfsqword(&[0_i64]).wrapping_sub(208_i64))]);
            return Some(if (l.v81 == 0_i64) { 504 } else { 506 });
        }
        504 => {
            return Some(206);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            let _ = ((l.v538.wrapping_add(0_i64)), l.v81);
            let _ = ((l.v538.wrapping_add(1_i64)), l.v81);
            let _ = ((l.v538.wrapping_add(2_i64)), 0_i64);
            return Some(match (((((l.v500 as i64) as u64) >> 24) as u8) as i64) {
                0_i64 => 509, /* unrecovered variant at 0x2e50d0 */
                1_i64 => 515, /* unrecovered variant at 0x2e50d0 */
                2_i64 => 517, /* unrecovered variant at 0x2e50d0 */
                3_i64 => 519, /* unrecovered variant at 0x2e50d0 */
                4_i64 => 527, /* unrecovered variant at 0x2e50d0 */
                _ => 529, /* unrecovered default arm at 0x2e50d0 */
            });
        }
        508 => {
            return Some(509);
        }
        509 => {
            return Some(510);
        }
        510 => {
            let _ = ((l.v497 as i64), ((l.v497 as i64).wrapping_add(1_i64)));
            let _ = (((l.v500 as i64).wrapping_add(1_i64)), 257_i64);
            l.v163 = (_mm_loadu_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v164 = (_mm_loadu_si128(&[(l.v493 as i64)]) as i128);
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v163 as i64));
            l.v488 = ((l.v164 as i64) as i128);
            l.v489 = ((l.v494 as i64) as i128);
            let _ = (l.v490, (l.v495 as i64));
            let _ = (l.v491, _mm_loadu_si128(&[(l.v496 as i64)]));
            let _ = (((l.v499 as i64).wrapping_add(4_i64)), l.v498);
            l.v500 = ((((((l.v500 as i64) >> 8) << 8) | (((((((l.v500 as i64) as u64) >> 32) as u8) as i64) as u8) as i64))) as i128);
            l.v499 = ((((l.v499 as u32) as i64) | ((l.v499 as i64).wrapping_shl(32))) as i128);
            let _ = (DWORD2(&[(l.v500 as i64)]), 2_i64);
            let _ = (BYTE12(&[(l.v500 as i64)]), 0_i64);
            l.v501 = 0_i64;
            l.v502 = ((((((l.v502 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            l.v165 = (((l.v497 as i64).wrapping_add(1_i64)).wrapping_add(16_i64));
            l.v167 = sub_1b167f0(&[(l.v165.wrapping_add(96_i64)), ((0_i64.wrapping_add(0_i64)).wrapping_add(24_i64))]);
            l.v414 = (0_i64 as u64);
            l.v415 = 0_i64;
            l.v416 = (0_i64 as u64);
            l.v168 = (l.v165.wrapping_add(48_i64));
            l.v451 = (l.v165.wrapping_add(56_i64));
            l.v450 = (3_i64.wrapping_mul(l.v451));
            l.v453 = (l.v168.wrapping_add((24_i64.wrapping_mul(l.v451))));
            l.v409 = l.v165;
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), (l.v165.wrapping_add(88_i64)));
            l.v395 = (0_i64 as i32);
            l.v452 = l.v168;
            l.v397 = (0_i64 as i32);
            l.v400 = l.v167;
            return Some(if (l.v168 == l.v453) { 511 } else { 513 });
        }
        511 => {
            return Some(754);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(529);
        }
        514 => {
            return Some(515);
        }
        515 => {
            return Some(516);
        }
        516 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(517);
        }
        517 => {
            return Some(772);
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

// split-helper 14/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part13(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(if (((l.v505 as i64).wrapping_add(0_i64)) == 0_i64) { 521 } else { 523 });
        }
        521 => {
            return Some(793);
        }
        522 => {
            return Some(523);
        }
        523 => {
            return Some(if (((l.v505 as i64).wrapping_add(0_i64)) != 3_i64) { 524 } else { 525 });
        }
        524 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(525);
        }
        525 => {
            l.v274 = ((l.v504 as i64) as i128);
            return Some(794);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(830);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(530);
        }
        530 => {
            return Some(if (2_i64 != 0_i64) { 531 } else { 753 });
        }
        531 => {
            return Some(532);
        }
        532 => {
            return Some(if (2_i64 != 0_i64) { 533 } else { 677 });
        }
        533 => {
            l.v169 = (l.v168 as u64);
            return Some(if ((l.v167.wrapping_add(5_i64)) != 0_i64) { 534 } else { 555 });
        }
        534 => {
            l.v170 = ((0_i64.wrapping_mul(((l.v167.wrapping_add(6_i64)) ^ (l.v169 as i64)))) as u128);
            let _ = (((l.v170 as i64).wrapping_add(1_i64)), (l.v170 as i64));
            l.v171 = (l.v167.wrapping_add(2_i64));
            l.v172 = (l.v167.wrapping_add(3_i64));
            l.v173 = (((l.v170 as i64).wrapping_add(1_i64)) & l.v172);
            l.v174 = (_mm_cvtsi32_si128(&[(((l.v170 as i64).wrapping_add(1_i64)).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v175 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v174 as i64), (l.v174 as i64)]), 0_i64]), 68_i64]) as i128);
            l.jj = 0_i64;
            return Some(535);
        }
        535 => {
            return Some(if true { 536 } else { 545 });
        }
        536 => {
            l.v177 = (_mm_loadu_si128(&[(l.v171.wrapping_add(l.v173))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v177 as i64), (l.v175 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 538 } else { 540 });
        }
        537 => {
            l.jj = (l.jj as i64).wrapping_add(16_i64);
            return Some(535);
        }
        538 => {
            return Some(545);
        }
        539 => {
            return Some(540);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v177 as i64), -1_i64])]) != 0_i64) { 542 } else { 544 });
        }
        542 => {
            return Some(556);
        }
        543 => {
            return Some(544);
        }
        544 => {
            l.v180 = (l.jj.wrapping_add((l.v173.wrapping_add(16_i64))));
            l.v173 = (l.v172 & l.v180);
            return Some(535);
        }
        545 => {
            return Some(546);
        }
        546 => {
            return Some(if true { 547 } else { 554 });
        }
        547 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v179 = (-3_i64.wrapping_mul((l.v172 & (l.v173.wrapping_add(0_i64)))));
            return Some(if ((l.v169 as i64) == (l.v171.wrapping_add(((8_i64.wrapping_mul(l.v179)).wrapping_sub(24_i64))))) { 548 } else { 550 });
        }
        548 => {
            return Some(554);
        }
        549 => {
            return Some(550);
        }
        550 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 551 } else { 553 });
        }
        551 => {
            return Some(541);
        }
        552 => {
            return Some(553);
        }
        553 => {
            return Some(546);
        }
        554 => {
            l.v181 = (l.v171.wrapping_add(((8_i64.wrapping_mul(l.v179)).wrapping_sub(16_i64))));
            return Some(557);
        }
        555 => {
            return Some(556);
        }
        556 => {
            l.v181 = 0_i64;
            return Some(557);
        }
        557 => {
            l.v444 = (l.v168.wrapping_add(24_i64));
            let _ = ({ let _ = l.v460; ({ let _ = (l.v168.wrapping_add(1_i64)); l.v181 }) });
            return Some(if (l.v462 == 0_i64) { 558 } else { 560 });
        }
        558 => {
            l.v397 = (((l.v397 as i64) | (1_i64.wrapping_shl(((l.v169 as i64) as u32)))) as i32);
            return Some(670);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part14(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v183 = l.v461;
            l.v184 = (0_i64 as u64);
            l.v401 = l.v461;
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), l.v462);
            return Some(561);
        }
        561 => {
            return Some(if true { 562 } else { 598 });
        }
        562 => {
            let _ = ((l.n.wrapping_add(0_i64)), (l.v184 as i64));
            l.v185 = (776_i64.wrapping_mul((l.v184 as i64)));
            l.v186 = (l.v183.wrapping_add((776_i64.wrapping_mul((l.v184 as i64)))));
            return Some(if ((l.v400.wrapping_add(5_i64)) == 0_i64) { 563 } else { 565 });
        }
        563 => {
            return Some(598);
        }
        564 => {
            return Some(565);
        }
        565 => {
            l.v187 = ((l.v183.wrapping_add((l.v185.wrapping_add(410_i64)))) as u64);
            l.v188 = ((0_i64.wrapping_mul(((l.v187 as i64) ^ (l.v400.wrapping_add(6_i64))))) as u128);
            let _ = (((l.v188 as i64).wrapping_add(1_i64)), (l.v188 as i64));
            l.v189 = (l.v400.wrapping_add(2_i64));
            l.v190 = (l.v400.wrapping_add(3_i64));
            l.v191 = (((l.v188 as i64).wrapping_add(1_i64)) & l.v190);
            l.v192 = (_mm_cvtsi32_si128(&[(((l.v188 as i64).wrapping_add(1_i64)).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v193 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v192 as i64), (l.v192 as i64)]), 0_i64]), 68_i64]) as i128);
            l.kk = 0_i64;
            return Some(566);
        }
        566 => {
            return Some(if true { 567 } else { 576 });
        }
        567 => {
            l.v195 = (_mm_loadu_si128(&[(l.v189.wrapping_add(l.v191))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v195 as i64), (l.v193 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 569 } else { 571 });
        }
        568 => {
            l.kk = (l.kk as i64).wrapping_add(16_i64);
            return Some(566);
        }
        569 => {
            return Some(576);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(572);
        }
        572 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v195 as i64), -1_i64])]) != 0_i64) { 573 } else { 575 });
        }
        573 => {
            return Some(599);
        }
        574 => {
            return Some(575);
        }
        575 => {
            l.v198 = (l.kk.wrapping_add((l.v191.wrapping_add(16_i64))));
            l.v191 = (l.v190 & l.v198);
            return Some(566);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(if true { 578 } else { 585 });
        }
        578 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v197 = (-3_i64.wrapping_mul((l.v190 & (l.v191.wrapping_add(0_i64)))));
            return Some(if ((l.v187 as i64) == (l.v189.wrapping_add(((8_i64.wrapping_mul(l.v197)).wrapping_sub(24_i64))))) { 579 } else { 581 });
        }
        579 => {
            return Some(585);
        }
        580 => {
            return Some(581);
        }
        581 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 582 } else { 584 });
        }
        582 => {
            return Some(572);
        }
        583 => {
            return Some(584);
        }
        584 => {
            return Some(577);
        }
        585 => {
            let _ = ({ let _ = l.ptr; ({ let _ = (l.v186.wrapping_add(93_i64)); ({ let _ = (l.v189.wrapping_add(((8_i64.wrapping_mul(l.v197)).wrapping_sub(16_i64)))); (l.v189.wrapping_add(((8_i64.wrapping_mul(l.v197)).wrapping_sub(8_i64)))) }) }) });
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 586 } else { 588 });
        }
        586 => {
            return Some(598);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v199 = (l.v464.wrapping_add(8_i64));
            l.v200 = (l.v464.wrapping_add(16_i64));
            l.v201 = ((l.v465 as i64).wrapping_add(1_i64));
            l.v202 = l.v466;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 589 } else { 590 });
        }
        589 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(590);
        }
        590 => {
            return Some(if (l.v199 != 0_i64) { 591 } else { 592 });
        }
        591 => {
            let _ = free(&[l.v200]);
            return Some(592);
        }
        592 => {
            l.v60 = ((if (l.v201 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v183 = l.v401;
            l.v203 = ((l.n.wrapping_add(0_i64)) as u64);
            return Some(if (!((l.v60 as i64) != 0_i64)) { 593 } else { 594 });
        }
        593 => {
            let _ = free(&[l.v202]);
            return Some(594);
        }
        594 => {
            l.v184 = (((l.v203 as i64).wrapping_add(1_i64)) as u64);
            l.v204 = ((l.v392 as i64).wrapping_add(0_i64));
            return Some(if ((l.v184 as i64) == ((l.v392 as i64).wrapping_add(0_i64))) { 595 } else { 597 });
        }
        595 => {
            return Some(678);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(561);
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.v406 = ((((((l.v406 as i64) >> 32) << 32) | (((1_i64.wrapping_shl(((l.v169 as i64) as u32))) as u32) as i64))) as i128);
            l.v205 = (l.v186.wrapping_add(93_i64));
            l.v206 = (l.v186.wrapping_add(94_i64));
            return Some(if (l.v206 != 0_i64) { 600 } else { 601 });
        }
        _ => None,
    }
}

// split-helper 16/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part15(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            let _ = (l.v186.wrapping_add(93_i64));
            return Some(601);
        }
        601 => {
            return Some(if ((l.v206.wrapping_add(8_i64)) != 0_i64) { 602 } else { 603 });
        }
        602 => {
            let _ = free(&[l.v205]);
            return Some(603);
        }
        603 => {
            return Some(if (l.v186 != 0_i64) { 604 } else { 605 });
        }
        604 => {
            let _ = free(&[(l.v186.wrapping_add(1_i64))]);
            return Some(605);
        }
        605 => {
            return Some(if ((l.v186.wrapping_add(3_i64)) != 0_i64) { 606 } else { 607 });
        }
        606 => {
            let _ = free(&[(l.v186.wrapping_add(4_i64))]);
            return Some(607);
        }
        607 => {
            return Some(if ((l.v186.wrapping_add(6_i64)) != 0_i64) { 608 } else { 609 });
        }
        608 => {
            let _ = free(&[(l.v186.wrapping_add(7_i64))]);
            return Some(609);
        }
        609 => {
            return Some(if ((l.v186.wrapping_add(9_i64)) != 0_i64) { 610 } else { 611 });
        }
        610 => {
            let _ = free(&[(l.v186.wrapping_add(10_i64))]);
            return Some(611);
        }
        611 => {
            return Some(if ((l.v186.wrapping_add(12_i64)) > 0_i64) { 612 } else { 613 });
        }
        612 => {
            let _ = free(&[(l.v186.wrapping_add(13_i64))]);
            return Some(613);
        }
        613 => {
            return Some(if ((l.v186.wrapping_add(52_i64)) != 0_i64) { 614 } else { 615 });
        }
        614 => {
            let _ = free(&[(l.v186.wrapping_add(53_i64))]);
            return Some(615);
        }
        615 => {
            l.v395 = (((l.v395 as i64) | (1_i64.wrapping_shl(((l.v169 as i64) as u32)))) as i32);
            l.v207 = (((l.n.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            return Some(if (((l.n.wrapping_add(0_i64)).wrapping_add(1_i64)) < ((l.v392 as i64).wrapping_add(0_i64))) { 616 } else { 668 });
        }
        616 => {
            return Some(617);
        }
        617 => {
            l.v225 = (l.v401.wrapping_add((776_i64.wrapping_mul((l.v207 as i64)))));
            return Some(if ((l.v400.wrapping_add(5_i64)) == 0_i64) { 618 } else { 620 });
        }
        618 => {
            return Some(642);
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v226 = ((l.v401.wrapping_add(((776_i64.wrapping_mul((l.v207 as i64))).wrapping_add(410_i64)))) as u64);
            l.v227 = ((0_i64.wrapping_mul(((l.v226 as i64) ^ (l.v400.wrapping_add(6_i64))))) as u128);
            let _ = (((l.v227 as i64).wrapping_add(1_i64)), (l.v227 as i64));
            l.v228 = (l.v400.wrapping_add(2_i64));
            l.v229 = (l.v400.wrapping_add(3_i64));
            l.v230 = (((l.v227 as i64).wrapping_add(1_i64)) & l.v229);
            l.v231 = (_mm_cvtsi32_si128(&[(((l.v227 as i64).wrapping_add(1_i64)).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v232 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v231 as i64), (l.v231 as i64)]), 0_i64]), 68_i64]) as i128);
            l.mm = 0_i64;
            return Some(621);
        }
        621 => {
            return Some(if true { 622 } else { 631 });
        }
        622 => {
            l.v234 = (_mm_loadu_si128(&[(l.v228.wrapping_add(l.v230))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v234 as i64), (l.v232 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 624 } else { 626 });
        }
        623 => {
            l.mm = (l.mm as i64).wrapping_add(16_i64);
            return Some(621);
        }
        624 => {
            return Some(631);
        }
        625 => {
            return Some(626);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v234 as i64), -1_i64])]) != 0_i64) { 628 } else { 630 });
        }
        628 => {
            return Some(642);
        }
        629 => {
            return Some(630);
        }
        630 => {
            l.v237 = (l.mm.wrapping_add((l.v230.wrapping_add(16_i64))));
            l.v230 = (l.v229 & l.v237);
            return Some(621);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(if true { 633 } else { 640 });
        }
        633 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v236 = (-3_i64.wrapping_mul((l.v229 & (l.v230.wrapping_add(0_i64)))));
            return Some(if ((l.v226 as i64) == (l.v228.wrapping_add(((8_i64.wrapping_mul(l.v236)).wrapping_sub(24_i64))))) { 634 } else { 636 });
        }
        634 => {
            return Some(640);
        }
        635 => {
            return Some(636);
        }
        636 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 637 } else { 639 });
        }
        637 => {
            return Some(627);
        }
        638 => {
            return Some(639);
        }
        639 => {
            return Some(632);
        }
        _ => None,
    }
}

// split-helper 17/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part16(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ab8700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            let _ = ({ let _ = l.ptr; ({ let _ = (l.v225.wrapping_add(93_i64)); ({ let _ = (l.v228.wrapping_add(((8_i64.wrapping_mul(l.v236)).wrapping_sub(16_i64)))); (l.v228.wrapping_add(((8_i64.wrapping_mul(l.v236)).wrapping_sub(8_i64)))) }) }) });
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 641 } else { 659 });
        }
        641 => {
            return Some(642);
        }
        642 => {
            l.v242 = (l.v225.wrapping_add(93_i64));
            l.v243 = (l.v225.wrapping_add(94_i64));
            return Some(if (l.v243 != 0_i64) { 643 } else { 644 });
        }
        643 => {
            let _ = (l.v225.wrapping_add(93_i64));
            return Some(644);
        }
        644 => {
            return Some(if ((l.v243.wrapping_add(8_i64)) != 0_i64) { 645 } else { 646 });
        }
        645 => {
            let _ = free(&[l.v242]);
            return Some(646);
        }
        646 => {
            return Some(if (l.v225 != 0_i64) { 647 } else { 648 });
        }
        647 => {
            let _ = free(&[(l.v225.wrapping_add(1_i64))]);
            return Some(648);
        }
        648 => {
            return Some(if ((l.v225.wrapping_add(3_i64)) != 0_i64) { 649 } else { 650 });
        }
        649 => {
            let _ = free(&[(l.v225.wrapping_add(4_i64))]);
            return Some(650);
        }
        650 => {
            return Some(if ((l.v225.wrapping_add(6_i64)) != 0_i64) { 651 } else { 652 });
        }
        651 => {
            let _ = free(&[(l.v225.wrapping_add(7_i64))]);
            return Some(652);
        }
        652 => {
            return Some(if ((l.v225.wrapping_add(9_i64)) != 0_i64) { 653 } else { 654 });
        }
        653 => {
            let _ = free(&[(l.v225.wrapping_add(10_i64))]);
            return Some(654);
        }
        654 => {
            return Some(if ((l.v225.wrapping_add(12_i64)) > 0_i64) { 655 } else { 656 });
        }
        655 => {
            let _ = free(&[(l.v225.wrapping_add(13_i64))]);
            return Some(656);
        }
        656 => {
            l.v395 = (((l.v395 as i64) | (l.v406 as i64)) as i32);
            return Some(if ((l.v225.wrapping_add(52_i64)) != 0_i64) { 657 } else { 658 });
        }
        657 => {
            let _ = free(&[(l.v225.wrapping_add(53_i64))]);
            return Some(658);
        }
        658 => {
            return Some(666);
        }
        659 => {
            l.v238 = (l.v464.wrapping_add(8_i64));
            l.v239 = (l.v464.wrapping_add(16_i64));
            l.v240 = ((l.v465 as i64).wrapping_add(1_i64));
            l.v241 = l.v466;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 660 } else { 661 });
        }
        660 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(661);
        }
        661 => {
            return Some(if (l.v238 != 0_i64) { 662 } else { 663 });
        }
        662 => {
            let _ = free(&[l.v239]);
            return Some(663);
        }
        663 => {
            return Some(if (l.v240 != 0_i64) { 664 } else { 665 });
        }
        664 => {
            let _ = free(&[l.v241]);
            return Some(665);
        }
        665 => {
            l.v224 = ((l.n.wrapping_add(0_i64)) as u64);
            let _ = memcpy(&[(l.v401.wrapping_add((776_i64.wrapping_mul((l.n.wrapping_add(0_i64)))))), l.v225, 776_i64]);
            let _ = ((l.n.wrapping_add(0_i64)), ((l.v224 as i64).wrapping_add(1_i64)));
            return Some(666);
        }
        666 => {
            l.v207 = (l.v207 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v207 as i64) != ((l.v392 as i64).wrapping_add(0_i64))) { 617 } else { 667 });
        }
        667 => {
            return Some(668);
        }
        668 => {
            l.v204 = (l.n.wrapping_add(0_i64));
            l.v462 = (l.n.wrapping_add(0_i64));
            return Some(if ((l.n.wrapping_add(0_i64)) == 0_i64) { 669 } else { 675 });
        }
        669 => {
            l.v395 = (((l.v395 as i64) | (l.v406 as i64)) as i32);
            l.v167 = l.v400;
            return Some(670);
        }
        670 => {
            let _ = sub_1ab8700(&[l.v460]);
            l.v168 = l.v444;
            return Some(if (l.v444 != l.v453) { 671 } else { 673 });
        }
        671 => {
            return Some(532);
        }
        672 => {
            return Some(673);
        }
        673 => {
            return Some(754);
        }
        674 => {
            return Some(675);
        }
        675 => {
            return Some(677);
        }
        676 => {
            return Some(532);
        }
        677 => {
            l.v183 = l.v401;
            return Some(678);
        }
        678 => {
            l.v455 = l.v460;
            l.v208 = (776_i64.wrapping_mul(l.v204));
            l.v454 = (l.v183.wrapping_add((776_i64.wrapping_mul(l.v204))));
            l.nn = (l.v183.wrapping_add(776_i64));
            return Some(679);
        }
        679 => {
            return Some(if true { 680 } else { 717 });
        }
        _ => None,
    }
}

// split-helper 18/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part17(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let SLOBYTE = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abd970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v210 = ((l.nn.wrapping_sub(26_i64)) as u64);
            l.v211 = ((l.nn.wrapping_sub(25_i64)) as u64);
            l.v212 = ((l.nn.wrapping_sub(23_i64)) as u64);
            let _ = ((l.v406 as i64), (l.v208.wrapping_sub(776_i64)));
            return Some(if (((l.src.wrapping_add(0_i64)) & 32_i64) != 0_i64) { 682 } else { 689 });
        }
        681 => {
            l.nn = (l.nn as i64).wrapping_add(776_i64);
            return Some(679);
        }
        682 => {
            return Some(if ((l.v212 as i64) >= 4294967295_i64) { 683 } else { 684 });
        }
        683 => {
            l.v212 = (4294967295_i64 as u64);
            return Some(684);
        }
        684 => {
            let _ = (((l.v410 as i64).wrapping_add(0_i64)), (l.v212 as i64));
            return Some(if ((l.v210 as i64) >= 4294967295_i64) { 685 } else { 686 });
        }
        685 => {
            l.v210 = (4294967295_i64 as u64);
            return Some(686);
        }
        686 => {
            return Some(if ((l.v211 as i64) >= 4294967292_i64) { 687 } else { 688 });
        }
        687 => {
            l.v211 = (4294967292_i64 as u64);
            return Some(688);
        }
        688 => {
            return Some(690);
        }
        689 => {
            let _ = (((l.v410 as i64).wrapping_add(0_i64)), (l.v212 as i64));
            return Some(690);
        }
        690 => {
            let _ = (l.n, (l.nn.wrapping_sub(28_i64)));
            l.v213 = ((l.nn.wrapping_sub(54_i64)) as i32);
            l.v413 = (((((l.v413 as i64) >> 32) << 32) | (((l.nn.wrapping_sub(53_i64)) as u32) as i64)));
            let _ = (((l.v445 as i64).wrapping_add(0_i64)), (l.nn.wrapping_sub(24_i64)));
            l.v392 = ((l.nn.wrapping_sub(1_i64)) as i128);
            let _ = memcpy(&[l.v592, (l.nn.wrapping_sub(176_i64)), 0_i64]);
            return Some(if (SLOBYTE(&[(l.src.wrapping_add(0_i64))]) < 0_i64) { 691 } else { 692 });
        }
        691 => {
            l.v392 = (_mm_and_ps(&[(l.v392 as i64), 0_i64]) as i128);
            let _ = memset(&[(l.v592.wrapping_add(60_i64)), 0_i64, 84_i64]);
            let _ = (l.n, 0_i64);
            l.v213 = (0_i64 as i32);
            return Some(692);
        }
        692 => {
            let _ = (l.v485, (l.nn.wrapping_sub(2_i64)));
            let _ = memcpy(&[l.ptr, (l.nn.wrapping_sub(776_i64)), 552_i64]);
            let _ = _mm_storel_ps(&[l.v477, l.n]);
            l.v478 = ((l.v213 as i64) as i32);
            l.v479 = (l.v413 as i32);
            l.v480 = ((l.v210 as i64) as u64);
            l.v481 = ((l.v211 as i64) as u64);
            l.v482 = ((l.v445 as i64).wrapping_add(0_i64));
            l.v483 = ((l.v410 as i64).wrapping_add(0_i64));
            let _ = memcpy(&[l.v484, l.v592, 0_i64]);
            let _ = ((l.v486.wrapping_add(0_i64)), _mm_load_si128(&[(l.v392 as i64)]));
            return Some(if (sub_1abd970(&[(((l.src.wrapping_add(0_i64)) as u32) as i64), l.ptr]) != 0_i64) { 693 } else { 695 });
        }
        693 => {
            return Some(717);
        }
        694 => {
            return Some(695);
        }
        695 => {
            l.v222 = (l.v485.wrapping_add(0_i64));
            l.v223 = (l.v485.wrapping_add(1_i64));
            return Some(if ((l.v485.wrapping_add(1_i64)) != 0_i64) { 696 } else { 697 });
        }
        696 => {
            let _ = (l.v485.wrapping_add(0_i64));
            return Some(697);
        }
        697 => {
            return Some(if ((l.v223.wrapping_add(1_i64)) != 0_i64) { 698 } else { 699 });
        }
        698 => {
            let _ = free(&[l.v222]);
            return Some(699);
        }
        699 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 700 } else { 701 });
        }
        700 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(701);
        }
        701 => {
            return Some(if ((l.v464.wrapping_add(8_i64)) != 0_i64) { 702 } else { 703 });
        }
        702 => {
            let _ = free(&[(l.v464.wrapping_add(16_i64))]);
            return Some(703);
        }
        703 => {
            return Some(if (((l.v465 as i64).wrapping_add(1_i64)) != 0_i64) { 704 } else { 705 });
        }
        704 => {
            let _ = free(&[l.v466]);
            return Some(705);
        }
        705 => {
            return Some(if (((l.v467 as i64).wrapping_add(1_i64)) != 0_i64) { 706 } else { 707 });
        }
        706 => {
            let _ = free(&[l.v468]);
            return Some(707);
        }
        707 => {
            return Some(if (((l.v469 as i64).wrapping_add(1_i64)) > 0_i64) { 708 } else { 709 });
        }
        708 => {
            let _ = free(&[l.v470]);
            return Some(709);
        }
        709 => {
            return Some(if (l.v474 != 0_i64) { 710 } else { 711 });
        }
        710 => {
            let _ = free(&[l.v475]);
            return Some(711);
        }
        711 => {
            return Some(712);
        }
        712 => {
            l.v208 = (l.v406 as i64);
            return Some(if ((l.v406 as i64) == 0_i64) { 713 } else { 715 });
        }
        713 => {
            return Some(726);
        }
        714 => {
            return Some(715);
        }
        715 => {
            return Some(716);
        }
        716 => {
            return Some(679);
        }
        717 => {
            l.v216 = (l.ptr.wrapping_add(0_i64));
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = (l.n, l.v464);
            let _ = (((l.v410 as i64).wrapping_add(0_i64)), (l.v464.wrapping_add(16_i64)));
            l.v445 = ((l.v465 as i64) as i128);
            l.v413 = l.v466;
            l.v541 = ((l.v467 as i64) as i128);
            l.v459 = l.v468;
            l.v540 = ((l.v469 as i64) as i128);
            l.v458 = l.v470;
            let _ = memcpy(&[(l.v558 as i64), l.v471, 304_i64]);
            l.v217 = l.v474;
            l.v218 = l.v475;
            let _ = memcpy(&[l.v571, l.v476, 312_i64]);
            l.v215 = (_mm_loadu_si128(&[l.v485]) as i128);
            l.v214 = (_mm_loadu_si128(&[l.v486]) as i128);
            l.v544 = ((l.v214 as i64) as i128);
            return Some(if (l.v216 == -1_i64) { 718 } else { 720 });
        }
        718 => {
            return Some(712);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part18(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ab7aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abd580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2368e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v456 = l.v218;
            l.v457 = l.v217;
            l.v539 = ((l.v215 as i64) as i128);
            let _ = memcpy(&[l.v580, (l.v558 as i64), 0_i64]);
            let _ = memcpy(&[(l.v561 as i64), l.v571, 312_i64]);
            l.v543 = ((l.v544 as i64) as i128);
            l.v219 = ((l.v416 as i64) as u64);
            return Some(if ((l.v416 as i64) == (l.v414 as i64)) { 721 } else { 722 });
        }
        721 => {
            let _ = sub_2368e0(&[(l.v414 as i64), (l.v416 as i64), 1_i64, 8_i64, 776_i64]);
            return Some(722);
        }
        722 => {
            l.v220 = l.v415;
            l.v221 = (776_i64.wrapping_mul((l.v219 as i64)));
            let _ = ((l.v415.wrapping_add(l.v221)), l.v216);
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(8_i64)))), ((l.v392 as i64).wrapping_add(0_i64)));
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(16_i64)))), l.n);
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(32_i64)))), ((l.v410 as i64).wrapping_add(0_i64)));
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(40_i64)))), (l.v445 as i64));
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(56_i64)))), l.v413);
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(64_i64)))), (l.v541 as i64));
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(80_i64)))), l.v459);
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(88_i64)))), (l.v540 as i64));
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(104_i64)))), l.v458);
            let _ = ({ let _ = (l.v220.wrapping_add(((776_i64.wrapping_mul((l.v219 as i64))).wrapping_add(112_i64)))); ({ let _ = l.v580; 304_i64 }) });
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(416_i64)))), l.v457);
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(424_i64)))), l.v456);
            let _ = ({ let _ = (l.v220.wrapping_add(((776_i64.wrapping_mul((l.v219 as i64))).wrapping_add(432_i64)))); ({ let _ = (l.v561 as i64); 312_i64 }) });
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(744_i64)))), (l.v539 as i64));
            l.v214 = (_mm_load_si128(&[(l.v543 as i64)]) as i128);
            let _ = ((l.v220.wrapping_add((l.v221.wrapping_add(760_i64)))), (l.v214 as i64));
            l.v416 = (((l.v219 as i64).wrapping_add(1_i64)) as u64);
            l.v208 = (l.v406 as i64);
            return Some(if ((l.v406 as i64) != 0_i64) { 723 } else { 725 });
        }
        723 => {
            return Some(716);
        }
        724 => {
            return Some(725);
        }
        725 => {
            return Some(726);
        }
        726 => {
            return Some(if (l.v454 != l.nn) { 727 } else { 746 });
        }
        727 => {
            l.v244 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v454.wrapping_sub(l.nn)).wrapping_div(_d) } }) as u64);
            return Some(728);
        }
        728 => {
            l.v245 = (l.nn.wrapping_add(93_i64));
            l.v246 = (l.nn.wrapping_add(94_i64));
            return Some(if (l.v246 != 0_i64) { 729 } else { 730 });
        }
        729 => {
            let _ = ({ let _ = (l.nn.wrapping_add(93_i64)); ({ let _ = (l.v214 as i64); (l.v215 as i64) }) });
            return Some(730);
        }
        730 => {
            return Some(if ((l.v246.wrapping_add(8_i64)) != 0_i64) { 731 } else { 732 });
        }
        731 => {
            let _ = free(&[l.v245]);
            return Some(732);
        }
        732 => {
            return Some(if (l.nn != 0_i64) { 733 } else { 734 });
        }
        733 => {
            let _ = free(&[(l.nn.wrapping_add(1_i64))]);
            return Some(734);
        }
        734 => {
            return Some(if ((l.nn.wrapping_add(3_i64)) != 0_i64) { 735 } else { 736 });
        }
        735 => {
            let _ = free(&[(l.nn.wrapping_add(4_i64))]);
            return Some(736);
        }
        736 => {
            return Some(if ((l.nn.wrapping_add(6_i64)) != 0_i64) { 737 } else { 738 });
        }
        737 => {
            let _ = free(&[(l.nn.wrapping_add(7_i64))]);
            return Some(738);
        }
        738 => {
            return Some(if ((l.nn.wrapping_add(9_i64)) != 0_i64) { 739 } else { 740 });
        }
        739 => {
            let _ = free(&[(l.nn.wrapping_add(10_i64))]);
            return Some(740);
        }
        740 => {
            return Some(if ((l.nn.wrapping_add(12_i64)) > 0_i64) { 741 } else { 742 });
        }
        741 => {
            let _ = free(&[(l.nn.wrapping_add(13_i64))]);
            return Some(742);
        }
        742 => {
            return Some(if ((l.nn.wrapping_add(52_i64)) != 0_i64) { 743 } else { 744 });
        }
        743 => {
            let _ = free(&[(l.nn.wrapping_add(53_i64))]);
            return Some(744);
        }
        744 => {
            l.nn = (l.nn as i64).wrapping_add(776_i64);
            l.v244 = (l.v244 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v244 as i64) != 0_i64) { 728 } else { 745 });
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(if (l.v455 != 0_i64) { 747 } else { 748 });
        }
        747 => {
            let _ = free(&[l.v401]);
            return Some(748);
        }
        748 => {
            l.v168 = l.v444;
            l.v167 = l.v400;
            return Some(if (l.v444 != l.v453) { 749 } else { 751 });
        }
        749 => {
            return Some(530);
        }
        750 => {
            return Some(751);
        }
        751 => {
            return Some(753);
        }
        752 => {
            return Some(530);
        }
        753 => {
            return Some(754);
        }
        754 => {
            l.v247 = ((l.v416 as i64) as u64);
            l.v561 = ((((((l.v561 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = ((l.v571.wrapping_add(0_i64)), (l.v561 as i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v571);
            l.v248 = l.v452;
            return Some(if ((l.v416 as i64) >= 2_i64) { 755 } else { 759 });
        }
        755 => {
            return Some(if ((l.v416 as i64) >= 21_i64) { 756 } else { 757 });
        }
        756 => {
            let _ = sub_1ab7aa0(&[l.v415, (l.v416 as i64), l.ptr]);
            return Some(758);
        }
        757 => {
            let _ = sub_1abd580(&[l.v415, (l.v387 as i64)]);
            return Some(758);
        }
        758 => {
            return Some(759);
        }
        759 => {
            let _ = ((l.v571.wrapping_add(0_i64)), l.v415);
            let _ = (((l.v572 as i64).wrapping_add(0_i64)), (l.v414 as i64));
            let _ = ((l.v571.wrapping_add(1_i64)), l.v415);
            let _ = (((l.v572 as i64).wrapping_add(1_i64)), (l.v415.wrapping_add((776_i64.wrapping_mul((l.v247 as i64))))));
            return Some(if ((l.v247 as i64) != 0_i64) { 760 } else { 774 });
        }
        _ => None,
    }
}

// split-helper 20/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part19(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1846410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abd840 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b16930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b5d470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b5d570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            let _ = ((l.v571.wrapping_add(1_i64)), (l.v415.wrapping_add(776_i64)));
            l.v249 = l.v415;
            return Some(if (l.v415 != -1_i64) { 761 } else { 773 });
        }
        761 => {
            l.v250 = ((l.v415.wrapping_add(2_i64)) as i32);
            l.v251 = (l.v415.wrapping_add(12_i64));
            let _ = (l.src, (l.v415.wrapping_add(20_i64)));
            let _ = memcpy(&[l.ptr, (l.v415.wrapping_add(36_i64)), 740_i64]);
            let _ = sub_1abd840(&[l.v571]);
            l.v252 = sub_1b5d470(&[(l.v409.wrapping_add(17_i64))]);
            l.v254 = l.v253;
            l.v255 = malloc(&[792_i64]);
            return Some(if (l.v255 == 0_i64) { 762 } else { 763 });
        }
        762 => {
            let _ = sub_16c986(&[8_i64, 792_i64]);
            return Some(763);
        }
        763 => {
            l.v256 = l.v255;
            let _ = (l.v255, 1_i64);
            let _ = ((l.v255.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v255.wrapping_add(2_i64)), l.v249);
            let _ = ((l.v255.wrapping_add(6_i64)), (l.v250 as i64));
            let _ = ((l.v255.wrapping_add(28_i64)), l.v251);
            let _ = ((l.v255.wrapping_add(36_i64)), _mm_load_si128(&[l.src]));
            let _ = memcpy(&[(l.v255.wrapping_add(52_i64)), l.ptr, 740_i64]);
            let _ = sub_1b5d570(&[l.v252, l.v254, l.v256]);
            l.v258 = l.v400;
            return Some(if (_InterlockedDecrement64(&[l.v400]) == 0_i64) { 764 } else { 765 });
        }
        764 => {
            let _ = sub_1b16930(&[l.v258]);
            return Some(765);
        }
        765 => {
            l.v259 = _InterlockedIncrement64(&[l.v409]);
            return Some(if (!((((if (l.v259 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v257 as i64)) | (if (l.v259 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 766 } else { 771 });
        }
        766 => {
            l.v260 = malloc(&[32_i64]);
            return Some(if (l.v260 != 0_i64) { 767 } else { 769 });
        }
        767 => {
            l.v261 = l.v260;
            let _ = (l.v260, 1_i64);
            let _ = ((l.v260.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v260.wrapping_add(2_i64)), l.v409);
            let _ = ((l.v260.wrapping_add(3_i64)), l.v252);
            l.v262 = (0_i64 as i32);
            l.v263 = ((l.v417 as i64) as i32);
            l.v264 = ((l.v418 as i64) as i32);
            l.v265 = ((l.v419 as i64) as i32);
            return Some(789);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(791);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            let _ = BUG(&[]);
            return Some(773);
        }
        773 => {
            return Some(774);
        }
        774 => {
            l.v266 = (l.v409.wrapping_add(20_i64));
            l.v265 = ((l.v409.wrapping_add(21_i64)) as i32);
            l.v267 = 0_i64;
            return Some(if (l.v451 != 0_i64) { 775 } else { 786 });
        }
        775 => {
            l.v268 = (0_i64 as u32);
            return Some(if (((8_i64.wrapping_mul(l.v450)).wrapping_sub(24_i64)) < 168_i64) { 776 } else { 778 });
        }
        776 => {
            return Some(782);
        }
        777 => {
            return Some(778);
        }
        778 => {
            l.v269 = (((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((8_i64.wrapping_mul(l.v450)).wrapping_sub(24_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & -8_i64) as u64);
            l.v268 = (0_i64 as u32);
            return Some(779);
        }
        779 => {
            l.v270 = (((l.v268 as i64) | ((1_i64.wrapping_shl((l.v248 as u32))) | ((1_i64.wrapping_shl(((l.v248.wrapping_add(24_i64)) as u32))) | ((1_i64.wrapping_shl(((l.v248.wrapping_add(48_i64)) as u32))) | ((1_i64.wrapping_shl(((l.v248.wrapping_add(72_i64)) as u32))) | ((1_i64.wrapping_shl(((l.v248.wrapping_add(96_i64)) as u32))) | ((1_i64.wrapping_shl(((l.v248.wrapping_add(120_i64)) as u32))) | (1_i64.wrapping_shl(((l.v248.wrapping_add(144_i64)) as u32)))))))))) as i32);
            l.v271 = ((l.v248.wrapping_add(168_i64)) as u8);
            l.v248 = (l.v248 as i64).wrapping_add(192_i64);
            l.v268 = (((l.v270 as i64) | (1_i64.wrapping_shl(((l.v271 as i64) as u32)))) as u32);
            l.v269 = ((l.v269 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v269 as i64) != 0_i64) { 779 } else { 780 });
        }
        780 => {
            return Some(if (((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((8_i64.wrapping_mul(l.v450)).wrapping_sub(24_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & 7_i64) != 0_i64) { 781 } else { 785 });
        }
        781 => {
            return Some(782);
        }
        782 => {
            l.v272 = 0_i64;
            return Some(783);
        }
        783 => {
            l.v268 = (((l.v268 as i64) | (1_i64.wrapping_shl(((l.v248.wrapping_add(l.v272)) as u32)))) as u32);
            l.v272 = (l.v272 as i64).wrapping_add(24_i64);
            return Some(if ((24_i64.wrapping_mul(((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((8_i64.wrapping_mul(l.v450)).wrapping_sub(24_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & 7_i64))) != l.v272) { 783 } else { 784 });
        }
        784 => {
            return Some(785);
        }
        785 => {
            l.v267 = (l.v268 as i64);
            return Some(786);
        }
        786 => {
            let _ = sub_1abd840(&[l.v571]);
            l.v261 = (l.v267 | (l.v266.wrapping_shl((32_i64 as u32))));
            return Some(if (_InterlockedDecrement64(&[l.v167]) == 0_i64) { 787 } else { 788 });
        }
        787 => {
            let _ = sub_1b16930(&[l.v167]);
            return Some(788);
        }
        788 => {
            l.v262 = (1_i64 as i32);
            l.v264 = ((l.v397 as i64) as i32);
            l.v421 = ((l.v397 as i64) as i32);
            l.v263 = ((l.v395 as i64) as i32);
            l.v420 = ((l.v395 as i64) as i32);
            return Some(789);
        }
        789 => {
            l.v273 = malloc(&[32_i64]);
            return Some(if (l.v273 == 0_i64) { 790 } else { 792 });
        }
        790 => {
            return Some(791);
        }
        791 => {
            let _ = sub_16c986(&[8_i64, 32_i64]);
            return Some(792);
        }
        792 => {
            let _ = (l.v273, (l.v262 as i64));
            let _ = ((l.v273.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v273.wrapping_add(1_i64)), l.v261);
            l.v419 = ((l.v265 as i64) as i32);
            let _ = ((l.v273.wrapping_add(4_i64)), (l.v265 as i64));
            let _ = ((l.v273.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v273.wrapping_add(6_i64)), (l.v421 as i64));
            let _ = ((l.v273.wrapping_add(7_i64)), (l.v420 as i64));
            let _ = ((l.v503.wrapping_add(4_i64)), l.v273);
            let _ = ((l.v503.wrapping_add(12_i64)), 0_i64);
            let _ = (((l.v505 as i64).wrapping_add(0_i64)), 0_i64);
            l.v417 = ((l.v263 as i64) as i32);
            l.v418 = ((l.v264 as i64) as i32);
            return Some(793);
        }
        793 => {
            l.v504 = ((l.v503.wrapping_add(4_i64)) as i128);
            l.v274 = ((l.v503.wrapping_add(4_i64)) as i128);
            return Some(794);
        }
        794 => {
            let _ = ({ let _ = l.ptr; ({ let _ = ((l.v274 as i64).wrapping_add(0_i64)); l.v538 }) });
            l.v275 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 795 } else { 809 });
        }
        795 => {
            let _ = (((l.v505 as i64).wrapping_add(0_i64)), 3_i64);
            l.v276 = (3_i64 as i8);
            return Some(796);
        }
        796 => {
            let _ = ((((((l.v500 as i64) as u64) >> 24) as u8) as i64), (l.v276 as i64));
            let _ = sub_1846410(&[]);
            return Some(match (((((l.v500 as i64) as u64) >> 24) as u8) as i64) {
                0_i64 => 798, /* unrecovered variant at 0x2e50d0 */
                1_i64 => 800, /* unrecovered variant at 0x2e50d0 */
                2_i64 => 802, /* unrecovered variant at 0x2e50d0 */
                3_i64 => 804, /* unrecovered variant at 0x2e50d0 */
                4_i64 => 806, /* unrecovered variant at 0x2e50d0 */
                _ => 808, /* unrecovered default arm at 0x2e50d0 */
            });
        }
        797 => {
            return Some(798);
        }
        798 => {
            return Some(510);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part20(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aadcb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_28ea80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2bed40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59b4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(516);
        }
        801 => {
            return Some(802);
        }
        802 => {
            return Some(772);
        }
        803 => {
            return Some(804);
        }
        804 => {
            return Some(520);
        }
        805 => {
            return Some(806);
        }
        806 => {
            return Some(830);
        }
        807 => {
            return Some(808);
        }
        808 => {
            return Some(809);
        }
        809 => {
            l.v277 = (((((l.ptr.wrapping_add(0_i64)) as u64) >> 32) as i64) as i32);
            l.v278 = (l.ptr.wrapping_add(1_i64));
            l.v542 = (l.v464 as i128);
            l.v279 = ((l.v504 as i64) as i128);
            return Some(if (((l.v504 as i64).wrapping_add(1_i64)) != 0_i64) { 810 } else { 811 });
        }
        810 => {
            let _ = ((l.v504 as i64).wrapping_add(0_i64));
            return Some(811);
        }
        811 => {
            return Some(if ((((l.v279 as i64).wrapping_add(1_i64)).wrapping_add(8_i64)) != 0_i64) { 812 } else { 813 });
        }
        812 => {
            let _ = free(&[((l.v279 as i64).wrapping_add(0_i64))]);
            return Some(813);
        }
        813 => {
            return Some(if (((l.v275 as i64) & 1_i64) != 0_i64) { 814 } else { 829 });
        }
        814 => {
            l.v561 = ((l.v542 as i64) as i128);
            let _ = (((l.v505 as i64).wrapping_add(0_i64)), 1_i64);
            return Some(if (_InterlockedDecrement64(&[(0_i64.wrapping_add(0_i64))]) == 0_i64) { 815 } else { 816 });
        }
        815 => {
            let _ = sub_1aadcb0(&[(0_i64.wrapping_add(0_i64))]);
            return Some(816);
        }
        816 => {
            return Some(if (((l.v489 as i64).wrapping_add(1_i64)) > 0_i64) { 817 } else { 818 });
        }
        817 => {
            let _ = free(&[(l.v490.wrapping_add(0_i64))]);
            return Some(818);
        }
        818 => {
            l.v286 = (l.v491.wrapping_add(0_i64));
            return Some(if ((l.v491.wrapping_add(0_i64)) != 0_i64) { 819 } else { 824 });
        }
        819 => {
            l.v287 = (l.v491.wrapping_add(1_i64));
            return Some(if ((l.v491.wrapping_add(1_i64)) != 0_i64) { 820 } else { 821 });
        }
        820 => {
            let _ = (l.v491.wrapping_add(0_i64));
            return Some(821);
        }
        821 => {
            return Some(if ((l.v287.wrapping_add(1_i64)) != 0_i64) { 822 } else { 823 });
        }
        822 => {
            let _ = free(&[l.v286]);
            return Some(823);
        }
        823 => {
            return Some(824);
        }
        824 => {
            let _ = ((((((l.v500 as i64) as u64) >> 8) as u8) as i64), 0_i64);
            return Some(if (_InterlockedDecrement64(&[(l.v497 as i64)]) == 0_i64) { 825 } else { 826 });
        }
        825 => {
            let _ = sub_59b4a0(&[(l.v497 as i64)]);
            return Some(826);
        }
        826 => {
            l.v288 = (42_i64 as i8);
            l.v74 = 0_i64;
            return Some(827);
        }
        827 => {
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.v558 as i64).wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v558 as i64).wrapping_add(0_i64)));
            let _ = ((l.v490.wrapping_add(0_i64)), l.v564);
            l.v292 = (_mm_load_si128(&[(l.v562 as i64)]) as i128);
            l.v489 = (_mm_load_si128(&[(l.v563 as i64)]) as i128);
            l.v488 = ((l.v292 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v561 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v288 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v277 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v278);
            return Some(405);
        }
        828 => {
            return Some(829);
        }
        829 => {
            l.v280 = (l.v497 as i64);
            let _ = (((l.v500 as i64).wrapping_add(1_i64)), 0_i64);
            l.v601 = (l.v491 as i128);
            l.v600 = (l.v490 as i128);
            l.v281 = (_mm_load_si128(&[0_i64]) as i128);
            l.v282 = (_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]) as i128);
            l.v283 = (_mm_load_si128(&[(l.v488 as i64)]) as i128);
            l.v599 = ((l.v489 as i64) as i128);
            l.v598 = ((l.v283 as i64) as i128);
            l.v597 = ((l.v282 as i64) as i128);
            l.v596 = ((l.v281 as i64) as i128);
            l.v284 = ((l.v500 as i64) as i8);
            l.v285 = (((((l.v499 as i64) as u64) >> 32) as i64) as i32);
            let _ = memcpy(&[((l.v500 as i64).wrapping_add(8_i64)), l.v593, 672_i64]);
            l.v514 = l.v280;
            l.v515 = l.v278;
            l.v516 = ((l.v499 as i64).wrapping_add(4_i64));
            l.v517 = ((l.v285 as i64) as i32);
            l.v518 = (0_i64 as i8);
            l.v519 = ((l.v284 as i64) as i8);
            return Some(830);
        }
        830 => {
            let _ = sub_2bed40(&[l.ptr, ((l.v500 as i64).wrapping_add(8_i64)), l.v538]);
            l.v289 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -3_i64) { 831 } else { 833 });
        }
        831 => {
            l.v276 = (4_i64 as i8);
            return Some(796);
        }
        832 => {
            return Some(833);
        }
        833 => {
            l.v288 = ((l.ptr.wrapping_add(1_i64)) as i8);
            let _ = (((l.v558 as i64).wrapping_add(0_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = (((l.v558 as i64).wrapping_add(2_i64)), (((((l.ptr.wrapping_add(1_i64)) as u64) >> 24) as u8) as i64));
            l.v277 = (((((l.ptr.wrapping_add(1_i64)) as u64) >> 32) as i64) as i32);
            l.v278 = l.v464;
            l.v290 = (_mm_loadu_si128(&[(l.v465 as i64)]) as i128);
            l.v291 = (_mm_loadu_si128(&[l.v466]) as i128);
            l.v561 = ((l.v464.wrapping_add(8_i64)) as i128);
            l.v562 = ((l.v290 as i64) as i128);
            l.v563 = ((l.v291 as i64) as i128);
            l.v564 = ((l.v467 as i64).wrapping_add(1_i64));
            let _ = memcpy(&[l.v571, l.v468, 976_i64]);
            let _ = sub_28ea80(&[((l.v500 as i64).wrapping_add(8_i64))]);
            return Some(if (l.v289 == -2_i64) { 834 } else { 836 });
        }
        834 => {
            l.v74 = 0_i64;
            return Some(827);
        }
        835 => {
            return Some(836);
        }
        836 => {
            let _ = ((((((l.v546 as i64) as u64) >> 24) as u8) as i64), ((l.v558 as i64).wrapping_add(2_i64)));
            let _ = (((l.v546 as i64).wrapping_add(1_i64)), ((l.v558 as i64).wrapping_add(0_i64)));
            l.v550 = l.v564;
            l.v293 = (_mm_load_si128(&[(l.v562 as i64)]) as i128);
            l.v549 = (_mm_load_si128(&[(l.v563 as i64)]) as i128);
            l.v548 = ((l.v293 as i64) as i128);
            l.v547 = ((l.v561 as i64) as i128);
            let _ = memcpy(&[l.v551, l.v571, 976_i64]);
            l.v545 = l.v289;
            l.v546 = ((((((l.v546 as i64) >> 8) << 8) | (((l.v288 as i64) as u8) as i64))) as i128);
            let _ = (DWORD1(&[(l.v546 as i64)]), (l.v277 as i64));
            let _ = (((l.v546 as i64).wrapping_add(1_i64)), l.v278);
            l.v74 = 0_i64;
            return Some(837);
        }
        837 => {
            l.v27 = (0_i64 as u64);
            return Some(838);
        }
        838 => {
            let _ = ({ let _ = l.v591; ({ let _ = l.v545; 376_i64 }) });
            let _ = (l.src, (l.v552 as i64));
            l.v392 = ((l.v553 as i64) as i128);
            let _ = (l.n, (l.v554 as i64));
            l.v406 = ((l.v555 as i64) as i128);
            l.v410 = ((l.v556 as i64) as i128);
            let _ = ({ let _ = 0_i64; ({ let _ = l.v557; 600_i64 }) });
            let _ = ({ let _ = l.ptr; ({ let _ = l.v591; 376_i64 }) });
            return Some(if (l.v581 == -2_i64) { 839 } else { 842 });
        }
        839 => {
            l.v7 = (l.v399 as u64);
            return Some(if (((l.v582 as i64).wrapping_add(0_i64)) != 0_i64) { 840 } else { 841 });
        }
        _ => None,
    }
}

// split-helper 22/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part21(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_29f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5937c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_593e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7385c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78d970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            let _ = free(&[((l.v582 as i64).wrapping_add(1_i64))]);
            return Some(841);
        }
        841 => {
            return Some(843);
        }
        842 => {
            let _ = sub_29f8f0(&[l.v581]);
            l.v7 = (l.v399 as u64);
            return Some(843);
        }
        843 => {
            l.v408 = (l.v408 as i64).wrapping_add(1_i64) as u64;
            let _ = ({ let _ = l.v581; ({ let _ = l.ptr; 376_i64 }) });
            l.v585 = (l.src as i128);
            l.v586 = ((l.v392 as i64) as i128);
            l.v587 = (l.n as i128);
            l.v588 = ((l.v406 as i64) as i128);
            l.v589 = (_mm_load_si128(&[(l.v410 as i64)]) as i128);
            let _ = ({ let _ = l.v590; ({ let _ = 0_i64; 600_i64 }) });
            return Some(if (l.v581 != -2_i64) { 844 } else { 883 });
        }
        844 => {
            return Some(if (0_i64 >= 3_i64) { 845 } else { 850 });
        }
        845 => {
            let _ = ((l.v571.wrapping_add(0_i64)), (l.v408 as i64));
            l.v545 = l.v390;
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v422);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v464, l.v571);
            let _ = ((l.v464.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v464.wrapping_add(16_i64)), l.v545);
            let _ = (((l.v465 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v489 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v489 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v490.wrapping_add(0_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = ((l.v491.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v491.wrapping_add(1_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = (((l.v488 as i64).wrapping_add(0_i64)), 33683462_i64);
            let _ = (((l.v488 as i64).wrapping_add(1_i64)), 27_i64);
            let _ = ((l.v490.wrapping_add(1_i64)), 4870492913665_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 846 } else { 847 });
        }
        846 => {
            let _ = (0_i64, 0_i64);
            return Some(847);
        }
        847 => {
            l.v311 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 848 } else { 849 });
        }
        848 => {
            l.v311 = 0_i64;
            return Some(849);
        }
        849 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v311, 0_i64]); 0_i64 });
            return Some(850);
        }
        850 => {
            return Some(if (l.v432 != -1_i64) { 851 } else { 866 });
        }
        851 => {
            let _ = ((l.v571.wrapping_add(0_i64)), l.v432);
            l.v312 = 0_i64;
            l.v545 = sub_18308d0(&[0_i64]);
            l.v546 = ((((((l.v546 as i64) >> 32) << 32) | (((l.v313 as i64) as u32) as i64))) as i128);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.ptr.wrapping_add(1_i64)) as u32) as i64), 0_i64);
            let _ = sub_18307c0(&[0_i64, l.v545, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 852 } else { 853 });
        }
        852 => {
            l.v312 = (0_i64.wrapping_add(1_i64));
            return Some(853);
        }
        853 => {
            return Some(if (0_i64 > 1_i64) { 854 } else { 861 });
        }
        854 => {
            let _ = sub_7385c0(&[l.v545, l.v425]);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v545);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v464, l.v571);
            let _ = ((l.v464.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v464.wrapping_add(16_i64)), l.v422);
            let _ = (((l.v465 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v489 as i64).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.v489 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v490.wrapping_add(0_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = ((l.v491.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v491.wrapping_add(1_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = (((l.v488 as i64).wrapping_add(0_i64)), 33683462_i64);
            let _ = (((l.v488 as i64).wrapping_add(1_i64)), 27_i64);
            let _ = ((l.v490.wrapping_add(1_i64)), 4883377815553_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 855 } else { 856 });
        }
        855 => {
            let _ = (0_i64, 0_i64);
            return Some(856);
        }
        856 => {
            l.v315 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 857 } else { 858 });
        }
        857 => {
            l.v315 = 0_i64;
            return Some(858);
        }
        858 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v315, 0_i64]); 0_i64 });
            return Some(if (l.v545 != 0_i64) { 859 } else { 860 });
        }
        859 => {
            let _ = free(&[(l.v546 as i64)]);
            return Some(860);
        }
        860 => {
            return Some(861);
        }
        861 => {
            let _ = sub_593e70(&[0_i64, l.v425, l.v433, (l.v434 as i64), l.v423, l.v424, l.v312]);
            l.v316 = (0_i64.wrapping_add(1_i64));
            let _ = sub_5937c0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 862 } else { 864 });
        }
        862 => {
            l.v317 = l.v316;
            return Some(873);
        }
        863 => {
            return Some(864);
        }
        864 => {
            return Some(875);
        }
        865 => {
            return Some(866);
        }
        866 => {
            let _ = sub_18468f0(&[0_i64, 0_i64, 17_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 867 } else { 871 });
        }
        867 => {
            let _ = sub_78d970(&[]);
            return Some(if (l.v435 > 0_i64) { 868 } else { 870 });
        }
        868 => {
            return Some(877);
        }
        869 => {
            return Some(870);
        }
        870 => {
            return Some(879);
        }
        871 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 872 } else { 874 });
        }
        872 => {
            l.v317 = (0_i64.wrapping_add(1_i64));
            return Some(873);
        }
        873 => {
            let _ = free(&[l.v317]);
            return Some(874);
        }
        874 => {
            return Some(875);
        }
        875 => {
            return Some(if (l.v435 > 0_i64) { 876 } else { 878 });
        }
        876 => {
            return Some(877);
        }
        877 => {
            let _ = free(&[l.v436]);
            return Some(878);
        }
        878 => {
            return Some(879);
        }
        879 => {
            return Some(if (l.v422 != 0_i64) { 880 } else { 881 });
        }
        _ => None,
    }
}

// split-helper 23/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part22(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            let _ = free(&[l.v423]);
            return Some(881);
        }
        881 => {
            return Some(953);
        }
        882 => {
            return Some(883);
        }
        883 => {
            let _ = ((l.v571.wrapping_add(0_i64)), (l.v582 as i64));
            l.v294 = (l.v390 as u64);
            return Some(if ((((l.v7 as i64).wrapping_add(48_i64)) != 1_i64) || (l.v432 != -1_i64)) { 884 } else { 886 });
        }
        884 => {
            return Some(931);
        }
        885 => {
            return Some(886);
        }
        886 => {
            return Some(if ((l.v7 as i64) == -1_i64) { 887 } else { 888 });
        }
        887 => {
            l.v298 = -1_i64;
            l.v5 = ((l.v440 as i64) as u64);
            l.v297 = l.v439;
            return Some(898);
        }
        888 => {
            l.v5 = (((l.v7 as i64).wrapping_add(16_i64)) as u64);
            return Some(if ((l.v5 as i64) != 0_i64) { 889 } else { 897 });
        }
        889 => {
            l.v295 = ((l.v7 as i64).wrapping_add(8_i64));
            l.v296 = malloc(&[((l.v7 as i64).wrapping_add(16_i64))]);
            return Some(if (l.v296 != 0_i64) { 890 } else { 892 });
        }
        890 => {
            l.v297 = l.v296;
            let _ = ({ let _ = l.v296; ({ let _ = l.v295; (l.v5 as i64) }) });
            l.v298 = (l.v5 as i64);
            l.v294 = (l.v390 as u64);
            return Some(899);
        }
        891 => {
            return Some(892);
        }
        892 => {
            return Some(893);
        }
        893 => {
            let _ = sub_16c973(&[1_i64, (l.v5 as i64)]);
            return Some(894);
        }
        894 => {
            let _ = sub_16c973(&[1_i64, (l.v27 as i64)]);
            return Some(895);
        }
        895 => {
            let _ = sub_16c973(&[8_i64, (l.v7 as i64)]);
            return Some(896);
        }
        896 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(897);
        }
        897 => {
            l.v297 = 1_i64;
            l.v5 = (0_i64 as u64);
            l.v298 = 0_i64;
            return Some(898);
        }
        898 => {
            return Some(899);
        }
        899 => {
            l.v10 = (((l.v7 as i64).wrapping_add(24_i64)) as u64);
            l.v440 = ((l.v5 as i64) as u64);
            l.v439 = l.v297;
            return Some(if ((l.v10 as i64) == -2_i64) { 900 } else { 909 });
        }
        900 => {
            l.v299 = (((l.v7 as i64).wrapping_add(48_i64)) as i8);
            l.v5 = ((l.size as i64) as u64);
            return Some(if ((l.size as i64) == 0_i64) { 901 } else { 903 });
        }
        901 => {
            return Some(929);
        }
        902 => {
            return Some(903);
        }
        903 => {
            return Some(904);
        }
        904 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), (l.v299 as i64));
            l.v27 = (l.v74 as u64);
            l.v300 = l.v298;
            l.v7 = (((l.v582 as i64).wrapping_add(1_i64)) as u64);
            l.v301 = malloc(&[(l.v5 as i64)]);
            return Some(if (l.v301 == 0_i64) { 905 } else { 907 });
        }
        905 => {
            return Some(893);
        }
        906 => {
            return Some(907);
        }
        907 => {
            l.v302 = l.v301;
            let _ = memcpy(&[l.v301, (l.v7 as i64), (l.v5 as i64)]);
            l.v294 = (l.v390 as u64);
            l.v7 = (l.v399 as u64);
            l.v298 = l.v300;
            l.v74 = (l.v27 as i64);
            l.v299 = ((l.src.wrapping_add(0_i64)) as i8);
            return Some(930);
        }
        908 => {
            return Some(909);
        }
        909 => {
            return Some(if ((l.v10 as i64) != -1_i64) { 910 } else { 925 });
        }
        910 => {
            l.v10 = (((l.v7 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v10 as i64) == 0_i64) { 911 } else { 916 });
        }
        911 => {
            l.v74 = (0_i64.wrapping_add(1_i64));
            l.v10 = (0_i64 as u64);
            l.v299 = (((l.v7 as i64).wrapping_add(48_i64)) as i8);
            l.v5 = ((l.size as i64) as u64);
            return Some(if ((l.size as i64) == 0_i64) { 912 } else { 914 });
        }
        912 => {
            return Some(929);
        }
        913 => {
            return Some(914);
        }
        914 => {
            return Some(904);
        }
        915 => {
            return Some(916);
        }
        916 => {
            l.v307 = l.v298;
            l.v308 = ((l.v7 as i64).wrapping_add(32_i64));
            l.v309 = malloc(&[(l.v10 as i64)]);
            return Some(if (l.v309 != 0_i64) { 917 } else { 922 });
        }
        917 => {
            l.v74 = l.v309;
            let _ = memcpy(&[l.v309, l.v308, (l.v10 as i64)]);
            l.v294 = (l.v390 as u64);
            l.v7 = (l.v399 as u64);
            l.v298 = l.v307;
            l.v299 = ((l.v399.wrapping_add(48_i64)) as i8);
            l.v5 = ((l.size as i64) as u64);
            return Some(if ((l.size as i64) == 0_i64) { 918 } else { 920 });
        }
        918 => {
            return Some(929);
        }
        919 => {
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part23(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5937c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_593e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7385c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(904);
        }
        921 => {
            return Some(922);
        }
        922 => {
            return Some(923);
        }
        923 => {
            let _ = sub_16c973(&[1_i64, (l.v10 as i64)]);
            return Some(463);
        }
        924 => {
            return Some(925);
        }
        925 => {
            l.v74 = ({ let _ = (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [0_i64, 0_i64, 0_i64]); 0_i64 }), [((l.v7 as i64).wrapping_add(32_i64))]); 0_i64 });
            l.v10 = (-1_i64 as u64);
            l.v299 = (((l.v7 as i64).wrapping_add(48_i64)) as i8);
            l.v5 = ((l.size as i64) as u64);
            return Some(if ((l.size as i64) != 0_i64) { 926 } else { 928 });
        }
        926 => {
            return Some(904);
        }
        927 => {
            return Some(928);
        }
        928 => {
            return Some(929);
        }
        929 => {
            l.v302 = (0_i64.wrapping_add(1_i64));
            return Some(930);
        }
        930 => {
            l.v425 = l.v298;
            l.v426 = l.v439;
            l.v427 = ((l.v440 as i64) as u64);
            l.v428 = (l.v10 as i64);
            l.v429 = l.v74;
            l.v430 = ((l.v10 as i64) as u64);
            l.v431 = ((l.v299 as i64) as i8);
            l.v432 = (l.v5 as i64);
            l.v433 = l.v302;
            l.v434 = ((l.v5 as i64) as u64);
            return Some(931);
        }
        931 => {
            return Some(if ((l.v408 as i64) >= (l.v294 as i64)) { 932 } else { 939 });
        }
        932 => {
            return Some(if (0_i64 > 1_i64) { 933 } else { 938 });
        }
        933 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v422);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v464, l.v571);
            let _ = ((l.v464.wrapping_add(8_i64)), 0_i64);
            let _ = (((l.v489 as i64).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.v489 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v490.wrapping_add(0_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = ((l.v491.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v491.wrapping_add(1_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = (((l.v488 as i64).wrapping_add(0_i64)), 33683462_i64);
            let _ = (((l.v488 as i64).wrapping_add(1_i64)), 27_i64);
            let _ = ((l.v490.wrapping_add(1_i64)), 4939212390401_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 934 } else { 935 });
        }
        934 => {
            let _ = (0_i64, 0_i64);
            return Some(935);
        }
        935 => {
            l.v306 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 936 } else { 937 });
        }
        936 => {
            l.v306 = 0_i64;
            return Some(937);
        }
        937 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v306, 0_i64]); 0_i64 });
            return Some(938);
        }
        938 => {
            return Some(948);
        }
        939 => {
            return Some(if (0_i64 > 1_i64) { 940 } else { 947 });
        }
        940 => {
            let _ = sub_7385c0(&[l.v545, (l.v394.wrapping_add((56_i64.wrapping_mul((l.v408 as i64)))))]);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v422);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v464, l.v571);
            let _ = ((l.v464.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v464.wrapping_add(16_i64)), l.v545);
            let _ = (((l.v465 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v489 as i64).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.v489 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v490.wrapping_add(0_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = ((l.v491.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v491.wrapping_add(1_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = (((l.v488 as i64).wrapping_add(0_i64)), 33683462_i64);
            let _ = (((l.v488 as i64).wrapping_add(1_i64)), 27_i64);
            let _ = ((l.v490.wrapping_add(1_i64)), 4934917423105_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 941 } else { 942 });
        }
        941 => {
            let _ = (0_i64, 0_i64);
            return Some(942);
        }
        942 => {
            l.v304 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 943 } else { 944 });
        }
        943 => {
            l.v304 = 0_i64;
            return Some(944);
        }
        944 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v304, 0_i64]); 0_i64 });
            return Some(if (l.v545 != 0_i64) { 945 } else { 946 });
        }
        945 => {
            let _ = free(&[(l.v546 as i64)]);
            return Some(946);
        }
        946 => {
            l.v7 = (l.v399 as u64);
            return Some(947);
        }
        947 => {
            return Some(948);
        }
        948 => {
            return Some(if (l.v435 > 0_i64) { 949 } else { 950 });
        }
        949 => {
            let _ = free(&[l.v436]);
            return Some(950);
        }
        950 => {
            return Some(if (l.v422 != 0_i64) { 951 } else { 952 });
        }
        951 => {
            let _ = free(&[l.v423]);
            return Some(952);
        }
        952 => {
            l.v57 = ((l.v7 as i64).wrapping_add(56_i64));
            return Some(if (l.v57 != l.v449) { 161 } else { 953 });
        }
        953 => {
            return Some(954);
        }
        954 => {
            l.v318 = l.v581;
            return Some(if ((l.v581 == -2_i64) && (l.v432 != -1_i64)) { 955 } else { 960 });
        }
        955 => {
            l.v545 = sub_18308d0(&[0_i64]);
            l.v546 = ((((((l.v546 as i64) >> 32) << 32) | (((l.v319 as i64) as u32) as i64))) as i128);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.ptr.wrapping_add(1_i64)) as u32) as i64), 0_i64);
            let _ = sub_18307c0(&[0_i64, l.v545, l.ptr]);
            l.v321 = 0_i64;
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 956 } else { 957 });
        }
        956 => {
            l.v321 = (0_i64.wrapping_add(1_i64));
            return Some(957);
        }
        957 => {
            let _ = sub_593e70(&[0_i64, l.v425, l.v433, (l.v434 as i64), 0_i64, (l.v320 as i64), l.v321]);
            l.v322 = (0_i64.wrapping_add(1_i64));
            let _ = sub_5937c0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 958 } else { 959 });
        }
        958 => {
            let _ = free(&[l.v322]);
            return Some(959);
        }
        959 => {
            l.v318 = l.v581;
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part24(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b05960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b0c990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b196b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7619e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(if (l.v318 == -2_i64) { 961 } else { 979 });
        }
        961 => {
            l.v323 = l.v438;
            let _ = ((l.v438.wrapping_add(3_i64)), (l.size as i64));
            let _ = ((l.v323.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v582 as i64)]));
            let _ = (l.v323, -2_i64);
            l.v324 = l.v432;
            l.v325 = l.v390;
            return Some(if (l.v432 != -1_i64) { 962 } else { 969 });
        }
        962 => {
            return Some(if (l.v425 > 0_i64) { 963 } else { 964 });
        }
        963 => {
            let _ = free(&[l.v426]);
            l.v325 = l.v390;
            return Some(964);
        }
        964 => {
            return Some(if (l.v428 > 0_i64) { 965 } else { 966 });
        }
        965 => {
            let _ = free(&[l.v429]);
            l.v325 = l.v390;
            return Some(966);
        }
        966 => {
            return Some(if (l.v324 != 0_i64) { 967 } else { 968 });
        }
        967 => {
            let _ = free(&[l.v433]);
            l.v325 = l.v390;
            return Some(968);
        }
        968 => {
            return Some(969);
        }
        969 => {
            return Some(if (l.v325 != 0_i64) { 970 } else { 977 });
        }
        970 => {
            l.v326 = (l.v394.wrapping_add(32_i64));
            return Some(971);
        }
        971 => {
            return Some(if ((l.v326.wrapping_sub(4_i64)) > 0_i64) { 972 } else { 973 });
        }
        972 => {
            l.v327 = l.v325;
            let _ = free(&[(l.v326.wrapping_sub(3_i64))]);
            l.v325 = l.v327;
            return Some(973);
        }
        973 => {
            return Some(if ((l.v326.wrapping_sub(1_i64)) > 0_i64) { 974 } else { 975 });
        }
        974 => {
            l.v328 = l.v325;
            l.v325 = l.v328;
            return Some(975);
        }
        975 => {
            l.v326 = (l.v326 as i64).wrapping_add(7_i64);
            l.v325 = (l.v325 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v325 != 0_i64) { 971 } else { 976 });
        }
        976 => {
            return Some(977);
        }
        977 => {
            return Some(1200);
        }
        978 => {
            return Some(979);
        }
        979 => {
            let _ = memcpy(&[(l.v488 as i64), l.v584, 1024_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), _mm_loadu_si128(&[(l.v582 as i64)]));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.size as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v318);
            l.v329 = sub_1b0c990(&[((l.v513.wrapping_add(16_i64)).wrapping_add(176_i64)), (l.v513.wrapping_add(24_i64))]);
            l.v545 = l.v329;
            let _ = sub_1b196b0(&[l.ptr, ((l.v329.wrapping_add(64_i64)).wrapping_add(16_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v329]) == 0_i64) { 980 } else { 981 });
        }
        980 => {
            let _ = sub_1b05960(&[l.v545]);
            return Some(981);
        }
        981 => {
            l.v10 = ((l.v473 as i64) as u64);
            let _ = sub_7619e0(&[l.v591]);
            return Some(if ((l.v10 as i64) != 4_i64) { 982 } else { 984 });
        }
        982 => {
            return Some(999);
        }
        983 => {
            return Some(984);
        }
        984 => {
            let _ = sub_18468f0(&[l.v545, 0_i64, 17_i64]);
            return Some(if (l.v545 == 0_i64) { 985 } else { 987 });
        }
        985 => {
            return Some(989);
        }
        986 => {
            return Some(987);
        }
        987 => {
            return Some(if (l.v545 != -1_i64) { 988 } else { 997 });
        }
        988 => {
            let _ = free(&[(l.v546 as i64)]);
            return Some(989);
        }
        989 => {
            return Some(if (0_i64 > 2_i64) { 990 } else { 995 });
        }
        990 => {
            let _ = (((l.v548 as i64).wrapping_add(1_i64)), 3_i64);
            let _ = (((l.v549 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v549 as i64).wrapping_add(1_i64)), 13_i64);
            let _ = ((l.v551.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v551.wrapping_add(1_i64)), 131_i64);
            l.v545 = 0_i64;
            let _ = ((l.v546 as i64), 0_i64);
            let _ = (((l.v546 as i64).wrapping_add(1_i64)), 13_i64);
            let _ = ((l.v547 as i64), 0_i64);
            let _ = (((l.v547 as i64).wrapping_add(1_i64)), 33683318_i64);
            let _ = (((l.v548 as i64).wrapping_add(0_i64)), 26_i64);
            l.v550 = 463856467969_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 991 } else { 992 });
        }
        991 => {
            let _ = (0_i64, 0_i64);
            return Some(992);
        }
        992 => {
            l.v337 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 993 } else { 994 });
        }
        993 => {
            l.v337 = 0_i64;
            return Some(994);
        }
        994 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v337, l.v545]); 0_i64 });
            return Some(995);
        }
        995 => {
            return Some(999);
        }
        996 => {
            return Some(997);
        }
        997 => {
            l.v331 = (0_i64 as i8);
            let _ = (0_i64, 1_i64);
            return Some(if ((l.v331 as i64) != 0_i64) { 998 } else { 1009 });
        }
        998 => {
            return Some(999);
        }
        999 => {
            l.v338 = (l.v591.wrapping_add(1_i64));
            l.v339 = (l.v591.wrapping_add(2_i64));
            return Some(if ((l.v591.wrapping_add(2_i64)) != 0_i64) { 1000 } else { 1005 });
        }
        _ => None,
    }
}

// split-helper 26/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part25(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            l.v340 = ((l.v591.wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(1001);
        }
        1001 => {
            return Some(if ((l.v340.wrapping_sub(1_i64)) != 0_i64) { 1002 } else { 1003 });
        }
        1002 => {
            return Some(1003);
        }
        1003 => {
            l.v340 = (l.v340 as i64).wrapping_add(3_i64);
            l.v339 = (l.v339 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v339 != 0_i64) { 1001 } else { 1004 });
        }
        1004 => {
            return Some(1005);
        }
        1005 => {
            return Some(if ((l.v591.wrapping_add(0_i64)) != 0_i64) { 1006 } else { 1007 });
        }
        1006 => {
            let _ = free(&[l.v338]);
            return Some(1007);
        }
        1007 => {
            return Some(1098);
        }
        1008 => {
            return Some(1009);
        }
        1009 => {
            let _ = ((l.v332 as i64), malloc(&[8_i64]));
            return Some(if ((l.v332 as i64) == 0_i64) { 1010 } else { 1012 });
        }
        1010 => {
            return Some(464);
        }
        1011 => {
            return Some(1012);
        }
        1012 => {
            l.v334 = (7812726606357426795_i64 as u64);
            let _ = ((l.v332 as i64), 7812726606357426795_i64);
            l.v545 = 0_i64;
            let _ = (((l.v546 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v547 as i64), (l.v332 as i64));
            let _ = (((l.v547 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = (((l.v548 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (0_i64 == 0_i64) { 1013 } else { 1067 });
        }
        1013 => {
            let _ = sub_18468f0(&[l.v593, 0_i64, 14_i64]);
            l.v363 = l.v593;
            return Some(if (l.v593 == -1_i64) { 1014 } else { 1016 });
        }
        1014 => {
            l.v335 = (2097152_i64 as u64);
            return Some(1054);
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            l.v364 = l.v594;
            let _ = sub_34ea90(&[l.v571, l.v594, l.v595]);
            return Some(if ((((l.v571.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 1017 } else { 1061 });
        }
        1017 => {
            l.v334 = (((l.v572 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v572 as i64).wrapping_add(0_i64)) != 0_i64) { 1018 } else { 1060 });
        }
        1018 => {
            return Some(if (((l.v572 as i64).wrapping_add(0_i64)) != 1_i64) { 1019 } else { 1056 });
        }
        1019 => {
            l.v365 = ((((((l.v365 as i64) >> 8) << 8) | (((l.v571.wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(1020);
        }
        1020 => {
            l.v333 = (if ((l.v365 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            let _ = (((l.v332 as i64).wrapping_add(1_i64)), (((l.v572 as i64).wrapping_add(0_i64)).wrapping_sub(l.v333)));
            l.v366 = ((l.v571.wrapping_add(1_i64)).wrapping_add(l.v333));
            return Some(if ((((l.v572 as i64).wrapping_add(0_i64)).wrapping_sub(l.v333)) >= 17_i64) { 1021 } else { 1033 });
        }
        1021 => {
            l.v334 = ((l.v333.wrapping_sub(((l.v572 as i64).wrapping_add(0_i64)))) as u64);
            l.v335 = (0_i64 as u64);
            l.v333 = 10_i64;
            l.v367 = 0_i64;
            return Some(1022);
        }
        1022 => {
            return Some(if ((l.v367.wrapping_add((l.v334 as i64))) != 0_i64) { 1023 } else { 1032 });
        }
        1023 => {
            l.v332 = ((10_i64.wrapping_mul((l.v335 as i64))) as u128);
            return Some(if (is_mul_ok(&[10_i64, (l.v335 as i64)]) != 0_i64) { 1024 } else { 1030 });
        }
        1024 => {
            let _ = (((l.v332 as i64).wrapping_add(1_i64)), ((l.v366.wrapping_add(l.v367)).wrapping_sub(48_i64)));
            l.v335 = ((((l.v332 as i64).wrapping_add(1_i64)).wrapping_add((l.v332 as i64))) as u64);
            l.v332 = ((((((l.v332 as i64) >> 8) << 8) | (((if (((l.v332 as i64).wrapping_add(1_i64)) as u64).overflowing_add((l.v332 as i64) as u64).1 { 1_i64 } else { 0_i64 }) as u8) as i64))) as u128);
            return Some(if (DWORD2(&[(l.v332 as i64)]) <= 9_i64) { 1025 } else { 1029 });
        }
        1025 => {
            l.v367 = (l.v367 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v332 as i64) == 0_i64) { 1026 } else { 1028 });
        }
        1026 => {
            return Some(1022);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            return Some(1030);
        }
        1030 => {
            return Some(1062);
        }
        1031 => {
            return Some(1022);
        }
        1032 => {
            return Some(1049);
        }
        1033 => {
            return Some(if (((l.v332 as i64).wrapping_add(1_i64)) == 0_i64) { 1034 } else { 1039 });
        }
        1034 => {
            l.v335 = (0_i64 as u64);
            return Some(if (l.v363 == 0_i64) { 1035 } else { 1037 });
        }
        1035 => {
            return Some(1054);
        }
        1036 => {
            return Some(1037);
        }
        1037 => {
            return Some(1052);
        }
        1038 => {
            return Some(1039);
        }
        1039 => {
            l.v334 = ((l.v333.wrapping_sub(((l.v572 as i64).wrapping_add(0_i64)))) as u64);
            l.v335 = (0_i64 as u64);
            let _ = ((l.v332 as i64), 0_i64);
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part26(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1831930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18465d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            return Some(if true { 1041 } else { 1048 });
        }
        1041 => {
            let _ = (((l.v332 as i64).wrapping_add(1_i64)), ((l.v366.wrapping_add((l.v332 as i64))).wrapping_sub(48_i64)));
            return Some(if (DWORD2(&[(l.v332 as i64)]) > 9_i64) { 1042 } else { 1044 });
        }
        1042 => {
            return Some(1048);
        }
        1043 => {
            return Some(1044);
        }
        1044 => {
            l.v333 = (5_i64.wrapping_mul((l.v335 as i64)));
            l.v335 = ((DWORD2(&[(l.v332 as i64)]).wrapping_add((10_i64.wrapping_mul((l.v335 as i64))))) as u64);
            let _ = ((l.v332 as i64), ((l.v332 as i64).wrapping_add(1_i64)));
            let _ = (((l.v332 as i64).wrapping_add(1_i64)), ((l.v332 as i64).wrapping_add((l.v334 as i64))));
            return Some(if (((l.v332 as i64).wrapping_add((l.v334 as i64))) == 0_i64) { 1045 } else { 1047 });
        }
        1045 => {
            return Some(1050);
        }
        1046 => {
            return Some(1047);
        }
        1047 => {
            return Some(1040);
        }
        1048 => {
            l.v335 = (2097152_i64 as u64);
            return Some(1049);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            return Some(if (l.v363 != 0_i64) { 1051 } else { 1053 });
        }
        1051 => {
            return Some(1052);
        }
        1052 => {
            let _ = free(&[l.v364]);
            return Some(1053);
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            let _ = (0_i64, ((l.v335 as i64).wrapping_add(1_i64)));
            return Some(1068);
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            l.v365 = ((l.v571.wrapping_add(1_i64)) as i32);
            return Some(if (((l.v365 as i64) != 43_i64) && ((l.v365 as i64) != 45_i64)) { 1057 } else { 1059 });
        }
        1057 => {
            return Some(1020);
        }
        1058 => {
            return Some(1059);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            return Some(1061);
        }
        1061 => {
            return Some(1062);
        }
        1062 => {
            l.v335 = (2097152_i64 as u64);
            return Some(if (l.v363 == 0_i64) { 1063 } else { 1065 });
        }
        1063 => {
            return Some(1054);
        }
        1064 => {
            return Some(1065);
        }
        1065 => {
            return Some(1052);
        }
        1066 => {
            return Some(1067);
        }
        1067 => {
            l.v335 = ((0_i64.wrapping_sub(1_i64)) as u64);
            return Some(1068);
        }
        1068 => {
            l.v368 = 0_i64;
            return Some(1069);
        }
        1069 => {
            return Some(if (l.v368 == -1_i64) { 1070 } else { 1071 });
        }
        1070 => {
            let _ = sub_224dc0(&[l.v333, ((l.v546 as i64).wrapping_add(8_i64)), ((l.v332 as i64).wrapping_add(1_i64)), (l.v334 as i64)]);
            return Some(1071);
        }
        1071 => {
            l.v333 = (l.v368.wrapping_add(1_i64));
            l.v369 = l.v368;
            l.v368 = _InterlockedCompareExchange64(&[0_i64, (l.v368.wrapping_add(1_i64)), l.v368]);
            return Some(if (l.v369 != l.v368) { 1069 } else { 1072 });
        }
        1072 => {
            l.v370 = sub_1831930(&[l.v333, ((l.v546 as i64).wrapping_add(8_i64))]);
            l.v593 = l.v370;
            let _ = sub_18465d0(&[l.v571, l.v593]);
            l.v371 = malloc(&[48_i64]);
            return Some(if (l.v371 == 0_i64) { 1073 } else { 1074 });
        }
        1073 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(1074);
        }
        1074 => {
            l.v372 = l.v371;
            let _ = (l.v371, 1_i64);
            let _ = ((l.v371.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v371.wrapping_add(1_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v371]) <= 0_i64) { 1075 } else { 1077 });
        }
        1075 => {
            return Some(772);
        }
        1076 => {
            return Some(1077);
        }
        1077 => {
            l.v373 = malloc(&[72_i64]);
            return Some(if (l.v373 == 0_i64) { 1078 } else { 1079 });
        }
        1078 => {
            let _ = sub_16c986(&[8_i64, 72_i64]);
            return Some(1079);
        }
        1079 => {
            l.v374 = l.v373;
            let _ = qmemcpy(&[l.v373, l.v591, 24_i64]);
            let _ = (((l.v373.wrapping_add(1_i64)).wrapping_add(1_i64)), 5000_i64);
            l.v375 = (_mm_loadu_si128(&[(l.v572 as i64)]) as i128);
            let _ = ((l.v373.wrapping_add(2_i64)), _mm_loadu_si128(&[l.v571]));
            let _ = ((l.v373.wrapping_add(3_i64)), (l.v375 as i64));
            let _ = (((l.v373.wrapping_add(4_i64)).wrapping_add(0_i64)), l.v372);
            return Some(if (_InterlockedIncrement64(&[l.v370]) <= 0_i64) { 1080 } else { 1082 });
        }
        _ => None,
    }
}

// split-helper 28/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part27(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pthread_detach = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1832060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(772);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            l.v376 = malloc(&[24_i64]);
            return Some(if (l.v376 == 0_i64) { 1083 } else { 1084 });
        }
        1083 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(1084);
        }
        1084 => {
            let _ = (l.v376, l.v370);
            let _ = ((l.v376.wrapping_add(1_i64)), l.v374);
            let _ = ((l.v376.wrapping_add(2_i64)), 0_i64);
            l.v377 = (sub_1832060(&[(l.v335 as i64), l.v376]) as i8);
            l.v379 = ((l.v378 as i64) as u64);
            return Some(if (((l.v377 as i64) & 1_i64) != 0_i64) { 1085 } else { 1092 });
        }
        1085 => {
            return Some(if (_InterlockedDecrement64(&[l.v372]) == 0_i64) { 1086 } else { 1087 });
        }
        1086 => {
            let _ = sub_1c801d0(&[l.v372]);
            return Some(1087);
        }
        1087 => {
            return Some(if (_InterlockedDecrement64(&[l.v370]) == 0_i64) { 1088 } else { 1089 });
        }
        1088 => {
            let _ = sub_182f2d0(&[l.v370]);
            return Some(1089);
        }
        1089 => {
            return Some(if (((((l.v379 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v379 as i64) & 3_i64) != 0_i64)) { 1090 } else { 1091 });
        }
        1090 => {
            let _ = ((l.v379 as i64).wrapping_sub(1_i64));
            return Some(1091);
        }
        1091 => {
            return Some(1097);
        }
        1092 => {
            let _ = pthread_detach(&[(l.v378 as i64)]);
            return Some(if (_InterlockedDecrement64(&[l.v370]) == 0_i64) { 1093 } else { 1094 });
        }
        1093 => {
            let _ = sub_182f2d0(&[l.v370]);
            return Some(1094);
        }
        1094 => {
            return Some(if (_InterlockedDecrement64(&[l.v372]) == 0_i64) { 1095 } else { 1096 });
        }
        1095 => {
            let _ = sub_1c801d0(&[l.v372]);
            return Some(1096);
        }
        1096 => {
            return Some(1097);
        }
        1097 => {
            return Some(1098);
        }
        1098 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 1099 } else { 1100 });
        }
        1099 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(1100);
        }
        1100 => {
            l.v341 = l.v412;
            return Some(if ((l.v464.wrapping_add(8_i64)) != 0_i64) { 1101 } else { 1102 });
        }
        1101 => {
            let _ = free(&[(l.v464.wrapping_add(16_i64))]);
            return Some(1102);
        }
        1102 => {
            return Some(if (((l.v465 as i64).wrapping_add(1_i64)) != 0_i64) { 1103 } else { 1104 });
        }
        1103 => {
            let _ = free(&[l.v466]);
            return Some(1104);
        }
        1104 => {
            return Some(if (((l.v467 as i64).wrapping_add(1_i64)) != 0_i64) { 1105 } else { 1106 });
        }
        1105 => {
            let _ = free(&[l.v468]);
            return Some(1106);
        }
        1106 => {
            return Some(if (((l.v469 as i64).wrapping_add(1_i64)) > 0_i64) { 1107 } else { 1108 });
        }
        1107 => {
            let _ = free(&[l.v470]);
            return Some(1108);
        }
        1108 => {
            return Some(if ((l.v341.wrapping_add(88808_i64)) == 1_i64) { 1109 } else { 1114 });
        }
        1109 => {
            l.v342 = ((l.v341.wrapping_add(88812_i64)) as u32);
            l.v343 = (3_i64 as i32);
            return Some(if ((l.v342 as i64) < 3_i64) { 1110 } else { 1111 });
        }
        1110 => {
            l.v343 = ((l.v341.wrapping_add(88812_i64)) as i32);
            return Some(1111);
        }
        1111 => {
            l.v60 = ((if ((l.v342 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v344 = (1_i64 as i32);
            return Some(if (!((l.v60 as i64) != 0_i64)) { 1112 } else { 1113 });
        }
        1112 => {
            l.v344 = ((l.v343 as i64) as i32);
            return Some(1113);
        }
        1113 => {
            l.v524 = ((l.v344 as i64) as i32);
            return Some(1114);
        }
        1114 => {
            l.v345 = ((l.v341.wrapping_add(88854_i64)) as i8);
            l.v526 = ((l.v345 as i64) as i8);
            return Some(if ((l.v512 as i64) != -1_i64) { 1115 } else { 1139 });
        }
        1115 => {
            l.v346 = l.v511;
            l.v347 = (l.v511.wrapping_add(16_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v511.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 1116 } else { 1126 });
        }
        1116 => {
            l.v380 = l.v346;
            let _ = sub_220730(&[l.v347]);
            l.v346 = l.v380;
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 1117 } else { 1119 });
        }
        1117 => {
            return Some(1130);
        }
        1118 => {
            return Some(1119);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part28(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1197d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            l.v348 = (l.v346.wrapping_add(20_i64));
            let _ = ((l.v346.wrapping_add(354_i64)), (l.v345 as i64));
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 1121 } else { 1125 });
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            l.v383 = l.v346;
            l.v384 = (sub_220540(&[l.v330]) as i8);
            l.v346 = l.v383;
            l.v341 = l.v412;
            return Some(if ((l.v384 as i64) == 0_i64) { 1123 } else { 1124 });
        }
        1123 => {
            let _ = (l.v348, 1_i64);
            return Some(1124);
        }
        1124 => {
            return Some(1125);
        }
        1125 => {
            return Some(1136);
        }
        1126 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 1127 } else { 1129 });
        }
        1127 => {
            return Some(1120);
        }
        1128 => {
            return Some(1129);
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            l.v381 = l.v346;
            l.v382 = (sub_220540(&[l.v330]) as i8);
            l.v346 = l.v381;
            let _ = ((l.v381.wrapping_add(354_i64)), (l.v345 as i64));
            return Some(if ((l.v382 as i64) != 0_i64) { 1131 } else { 1135 });
        }
        1131 => {
            l.v348 = (l.v381.wrapping_add(20_i64));
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 1132 } else { 1134 });
        }
        1132 => {
            return Some(1122);
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            return Some(1135);
        }
        1135 => {
            return Some(1136);
        }
        1136 => {
            return Some(if (_InterlockedExchange(&[l.v347, 0_i64]) == 2_i64) { 1137 } else { 1138 });
        }
        1137 => {
            l.v385 = l.v346;
            let _ = syscall(&[202_i64, l.v347, 129_i64, 1_i64]);
            l.v346 = l.v385;
            return Some(1138);
        }
        1138 => {
            let _ = _InterlockedIncrement(&[(l.v346.wrapping_add(360_i64))]);
            let _ = syscall(&[202_i64, (l.v346.wrapping_add(360_i64)), 129_i64, 2147483647_i64]);
            return Some(1139);
        }
        1139 => {
            return Some(if ((0_i64.wrapping_add(l.v341)) != 0_i64) { 1140 } else { 1177 });
        }
        1140 => {
            l.v528 = (1_i64 as i8);
            return Some(if (l.v503 == -1_i64) { 1141 } else { 1143 });
        }
        1141 => {
            return Some(1170);
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            l.v349 = (l.v499 as i64);
            return Some(if (_InterlockedDecrement64(&[(l.v499 as i64)]) == 0_i64) { 1144 } else { 1158 });
        }
        1144 => {
            let _ = sub_1a9fb40(&[l.v349]);
            l.v350 = ((l.v505 as i64).wrapping_add(0_i64));
            return Some(if (_InterlockedDecrement64(&[((l.v505 as i64).wrapping_add(0_i64))]) != 0_i64) { 1145 } else { 1147 });
        }
        1145 => {
            return Some(1162);
        }
        1146 => {
            return Some(1147);
        }
        1147 => {
            return Some(1148);
        }
        1148 => {
            let _ = sub_1197d30(&[l.v350]);
            l.v351 = ((l.v505 as i64).wrapping_add(1_i64));
            return Some(if (_InterlockedDecrement64(&[((l.v505 as i64).wrapping_add(1_i64))]) != 0_i64) { 1149 } else { 1151 });
        }
        1149 => {
            return Some(1166);
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            return Some(1152);
        }
        1152 => {
            let _ = sub_1a9fb40(&[l.v351]);
            l.v352 = l.v508;
            return Some(if (_InterlockedDecrement64(&[l.v508]) != 0_i64) { 1153 } else { 1155 });
        }
        1153 => {
            return Some(1170);
        }
        1154 => {
            return Some(1155);
        }
        1155 => {
            return Some(1156);
        }
        1156 => {
            let _ = sub_1a9fb40(&[l.v352]);
            return Some(1170);
        }
        1157 => {
            return Some(1158);
        }
        1158 => {
            l.v350 = ((l.v505 as i64).wrapping_add(0_i64));
            return Some(if (_InterlockedDecrement64(&[((l.v505 as i64).wrapping_add(0_i64))]) == 0_i64) { 1159 } else { 1161 });
        }
        1159 => {
            return Some(1148);
        }
        _ => None,
    }
}

// split-helper 30/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part29(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_733bf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1161);
        }
        1161 => {
            return Some(1162);
        }
        1162 => {
            l.v351 = ((l.v505 as i64).wrapping_add(1_i64));
            return Some(if (_InterlockedDecrement64(&[((l.v505 as i64).wrapping_add(1_i64))]) == 0_i64) { 1163 } else { 1165 });
        }
        1163 => {
            return Some(1152);
        }
        1164 => {
            return Some(1165);
        }
        1165 => {
            return Some(1166);
        }
        1166 => {
            l.v352 = l.v508;
            return Some(if (_InterlockedDecrement64(&[l.v508]) == 0_i64) { 1167 } else { 1169 });
        }
        1167 => {
            return Some(1156);
        }
        1168 => {
            return Some(1169);
        }
        1169 => {
            return Some(1170);
        }
        1170 => {
            let _ = (l.v503, -1_i64);
            l.v525 = (1_i64 as i8);
            let _ = sub_733bf0(&[0_i64, (l.v527 as i64)]);
            return Some(if (0_i64 >= 3_i64) { 1171 } else { 1176 });
        }
        1171 => {
            let _ = ((l.v571.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v571.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            l.v545 = l.v571;
            let _ = ((l.v546 as i64), 0_i64);
            let _ = (((l.v465 as i64).wrapping_add(1_i64)), 3_i64);
            l.v466 = 0_i64;
            let _ = ((l.v467 as i64), 11_i64);
            l.v468 = 0_i64;
            let _ = ((l.v469 as i64), l.v545);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v464, 11_i64);
            let _ = ((l.v464.wrapping_add(16_i64)), 33673537_i64);
            let _ = (((l.v465 as i64).wrapping_add(0_i64)), 24_i64);
            let _ = (((l.v467 as i64).wrapping_add(1_i64)), 3856880631809_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1172 } else { 1173 });
        }
        1172 => {
            let _ = (0_i64, 0_i64);
            return Some(1173);
        }
        1173 => {
            l.v354 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1174 } else { 1175 });
        }
        1174 => {
            l.v354 = 0_i64;
            return Some(1175);
        }
        1175 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v354, l.ptr]); 0_i64 });
            return Some(1176);
        }
        1176 => {
            return Some(1177);
        }
        1177 => {
            return Some(if (0_i64 > 2_i64) { 1178 } else { 1183 });
        }
        1178 => {
            let _ = ((((l.v571.wrapping_add(0_i64)) as u32) as i64), (l.v524 as i64));
            l.v593 = (((((l.v593 as i64) >> 8) << 8) | ((((l.v526 as i64) & (if ((l.v512 as i64) != -1_i64) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            l.v545 = l.v571;
            let _ = ((l.v546 as i64), 0_i64);
            let _ = (((l.v546 as i64).wrapping_add(1_i64)), l.v593);
            let _ = ((l.v547 as i64), 0_i64);
            let _ = (((l.v465 as i64).wrapping_add(1_i64)), 3_i64);
            l.v466 = 0_i64;
            let _ = ((l.v467 as i64), 14_i64);
            l.v468 = 0_i64;
            let _ = ((l.v469 as i64), l.v545);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v464, 14_i64);
            let _ = ((l.v464.wrapping_add(16_i64)), 33683462_i64);
            let _ = (((l.v465 as i64).wrapping_add(0_i64)), 27_i64);
            let _ = (((l.v467 as i64).wrapping_add(1_i64)), 5033701670913_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1179 } else { 1180 });
        }
        1179 => {
            let _ = (0_i64, 0_i64);
            return Some(1180);
        }
        1180 => {
            l.v356 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1181 } else { 1182 });
        }
        1181 => {
            l.v356 = 0_i64;
            return Some(1182);
        }
        1182 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v356, l.ptr]); 0_i64 });
            return Some(1183);
        }
        1183 => {
            let _ = memcpy(&[l.v438, 0_i64, 1056_i64]);
            l.v357 = l.v432;
            l.v358 = l.v390;
            return Some(if (l.v432 != -1_i64) { 1184 } else { 1191 });
        }
        1184 => {
            return Some(if (l.v425 > 0_i64) { 1185 } else { 1186 });
        }
        1185 => {
            let _ = free(&[l.v426]);
            l.v358 = l.v390;
            return Some(1186);
        }
        1186 => {
            return Some(if (l.v428 > 0_i64) { 1187 } else { 1188 });
        }
        1187 => {
            let _ = free(&[l.v429]);
            l.v358 = l.v390;
            return Some(1188);
        }
        1188 => {
            return Some(if (l.v357 != 0_i64) { 1189 } else { 1190 });
        }
        1189 => {
            let _ = free(&[l.v433]);
            l.v358 = l.v390;
            return Some(1190);
        }
        1190 => {
            return Some(1191);
        }
        1191 => {
            return Some(if (l.v358 != 0_i64) { 1192 } else { 1199 });
        }
        1192 => {
            l.v359 = (l.v394.wrapping_add(32_i64));
            return Some(1193);
        }
        1193 => {
            return Some(if ((l.v359.wrapping_sub(4_i64)) > 0_i64) { 1194 } else { 1195 });
        }
        1194 => {
            l.v360 = l.v358;
            let _ = free(&[(l.v359.wrapping_sub(3_i64))]);
            l.v358 = l.v360;
            return Some(1195);
        }
        1195 => {
            return Some(if ((l.v359.wrapping_sub(1_i64)) > 0_i64) { 1196 } else { 1197 });
        }
        1196 => {
            l.v361 = l.v358;
            l.v358 = l.v361;
            return Some(1197);
        }
        1197 => {
            l.v359 = (l.v359 as i64).wrapping_add(7_i64);
            l.v358 = (l.v358 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v358 != 0_i64) { 1193 } else { 1198 });
        }
        1198 => {
            return Some(1199);
        }
        1199 => {
            return Some(1200);
        }
        _ => None,
    }
}

// split-helper 31/31 | addr=0x2e50d0 | source=crates/kr-app/src/gpu.rs:683 | blocks=1200..1207
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e50d0_part30(l: &mut Locals2E50D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            return Some(if (l.v411 != 0_i64) { 1201 } else { 1202 });
        }
        1201 => {
            let _ = free(&[l.v394]);
            return Some(1202);
        }
        1202 => {
            l.v362 = l.v407;
            return Some(if ((l.v396.wrapping_sub(1_i64)) <= -3_i64) { 1203 } else { 1204 });
        }
        1203 => {
            let _ = free(&[l.s1]);
            return Some(1204);
        }
        1204 => {
            return Some(if (l.v398 > 0_i64) { 1205 } else { 1206 });
        }
        1205 => {
            let _ = free(&[l.v362]);
            return Some(1206);
        }
        1206 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2e50d0 | size=19953B | source=crates/kr-app/src/gpu.rs:683
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_2e50d0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = Locals2E50D0 {
        a1,
        a2,
        a3,
        a4,
        dest: 0_i64,
        i: 0_i64,
        ii: 0_i64,
        j: 0_i64,
        jj: 0_i64,
        k: 0_i64,
        kk: 0_i64,
        m: 0_i64,
        mm: 0_i64,
        n: 0_i64,
        nn: 0_i64,
        ptr: 0_i64,
        s1: 0_i64,
        si128: 0_i128,
        size: 0_u64,
        src: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v103: 0_i64,
        v104: 0_i8,
        v105: 0_u64,
        v106: 0_i64,
        v107: false,
        v108: 0_i8,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i8,
        v112: 0_i128,
        v113: 0_u64,
        v114: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u128,
        v121: 0_i64,
        v122: 0_i8,
        v123: 0_u64,
        v124: 0_u128,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i64,
        v131: 0_i128,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i8,
        v142: 0_i64,
        v143: 0_i64,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i8,
        v148: 0_i32,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i8,
        v158: 0_i64,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i64,
        v170: 0_u128,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i128,
        v175: 0_i128,
        v177: 0_i128,
        v179: 0_i64,
        v18: 0_i32,
        v180: 0_i64,
        v181: 0_i64,
        v183: 0_i64,
        v184: 0_u64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_u64,
        v188: 0_u128,
        v189: 0_i64,
        v19: 0_i32,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i128,
        v195: 0_i128,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_u64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_u64,
        v208: 0_i64,
        v21: 0_u64,
        v210: 0_u64,
        v211: 0_u64,
        v212: 0_u64,
        v213: 0_i32,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_u64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0_u128,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i128,
        v232: 0_i128,
        v234: 0_i128,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_u64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_u64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i32,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i8,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_u64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i32,
        v263: 0_i32,
        v264: 0_i32,
        v265: 0_i32,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_u32,
        v269: 0_u64,
        v27: 0_u64,
        v270: 0_i32,
        v271: 0_u8,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i128,
        v275: 0_i8,
        v276: 0_i8,
        v277: 0_i32,
        v278: 0_i64,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i128,
        v282: 0_i128,
        v283: 0_i128,
        v284: 0_i8,
        v285: 0_i32,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i8,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i128,
        v291: 0_i128,
        v292: 0_i128,
        v293: 0_i128,
        v294: 0_u64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i8,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v304: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_u64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i32,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i32,
        v32: 0_i64,
        v320: 0_i32,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i32,
        v330: 0_i64,
        v331: 0_i8,
        v332: 0_u128,
        v333: 0_i64,
        v334: 0_u64,
        v335: 0_u64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_u32,
        v343: 0_i32,
        v344: 0_i32,
        v345: 0_i8,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v354: 0_i64,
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
        v365: 0_i32,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_u64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i128,
        v376: 0_i64,
        v377: 0_i8,
        v378: 0_u64,
        v379: 0_u64,
        v38: 0_u64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i8,
        v383: 0_i64,
        v384: 0_i8,
        v385: 0_i64,
        v386: 0.0_f64,
        v387: 0_i32,
        v388: 0_i8,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i8,
        v392: 0_i128,
        v394: 0_i64,
        v395: 0_i32,
        v396: 0_i64,
        v397: 0_i32,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v403: 0_i32,
        v404: 0_u32,
        v405: 0_u32,
        v406: 0_i128,
        v407: 0_i64,
        v408: 0_u64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i128,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_u64,
        v415: 0_i64,
        v416: 0_u64,
        v417: 0_i32,
        v418: 0_i32,
        v419: 0_i32,
        v42: 0_i64,
        v420: 0_i32,
        v421: 0_i32,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_u64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_u64,
        v431: 0_i8,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_u64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_u64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_u64,
        v441: 0_u64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i128,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_u64,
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
        v464: 0_i64,
        v465: 0_i128,
        v466: 0_i64,
        v467: 0_i128,
        v468: 0_i64,
        v469: 0_i128,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_u8,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i32,
        v479: 0_i32,
        v48: 0_u64,
        v480: 0_u64,
        v481: 0_u64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v488: 0_i128,
        v489: 0_i128,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v493: 0_i128,
        v494: 0_i128,
        v495: 0_i128,
        v496: 0_i128,
        v497: 0_i128,
        v498: 0_i64,
        v499: 0_i128,
        v5: 0_u64,
        v50: 0_i64,
        v500: 0_i128,
        v501: 0_i64,
        v502: 0_i32,
        v503: 0_i64,
        v504: 0_i128,
        v505: 0_i128,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_u64,
        v51: 0_i64,
        v510: 0_i32,
        v511: 0_i64,
        v512: 0_i32,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i32,
        v518: 0_i8,
        v519: 0_i8,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i32,
        v524: 0_i32,
        v525: 0_i8,
        v526: 0_i8,
        v527: 0_u8,
        v528: 0_i8,
        v529: 0_i8,
        v53: 0_u64,
        v530: 0_i8,
        v531: 0_i64,
        v532: 0_i128,
        v533: 0_i128,
        v534: 0_i64,
        v535: 0_i128,
        v536: 0_i128,
        v537: 0_i128,
        v538: 0_i64,
        v539: 0_i128,
        v54: 0_i128,
        v540: 0_i128,
        v541: 0_i128,
        v542: 0_i128,
        v543: 0_i128,
        v544: 0_i128,
        v545: 0_i64,
        v546: 0_i128,
        v547: 0_i128,
        v548: 0_i128,
        v549: 0_i128,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i128,
        v553: 0_i128,
        v554: 0_i128,
        v555: 0_i128,
        v556: 0_i128,
        v557: 0_i64,
        v558: 0_i128,
        v559: 0_i128,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i128,
        v562: 0_i128,
        v563: 0_i128,
        v564: 0_i64,
        v565: 0_i128,
        v566: 0_i128,
        v567: 0_i128,
        v568: 0_i128,
        v569: 0_i128,
        v57: 0_i64,
        v570: 0_i128,
        v571: 0_i64,
        v572: 0_i128,
        v573: 0_i64,
        v574: 0_i128,
        v575: 0_i128,
        v576: 0_i128,
        v577: 0_i128,
        v578: 0_i128,
        v579: 0_i128,
        v58: 0_i64,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i128,
        v584: 0_i64,
        v585: 0_i128,
        v586: 0_i128,
        v587: 0_i128,
        v588: 0_i128,
        v589: 0_i128,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_i64,
        v596: 0_i128,
        v597: 0_i128,
        v598: 0_i128,
        v599: 0_i128,
        v6: 0_u64,
        v60: false,
        v600: 0_i128,
        v601: 0_i128,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i32,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i64,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_i128,
        v93: 0_i64,
        v94: false,
        v96: 0_i64,
        v97: 0_i64,
        v99: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2e50d0_part0(&mut l, _pc),
            1 => sub_2e50d0_part1(&mut l, _pc),
            2 => sub_2e50d0_part2(&mut l, _pc),
            3 => sub_2e50d0_part3(&mut l, _pc),
            4 => sub_2e50d0_part4(&mut l, _pc),
            5 => sub_2e50d0_part5(&mut l, _pc),
            6 => sub_2e50d0_part6(&mut l, _pc),
            7 => sub_2e50d0_part7(&mut l, _pc),
            8 => sub_2e50d0_part8(&mut l, _pc),
            9 => sub_2e50d0_part9(&mut l, _pc),
            10 => sub_2e50d0_part10(&mut l, _pc),
            11 => sub_2e50d0_part11(&mut l, _pc),
            12 => sub_2e50d0_part12(&mut l, _pc),
            13 => sub_2e50d0_part13(&mut l, _pc),
            14 => sub_2e50d0_part14(&mut l, _pc),
            15 => sub_2e50d0_part15(&mut l, _pc),
            16 => sub_2e50d0_part16(&mut l, _pc),
            17 => sub_2e50d0_part17(&mut l, _pc),
            18 => sub_2e50d0_part18(&mut l, _pc),
            19 => sub_2e50d0_part19(&mut l, _pc),
            20 => sub_2e50d0_part20(&mut l, _pc),
            21 => sub_2e50d0_part21(&mut l, _pc),
            22 => sub_2e50d0_part22(&mut l, _pc),
            23 => sub_2e50d0_part23(&mut l, _pc),
            24 => sub_2e50d0_part24(&mut l, _pc),
            25 => sub_2e50d0_part25(&mut l, _pc),
            26 => sub_2e50d0_part26(&mut l, _pc),
            27 => sub_2e50d0_part27(&mut l, _pc),
            28 => sub_2e50d0_part28(&mut l, _pc),
            29 => sub_2e50d0_part29(&mut l, _pc),
            30 => sub_2e50d0_part30(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=584 | chunks=15
#[allow(dead_code)]
struct Locals2BED40 {
    a1: i64,
    a2: i64,
    a3: i64,
    dest: i128,
    p_dest: i64,
    ptr: i64,
    result: i8,
    si128: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i128,
    v106: i128,
    v107: i128,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i32,
    v118: i64,
    v119: i64,
    v12: i128,
    v120: i64,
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
    v130: i32,
    v131: i32,
    v132: i64,
    v133: i32,
    v135: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: u64,
    v140: u64,
    v141: u64,
    v142: i64,
    v143: u64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: i64,
    v15: u64,
    v150: i64,
    v151: i64,
    v152: u64,
    v153: u64,
    v154: i64,
    v155: u64,
    v156: i64,
    v157: bool,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: u64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: u128,
    v166: i64,
    v167: i64,
    v168: i128,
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
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i32,
    v182: i64,
    v183: i64,
    v184: i32,
    v185: i64,
    v186: i64,
    v187: i32,
    v188: i64,
    v189: i32,
    v19: i64,
    v190: i64,
    v191: i32,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i32,
    v196: i64,
    v197: i8,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i128,
    v204: i128,
    v205: i128,
    v206: i8,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: u32,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i128,
    v217: i128,
    v218: i64,
    v219: i64,
    v22: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i8,
    v227: u64,
    v228: u64,
    v229: i128,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i128,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i128,
    v242: i32,
    v243: i64,
    v244: i64,
    v245: i64,
    v247: i64,
    v249: i64,
    v25: i64,
    v250: i128,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i32,
    v255: i128,
    v256: i128,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: i64,
    v260: i32,
    v261: i8,
    v262: i8,
    v263: i8,
    v265: i128,
    v266: i64,
    v268: i64,
    v27: i64,
    v270: i64,
    v272: i64,
    v274: i64,
    v276: i64,
    v277: i128,
    v278: i128,
    v279: i64,
    v280: i128,
    v281: i128,
    v282: i64,
    v283: i128,
    v284: i64,
    v285: i64,
    v286: i8,
    v287: i64,
    v288: i128,
    v289: i64,
    v29: i64,
    v290: i128,
    v291: i128,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i128,
    v296: i128,
    v297: i128,
    v298: i128,
    v299: i128,
    v3: i64,
    v30: i64,
    v300: i32,
    v301: i32,
    v302: i128,
    v303: i128,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i128,
    v309: i64,
    v31: i64,
    v310: i32,
    v311: i64,
    v312: i32,
    v313: i32,
    v314: i16,
    v315: i8,
    v316: i8,
    v317: i8,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i128,
    v41: i64,
    v42: i64,
    v43: i128,
    v45: i64,
    v46: i64,
    v47: i8,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: u32,
    v57: u64,
    v58: u64,
    v59: u64,
    v6: i64,
    v60: u64,
    v61: i8,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i32,
    v67: i128,
    v68: i8,
    v69: i64,
    v7: i128,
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
    v80: bool,
    v81: i64,
    v82: i64,
    v83: i32,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: i64,
    v91: i8,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part0(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b06af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b196b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b21a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2095e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v3 = l.a3;
            return Some(match (l.a2.wrapping_add(742_i64)) {
                0_i64 => 2, /* unrecovered variant at 0x2bed40 */
                1_i64 => 569, /* unrecovered variant at 0x2bed40 */
                2_i64 => 570, /* unrecovered variant at 0x2bed40 */
                3_i64 => 572, /* unrecovered variant at 0x2bed40 */
                4_i64 => 579, /* unrecovered variant at 0x2bed40 */
                5_i64 => 581, /* unrecovered variant at 0x2bed40 */
                _ => 583, /* unrecovered default arm at 0x2bed40 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = ((l.v232 as i64), l.a3);
            l.v6 = (l.a2.wrapping_add(85_i64));
            let _ = ((l.a2.wrapping_add(17_i64)), (l.a2.wrapping_add(42_i64)));
            l.v7 = (_mm_loadu_si128(&[(l.a2.wrapping_add(11_i64))]) as i128);
            l.v8 = ((l.a2.wrapping_add(12_i64)) as i128);
            l.v9 = ((l.a2.wrapping_add(13_i64)) as i128);
            let _ = ((l.a2.wrapping_add(4_i64)), (l.a2.wrapping_add(10_i64)));
            let _ = ((l.a2.wrapping_add(5_i64)), (l.v7 as i64));
            let _ = ((l.a2.wrapping_add(6_i64)), (l.v8 as i64));
            let _ = ((l.a2.wrapping_add(7_i64)), (l.v9 as i64));
            let _ = ((l.a2.wrapping_add(8_i64)), (l.a2.wrapping_add(14_i64)));
            let _ = ((l.a2.wrapping_add(9_i64)), (l.a2.wrapping_add(15_i64)));
            let _ = ((l.a2.wrapping_add(700_i64)), (l.a2.wrapping_add(86_i64)));
            let _ = ((l.a2.wrapping_add(740_i64)), (l.a2.wrapping_add(743_i64)));
            let _ = ((l.a2.wrapping_add(177_i64)), (l.a2.wrapping_add(174_i64)));
            l.v10 = sub_1b21a30(&[((l.v6.wrapping_add(16_i64)).wrapping_add(136_i64)), (l.v6.wrapping_add(24_i64))]);
            let _ = sub_1b196b0(&[l.ptr, (l.v10.wrapping_add(16_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v10]) == 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = sub_1b06af0(&[l.v10]);
            return Some(4);
        }
        4 => {
            let _ = ((l.a2.wrapping_add(741_i64)), (l.v263 as i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = free(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(6);
        }
        6 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)) != 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = free(&[((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64))]);
            return Some(8);
        }
        8 => {
            return Some(if ((l.v249.wrapping_add(0_i64)) != 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = free(&[(l.v249.wrapping_add(1_i64))]);
            return Some(10);
        }
        10 => {
            return Some(if (((l.v250 as i64).wrapping_add(1_i64)) != 0_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = free(&[(l.v251.wrapping_add(0_i64))]);
            return Some(12);
        }
        12 => {
            return Some(if ((l.v251.wrapping_add(2_i64)) > 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = free(&[l.v252]);
            return Some(14);
        }
        14 => {
            l.v231 = l.a1;
            l.v11 = sub_1b21a30(&[(((l.a2.wrapping_add(35_i64)).wrapping_add(16_i64)).wrapping_add(136_i64)), ((l.a2.wrapping_add(35_i64)).wrapping_add(24_i64))]);
            l.v12 = ((l.v11.wrapping_add(776_i64)) as i128);
            return Some(if (_InterlockedDecrement64(&[l.v11]) == 0_i64) { 15 } else { 16 });
        }
        15 => {
            l.v229 = ((l.v12 as i64) as i128);
            let _ = sub_1b06af0(&[l.v11]);
            l.v12 = ((l.v229 as i64) as i128);
            return Some(16);
        }
        16 => {
            let _ = ((l.a2.wrapping_add(16_i64)), _mm_and_ps(&[(l.v12 as i64), 0_i64]));
            l.v13 = sub_1b21a30(&[(((l.a2.wrapping_add(35_i64)).wrapping_add(16_i64)).wrapping_add(136_i64)), ((l.a2.wrapping_add(35_i64)).wrapping_add(24_i64))]);
            let _ = memcpy(&[(l.a2.wrapping_add(18_i64)), (l.v13.wrapping_add(512_i64)), 248_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v13]) == 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_1b06af0(&[l.v13]);
            return Some(18);
        }
        18 => {
            l.v14 = ((l.a2.wrapping_add(32_i64)) as u64);
            l.v15 = ((l.a2.wrapping_add(33_i64)) as u64);
            let _ = ((l.a2.wrapping_add(96_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(97_i64)), 9_i64);
            let _ = (((l.v229 as i64).wrapping_add(0_i64)), (l.v14 as i64));
            let _ = ((l.a2.wrapping_add(98_i64)), (l.v14 as i64));
            let _ = ((l.v241 as i64), (l.v15 as i64));
            let _ = ((l.a2.wrapping_add(99_i64)), (l.v15 as i64));
            let _ = memcpy(&[(l.a2.wrapping_add(50_i64)), (l.a2.wrapping_add(18_i64)), 248_i64]);
            let _ = ((l.a2.wrapping_add(1048_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(93_i64)), 0_i64);
            l.v16 = (l.a2.wrapping_add(35_i64));
            l.v17 = (l.v16.wrapping_add(16_i64));
            l.v18 = (l.v16.wrapping_add(24_i64));
            let _ = memcpy(&[(l.dest as i64), (l.a2.wrapping_add(18_i64)), 248_i64]);
            l.v22 = (l.v17.wrapping_add(176_i64));
            return Some(if (_InterlockedCompareExchange8(&[(l.v22.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 19 } else { 23 });
        }
        19 => {
            let _ = sub_209890(&[(l.v22.wrapping_add(16_i64)), l.v19, 4294967295_i64]);
            return Some(if ((l.v22.wrapping_add(60_i64)) == 0_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(44);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(27);
        }
        23 => {
            return Some(if ((l.v22.wrapping_add(60_i64)) == 0_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(44);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = ((l.v22.wrapping_add(60_i64)), 1_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v22.wrapping_add(48_i64))]); 0_i64 });
            l.v23 = (l.v22.wrapping_add(40_i64));
            return Some(if (l.v23 != 0_i64) { 28 } else { 32 });
        }
        28 => {
            let _ = ((l.v22.wrapping_add(40_i64)), (l.v23.wrapping_sub(1_i64)));
            l.v24 = (l.v22.wrapping_add(32_i64));
            l.v228 = (((l.v24.wrapping_add(((8_i64.wrapping_mul(l.v23)).wrapping_sub(8_i64)))) | (((l.v24.wrapping_add(((8_i64.wrapping_mul(l.v23)).wrapping_sub(4_i64)))).wrapping_add(1_i64)).wrapping_shl((32_i64 as u32)))) as u64);
            return Some(if ((l.v228 as i64) == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            let _ = sub_172730(&[0_i64, 19_i64, 0_i64, l.v24, l.v20, l.v21]);
            return Some(31);
        }
        31 => {
            return Some(33);
        }
        32 => {
            l.v50 = (l.v22.wrapping_add(56_i64));
            let _ = ((l.v22.wrapping_add(56_i64)), (l.v50.wrapping_add(1_i64)));
            l.v228 = ((l.v50 | 4294967296_i64) as u64);
            return Some(33);
        }
        33 => {
            return Some(if (_InterlockedCompareExchange8(&[(l.v22.wrapping_add(16_i64)), 0_i64, 1_i64]) == 1_i64) { 34 } else { 38 });
        }
        34 => {
            l.v51 = (l.v17.wrapping_add(216_i64));
            return Some(if (_InterlockedCompareExchange8(&[(l.v51.wrapping_add(16_i64)), 1_i64, 0_i64]) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(40);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(46);
        }
        38 => {
            let _ = sub_2095e0(&[(l.v22.wrapping_add(16_i64))]);
            l.v51 = (l.v17.wrapping_add(216_i64));
            return Some(if (_InterlockedCompareExchange8(&[(l.v51.wrapping_add(16_i64)), 1_i64, 0_i64]) == 0_i64) { 39 } else { 45 });
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part1(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b21a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2095e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v51.wrapping_add(60_i64)) != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(50);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            let _ = sub_1724b0(&[0_i64, 111_i64, 0_i64]);
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = sub_209890(&[(l.v51.wrapping_add(16_i64)), l.v19, 4294967295_i64]);
            return Some(if ((l.v51.wrapping_add(60_i64)) == 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(44);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            let _ = ((l.v51.wrapping_add(60_i64)), 1_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v51.wrapping_add(48_i64))]); 0_i64 });
            l.v52 = (l.v51.wrapping_add(40_i64));
            return Some(if (l.v52 != 0_i64) { 51 } else { 55 });
        }
        51 => {
            let _ = ((l.v51.wrapping_add(40_i64)), (l.v52.wrapping_sub(1_i64)));
            l.v24 = (l.v51.wrapping_add(32_i64));
            l.v227 = (((l.v24.wrapping_add(((8_i64.wrapping_mul(l.v52)).wrapping_sub(8_i64)))) | (((l.v24.wrapping_add(((8_i64.wrapping_mul(l.v52)).wrapping_sub(4_i64)))).wrapping_add(1_i64)).wrapping_shl((32_i64 as u32)))) as u64);
            return Some(if ((l.v227 as i64) == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(30);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(56);
        }
        55 => {
            l.v53 = (l.v51.wrapping_add(56_i64));
            let _ = ((l.v51.wrapping_add(56_i64)), (l.v53.wrapping_add(1_i64)));
            l.v227 = ((l.v53 | 4294967296_i64) as u64);
            return Some(56);
        }
        56 => {
            l.v54 = (l.v17.wrapping_add(136_i64));
            return Some(if (_InterlockedCompareExchange8(&[(l.v51.wrapping_add(16_i64)), 0_i64, 1_i64]) != 1_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_2095e0(&[(l.v51.wrapping_add(16_i64))]);
            l.v54 = (l.v17.wrapping_add(136_i64));
            return Some(58);
        }
        58 => {
            l.v55 = sub_1b21a30(&[l.v54, l.v18]);
            l.v223 = l.v17;
            l.v56 = ((l.v17.wrapping_add(88_i64)) as u32);
            let _ = memcpy(&[(l.v250 as i64), (l.dest as i64), 248_i64]);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), -1_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 9_i64);
            let _ = ((l.v249.wrapping_add(0_i64)), ((l.v229 as i64).wrapping_add(0_i64)));
            let _ = ((l.v249.wrapping_add(1_i64)), (l.v241 as i64));
            l.v261 = (0_i64 as i8);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            l.v57 = ((l.v241 as i64) as u64);
            l.v58 = (((l.v229 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v56 as i64) & 128_i64) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            l.v58 = ((((l.v229 as i64).wrapping_add(0_i64)) & 3758096386_i64) as u64);
            let _ = ((l.v249.wrapping_add(0_i64)), (l.v58 as i64));
            l.v57 = (((l.v241 as i64) & 262143_i64) as u64);
            let _ = ((l.v249.wrapping_add(1_i64)), (l.v57 as i64));
            l.v253 = 0_i64;
            l.v254 = (0_i64 as i32);
            l.v255 = (0_i64 as i128);
            l.v256 = (0_i64 as i128);
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i32);
            return Some(60);
        }
        60 => {
            l.v59 = (((l.v58 as i64) & (!(l.v55.wrapping_add(776_i64)))) as u64);
            l.v60 = (((l.v57 as i64) & (!(l.v55.wrapping_add(784_i64)))) as u64);
            return Some(if (((l.v60 as i64) | (l.v59 as i64)) != 0_i64) { 61 } else { 63 });
        }
        61 => {
            let _ = ((l.v247.wrapping_add(0_i64)), 39_i64);
            let _ = ((l.v247.wrapping_add(8_i64)), (l.v59 as i64));
            let _ = ((l.v247.wrapping_add(16_i64)), (l.v60 as i64));
            l.v61 = (39_i64 as i8);
            return Some(98);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if (((l.v58 as i64) & 182114314243538944_i64) != 0_i64) { 64 } else { 66 });
        }
        64 => {
            let _ = ((l.v247.wrapping_add(0_i64)), 40_i64);
            let _ = ((l.v247.wrapping_add(8_i64)), ((l.v58 as i64) & 182114314243538944_i64));
            let _ = ((l.v247.wrapping_add(16_i64)), 0_i64);
            l.v61 = (40_i64 as i8);
            return Some(98);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v116 = (17_i64 as i32);
            return Some(if (!(_bittest(&[(l.v116 as i64), (l.v55.wrapping_add(426_i64))]) != 0_i64)) { 67 } else { 82 });
        }
        67 => {
            l.v133 = (((l.v55.wrapping_add(456_i64)) & 67107839_i64) as i32);
            return Some(if (((l.v133 as i64) != 67107839_i64) || ((l.v55.wrapping_add(460_i64)) <= 1_i64)) { 68 } else { 81 });
        }
        68 => {
            l.v242 = (((l.v133 as i64) ^ 67107839_i64) as i32);
            return Some(if (0_i64 >= 2_i64) { 69 } else { 74 });
        }
        69 => {
            l.v243 = (l.v242 as i64);
            l.v244 = 0_i64;
            l.v245 = 0_i64;
            let _ = (0_i64, 0_i64);
            l.v235 = 2_i64;
            l.v236 = 0_i64;
            l.v237 = 19_i64;
            l.v239 = 0_i64;
            l.v240 = l.v243;
            let _ = (l.v234, 0_i64);
            let _ = ((l.v234.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v234.wrapping_add(16_i64)), 19_i64);
            let _ = ((l.v234.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v234.wrapping_add(40_i64)), 85_i64);
            l.v238 = 3968549781505_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 70 } else { 71 });
        }
        70 => {
            let _ = (0_i64, 0_i64);
            return Some(71);
        }
        71 => {
            l.v135 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 72 } else { 73 });
        }
        72 => {
            l.v135 = 0_i64;
            return Some(73);
        }
        73 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v135, l.v234]); 0_i64 });
            return Some(74);
        }
        74 => {
            return Some(if (0_i64 >= 2_i64) { 75 } else { 80 });
        }
        75 => {
            l.v243 = (l.v55.wrapping_add(456_i64));
            l.v244 = 0_i64;
            l.v235 = 2_i64;
            l.v236 = 0_i64;
            l.v237 = 19_i64;
            l.v239 = 0_i64;
            l.v240 = l.v243;
            let _ = (l.v234, 0_i64);
            let _ = ((l.v234.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v234.wrapping_add(16_i64)), 19_i64);
            let _ = ((l.v234.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v234.wrapping_add(40_i64)), 85_i64);
            l.v238 = 3972844748801_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = (0_i64, 0_i64);
            return Some(77);
        }
        77 => {
            l.v137 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 78 } else { 79 });
        }
        78 => {
            l.v137 = 0_i64;
            return Some(79);
        }
        79 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v137, l.v234]); 0_i64 });
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part2(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1abecd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b06af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b45a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20aef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2368e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if ((((l.v58 as i64) & 128_i64) != 0_i64) && (((l.v55.wrapping_add(425_i64)) == 2_i64) && (0_i64 >= 2_i64))) { 83 } else { 88 });
        }
        83 => {
            l.v235 = 2_i64;
            l.v236 = 0_i64;
            l.v237 = 19_i64;
            l.v239 = 0_i64;
            l.v240 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v234, 0_i64);
            let _ = ((l.v234.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v234.wrapping_add(16_i64)), 19_i64);
            let _ = ((l.v234.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v234.wrapping_add(40_i64)), 85_i64);
            l.v238 = 4011499454465_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 84 } else { 85 });
        }
        84 => {
            let _ = (0_i64, 0_i64);
            return Some(85);
        }
        85 => {
            l.v118 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 86 } else { 87 });
        }
        86 => {
            l.v118 = 0_i64;
            return Some(87);
        }
        87 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v118, l.v234]); 0_i64 });
            return Some(88);
        }
        88 => {
            let _ = sub_1abecd0(&[l.v243, (l.v250 as i64), (l.v55.wrapping_add(512_i64))]);
            return Some(if (l.v245 == 0_i64) { 89 } else { 105 });
        }
        89 => {
            return Some(if (l.v243 != 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = free(&[l.v244]);
            return Some(91);
        }
        91 => {
            let _ = ({ let _ = l.v234; ({ let _ = (l.v55.wrapping_add(760_i64)); ({ let _ = (l.v58 as i64); ({ let _ = (l.v57 as i64); ({ let _ = (l.v250 as i64); l.ptr }) }) }) }) });
            return Some(if (l.v234 != 0_i64) { 92 } else { 96 });
        }
        92 => {
            let _ = qmemcpy(&[l.v276, l.v234, 0_i64]);
            let _ = sub_1b45a60(&[l.v247, l.v55, l.v276, l.ptr, (l.v56 as i64)]);
            l.v61 = ((l.v247.wrapping_add(0_i64)) as i8);
            l.v129 = l.v223;
            return Some(if ((l.v247.wrapping_add(0_i64)) == 255_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(115);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(97);
        }
        96 => {
            let _ = ((l.v247.wrapping_add(0_i64)), 36_i64);
            let _ = ((l.v247.wrapping_add(8_i64)), (if ((l.v234.wrapping_add(8_i64)) == 0_i64) { 1_i64 } else { 0_i64 }));
            l.v61 = (36_i64 as i8);
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            let _ = ((l.v234.wrapping_add(3_i64)), (l.v247.wrapping_add(4_i64)));
            let _ = (l.v234, (l.v247.wrapping_add(1_i64)));
            l.v62 = (l.v247.wrapping_add(8_i64));
            l.v63 = (l.v247.wrapping_add(16_i64));
            let _ = qmemcpy(&[l.ptr, (l.v247.wrapping_add(24_i64)), 0_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v55]) == 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = sub_1b06af0(&[l.v55]);
            return Some(100);
        }
        100 => {
            l.v3 = (l.v232 as i64);
            l.v64 = malloc(&[72_i64]);
            return Some(if (l.v64 != 0_i64) { 101 } else { 103 });
        }
        101 => {
            let _ = (l.v64, (l.v61 as i64));
            l.v65 = ((l.v234.wrapping_add(3_i64)) as i32);
            let _ = ((l.v64.wrapping_add(1_i64)), l.v234);
            let _ = ((l.v64.wrapping_add(1_i64)), (l.v65 as i64));
            let _ = ((l.v64.wrapping_add(1_i64)), l.v62);
            let _ = ((l.v64.wrapping_add(2_i64)), l.v63);
            l.si128 = (_mm_load_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            l.v67 = ((l.ptr.wrapping_add(2_i64)) as i128);
            let _ = ((l.v64.wrapping_add(24_i64)), (l.ptr.wrapping_add(0_i64)));
            let _ = ((l.v64.wrapping_add(40_i64)), (l.si128 as i64));
            let _ = ((l.v64.wrapping_add(56_i64)), (l.v67 as i64));
            return Some(190);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = sub_16c986(&[8_i64, 72_i64]);
            return Some(105);
        }
        105 => {
            l.v119 = ((l.v245.wrapping_add(-1_i64)).wrapping_add(7_i64));
            l.v120 = l.v244;
            l.v121 = (_mm_loadu_si128(&[(l.v244.wrapping_add(((40_i64.wrapping_mul((l.v245.wrapping_sub(1_i64)))).wrapping_add(16_i64))))]) as i128);
            let _ = ((l.v234.wrapping_add(7_i64)), (l.v244.wrapping_add((40_i64.wrapping_mul((l.v245.wrapping_sub(1_i64)))))));
            let _ = ((l.v234.wrapping_add(23_i64)), (l.v121 as i64));
            let _ = ((l.v234.wrapping_add(39_i64)), (l.v244.wrapping_add(((5_i64.wrapping_mul((l.v245.wrapping_sub(1_i64)))).wrapping_add(4_i64)))));
            let _ = ((l.v247.wrapping_add(0_i64)), 37_i64);
            let _ = qmemcpy(&[(l.v247.wrapping_add(1_i64)), l.v234, 32_i64]);
            let _ = ((l.v247.wrapping_add(32_i64)), __PAIR128__(&[(l.v234.wrapping_add(39_i64)), ((l.v121 as i64).wrapping_add(1_i64))]));
            return Some(if (l.v245 != (0_i64.wrapping_add(1_i64))) { 106 } else { 111 });
        }
        106 => {
            l.v122 = (l.v244.wrapping_add(8_i64));
            return Some(107);
        }
        107 => {
            return Some(if ((l.v122.wrapping_sub(1_i64)) > 0_i64) { 108 } else { 109 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v122 = (l.v122 as i64).wrapping_add(5_i64);
            l.v119 = (l.v119 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v119 != 0_i64) { 107 } else { 110 });
        }
        110 => {
            return Some(111);
        }
        111 => {
            let _ = free(&[l.v120]);
            l.v61 = ((l.v247.wrapping_add(0_i64)) as i8);
            l.v129 = l.v223;
            return Some(if ((l.v247.wrapping_add(0_i64)) != 255_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(98);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v138 = (l.v247.wrapping_add(8_i64));
            l.v139 = (l.v247.wrapping_add(16_i64));
            return Some(if (_InterlockedCompareExchange64(&[(l.v129.wrapping_add(184_i64)), 8_i64, 0_i64]) != 0_i64) { 116 } else { 117 });
        }
        116 => {
            l.v219 = l.v139;
            let _ = sub_20aef0(&[(l.v129.wrapping_add(184_i64))]);
            l.v139 = l.v219;
            return Some(117);
        }
        117 => {
            let _ = (l.v247, (l.v228 as i64));
            l.v104 = (l.v228 as i64);
            l.v140 = ((l.v129.wrapping_add(208_i64)) as u64);
            l.v141 = (((l.v228 as i64).wrapping_sub((l.v140 as i64))) as u64);
            return Some(if ((l.v228 as i64) >= (l.v140 as i64)) { 118 } else { 129 });
        }
        118 => {
            l.v142 = l.v129;
            l.v143 = (((l.v141 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v141 as i64).wrapping_add(1_i64)) > ((l.v142.wrapping_add(192_i64)).wrapping_sub((l.v140 as i64)))) { 119 } else { 120 });
        }
        119 => {
            l.v230 = l.v139;
            let _ = sub_2368e0(&[(l.v223.wrapping_add(192_i64)), (l.v140 as i64), ((l.v141 as i64).wrapping_add(1_i64)), 8_i64, 16_i64]);
            l.v139 = l.v230;
            l.v140 = ((l.v223.wrapping_add(208_i64)) as u64);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part3(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1abd520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20a940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20aef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2368e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v144 = (l.v223.wrapping_add(200_i64));
            return Some(if (((l.v143 as i64) & 3_i64) != 0_i64) { 121 } else { 124 });
        }
        121 => {
            l.v128 = (l.v144.wrapping_add((16_i64.wrapping_mul((l.v140 as i64)))));
            l.v127 = 0_i64;
            return Some(122);
        }
        122 => {
            let _ = (l.v128, 0_i64);
            l.v127 = (l.v127 as i64).wrapping_add(1_i64) as i64;
            l.v128 = (l.v128 as i64).wrapping_add(4_i64);
            return Some(if (((l.v143 as i64) & 3_i64) != l.v127) { 122 } else { 123 });
        }
        123 => {
            l.v140 = ((l.v140 as i64).wrapping_add(l.v127) as u64);
            l.v143 = ((l.v143 as i64).wrapping_sub(l.v127) as u64);
            return Some(124);
        }
        124 => {
            return Some(if ((l.v141 as i64) >= 3_i64) { 125 } else { 128 });
        }
        125 => {
            l.v145 = ((16_i64.wrapping_mul((l.v140 as i64))).wrapping_add((l.v144.wrapping_add(48_i64))));
            l.v146 = ((l.v143 as i64).wrapping_neg());
            l.v147 = 0_i64;
            return Some(126);
        }
        126 => {
            let _ = ((l.v145.wrapping_sub(12_i64)), 0_i64);
            let _ = ((l.v145.wrapping_sub(8_i64)), 0_i64);
            let _ = ((l.v145.wrapping_sub(4_i64)), 0_i64);
            let _ = (l.v145, 0_i64);
            l.v145 = (l.v145 as i64).wrapping_add(16_i64);
            l.v147 = (l.v147 as i64).wrapping_sub(4_i64);
            return Some(if (l.v146 != l.v147) { 126 } else { 127 });
        }
        127 => {
            l.v140 = ((l.v140 as i64).wrapping_sub(l.v147) as u64);
            return Some(128);
        }
        128 => {
            l.v129 = l.v223;
            let _ = ((l.v223.wrapping_add(208_i64)), (l.v140 as i64));
            return Some(129);
        }
        129 => {
            return Some(if (l.v104 >= (l.v140 as i64)) { 130 } else { 132 });
        }
        130 => {
            return Some(131);
        }
        131 => {
            let _ = sub_172658(&[l.v104, (l.v140 as i64), 0_i64]);
            return Some(132);
        }
        132 => {
            l.v148 = (((((l.v228 as i64) as u64) >> 32) as i64) as u64);
            l.v149 = (l.v129.wrapping_add(200_i64));
            l.v150 = (16_i64.wrapping_mul(l.v104));
            l.v80 = ((if (((l.v149.wrapping_add(l.v150)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v151 = (l.v149.wrapping_add((l.v150.wrapping_add(4_i64))));
            let _ = ((l.v149.wrapping_add(l.v150)), 1_i64);
            let _ = ((l.v149.wrapping_add((l.v150.wrapping_add(4_i64)))), (l.v148 as i64));
            let _ = ((l.v149.wrapping_add((l.v150.wrapping_add(8_i64)))), l.v138);
            return Some(if (!((l.v80 as i64) != 0_i64)) { 133 } else { 135 });
        }
        133 => {
            let _ = (l.v234, sub_1abd520(&[(l.v228 as i64), l.v151, l.v127, l.v149, l.v139]));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v247);
            let _ = (0_i64, 0_i64);
            return Some(163);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(if (_InterlockedCompareExchange64(&[(l.v129.wrapping_add(184_i64)), 0_i64, 8_i64]) == 8_i64) { 136 } else { 140 });
        }
        136 => {
            return Some(if (_InterlockedCompareExchange64(&[(l.v129.wrapping_add(224_i64)), 8_i64, 0_i64]) == 0_i64) { 137 } else { 139 });
        }
        137 => {
            return Some(145);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(144);
        }
        140 => {
            l.v221 = l.v139;
            let _ = sub_20a940(&[(l.v129.wrapping_add(184_i64)), l.v151]);
            l.v139 = l.v221;
            return Some(if (_InterlockedCompareExchange64(&[(l.v129.wrapping_add(224_i64)), 8_i64, 0_i64]) == 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(145);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v222 = l.v139;
            let _ = sub_20aef0(&[(l.v129.wrapping_add(224_i64))]);
            l.v139 = l.v222;
            return Some(145);
        }
        145 => {
            let _ = (l.v247, (l.v227 as i64));
            l.v104 = (l.v227 as i64);
            l.v140 = ((l.v129.wrapping_add(248_i64)) as u64);
            l.v152 = (((l.v227 as i64).wrapping_sub((l.v140 as i64))) as u64);
            return Some(if ((l.v227 as i64) >= (l.v140 as i64)) { 146 } else { 157 });
        }
        146 => {
            l.v154 = l.v129;
            l.v155 = (((l.v152 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v152 as i64).wrapping_add(1_i64)) > ((l.v154.wrapping_add(232_i64)).wrapping_sub((l.v140 as i64)))) { 147 } else { 148 });
        }
        147 => {
            l.v230 = l.v139;
            let _ = sub_2368e0(&[(l.v223.wrapping_add(232_i64)), (l.v140 as i64), ((l.v152 as i64).wrapping_add(1_i64)), 8_i64, 16_i64]);
            l.v139 = l.v230;
            l.v140 = ((l.v223.wrapping_add(248_i64)) as u64);
            return Some(148);
        }
        148 => {
            l.v156 = (l.v223.wrapping_add(240_i64));
            return Some(if (((l.v155 as i64) & 3_i64) != 0_i64) { 149 } else { 152 });
        }
        149 => {
            l.v128 = (l.v156.wrapping_add((16_i64.wrapping_mul((l.v140 as i64)))));
            l.v127 = 0_i64;
            return Some(150);
        }
        150 => {
            let _ = (l.v128, 0_i64);
            l.v127 = (l.v127 as i64).wrapping_add(1_i64) as i64;
            l.v128 = (l.v128 as i64).wrapping_add(4_i64);
            return Some(if (((l.v155 as i64) & 3_i64) != l.v127) { 150 } else { 151 });
        }
        151 => {
            l.v140 = ((l.v140 as i64).wrapping_add(l.v127) as u64);
            l.v155 = ((l.v155 as i64).wrapping_sub(l.v127) as u64);
            return Some(152);
        }
        152 => {
            l.v157 = ((if ((l.v152 as i64) < 3_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v153 = (((l.v229 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (!((l.v157 as i64) != 0_i64)) { 153 } else { 156 });
        }
        153 => {
            l.v158 = ((16_i64.wrapping_mul((l.v140 as i64))).wrapping_add((l.v156.wrapping_add(48_i64))));
            l.v159 = ((l.v155 as i64).wrapping_neg());
            l.v160 = 0_i64;
            return Some(154);
        }
        154 => {
            let _ = ((l.v158.wrapping_sub(12_i64)), 0_i64);
            let _ = ((l.v158.wrapping_sub(8_i64)), 0_i64);
            let _ = ((l.v158.wrapping_sub(4_i64)), 0_i64);
            let _ = (l.v158, 0_i64);
            l.v158 = (l.v158 as i64).wrapping_add(16_i64);
            l.v160 = (l.v160 as i64).wrapping_sub(4_i64);
            return Some(if (l.v159 != l.v160) { 154 } else { 155 });
        }
        155 => {
            l.v140 = ((l.v140 as i64).wrapping_sub(l.v160) as u64);
            return Some(156);
        }
        156 => {
            l.v129 = l.v223;
            let _ = ((l.v223.wrapping_add(248_i64)), (l.v140 as i64));
            return Some(158);
        }
        157 => {
            l.v153 = (((l.v229 as i64).wrapping_add(0_i64)) as u64);
            return Some(158);
        }
        158 => {
            return Some(if (l.v104 >= (l.v140 as i64)) { 159 } else { 161 });
        }
        159 => {
            return Some(131);
        }
        _ => None,
    }
}

// split-helper 5/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part4(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_178750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abd520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b06af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_20a940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v161 = (((((l.v227 as i64) as u64) >> 32) as i64) as u64);
            l.v162 = (l.v129.wrapping_add(240_i64));
            l.v163 = (16_i64.wrapping_mul(l.v104));
            l.v80 = ((if (((l.v162.wrapping_add(l.v163)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v164 = (l.v162.wrapping_add((l.v163.wrapping_add(4_i64))));
            let _ = ((l.v162.wrapping_add(l.v163)), 1_i64);
            let _ = ((l.v162.wrapping_add((l.v163.wrapping_add(4_i64)))), (l.v161 as i64));
            let _ = ((l.v162.wrapping_add((l.v163.wrapping_add(8_i64)))), l.v139);
            return Some(if (!((l.v80 as i64) != 0_i64)) { 162 } else { 164 });
        }
        162 => {
            let _ = (l.v234, sub_1abd520(&[(l.v227 as i64), l.v164, l.v127, l.v162, l.v139]));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v247);
            let _ = (0_i64, 0_i64);
            return Some(163);
        }
        163 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v234);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, l.ptr, 0_i64]);
            return Some(164);
        }
        164 => {
            return Some(if (_InterlockedCompareExchange64(&[(l.v129.wrapping_add(224_i64)), 0_i64, 8_i64]) == 8_i64) { 165 } else { 170 });
        }
        165 => {
            return Some(if (_InterlockedDecrement64(&[l.v55]) != 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(174);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(172);
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = sub_20a940(&[(l.v129.wrapping_add(224_i64)), l.v164]);
            return Some(if (_InterlockedDecrement64(&[l.v55]) == 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(172);
        }
        172 => {
            let _ = sub_1b06af0(&[l.v55]);
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            let _ = (0_i64, (((l.ptr.wrapping_mul((0_i64 ^ 0_i64))).wrapping_shr((64_i64 as u32))) ^ (l.ptr.wrapping_mul((0_i64 ^ 1376283091369227076_i64)))));
            l.v165 = ((-6626703657320631856_i64.wrapping_mul(0_i64)) as u128);
            return Some(if (0_i64 != 2_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = sub_178750(&[l.v128, l.v164]);
            return Some(176);
        }
        176 => {
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(3_i64)), 0_i64);
            l.v166 = malloc(&[80_i64]);
            return Some(if (l.v166 == 0_i64) { 177 } else { 178 });
        }
        177 => {
            let _ = sub_16c986(&[8_i64, 80_i64]);
            return Some(178);
        }
        178 => {
            l.v167 = l.v166;
            let _ = (l.v166, 1_i64);
            let _ = ((l.v166.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v166.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v166.wrapping_add(20_i64)), 0_i64);
            l.v168 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            let _ = ((l.v166.wrapping_add(21_i64)), (l.ptr.wrapping_add(0_i64)));
            let _ = ((l.v166.wrapping_add(37_i64)), (l.v168 as i64));
            let _ = ((l.v166.wrapping_add(13_i64)), (((l.ptr.wrapping_add(1_i64)).wrapping_add(3_i64)).wrapping_add(3_i64)));
            let _ = ((l.v166.wrapping_add(7_i64)), ((l.v165 as i64) ^ ((l.v165 as i64).wrapping_add(1_i64))));
            let _ = ((l.v166.wrapping_add(8_i64)), 0_i64);
            return Some(if ((_InterlockedIncrement64(&[l.v223]) <= 0_i64) || ((_InterlockedIncrement64(&[l.v166]) <= 0_i64) || (_InterlockedIncrement64(&[l.v223]) <= 0_i64))) { 179 } else { 181 });
        }
        179 => {
            return Some(248);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v169 = malloc(&[56_i64]);
            return Some(if (l.v169 == 0_i64) { 182 } else { 183 });
        }
        182 => {
            let _ = sub_16c986(&[8_i64, 56_i64]);
            return Some(183);
        }
        183 => {
            l.v170 = l.v169;
            let _ = (l.v169, 1_i64);
            let _ = ((l.v169.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v169.wrapping_add(2_i64)), l.v223);
            let _ = ((l.v169.wrapping_add(3_i64)), (l.v228 as i64));
            let _ = ((l.v169.wrapping_add(4_i64)), l.v167);
            let _ = ((l.v169.wrapping_add(5_i64)), (l.v153 as i64));
            let _ = ((l.v169.wrapping_add(6_i64)), (l.v241 as i64));
            l.v171 = malloc(&[40_i64]);
            return Some(if (l.v171 == 0_i64) { 184 } else { 186 });
        }
        184 => {
            return Some(185);
        }
        185 => {
            let _ = sub_16c986(&[8_i64, 40_i64]);
            return Some(186);
        }
        186 => {
            l.v172 = l.v171;
            let _ = (l.v171, 1_i64);
            let _ = ((l.v171.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v171.wrapping_add(2_i64)), l.v223);
            let _ = ((l.v171.wrapping_add(3_i64)), (l.v227 as i64));
            let _ = ((l.v171.wrapping_add(4_i64)), l.v167);
            l.v64 = malloc(&[72_i64]);
            return Some(if (l.v64 == 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(104);
        }
        188 => {
            return Some(189);
        }
        189 => {
            let _ = (l.v64, -1_i64);
            let _ = ((l.v64.wrapping_add(1_i64)), l.v170);
            let _ = ((l.v64.wrapping_add(2_i64)), l.v172);
            l.v3 = (l.v232 as i64);
            return Some(190);
        }
        190 => {
            let _ = ((l.a2.wrapping_add(132_i64)), l.v64);
            let _ = ((l.a2.wrapping_add(133_i64)), 0_i64);
            l.v35 = (l.a2.wrapping_add(68_i64));
            let _ = ((l.a2.wrapping_add(1088_i64)), 0_i64);
            l.a1 = l.v231;
            return Some(191);
        }
        191 => {
            l.v36 = (l.a2.wrapping_add(132_i64));
            l.v37 = (l.a2.wrapping_add(133_i64));
            let _ = ((l.a2.wrapping_add(134_i64)), l.v36);
            let _ = ((l.a2.wrapping_add(135_i64)), l.v37);
            return Some(192);
        }
        192 => {
            let _ = ({ let _ = l.ptr; ({ let _ = l.v36; l.v3 }) });
            l.v68 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -2_i64) { 193 } else { 195 });
        }
        193 => {
            let _ = (l.v35, 3_i64);
            let _ = (l.a1, -3_i64);
            l.result = (3_i64 as i8);
            return Some(562);
        }
        194 => {
            return Some(195);
        }
        195 => {
            let _ = ((l.v232 as i64), l.v3);
            l.v231 = l.a1;
            let _ = ((l.v234.wrapping_add(3_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (l.v234, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = ((l.v241 as i64), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            l.v69 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64));
            let _ = (((l.v229 as i64).wrapping_add(0_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)));
            l.dest = ((l.ptr.wrapping_add(2_i64)) as i128);
            l.v265 = (l.v249 as i128);
            l.v266 = (l.v250 as i64);
            l.v70 = (l.a2.wrapping_add(134_i64));
            l.v71 = (l.a2.wrapping_add(135_i64));
            return Some(if (l.v71 != 0_i64) { 196 } else { 197 });
        }
        196 => {
            let _ = (l.a2.wrapping_add(134_i64));
            return Some(197);
        }
        197 => {
            return Some(if ((l.v71.wrapping_add(8_i64)) != 0_i64) { 198 } else { 199 });
        }
        198 => {
            let _ = free(&[l.v70]);
            return Some(199);
        }
        199 => {
            return Some(if ((l.v68 as i64) != -1_i64) { 200 } else { 209 });
        }
        _ => None,
    }
}

// split-helper 6/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part5(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aadcb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v72 = l.v69;
            let _ = qmemcpy(&[l.v287, l.v234, 0_i64]);
            let _ = ((l.v289.wrapping_add(40_i64)), l.v266);
            let _ = ((l.v289.wrapping_add(24_i64)), _mm_load_si128(&[(l.v265 as i64)]));
            let _ = ((l.v289.wrapping_add(8_i64)), (l.dest as i64));
            let _ = (l.v35, 1_i64);
            l.v73 = (l.v241 as i64);
            l.v74 = ((l.v229 as i64).wrapping_add(0_i64));
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(8_i64))]) != 0_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(479);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            let _ = sub_1aadcb0(&[(l.a2.wrapping_add(8_i64))]);
            return Some(if ((l.a2.wrapping_add(15_i64)) <= 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(481);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(495);
        }
        208 => {
            return Some(209);
        }
        209 => {
            let _ = ((l.a2.wrapping_add(1088_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(67_i64)), (l.v241 as i64));
            let _ = ((l.a2.wrapping_add(68_i64)), ((l.v229 as i64).wrapping_add(0_i64)));
            l.v84 = malloc(&[48_i64]);
            return Some(if (l.v84 == 0_i64) { 210 } else { 211 });
        }
        210 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(211);
        }
        211 => {
            l.v85 = l.v84;
            let _ = (l.v84, 1_i64);
            let _ = ((l.v84.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v84.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v84.wrapping_add(20_i64)), 0_i64);
            let _ = ((l.v84.wrapping_add(3_i64)), -1_i64);
            let _ = ((l.a2.wrapping_add(69_i64)), l.v84);
            return Some(if (_InterlockedIncrement64(&[l.v84]) <= 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(248);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v86 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            l.v87 = malloc(&[32_i64]);
            return Some(if (l.v87 == 0_i64) { 215 } else { 216 });
        }
        215 => {
            let _ = sub_16c986(&[8_i64, 32_i64]);
            return Some(216);
        }
        216 => {
            l.v88 = l.v87;
            l.v89 = (l.v86.wrapping_add(1_i64));
            let _ = (l.v87, 1_i64);
            let _ = ((l.v87.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v87.wrapping_add(2_i64)), l.v85);
            let _ = ((l.v87.wrapping_add(3_i64)), l.v89);
            l.v90 = ((l.a2.wrapping_add(67_i64)).wrapping_add(32_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v90.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 217 } else { 225 });
        }
        217 => {
            let _ = sub_220730(&[(l.v90.wrapping_add(16_i64))]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 218 } else { 224 });
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v91 = (0_i64 as i8);
            l.v92 = (l.v90.wrapping_add(64_i64));
            return Some(if (l.v92 == 0_i64) { 220 } else { 222 });
        }
        220 => {
            return Some(235);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(231);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(229);
        }
        225 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(219);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v91 = ((0_i64 ^ 1_i64) as i8);
            l.v92 = (l.v90.wrapping_add(64_i64));
            return Some(if (l.v92 != 0_i64) { 230 } else { 234 });
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(if (_InterlockedDecrement64(&[l.v92]) == 0_i64) { 232 } else { 233 });
        }
        232 => {
            let _ = sub_19bff20(&[(l.v90.wrapping_add(64_i64))]);
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            let _ = ((l.v90.wrapping_add(64_i64)), l.v88);
            let _ = ((l.v90.wrapping_add(72_i64)), 0_i64);
            return Some(if (((l.v91 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (0_i64 == 0_i64))) { 236 } else { 237 });
        }
        236 => {
            let _ = ((l.v90.wrapping_add(20_i64)), 1_i64);
            return Some(237);
        }
        237 => {
            return Some(if (_InterlockedExchange(&[(l.v90.wrapping_add(16_i64)), 0_i64]) == 2_i64) { 238 } else { 242 });
        }
        238 => {
            let _ = syscall(&[202_i64, (l.v90.wrapping_add(16_i64)), 129_i64, 1_i64]);
            l.v93 = malloc(&[24_i64]);
            return Some(if (l.v93 == 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(526);
        }
        _ => None,
    }
}

// split-helper 7/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part6(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b06af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b0c990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b196b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b21a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2095e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(246);
        }
        242 => {
            l.v93 = malloc(&[24_i64]);
            return Some(if (l.v93 == 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(526);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v94 = l.v93;
            let _ = (l.v93, 1_i64);
            let _ = ((l.v93.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v93.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(70_i64)), l.v93);
            return Some(if (_InterlockedIncrement64(&[l.v93]) <= 0_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(248);
        }
        248 => {
            let _ = BUG(&[]);
            return Some(249);
        }
        249 => {
            l.v95 = sub_1b21a30(&[(((l.a2.wrapping_add(35_i64)).wrapping_add(16_i64)).wrapping_add(136_i64)), ((l.a2.wrapping_add(35_i64)).wrapping_add(24_i64))]);
            let _ = sub_1b196b0(&[l.ptr, (l.v95.wrapping_add(16_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v95]) == 0_i64) { 250 } else { 251 });
        }
        250 => {
            let _ = sub_1b06af0(&[l.v95]);
            return Some(251);
        }
        251 => {
            let _ = (((l.dest as i64).wrapping_add(0_i64)), l.ptr);
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v265 as i64).wrapping_add(0_i64)), (l.v263 as i64));
            let _ = (((l.v265 as i64).wrapping_add(1_i64)), 0_i64);
            l.v266 = (l.v262 as i64);
            let _ = (0_i64, 0_i64);
            l.p_dest = (l.dest as i64);
            let _ = sub_30d440(&[(l.v283 as i64), 0_i64, (l.dest as i64)]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = free(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(253);
        }
        253 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)) != 0_i64) { 254 } else { 255 });
        }
        254 => {
            let _ = free(&[((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64))]);
            return Some(255);
        }
        255 => {
            return Some(if ((l.v249.wrapping_add(0_i64)) != 0_i64) { 256 } else { 257 });
        }
        256 => {
            let _ = free(&[(l.v249.wrapping_add(1_i64))]);
            return Some(257);
        }
        257 => {
            return Some(if (((l.v250 as i64).wrapping_add(1_i64)) != 0_i64) { 258 } else { 259 });
        }
        258 => {
            let _ = free(&[(l.v251.wrapping_add(0_i64))]);
            return Some(259);
        }
        259 => {
            return Some(if ((l.v251.wrapping_add(2_i64)) > 0_i64) { 260 } else { 261 });
        }
        260 => {
            let _ = free(&[l.v252]);
            return Some(261);
        }
        261 => {
            l.v97 = (l.a2.wrapping_add(67_i64));
            l.v98 = malloc(&[40_i64]);
            return Some(if (l.v98 == 0_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(185);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v99 = l.v98;
            let _ = (((l.v98.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v284);
            let _ = (l.v98, _mm_loadu_si128(&[(l.v283 as i64)]));
            let _ = (((l.v98.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v94);
            let _ = (((l.v98.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v89);
            l.v101 = sub_1b0c990(&[((l.v97.wrapping_add(16_i64)).wrapping_add(176_i64)), (l.v97.wrapping_add(24_i64))]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v101);
            return Some(if (_InterlockedCompareExchange8(&[(l.v101.wrapping_add(360_i64)), 1_i64, 0_i64]) != 0_i64) { 265 } else { 266 });
        }
        265 => {
            let _ = sub_209890(&[(l.v101.wrapping_add(360_i64)), l.v100, 4294967295_i64]);
            return Some(266);
        }
        266 => {
            l.v102 = (l.v101.wrapping_add(368_i64));
            l.v103 = (l.v101.wrapping_add(376_i64));
            let _ = ((l.v101.wrapping_add(368_i64)), l.v99);
            let _ = ((l.v101.wrapping_add(376_i64)), 0_i64);
            return Some(if (l.v102 != 0_i64) { 267 } else { 272 });
        }
        267 => {
            return Some(if (l.v103 != 0_i64) { 268 } else { 269 });
        }
        268 => {
            let _ = l.v102;
            return Some(269);
        }
        269 => {
            return Some(if ((l.v103.wrapping_add(8_i64)) != 0_i64) { 270 } else { 271 });
        }
        270 => {
            let _ = free(&[l.v102]);
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(if (_InterlockedCompareExchange8(&[(l.v101.wrapping_add(360_i64)), 0_i64, 1_i64]) == 1_i64) { 273 } else { 278 });
        }
        273 => {
            return Some(if (_InterlockedDecrement64(&[l.v101]) != 0_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(282);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(280);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = sub_2095e0(&[(l.v101.wrapping_add(360_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v101]) == 0_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part7(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1b05960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b21be0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = sub_1b05960(&[l.ptr]);
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v104 = l.ptr;
            let _ = sub_1b21be0(&[l.ptr, (((l.a2.wrapping_add(8_i64)).wrapping_add(16_i64)).wrapping_add(16_i64)), ((l.a2.wrapping_add(8_i64)).wrapping_add(24_i64)), ((l.a2.wrapping_add(35_i64)).wrapping_add(24_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 283 } else { 292 });
        }
        283 => {
            l.v125 = malloc(&[4_i64]);
            return Some(if (l.v125 == 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(285);
        }
        285 => {
            let _ = sub_16c986(&[4_i64, 4_i64]);
            return Some(286);
        }
        286 => {
            let _ = (l.v125, 1_i64);
            let _ = ((l.a2.wrapping_add(71_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(72_i64)), 4_i64);
            let _ = ((l.a2.wrapping_add(584_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(75_i64)), 4_i64);
            let _ = ((l.a2.wrapping_add(38_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(78_i64)), 4_i64);
            let _ = ((l.a2.wrapping_add(79_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(80_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(81_i64)), l.v125);
            let _ = ((l.a2.wrapping_add(82_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(166_i64)), 16_i64);
            return Some(287);
        }
        287 => {
            l.v73 = 56_i64;
            l.v126 = malloc(&[56_i64]);
            return Some(if (l.v126 != 0_i64) { 288 } else { 290 });
        }
        288 => {
            l.v74 = l.v126;
            let _ = qmemcpy(&[l.v126, 0_i64, 0_i64, 56_i64]);
            l.v72 = 56_i64;
            return Some(438);
        }
        289 => {
            return Some(290);
        }
        290 => {
            let _ = sub_16c973(&[1_i64, 56_i64]);
            return Some(523);
        }
        291 => {
            return Some(292);
        }
        292 => {
            let _ = qmemcpy(&[(l.a2.wrapping_add(648_i64)), l.v251, 24_i64]);
            let _ = ((l.a2.wrapping_add(632_i64)), (l.v250 as i64));
            l.v105 = (_mm_loadu_si128(&[l.ptr]) as i128);
            l.v106 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            l.v107 = ((l.ptr.wrapping_add(2_i64)) as i128);
            let _ = ((l.a2.wrapping_add(616_i64)), l.v249);
            let _ = ((l.a2.wrapping_add(600_i64)), (l.v107 as i64));
            let _ = ((l.a2.wrapping_add(584_i64)), (l.v106 as i64));
            let _ = ((l.a2.wrapping_add(568_i64)), (l.v105 as i64));
            l.v108 = (l.a2.wrapping_add(73_i64));
            return Some(if ((l.v108 == 0_i64) || (((l.a2.wrapping_add(82_i64)) == 0_i64) || ((l.a2.wrapping_add(79_i64)) == 0_i64))) { 293 } else { 295 });
        }
        293 => {
            return Some(287);
        }
        294 => {
            return Some(295);
        }
        295 => {
            l.v109 = (l.a2.wrapping_add(72_i64));
            l.v110 = (12_i64.wrapping_mul(l.v108));
            l.v111 = 0_i64;
            return Some(296);
        }
        296 => {
            return Some(if (2_i64 != 0_i64) { 297 } else { 568 });
        }
        297 => {
            l.v131 = ((l.v109.wrapping_add(l.v111)) as i32);
            return Some(match (l.v131 as i64) {
                -1_i64 => 299, /* unrecovered variant at 0x2bed40 */
                22_i64 => 301, /* unrecovered variant at 0x2bed40 */
                27_i64 => 303, /* unrecovered variant at 0x2bed40 */
                53_i64 => 305, /* unrecovered variant at 0x2bed40 */
                55_i64 => 307, /* unrecovered variant at 0x2bed40 */
                57_i64 => 309, /* unrecovered variant at 0x2bed40 */
                65_i64 => 311, /* unrecovered variant at 0x2bed40 */
                67_i64 => 313, /* unrecovered variant at 0x2bed40 */
                69_i64 => 315, /* unrecovered variant at 0x2bed40 */
                71_i64 => 317, /* unrecovered variant at 0x2bed40 */
                76_i64 => 323, /* unrecovered variant at 0x2bed40 */
                _ => 564, /* unrecovered default arm at 0x2bed40 */
            });
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(328);
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.v130 = (21_i64 as i32);
            return Some(318);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v130 = (26_i64 as i32);
            return Some(318);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v130 = (52_i64 as i32);
            return Some(318);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v130 = (54_i64 as i32);
            return Some(318);
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v130 = (56_i64 as i32);
            return Some(318);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v130 = (64_i64 as i32);
            return Some(318);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v130 = (66_i64 as i32);
            return Some(318);
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v130 = (68_i64 as i32);
            return Some(318);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v130 = (70_i64 as i32);
            return Some(318);
        }
        318 => {
            return Some(if ((l.v130 as i64) != (l.v131 as i64)) { 319 } else { 321 });
        }
        319 => {
            return Some(328);
        }
        _ => None,
    }
}

// split-helper 9/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part8(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1b06af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b21a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(565);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(if ((l.v109.wrapping_add((l.v111.wrapping_add(8_i64)))) != 1_i64) { 324 } else { 327 });
        }
        324 => {
            l.v132 = (l.v109.wrapping_add(l.v111));
            l.v131 = (76_i64 as i32);
            return Some(325);
        }
        325 => {
            l.v173 = (l.v132.wrapping_add(4_i64));
            let _ = (((l.dest as i64).wrapping_add(0_i64)), (l.v131 as i64));
            let _ = (((l.dest as i64).wrapping_add(4_i64)), l.v173);
            return Some(332);
        }
        326 => {
            return Some(327);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v111 = (l.v111 as i64).wrapping_add(12_i64);
            return Some(if (l.v110 != l.v111) { 329 } else { 331 });
        }
        329 => {
            return Some(296);
        }
        330 => {
            return Some(331);
        }
        331 => {
            let _ = (((l.dest as i64).wrapping_add(0_i64)), -1_i64);
            l.p_dest = l.ptr;
            return Some(332);
        }
        332 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v109.wrapping_add(8_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v109);
            l.v174 = (l.a2.wrapping_add(89_i64));
            let _ = ((l.a2.wrapping_add(180_i64)), (l.p_dest.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(89_i64)), (l.p_dest.wrapping_add(0_i64)));
            l.v175 = sub_1b21a30(&[(((l.a2.wrapping_add(35_i64)).wrapping_add(16_i64)).wrapping_add(136_i64)), ((l.a2.wrapping_add(35_i64)).wrapping_add(24_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v175]) == 0_i64) { 333 } else { 334 });
        }
        333 => {
            let _ = sub_1b06af0(&[l.v175]);
            return Some(334);
        }
        334 => {
            let _ = ((l.a2.wrapping_add(183_i64)), (l.a2.wrapping_add(180_i64)));
            let _ = ((l.a2.wrapping_add(724_i64)), l.v174);
            l.v176 = (l.a2.wrapping_add(81_i64));
            l.v177 = (l.a2.wrapping_add(82_i64));
            l.v178 = 0_i64;
            return Some(335);
        }
        335 => {
            return Some(if (l.v177 != l.v178) { 336 } else { 340 });
        }
        336 => {
            l.v80 = ((if ((l.v176.wrapping_add(0_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v80 as i64) != 0_i64) { 337 } else { 339 });
        }
        337 => {
            let _ = ((l.a2.wrapping_add(184_i64)), 1_i64);
            let _ = (((l.v229 as i64).wrapping_add(0_i64)), 1_i64);
            return Some(343);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(335);
        }
        340 => {
            return Some(if (l.v177 == 0_i64) { 341 } else { 342 });
        }
        341 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(342);
        }
        342 => {
            let _ = (((l.v229 as i64).wrapping_add(0_i64)), l.v176);
            let _ = ((l.a2.wrapping_add(184_i64)), ((l.v229 as i64).wrapping_add(0_i64)));
            return Some(343);
        }
        343 => {
            let _ = (((l.dest as i64).wrapping_add(2_i64)), (l.a2.wrapping_add(180_i64)));
            let _ = (((l.dest as i64).wrapping_add(0_i64)), l.v174);
            l.v179 = (_mm_loadl_epi64(&[(l.a2.wrapping_add(700_i64))]) as i128);
            l.v180 = (_mm_sub_epi32(&[(l.v179 as i64), _mm_cmpeq_epi32(&[0_i64, (l.v179 as i64)])]) as i128);
            l.v181 = ((l.a2.wrapping_add(740_i64)) as i32);
            l.v182 = 0_i64;
            return Some(if ((l.a2.wrapping_add(740_i64)) != 0_i64) { 344 } else { 345 });
        }
        344 => {
            l.v182 = 0_i64;
            return Some(345);
        }
        345 => {
            l.v183 = (l.v182.wrapping_add(((2_i64.wrapping_mul(((l.v181 as i64) ^ 1_i64))).wrapping_add(2_i64))));
            return Some(346);
        }
        346 => {
            l.v184 = (l.v182 as i32);
            l.v185 = 0_i64;
            return Some(347);
        }
        347 => {
            return Some(if ((4_i64.wrapping_mul((l.a2.wrapping_add(79_i64)))) != l.v185) { 348 } else { 352 });
        }
        348 => {
            l.v80 = ((if (((l.a2.wrapping_add(78_i64)).wrapping_add(l.v185)) == (l.v184 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v185 = (l.v185 as i64).wrapping_add(4_i64);
            return Some(if ((l.v80 as i64) != 0_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(354);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(347);
        }
        352 => {
            l.v182 = (l.v182 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v182 != l.v183) { 346 } else { 353 });
        }
        353 => {
            l.v184 = (((l.v181 as i64) ^ 1_i64) as i32);
            return Some(354);
        }
        354 => {
            l.v186 = (l.a2.wrapping_add(177_i64));
            l.v187 = ((l.a2.wrapping_add(181_i64)) as i32);
            l.v188 = 3_i64;
            return Some(if (l.v186 < 3_i64) { 355 } else { 356 });
        }
        355 => {
            l.v188 = l.v186;
            return Some(356);
        }
        356 => {
            l.v189 = (1_i64 as i32);
            return Some(if (l.v186 != 0_i64) { 357 } else { 358 });
        }
        357 => {
            l.v189 = (l.v188 as i32);
            return Some(358);
        }
        358 => {
            l.v80 = ((if ((l.v187 as i64) == (l.a2.wrapping_add(178_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v241 = ((l.v180 as i64) as i128);
            return Some(if (((l.v80 as i64) != 0_i64) && (({ let _ = ({ l.v190 = 4_i64; (l.v190 as i64) }); ((l.v187 as i64) != 76_i64) }) || (((l.a2.wrapping_add(182_i64)) == (l.a2.wrapping_add(179_i64))) && ((l.a2.wrapping_add(183_i64)) == (l.a2.wrapping_add(180_i64)))))) { 359 } else { 360 });
        }
        359 => {
            l.v224 = 0_i64;
            return Some(361);
        }
        _ => None,
    }
}

// split-helper 10/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part9(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a76e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa0070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aab710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b21be0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2b1a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f2d80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3059a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v190 = sub_2f2d80(&[4_i64, 12_i64, l.v188, l.v186, l.v185]);
            l.v191 = ((l.a2.wrapping_add(183_i64)) as i32);
            let _ = (l.v190, (l.a2.wrapping_add(724_i64)));
            let _ = ((l.v190.wrapping_add(8_i64)), (l.v191 as i64));
            l.v224 = 1_i64;
            return Some(361);
        }
        361 => {
            let _ = sub_1b21be0(&[l.ptr, (((l.a2.wrapping_add(8_i64)).wrapping_add(16_i64)).wrapping_add(16_i64)), ((l.a2.wrapping_add(8_i64)).wrapping_add(24_i64)), ((l.a2.wrapping_add(35_i64)).wrapping_add(24_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 362 } else { 373 });
        }
        362 => {
            l.v192 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.v193 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64));
            l.v227 = ((l.v249.wrapping_add(0_i64)) as u64);
            l.v230 = (l.v249.wrapping_add(1_i64));
            l.v228 = (((l.v250 as i64).wrapping_add(1_i64)) as u64);
            l.v194 = (l.v251.wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 363 } else { 364 });
        }
        363 => {
            l.v233 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64));
            let _ = free(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            l.v193 = l.v233;
            return Some(364);
        }
        364 => {
            return Some(if (l.v192 != 0_i64) { 365 } else { 366 });
        }
        365 => {
            let _ = free(&[l.v193]);
            return Some(366);
        }
        366 => {
            l.v195 = (((l.v229 as i64).wrapping_add(0_i64)) as i32);
            return Some(if ((l.v227 as i64) != 0_i64) { 367 } else { 368 });
        }
        367 => {
            let _ = free(&[l.v230]);
            return Some(368);
        }
        368 => {
            return Some(if ((l.v228 as i64) == 0_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(378);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(377);
        }
        372 => {
            return Some(373);
        }
        373 => {
            l.v196 = malloc(&[4_i64]);
            return Some(if (l.v196 == 0_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(285);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v194 = l.v196;
            let _ = (l.v196, 1_i64);
            l.v195 = (((l.v229 as i64).wrapping_add(0_i64)) as i32);
            return Some(377);
        }
        377 => {
            let _ = free(&[l.v194]);
            return Some(378);
        }
        378 => {
            let _ = (l.a2, 16_i64);
            let _ = ((l.a2.wrapping_add(4_i64)), ((l.dest as i64).wrapping_add(0_i64)));
            let _ = ((l.a2.wrapping_add(3_i64)), ((l.dest as i64).wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(4_i64)), 0_i64);
            let _ = _mm_storel_ps(&[(l.a2.wrapping_add(20_i64)), (l.v241 as i64)]);
            let _ = ((l.a2.wrapping_add(7_i64)), (l.v184 as i64));
            let _ = ((l.a2.wrapping_add(8_i64)), (l.v189 as i64));
            let _ = ((l.a2.wrapping_add(9_i64)), (l.v195 as i64));
            let _ = ((l.a2.wrapping_add(5_i64)), l.v224);
            let _ = ((l.a2.wrapping_add(6_i64)), l.v190);
            let _ = ((l.a2.wrapping_add(7_i64)), l.v224);
            let _ = sub_1a76e50(&[l.v247, (l.a2.wrapping_add(67_i64)), l.v193]);
            let _ = sub_1aa0070(&[(l.a2.wrapping_add(4_i64)), (l.a2.wrapping_add(67_i64)), l.a2]);
            l.v29 = sub_1aab710(&[l.v247]);
            let _ = ((l.a2.wrapping_add(93_i64)), l.v29);
            l.v30 = 0_i64;
            let _ = ((l.a2.wrapping_add(94_i64)), 0_i64);
            l.a1 = l.v231;
            l.v3 = (l.v232 as i64);
            return Some(379);
        }
        379 => {
            let _ = ({ let _ = l.ptr; ({ let _ = l.v29; l.v3 }) });
            l.v34 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -2_i64) { 380 } else { 382 });
        }
        380 => {
            let _ = (l.a1, -3_i64);
            l.result = (4_i64 as i8);
            return Some(562);
        }
        381 => {
            return Some(382);
        }
        382 => {
            let _ = ((l.v232 as i64), l.v3);
            l.v231 = l.a1;
            l.v279 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64));
            l.v278 = (_mm_loadu_si128(&[((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64))]) as i128);
            l.v277 = ((l.ptr.wrapping_add(8_i64)) as i128);
            l.v41 = (l.a2.wrapping_add(93_i64));
            l.v42 = (l.a2.wrapping_add(94_i64));
            return Some(if (l.v42 != 0_i64) { 383 } else { 384 });
        }
        383 => {
            let _ = (l.a2.wrapping_add(93_i64));
            return Some(384);
        }
        384 => {
            return Some(if ((l.v42.wrapping_add(8_i64)) != 0_i64) { 385 } else { 386 });
        }
        385 => {
            let _ = free(&[l.v41]);
            return Some(386);
        }
        386 => {
            return Some(if (l.v34 == -1_i64) { 387 } else { 389 });
        }
        387 => {
            return Some(498);
        }
        388 => {
            return Some(389);
        }
        389 => {
            let _ = ((l.a2.wrapping_add(93_i64)), l.v34);
            let _ = ((l.a2.wrapping_add(98_i64)), l.v279);
            l.v43 = ((l.v277 as i64) as i128);
            let _ = ((l.a2.wrapping_add(48_i64)), _mm_load_si128(&[(l.v278 as i64)]));
            let _ = ((l.a2.wrapping_add(47_i64)), (l.v43 as i64));
            return Some(if ((l.a2 & 1_i64) == 0_i64) { 390 } else { 401 });
        }
        390 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if (l.v34 != 0_i64) { 391 } else { 392 });
        }
        391 => {
            l.v123 = (l.a2.wrapping_add(97_i64));
            l.v124 = (l.a2.wrapping_add(98_i64));
            return Some(393);
        }
        392 => {
            l.v123 = 0_i64;
            l.v124 = 13_i64;
            return Some(393);
        }
        393 => {
            return Some(if (sub_3059a0(&[l.ptr, l.v123, l.v124]) != 0_i64) { 394 } else { 396 });
        }
        394 => {
            return Some(395);
        }
        395 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v226 as i64), 0_i64, 0_i64]);
            return Some(396);
        }
        396 => {
            l.v74 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v73 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            l.v72 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            let _ = sub_2b1a80(&[(l.a2.wrapping_add(744_i64))]);
            return Some(if ((l.a2.wrapping_add(5_i64)) != 0_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(552);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(438);
        }
        _ => None,
    }
}

// split-helper 11/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part10(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a76e50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa0070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aab710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2b1a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3059a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(if (0_i64 > 1_i64) { 402 } else { 407 });
        }
        402 => {
            let _ = (((l.dest as i64).wrapping_add(0_i64)), (l.a2.wrapping_add(744_i64)));
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v249.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v249.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v250 as i64), 11_i64);
            let _ = ((l.v251.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v251.wrapping_add(1_i64)), (l.dest as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 33673537_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 24_i64);
            let _ = (((l.v250 as i64).wrapping_add(1_i64)), 3504693313537_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 403 } else { 404 });
        }
        403 => {
            let _ = (0_i64, 0_i64);
            return Some(404);
        }
        404 => {
            l.v45 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 405 } else { 406 });
        }
        405 => {
            l.v45 = 0_i64;
            return Some(406);
        }
        406 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v45, l.ptr]); 0_i64 });
            return Some(407);
        }
        407 => {
            let _ = (l.a2, 16_i64);
            l.v46 = (l.a2.wrapping_add(69_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v46.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 408 } else { 409 });
        }
        408 => {
            let _ = sub_220730(&[(l.v46.wrapping_add(16_i64))]);
            return Some(409);
        }
        409 => {
            l.a1 = l.v231;
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 410 } else { 411 });
        }
        410 => {
            l.v47 = ((0_i64 ^ 1_i64) as i8);
            return Some(412);
        }
        411 => {
            l.v47 = (0_i64 as i8);
            return Some(412);
        }
        412 => {
            l.v48 = (l.v46.wrapping_add(24_i64));
            l.v49 = (l.v46.wrapping_add(32_i64));
            let _ = ((l.v46.wrapping_add(24_i64)), -1_i64);
            return Some(if ((l.v48.wrapping_sub(1_i64)) <= -3_i64) { 413 } else { 414 });
        }
        413 => {
            let _ = free(&[l.v49]);
            return Some(414);
        }
        414 => {
            return Some(if (((l.v47 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v49]) == 0_i64))) { 415 } else { 416 });
        }
        415 => {
            let _ = ((l.v46.wrapping_add(20_i64)), 1_i64);
            return Some(416);
        }
        416 => {
            return Some(if (_InterlockedExchange(&[(l.v46.wrapping_add(16_i64)), 0_i64]) == 2_i64) { 417 } else { 418 });
        }
        417 => {
            let _ = syscall(&[202_i64, (l.v46.wrapping_add(16_i64)), 129_i64, 1_i64]);
            return Some(418);
        }
        418 => {
            let _ = sub_1a76e50(&[l.v234, (l.a2.wrapping_add(67_i64)), l.v31]);
            let _ = sub_1aa0070(&[(l.a2.wrapping_add(4_i64)), (l.a2.wrapping_add(67_i64)), l.a2]);
            l.v25 = sub_1aab710(&[l.v234]);
            let _ = ((l.a2.wrapping_add(99_i64)), l.v25);
            l.v26 = 0_i64;
            let _ = ((l.a2.wrapping_add(100_i64)), 0_i64);
            l.v3 = (l.v232 as i64);
            return Some(419);
        }
        419 => {
            let _ = ({ let _ = l.ptr; ({ let _ = l.v25; l.v3 }) });
            l.v27 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -2_i64) { 420 } else { 561 });
        }
        420 => {
            l.v231 = l.a1;
            l.v282 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64));
            l.v281 = (_mm_loadu_si128(&[((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64))]) as i128);
            l.v280 = ((l.ptr.wrapping_add(8_i64)) as i128);
            l.v38 = (l.a2.wrapping_add(99_i64));
            l.v39 = (l.a2.wrapping_add(100_i64));
            return Some(if (l.v39 != 0_i64) { 421 } else { 422 });
        }
        421 => {
            let _ = (l.a2.wrapping_add(99_i64));
            return Some(422);
        }
        422 => {
            return Some(if ((l.v39.wrapping_add(8_i64)) != 0_i64) { 423 } else { 424 });
        }
        423 => {
            let _ = free(&[l.v38]);
            return Some(424);
        }
        424 => {
            return Some(if (l.v27 != -1_i64) { 425 } else { 497 });
        }
        425 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v27);
            l.v40 = (_mm_load_si128(&[(l.v281 as i64)]) as i128);
            let _ = ((l.ptr.wrapping_add(8_i64)), (l.v280 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(8_i64)), (l.v40 as i64));
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v282);
            let _ = (((l.dest as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v265 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v27 == 2_i64) || (l.v27 == 1_i64)) { 426 } else { 430 });
        }
        426 => {
            return Some(if (sub_3059a0(&[(l.dest as i64), ((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64))]) != 0_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(395);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(434);
        }
        430 => {
            return Some(if (sub_3059a0(&[(l.dest as i64), 0_i64, 13_i64]) != 0_i64) { 431 } else { 433 });
        }
        431 => {
            return Some(395);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v74 = ((l.dest as i64).wrapping_add(1_i64));
            l.v73 = ((l.dest as i64).wrapping_add(0_i64));
            l.v72 = ((l.v265 as i64).wrapping_add(0_i64));
            let _ = sub_2b1a80(&[l.ptr]);
            let _ = sub_2b1a80(&[(l.a2.wrapping_add(744_i64))]);
            return Some(if ((l.a2.wrapping_add(5_i64)) != 0_i64) { 435 } else { 437 });
        }
        435 => {
            return Some(552);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(if ((l.a2.wrapping_add(71_i64)) != 0_i64) { 439 } else { 440 });
        }
        439 => {
            let _ = free(&[(l.a2.wrapping_add(72_i64))]);
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part11(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cd550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9e670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9e8e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4e1a7a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(if ((l.a2.wrapping_add(74_i64)) != 0_i64) { 441 } else { 442 });
        }
        441 => {
            let _ = free(&[(l.a2.wrapping_add(75_i64))]);
            return Some(442);
        }
        442 => {
            return Some(if ((l.a2.wrapping_add(77_i64)) != 0_i64) { 443 } else { 444 });
        }
        443 => {
            let _ = free(&[(l.a2.wrapping_add(78_i64))]);
            return Some(444);
        }
        444 => {
            return Some(if ((l.a2.wrapping_add(80_i64)) != 0_i64) { 445 } else { 446 });
        }
        445 => {
            let _ = free(&[(l.a2.wrapping_add(81_i64))]);
            return Some(446);
        }
        446 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(70_i64))]) != 0_i64) { 447 } else { 455 });
        }
        447 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(69_i64))]) != 0_i64) { 448 } else { 454 });
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(68_i64))]) == 0_i64) { 450 } else { 452 });
        }
        450 => {
            return Some(461);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(467);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(459);
        }
        455 => {
            let _ = sub_4e1a7a(&[(l.a2.wrapping_add(70_i64)), l.v33, l.v31, l.v113]);
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(69_i64))]) != 0_i64) { 456 } else { 458 });
        }
        456 => {
            return Some(449);
        }
        457 => {
            return Some(458);
        }
        458 => {
            return Some(459);
        }
        459 => {
            let _ = sub_13cd550(&[(l.a2.wrapping_add(69_i64))]);
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(68_i64))]) == 0_i64) { 460 } else { 466 });
        }
        460 => {
            return Some(461);
        }
        461 => {
            let _ = sub_1a9e8e0(&[(l.a2.wrapping_add(68_i64))]);
            l.v68 = (44_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(67_i64))]) != 0_i64) { 462 } else { 464 });
        }
        462 => {
            return Some(469);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(475);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v68 = (44_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(67_i64))]) != 0_i64) { 468 } else { 474 });
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(8_i64))]) == 0_i64) { 470 } else { 472 });
        }
        470 => {
            return Some(204);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(479);
        }
        473 => {
            return Some(474);
        }
        474 => {
            return Some(475);
        }
        475 => {
            let _ = sub_1a9e670(&[(l.a2.wrapping_add(67_i64))]);
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(8_i64))]) == 0_i64) { 476 } else { 478 });
        }
        476 => {
            return Some(204);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(if ((l.a2.wrapping_add(15_i64)) <= 0_i64) { 480 } else { 494 });
        }
        _ => None,
    }
}

// split-helper 13/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part12(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cd550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1aabe40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b05960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b0c990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2b1a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_59b4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_733bf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            l.v75 = (l.a2.wrapping_add(18_i64));
            return Some(if (l.v75 != 0_i64) { 482 } else { 487 });
        }
        482 => {
            l.v232 = ((((((l.v232 as i64) >> 8) << 8) | (((l.v68 as i64) as u8) as i64))) as i128);
            l.v76 = l.v74;
            l.v77 = l.v73;
            l.v78 = l.v72;
            l.v79 = (l.a2.wrapping_add(19_i64));
            return Some(if (l.v79 != 0_i64) { 483 } else { 484 });
        }
        483 => {
            let _ = l.v75;
            return Some(484);
        }
        484 => {
            l.v80 = ((if ((l.v79.wrapping_add(8_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v72 = l.v78;
            l.v73 = l.v77;
            l.v74 = l.v76;
            l.v68 = ((l.v232 as i64) as i8);
            return Some(if (!((l.v80 as i64) != 0_i64)) { 485 } else { 486 });
        }
        485 => {
            let _ = free(&[l.v75]);
            return Some(486);
        }
        486 => {
            return Some(487);
        }
        487 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(35_i64))]) == 0_i64) { 488 } else { 489 });
        }
        488 => {
            let _ = sub_1aabe40(&[(l.a2.wrapping_add(35_i64))]);
            return Some(489);
        }
        489 => {
            l.v81 = -2_i64;
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(34_i64))]) == 0_i64) { 490 } else { 491 });
        }
        490 => {
            let _ = sub_59b4a0(&[(l.a2.wrapping_add(34_i64))]);
            return Some(491);
        }
        491 => {
            return Some(492);
        }
        492 => {
            l.v82 = l.v231;
            let _ = (l.v231, l.v81);
            let _ = ((l.v82.wrapping_add(8_i64)), (l.v68 as i64));
            l.v83 = ((l.v287.wrapping_add(3_i64)) as i32);
            let _ = ((l.v82.wrapping_add(9_i64)), l.v287);
            let _ = ((l.v82.wrapping_add(3_i64)), (l.v83 as i64));
            let _ = ((l.v82.wrapping_add(2_i64)), l.v73);
            let _ = ((l.v82.wrapping_add(3_i64)), l.v74);
            let _ = ((l.v82.wrapping_add(4_i64)), l.v72);
            let _ = memcpy(&[(l.v82.wrapping_add(5_i64)), (l.v289.wrapping_add(8_i64)), 1016_i64]);
            l.result = (1_i64 as i8);
            return Some(562);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(495);
        }
        495 => {
            let _ = free(&[(l.a2.wrapping_add(16_i64))]);
            return Some(481);
        }
        496 => {
            return Some(497);
        }
        497 => {
            let _ = sub_2b1a80(&[(l.a2.wrapping_add(744_i64))]);
            return Some(498);
        }
        498 => {
            l.v112 = (l.a2.wrapping_add(69_i64));
            l.v104 = (l.v112.wrapping_add(1_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v112.wrapping_add(1_i64)), 1_i64, 0_i64]) != 0_i64) { 499 } else { 500 });
        }
        499 => {
            let _ = sub_220730(&[(l.v112.wrapping_add(1_i64))]);
            return Some(500);
        }
        500 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 501 } else { 535 });
        }
        501 => {
            l.v197 = (sub_220540(&[l.v32]) as i8);
            l.v31 = ((l.v112.wrapping_add(1_i64)).wrapping_add(4_i64));
            l.v198 = ((l.v112.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.v74 = ((l.v112.wrapping_add(2_i64)).wrapping_add(0_i64));
            l.v72 = ((l.v112.wrapping_add(2_i64)).wrapping_add(1_i64));
            let _ = (((l.v112.wrapping_add(1_i64)).wrapping_add(1_i64)), -1_i64);
            return Some(if (l.v198 != -1_i64) { 502 } else { 507 });
        }
        502 => {
            l.v115 = l.v198;
            l.v113 = l.v31;
            return Some(if ((l.v197 as i64) == 0_i64) { 503 } else { 505 });
        }
        503 => {
            return Some(542);
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(537);
        }
        506 => {
            return Some(507);
        }
        507 => {
            l.v113 = ((l.v112.wrapping_add(1_i64)).wrapping_add(4_i64));
            return Some(if ((l.v197 as i64) == 0_i64) { 508 } else { 534 });
        }
        508 => {
            return Some(509);
        }
        509 => {
            return Some(if (_InterlockedExchange(&[({ let _ = l.v104; 0_i64 })]) == 2_i64) { 510 } else { 528 });
        }
        510 => {
            let _ = syscall(&[202_i64, l.v104, 129_i64, 1_i64]);
            return Some(if (0_i64 <= 2_i64) { 511 } else { 527 });
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v200 = sub_1b0c990(&[(((l.a2.wrapping_add(67_i64)).wrapping_add(16_i64)).wrapping_add(176_i64)), ((l.a2.wrapping_add(67_i64)).wrapping_add(24_i64))]);
            let _ = (((l.dest as i64).wrapping_add(0_i64)), l.v200);
            let _ = memcpy(&[l.ptr, (l.v200.wrapping_add(86_i64)), 248_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v200]) == 0_i64) { 513 } else { 514 });
        }
        513 => {
            let _ = sub_1b05960(&[(l.dest as i64)]);
            return Some(514);
        }
        514 => {
            l.v232 = ((l.a2.wrapping_add(17_i64)) as i128);
            l.v229 = ((l.a2.wrapping_add(536_i64)) as i128);
            l.v201 = malloc(&[112_i64]);
            return Some(if (l.v201 == 0_i64) { 515 } else { 516 });
        }
        515 => {
            let _ = sub_16c986(&[8_i64, 112_i64]);
            return Some(516);
        }
        516 => {
            l.v202 = l.v201;
            let _ = ((l.v201.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v201.wrapping_add(1_i64)), 1_i64);
            l.v203 = (_mm_loadu_si128(&[(l.a2.wrapping_add(5_i64))]) as i128);
            l.v204 = ((l.a2.wrapping_add(6_i64)) as i128);
            l.v205 = ((l.a2.wrapping_add(7_i64)) as i128);
            let _ = ((l.v201.wrapping_add(1_i64)), (l.a2.wrapping_add(4_i64)));
            let _ = ((l.v201.wrapping_add(2_i64)), (l.v203 as i64));
            let _ = ((l.v201.wrapping_add(3_i64)), (l.v204 as i64));
            let _ = ((l.v201.wrapping_add(4_i64)), (l.v205 as i64));
            let _ = ((l.v201.wrapping_add(5_i64)), (l.a2.wrapping_add(8_i64)));
            let _ = ((l.v201.wrapping_add(6_i64)), (l.a2.wrapping_add(9_i64)));
            l.v206 = ((l.a2.wrapping_add(741_i64)) as i8);
            l.v241 = ((l.a2.wrapping_add(16_i64)) as i128);
            l.v207 = malloc(&[24_i64]);
            return Some(if (l.v207 != 0_i64) { 517 } else { 525 });
        }
        517 => {
            l.v208 = l.v207;
            let _ = (l.v207, 1_i64);
            let _ = ((l.v207.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v207.wrapping_add(4_i64)), 0_i64);
            l.v209 = malloc(&[32_i64]);
            return Some(if (l.v209 != 0_i64) { 518 } else { 522 });
        }
        518 => {
            l.v210 = l.v209;
            l.v295 = (0_i64 as i128);
            l.v211 = ((l.a2.wrapping_add(740_i64)) as u32);
            l.v225 = (l.a2.wrapping_add(70_i64));
            l.v302 = ((l.v232 as i64) as i128);
            l.v303 = ((l.v229 as i64) as i128);
            l.v304 = l.v202;
            l.v212 = (l.a2 as i128);
            l.v213 = ((l.a2.wrapping_add(1_i64)) as i128);
            l.v214 = ((l.a2.wrapping_add(2_i64)) as i128);
            l.v299 = ((l.a2.wrapping_add(3_i64)) as i128);
            l.v298 = ((l.v214 as i64) as i128);
            l.v297 = ((l.v213 as i64) as i128);
            l.v296 = ((l.v212 as i64) as i128);
            l.v310 = ((l.a2.wrapping_add(180_i64)) as i32);
            l.v309 = (l.a2.wrapping_add(89_i64));
            l.v312 = ((l.a2.wrapping_add(183_i64)) as i32);
            l.v311 = (l.a2.wrapping_add(724_i64));
            l.v215 = (_mm_loadu_si128(&[(l.a2.wrapping_add(584_i64))]) as i128);
            l.v216 = ((l.a2.wrapping_add(600_i64)) as i128);
            l.v217 = ((l.a2.wrapping_add(616_i64)) as i128);
            l.v288 = ((l.a2.wrapping_add(568_i64)) as i128);
            let _ = (l.v289, (l.v215 as i64));
            let _ = ((l.v289.wrapping_add(16_i64)), (l.v216 as i64));
            let _ = ((l.v289.wrapping_add(32_i64)), (l.v217 as i64));
            l.v290 = ((l.a2.wrapping_add(632_i64)) as i128);
            l.v291 = ((l.a2.wrapping_add(648_i64)) as i128);
            l.v292 = (l.a2.wrapping_add(83_i64));
            l.v317 = ((l.v206 as i64) as i8);
            let _ = memcpy(&[l.v307, l.ptr, 0_i64]);
            l.v308 = ((l.v241 as i64) as i128);
            l.v314 = (0_i64 as i16);
            l.v301 = (-1_i64 as i32);
            l.v305 = l.v208;
            l.v313 = (3_i64 as i32);
            l.v293 = 4_i64;
            l.v294 = l.v210;
            l.v285 = -1_i64;
            l.v315 = ((l.v211 as i64) as i8);
            l.v300 = (-1_i64 as i32);
            l.v316 = (0_i64 as i8);
            l.v306 = l.v225;
            let _ = sub_733bf0(&[l.v285, (l.v211 as i64)]);
            l.v81 = l.v285;
            l.v68 = ((l.v286 as i64) as i8);
            l.v74 = ((l.v288 as i64).wrapping_add(1_i64));
            l.v73 = (l.v288 as i64);
            l.v72 = l.v289;
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(69_i64))]) == 0_i64) { 519 } else { 520 });
        }
        519 => {
            let _ = sub_13cd550(&[(l.a2.wrapping_add(69_i64))]);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part13(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1a9eb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_287700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_29f890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(492);
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(523);
        }
        523 => {
            let _ = sub_16c973(&[8_i64, 32_i64]);
            return Some(131);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return Some(526);
        }
        526 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(527);
        }
        527 => {
            return Some(532);
        }
        528 => {
            return Some(if (0_i64 <= 2_i64) { 529 } else { 531 });
        }
        529 => {
            return Some(512);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            let _ = sub_1a9eb60(&[l.ptr, ((l.a2.wrapping_add(35_i64)).wrapping_add(16_i64)), ((l.a2.wrapping_add(35_i64)).wrapping_add(24_i64)), l.v113]);
            let _ = ((((l.v276.wrapping_add(0_i64)) as u32) as i64), l.a2);
            let _ = (((l.dest as i64).wrapping_add(0_i64)), (l.a2.wrapping_add(741_i64)));
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v265 as i64).wrapping_add(0_i64)), l.ptr);
            let _ = (((l.v265 as i64).wrapping_add(1_i64)), 0_i64);
            l.v266 = (l.a2.wrapping_add(712_i64));
            let _ = (0_i64, 0_i64);
            l.v268 = (l.a2.wrapping_add(28_i64));
            let _ = (0_i64, 0_i64);
            l.v270 = (l.a2.wrapping_add(20_i64));
            let _ = (0_i64, 0_i64);
            l.v272 = (l.a2.wrapping_add(24_i64));
            let _ = (0_i64, 0_i64);
            l.v274 = l.v276;
            let _ = (0_i64, 0_i64);
            let _ = (l.v234, 0_i64);
            let _ = ((l.v234.wrapping_add(8_i64)), 11_i64);
            let _ = ((l.v234.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v234.wrapping_add(24_i64)), 11_i64);
            let _ = ((l.v234.wrapping_add(32_i64)), 0_i64);
            let _ = sub_287700(&[0_i64, (l.dest as i64), 3_i64, l.v234]);
            let _ = sub_29f890(&[l.ptr]);
            return Some(512);
        }
        533 => {
            return Some(534);
        }
        534 => {
            return Some(555);
        }
        535 => {
            l.v113 = ((l.v112.wrapping_add(1_i64)).wrapping_add(4_i64));
            l.v114 = ((l.v112.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.v74 = ((l.v112.wrapping_add(2_i64)).wrapping_add(0_i64));
            l.v72 = ((l.v112.wrapping_add(2_i64)).wrapping_add(1_i64));
            let _ = (((l.v112.wrapping_add(1_i64)).wrapping_add(1_i64)), -1_i64);
            l.v115 = l.v114;
            return Some(if (l.v114 != -1_i64) { 536 } else { 554 });
        }
        536 => {
            return Some(537);
        }
        537 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 538 } else { 541 });
        }
        538 => {
            l.v199 = l.v113;
            return Some(if (sub_220540(&[l.v32]) == 0_i64) { 539 } else { 540 });
        }
        539 => {
            let _ = (l.v199, 1_i64);
            return Some(540);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(542);
        }
        542 => {
            return Some(if (_InterlockedExchange(&[({ let _ = l.v104; 0_i64 })]) == 2_i64) { 543 } else { 547 });
        }
        543 => {
            let _ = syscall(&[202_i64, l.v104, 129_i64, 1_i64]);
            l.v73 = l.v115;
            return Some(if ((l.a2.wrapping_add(5_i64)) == 0_i64) { 544 } else { 546 });
        }
        544 => {
            return Some(438);
        }
        545 => {
            return Some(546);
        }
        546 => {
            return Some(551);
        }
        547 => {
            l.v73 = l.v115;
            return Some(if ((l.a2.wrapping_add(5_i64)) == 0_i64) { 548 } else { 550 });
        }
        548 => {
            return Some(438);
        }
        549 => {
            return Some(550);
        }
        550 => {
            return Some(551);
        }
        551 => {
            return Some(552);
        }
        552 => {
            let _ = free(&[(l.a2.wrapping_add(6_i64))]);
            return Some(438);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 556 } else { 559 });
        }
        556 => {
            l.v218 = l.v113;
            return Some(if (sub_220540(&[l.v32]) == 0_i64) { 557 } else { 558 });
        }
        557 => {
            let _ = (l.v218, 1_i64);
            return Some(558);
        }
        558 => {
            return Some(559);
        }
        559 => {
            return Some(509);
        }
        _ => None,
    }
}

// split-helper 15/15 | addr=0x2bed40 | source=crates/kr-app/src/gpu.rs:832 | blocks=560..584
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2bed40_part14(l: &mut Locals2BED40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            let _ = (l.a1, -3_i64);
            l.result = (5_i64 as i8);
            return Some(562);
        }
        562 => {
            let _ = ((l.a2.wrapping_add(742_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(565);
        }
        565 => {
            l.v132 = (l.v109.wrapping_add(l.v111));
            return Some(325);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(296);
        }
        568 => {
            return Some(569);
        }
        569 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(570);
        }
        570 => {
            return Some(248);
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v35 = (l.a2.wrapping_add(68_i64));
            return Some(if ((l.a2.wrapping_add(1088_i64)) == 0_i64) { 573 } else { 575 });
        }
        573 => {
            return Some(191);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(if ((l.a2.wrapping_add(1088_i64)) != 3_i64) { 576 } else { 577 });
        }
        576 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(577);
        }
        577 => {
            l.v36 = (l.a2.wrapping_add(134_i64));
            l.v37 = (l.a2.wrapping_add(135_i64));
            return Some(192);
        }
        578 => {
            return Some(579);
        }
        579 => {
            l.v29 = (l.a2.wrapping_add(93_i64));
            l.v30 = (l.a2.wrapping_add(94_i64));
            return Some(379);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v25 = (l.a2.wrapping_add(99_i64));
            l.v26 = (l.a2.wrapping_add(100_i64));
            return Some(419);
        }
        582 => {
            return Some(583);
        }
        583 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2bed40 | size=11215B | source=crates/kr-app/src/gpu.rs:832
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_2bed40(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals2BED40 {
        a1,
        a2,
        a3,
        dest: 0_i128,
        p_dest: 0_i64,
        ptr: 0_i64,
        result: 0_i8,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i32,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i128,
        v120: 0_i64,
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
        v130: 0_i32,
        v131: 0_i32,
        v132: 0_i64,
        v133: 0_i32,
        v135: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_u64,
        v140: 0_u64,
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_u64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_u64,
        v156: 0_i64,
        v157: false,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_u64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_u128,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i128,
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
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i32,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i32,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i32,
        v188: 0_i64,
        v189: 0_i32,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i32,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i32,
        v196: 0_i64,
        v197: 0_i8,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0_i128,
        v206: 0_i8,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_u32,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i8,
        v227: 0_u64,
        v228: 0_u64,
        v229: 0_i128,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i128,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i128,
        v242: 0_i32,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v247: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i128,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i32,
        v255: 0_i128,
        v256: 0_i128,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i32,
        v261: 0_i8,
        v262: 0_i8,
        v263: 0_i8,
        v265: 0_i128,
        v266: 0_i64,
        v268: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v272: 0_i64,
        v274: 0_i64,
        v276: 0_i64,
        v277: 0_i128,
        v278: 0_i128,
        v279: 0_i64,
        v280: 0_i128,
        v281: 0_i128,
        v282: 0_i64,
        v283: 0_i128,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i8,
        v287: 0_i64,
        v288: 0_i128,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i128,
        v291: 0_i128,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i128,
        v296: 0_i128,
        v297: 0_i128,
        v298: 0_i128,
        v299: 0_i128,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i32,
        v301: 0_i32,
        v302: 0_i128,
        v303: 0_i128,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i128,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i32,
        v311: 0_i64,
        v312: 0_i32,
        v313: 0_i32,
        v314: 0_i16,
        v315: 0_i8,
        v316: 0_i8,
        v317: 0_i8,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i128,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i128,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i8,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u32,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0_u64,
        v6: 0_i64,
        v60: 0_u64,
        v61: 0_i8,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i32,
        v67: 0_i128,
        v68: 0_i8,
        v69: 0_i64,
        v7: 0_i128,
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
        v80: false,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i32,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i8,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2bed40_part0(&mut l, _pc),
            1 => sub_2bed40_part1(&mut l, _pc),
            2 => sub_2bed40_part2(&mut l, _pc),
            3 => sub_2bed40_part3(&mut l, _pc),
            4 => sub_2bed40_part4(&mut l, _pc),
            5 => sub_2bed40_part5(&mut l, _pc),
            6 => sub_2bed40_part6(&mut l, _pc),
            7 => sub_2bed40_part7(&mut l, _pc),
            8 => sub_2bed40_part8(&mut l, _pc),
            9 => sub_2bed40_part9(&mut l, _pc),
            10 => sub_2bed40_part10(&mut l, _pc),
            11 => sub_2bed40_part11(&mut l, _pc),
            12 => sub_2bed40_part12(&mut l, _pc),
            13 => sub_2bed40_part13(&mut l, _pc),
            14 => sub_2bed40_part14(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=745 | chunks=19
#[allow(dead_code)]
struct Locals2CD850 {
    a1: i64,
    ptr: i64,
    v1: i64,
    v10: u64,
    v100: u64,
    v101: u64,
    v102: i64,
    v104: i64,
    v105: u32,
    v106: u32,
    v107: i64,
    v108: i64,
    v109: i8,
    v11: i64,
    v110: i8,
    v111: i64,
    v112: i64,
    v113: i8,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: u64,
    v121: i64,
    v122: i64,
    v123: f64,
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
    v135: u64,
    v136: i64,
    v137: u64,
    v138: u64,
    v139: i64,
    v14: f64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: u64,
    v148: i64,
    v149: u64,
    v15: i32,
    v150: u64,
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
    v161: u64,
    v162: i64,
    v163: i64,
    v164: f64,
    v165: f64,
    v166: f64,
    v167: f64,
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
    v178: u64,
    v179: i64,
    v18: i64,
    v180: f64,
    v181: f64,
    v182: f64,
    v183: f64,
    v184: i64,
    v185: i64,
    v186: f64,
    v187: i32,
    v188: i64,
    v189: i64,
    v19: i128,
    v190: i64,
    v191: i64,
    v192: u64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i32,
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
    v209: f64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: f64,
    v213: i8,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i32,
    v22: i64,
    v220: i64,
    v221: f64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: u64,
    v226: u64,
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
    v236: u64,
    v237: u64,
    v238: u64,
    v239: i64,
    v24: i32,
    v240: u64,
    v241: i64,
    v242: i64,
    v243: i8,
    v244: i8,
    v245: i64,
    v246: i8,
    v247: i8,
    v248: u64,
    v249: i64,
    v25: i8,
    v250: i64,
    v251: i32,
    v252: f64,
    v253: u8,
    v254: i128,
    v255: i8,
    v256: i128,
    v257: i8,
    v258: i64,
    v259: f64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: f64,
    v263: i64,
    v264: f64,
    v265: f64,
    v266: f64,
    v267: f64,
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
    v278: i64,
    v279: i128,
    v28: i8,
    v280: i128,
    v283: i128,
    v284: i64,
    v285: i32,
    v286: i64,
    v288: i128,
    v289: i64,
    v29: u32,
    v290: i64,
    v291: u32,
    v292: i64,
    v293: u64,
    v294: i64,
    v295: i64,
    v296: i32,
    v297: i64,
    v298: i32,
    v299: i64,
    v3: i64,
    v30: u64,
    v300: i32,
    v301: i64,
    v302: i32,
    v304: u32,
    v305: u32,
    v306: i64,
    v307: u32,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i32,
    v317: f64,
    v318: i32,
    v319: i64,
    v32: f64,
    v320: i32,
    v321: i32,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i32,
    v329: i64,
    v33: u64,
    v330: i32,
    v331: i64,
    v332: i32,
    v333: i32,
    v334: i64,
    v335: i64,
    v336: i8,
    v337: i8,
    v338: i64,
    v339: i64,
    v34: u64,
    v340: i128,
    v341: i64,
    v342: i64,
    v343: i32,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i32,
    v348: i32,
    v349: u32,
    v35: u64,
    v350: u32,
    v351: i32,
    v353: i64,
    v354: i32,
    v355: i64,
    v356: i32,
    v357: i64,
    v358: i32,
    v359: i64,
    v36: f64,
    v360: i32,
    v361: i64,
    v362: i32,
    v363: i64,
    v364: i32,
    v365: i64,
    v366: i32,
    v367: i128,
    v368: i64,
    v37: i64,
    v38: i64,
    v39: f64,
    v40: i64,
    v41: u64,
    v42: i64,
    v43: u64,
    v44: i64,
    v45: i64,
    v46: bool,
    v47: i64,
    v48: i64,
    v49: i64,
    v51: i64,
    v53: i64,
    v54: i64,
    v55: i32,
    v56: i32,
    v57: f64,
    v58: i128,
    v59: f64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i32,
    v63: i32,
    v64: i32,
    v65: i64,
    v66: i64,
    v67: i128,
    v68: i32,
    v69: i128,
    v7: i64,
    v70: i128,
    v71: i64,
    v72: u32,
    v73: u32,
    v74: i64,
    v75: u128,
    v76: i32,
    v77: i64,
    v78: i64,
    v79: i32,
    v8: i32,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: f64,
    v85: u64,
    v86: u64,
    v87: u64,
    v88: i64,
    v9: bool,
    v90: i64,
    v91: u8,
    v92: i64,
    v93: i64,
    v94: i32,
    v95: f64,
    v96: i128,
    v97: f64,
    v98: i64,
    v99: f64,
    _ret: i8,
}

// split-helper 1/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part0(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_735770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7358a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v277;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m256i rem;
            // __m256i v303;
            // __m256i v311;
            // __m256i v352;
            return Some(if ((l.a1.wrapping_add(87056_i64)) == -2_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v6 = (l.a1.wrapping_add(87056_i64));
            return Some(if (sub_735770(&[(l.a1.wrapping_add(87056_i64))]) != 0_i64) { 4 } else { 8 });
        }
        4 => {
            let _ = sub_7358a0(&[l.v6]);
            return Some(if ((l.a1.wrapping_add(88100_i64)) == 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(10);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(276);
        }
        8 => {
            return Some(if ((l.a1.wrapping_add(88100_i64)) == 0_i64) { 9 } else { 275 });
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(if ((l.a1.wrapping_add(88103_i64)) != 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(280);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v354 = ((l.a1.wrapping_add(88092_i64)) as i32);
            l.v353 = (l.a1.wrapping_add(88084_i64));
            return Some(if ((l.a1.wrapping_add(87708_i64)) != -1_i64) { 15 } else { 151 });
        }
        15 => {
            l.v26 = (0_i64.wrapping_add(l.a1));
            l.v27 = (l.v26.wrapping_add(16_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v26.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 16 } else { 24 });
        }
        16 => {
            let _ = sub_220730(&[(l.v26.wrapping_add(16_i64))]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 17 } else { 23 });
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v28 = (0_i64 as i8);
            return Some(if ((l.v26.wrapping_add(355_i64)) == 1_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(30);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(89);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(28);
        }
        24 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(18);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v28 = ((sub_220540(&[l.v7]) ^ 1_i64) as i8);
            return Some(if ((l.v26.wrapping_add(355_i64)) == 1_i64) { 29 } else { 88 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((l.v26.wrapping_add(353_i64)) != 0_i64) { 31 } else { 85 });
        }
        31 => {
            l.v29 = (((l.a1.wrapping_add(87744_i64)).wrapping_add(1_i64)) as u32);
            let _ = ((l.a1.wrapping_add(87744_i64)), (l.v29 as i64));
            return Some(if ((l.v29 as i64) >= 3_i64) { 32 } else { 84 });
        }
        32 => {
            l.v255 = ((l.v28 as i64) as i8);
            let _ = ((l.v272.wrapping_add(0_i64)), (if ((l.v26.wrapping_add(260_i64)) != -1_i64) { 1_i64 } else { 0_i64 }));
            l.v30 = ((l.v26.wrapping_add(84_i64)) as u64);
            let _ = (l.v310, (l.v26.wrapping_add(312_i64)));
            let _ = ((l.v310.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(16_i64)), (l.v26.wrapping_add(320_i64)));
            let _ = ((l.v310.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(32_i64)), (l.v26.wrapping_add(328_i64)));
            let _ = ((l.v310.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(48_i64)), l.v272);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v26.wrapping_add(353_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v26.wrapping_add(354_i64)));
            let _ = ((l.v312.wrapping_add(0_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, l.v310]);
            l.v291 = ((l.v29 as i64) as u32);
            l.v293 = ((l.v30 as i64) as u64);
            l.v32 = (0_i64 as f64);
            l.v33 = ((l.v32 as i64) as u64);
            return Some(if ((l.v32 as i64) < ((0.0_f64).to_bits() as i64)) { 33 } else { 34 });
        }
        33 => {
            l.v33 = (0_i64 as u64);
            return Some(34);
        }
        34 => {
            l.v34 = (-1_i64 as u64);
            return Some(if ((l.v32 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 35 } else { 36 });
        }
        35 => {
            l.v34 = ((l.v33 as i64) as u64);
            return Some(36);
        }
        36 => {
            l.v35 = (((l.v34 as i64).wrapping_sub(0_i64)) as u64);
            return Some(if ((l.v34 as i64) < 0_i64) { 37 } else { 38 });
        }
        37 => {
            l.v35 = (0_i64 as u64);
            return Some(38);
        }
        38 => {
            return Some(if ((0_i64 != 0_i64) && ((l.v35 as i64) < 5000_i64)) { 39 } else { 40 });
        }
        39 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            return Some(82);
        }
        _ => None,
    }
}

// split-helper 2/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part1(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (0_i64, ((if ((l.v34 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v34 as i64))));
            l.v44 = _InterlockedExchange64(&[0_i64, 0_i64]);
            l.v346 = l.v44;
            l.v344 = (((((l.v344 as i64) >> 32) << 32) | (((((0_i64 as u64) >> 32) as i64) as u32) as i64)));
            l.v345 = (((((l.v345 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (0_i64 > 1_i64) { 41 } else { 81 });
        }
        41 => {
            let _ = (l.v310, (l.v291 as i64));
            let _ = ((l.v310.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(16_i64)), l.ptr);
            let _ = ((l.v310.wrapping_add(24_i64)), 0_i64);
            let _ = sub_30d440(&[l.v309, 0_i64, l.v310]);
            return Some(if (l.v44 != 0_i64) { 42 } else { 43 });
        }
        42 => {
            let _ = (l.v310, l.v346);
            let _ = ((l.v310.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(24_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.v310]);
            return Some(44);
        }
        43 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            return Some(44);
        }
        44 => {
            let _ = (l.v272, l.v309);
            let _ = ((l.v272.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(16_i64)), (l.v293 as i64));
            let _ = ((l.v272.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(32_i64)), ((l.v293 as i64).wrapping_add(4_i64)));
            let _ = ((l.v272.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(48_i64)), l.v344);
            let _ = ((l.v272.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(64_i64)), l.v345);
            let _ = ((l.v272.wrapping_add(72_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(88_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(48_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v312.wrapping_add(0_i64)), l.v272);
            let _ = (l.v310, 0_i64);
            let _ = ((l.v310.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(16_i64)), 10_i64);
            let _ = ((l.v310.wrapping_add(32_i64)), 33670135_i64);
            let _ = ((l.v310.wrapping_add(40_i64)), 23_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 300647710721_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = (0_i64, 0_i64);
            return Some(46);
        }
        46 => {
            l.v53 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 47 } else { 48 });
        }
        47 => {
            l.v53 = 0_i64;
            return Some(48);
        }
        48 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v53, l.v310]); 0_i64 });
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(50);
        }
        50 => {
            l.v45 = (l.v26.wrapping_add(16_i64));
            return Some(if ((l.v309.wrapping_add(0_i64)) != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = free(&[(l.v309.wrapping_add(1_i64))]);
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = ((l.v26.wrapping_add(355_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(87744_i64)), 0_i64);
            return Some(if (((l.v255 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v31]) == 0_i64))) { 54 } else { 55 });
        }
        54 => {
            let _ = ((l.v26.wrapping_add(20_i64)), 1_i64);
            return Some(55);
        }
        55 => {
            return Some(if (_InterlockedExchange(&[l.v45, 0_i64]) == 2_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = syscall(&[202_i64, l.v45, 129_i64, 1_i64]);
            return Some(57);
        }
        57 => {
            let _ = _InterlockedIncrement(&[(l.v26.wrapping_add(360_i64))]);
            let _ = syscall(&[202_i64, (l.v26.wrapping_add(360_i64)), 129_i64, 2147483647_i64]);
            l.v46 = (0_i64 != 0_i64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 58 } else { 63 });
        }
        58 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            l.v10 = ((l.a1.wrapping_add(87576_i64)) as u64);
            l.v47 = _InterlockedIncrement64(&[(l.v10 as i64)]);
            return Some(if ((((if (l.v47 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v46 as i64)) | (if (l.v47 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(641);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(68);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v10 = ((l.a1.wrapping_add(87576_i64)) as u64);
            l.v77 = _InterlockedIncrement64(&[(l.v10 as i64)]);
            return Some(if ((((if (l.v77 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v46 as i64)) | (if (l.v77 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(641);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v12 = (l.a1.wrapping_add(87584_i64));
            l.v78 = (0_i64.wrapping_add(l.a1));
            let _ = ((l.v310.wrapping_add(8_i64)), (l.a1.wrapping_add(87608_i64)));
            let _ = (l.v310, (l.a1.wrapping_add(87600_i64)));
            l.v14 = ((l.a1.wrapping_add(87612_i64)) as f64);
            l.v79 = ((l.a1.wrapping_add(87620_i64)) as i32);
            let _ = ((l.v272.wrapping_add(8_i64)), (l.a1.wrapping_add(87632_i64)));
            let _ = (l.v272, (l.a1.wrapping_add(87624_i64)));
            l.v15 = ((l.a1.wrapping_add(87636_i64)) as i32);
            l.v16 = (0_i64.wrapping_add(l.a1));
            l.v80 = (l.a1.wrapping_add(87648_i64));
            l.v81 = _InterlockedIncrement64(&[(l.a1.wrapping_add(87656_i64))]);
            return Some(if ((((if (l.v81 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v46 as i64)) | (if (l.v81 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(641);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v268 = l.v80;
            let _ = (((l.v254 as i64).wrapping_add(1_i64)), l.v78);
            l.v254 = ((((((l.v254 as i64) >> 32) << 32) | (((l.v79 as i64) as u32) as i64))) as i128);
            l.v19 = ((l.a1.wrapping_add(87656_i64)) as i128);
            l.v82 = _InterlockedIncrement64(&[(0_i64.wrapping_add(l.a1))]);
            return Some(if ((((if (l.v82 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v46 as i64)) | (if (l.v82 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 72 } else { 74 });
        }
        72 => {
            return Some(641);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v21 = (l.a1.wrapping_add(87672_i64));
            l.v22 = (l.a1.wrapping_add(87680_i64));
            l.v298 = ((l.a1.wrapping_add(87696_i64)) as i32);
            l.v297 = (0_i64.wrapping_add(l.a1));
            l.v23 = (l.a1.wrapping_add(87700_i64));
            l.v24 = ((l.a1.wrapping_add(87708_i64)) as i32);
            l.v296 = ((l.a1.wrapping_add(87720_i64)) as i32);
            l.v295 = (0_i64.wrapping_add(l.a1));
            l.v6 = (((((l.v6 as i64) >> 32) << 32) | (((l.a1.wrapping_add(87724_i64)) as u32) as i64)));
            l.v1 = (l.a1.wrapping_add(87728_i64));
            l.v3 = (0_i64.wrapping_add(l.a1));
            l.v302 = ((l.v310.wrapping_add(8_i64)) as i32);
            l.v301 = l.v310;
            l.v299 = l.v272;
            l.v300 = ((l.v272.wrapping_add(8_i64)) as i32);
            l.v2 = (-1_i64 as i32);
            l.v41 = ((((((l.v41 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(75);
        }
        75 => {
            l.v25 = (0_i64 as i8);
            return Some(76);
        }
        76 => {
            l.v13 = (((((l.v13 as i64) >> 32) << 32) | (((l.v41 as i64) as u32) as i64)));
            return Some(if ((l.v24 as i64) != -1_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(330);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(300);
        }
        _ => None,
    }
}

// split-helper 3/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part2(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa30d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v45 = (l.v26.wrapping_add(16_i64));
            return Some(53);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(86);
        }
        85 => {
            let _ = ((l.a1.wrapping_add(87744_i64)), 0_i64);
            return Some(86);
        }
        86 => {
            return Some(140);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = ((l.a1.wrapping_add(87744_i64)), 0_i64);
            return Some(if ((l.v26.wrapping_add(353_i64)) == 1_i64) { 90 } else { 139 });
        }
        90 => {
            l.v62 = ((l.v26.wrapping_add(240_i64)) as i32);
            l.v63 = ((l.v26.wrapping_add(244_i64)) as i32);
            l.v64 = ((l.v26.wrapping_add(260_i64)) as i32);
            l.v7 = (l.v26.wrapping_add(304_i64));
            let _ = ((l.v26.wrapping_add(260_i64)), -1_i64);
            return Some(if ((l.v64 as i64) != -1_i64) { 91 } else { 138 });
        }
        91 => {
            l.v65 = (l.v26.wrapping_add(208_i64));
            l.v66 = (l.v26.wrapping_add(216_i64));
            l.v340 = ((l.v26.wrapping_add(224_i64)) as i128);
            l.v366 = ((l.v26.wrapping_add(256_i64)) as i32);
            l.v365 = (l.v26.wrapping_add(248_i64));
            l.v67 = ((l.v26.wrapping_add(264_i64)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v26.wrapping_add(280_i64)));
            let _ = (0_i64, (l.v67 as i64));
            l.v273 = (((((l.v273 as i64) >> 8) << 8) | (((l.v26.wrapping_add(296_i64)) as u8) as i64)));
            l.v68 = ((l.v26.wrapping_add(300_i64)) as i32);
            let _ = ((l.v339.wrapping_add(0_i64)), (l.v26.wrapping_add(297_i64)));
            let _ = ((l.v339.wrapping_add(3_i64)), (l.v68 as i64));
            l.v69 = ((l.v26.wrapping_add(208_i64)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v26.wrapping_add(224_i64)));
            let _ = (0_i64, (l.v69 as i64));
            let _ = (l.v278, (l.v62 as i64));
            let _ = ((l.v278.wrapping_add(4_i64)), (l.v63 as i64));
            let _ = ((l.v278.wrapping_add(8_i64)), (l.v26.wrapping_add(248_i64)));
            let _ = ((l.v278.wrapping_add(16_i64)), (l.v26.wrapping_add(256_i64)));
            l.v254 = ((((((l.v254 as i64) >> 32) << 32) | (((l.v64 as i64) as u32) as i64))) as i128);
            let _ = ((l.v278.wrapping_add(20_i64)), (l.v64 as i64));
            l.v70 = ((l.v26.wrapping_add(280_i64)) as i128);
            l.v279 = ((l.v26.wrapping_add(264_i64)) as i128);
            l.v280 = ((l.v70 as i64) as i128);
            let _ = (0_i64, (l.v26.wrapping_add(296_i64)));
            l.v344 = l.v7;
            l.v71 = (l.v26.wrapping_add(328_i64));
            l.v72 = ((l.a1.wrapping_add(87600_i64)) as u32);
            l.v73 = ((l.a1.wrapping_add(87604_i64)) as u32);
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | (((if ((l.v7 == l.v71) && ((l.v62 as i64) == (l.v72 as i64))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(if (((if ((l.v63 as i64) == (l.v73 as i64)) { 1_i64 } else { 0_i64 }) & l.v7) != 0_i64) { 92 } else { 104 });
        }
        92 => {
            l.v290 = (((((l.v290 as i64) >> 32) << 32) | (((l.v62 as i64) as u32) as i64)));
            l.v274 = (((((l.v274 as i64) >> 32) << 32) | (((l.v63 as i64) as u32) as i64)));
            let _ = ((l.v26.wrapping_add(355_i64)), 1_i64);
            return Some(if (((l.v28 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v7]) == 0_i64))) { 93 } else { 94 });
        }
        93 => {
            let _ = ((l.v26.wrapping_add(20_i64)), 1_i64);
            return Some(94);
        }
        94 => {
            return Some(if (_InterlockedExchange(&[l.v27, 0_i64]) == 2_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = syscall(&[202_i64, (l.v26.wrapping_add(16_i64)), 129_i64, 1_i64]);
            return Some(96);
        }
        96 => {
            l.v292 = l.v66;
            l.v275 = l.v65;
            let _ = ((l.v272.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(48_i64)), l.v353);
            let _ = ((l.v272.wrapping_add(56_i64)), (l.v354 as i64));
            let _ = (l.v272, 0_i64);
            let _ = ((l.v272.wrapping_add(40_i64)), -4294967296_i64);
            let _ = ((l.v272.wrapping_add(60_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(16_i64)), 0_i64);
            let _ = sub_1aa30d0(&[l.v310, (0_i64.wrapping_add(1_i64)), l.v272]);
            l.v10 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v74 = _InterlockedIncrement64(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if ((((if (l.v74 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v9 as i64)) | (if (l.v74 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(641);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = (((l.v254 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add(3_i64)));
            l.v12 = (0_i64.wrapping_add(2_i64));
            l.v361 = l.v278;
            l.v362 = ((l.v278.wrapping_add(8_i64)) as i32);
            l.v14 = ((l.v278.wrapping_add(12_i64)) as f64);
            l.v360 = (DWORD2(&[(l.v279 as i64)]) as i32);
            l.v359 = (l.v279 as i64);
            l.v15 = (((((l.v279 as i64) as u64) >> 32) as i64) as i32);
            l.v41 = ((((((l.v41 as i64) >> 32) << 32) | ((DWORD2(&[(l.v280 as i64)]) as u32) as i64))) as u64);
            l.v75 = ((l.v280 as i64) as u128);
            l.v268 = ((l.v75 as i64).wrapping_shr((64_i64 as u32)));
            l.v16 = (l.v75 as i64);
            l.v288 = ((l.v340 as i64) as i128);
            l.v363 = l.v365;
            l.v364 = ((l.v366 as i64) as i32);
            let _ = (0_i64, 0_i64);
            let _ = qmemcpy(&[l.v338, l.v339, 7_i64]);
            l.v19 = (l.v310 as i128);
            l.v22 = (l.v310.wrapping_add(24_i64));
            l.v21 = (l.v310.wrapping_add(16_i64));
            l.v358 = ((l.v310.wrapping_add(40_i64)) as i32);
            l.v357 = (l.v310.wrapping_add(32_i64));
            l.v23 = (l.v310.wrapping_add(44_i64));
            l.v24 = ((l.v310.wrapping_add(52_i64)) as i32);
            l.v356 = ((0_i64.wrapping_add(2_i64)) as i32);
            l.v355 = (0_i64.wrapping_add(0_i64));
            l.v46 = (__OFSUB__(&[(l.v310.wrapping_add(52_i64)), -1_i64]) != 0_i64);
            return Some(if ((l.v310.wrapping_add(52_i64)) != -1_i64) { 100 } else { 102 });
        }
        100 => {
            l.v6 = (((((l.v6 as i64) >> 32) << 32) | (((0_i64.wrapping_add(3_i64)) as u32) as i64)));
            l.v3 = (0_i64.wrapping_add(3_i64));
            l.v1 = (0_i64.wrapping_add(2_i64));
            l.v367 = ((l.v288 as i64) as i128);
            l.v342 = l.v363;
            l.v343 = ((l.v364 as i64) as i32);
            let _ = (0_i64, 0_i64);
            let _ = qmemcpy(&[l.v294, l.v338, 7_i64]);
            l.v301 = l.v361;
            l.v302 = ((l.v362 as i64) as i32);
            l.v300 = ((l.v360 as i64) as i32);
            l.v299 = l.v359;
            l.v298 = ((l.v358 as i64) as i32);
            l.v297 = l.v357;
            l.v296 = ((l.v356 as i64) as i32);
            l.v295 = l.v355;
            l.v41 = ((((((l.v41 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v2 = ((l.v254 as i64) as i32);
            return Some(75);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(64);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v257 = ((l.v28 as i64) as i8);
            l.v347 = ((l.v62 as i64) as i32);
            l.v348 = ((l.v63 as i64) as i32);
            l.v349 = ((l.v72 as i64) as u32);
            l.v350 = ((l.v73 as i64) as u32);
            l.v345 = l.v71;
            l.v293 = (__PAIR64__(&[(l.v73 as i64), (l.v72 as i64)]) as u64);
            l.v84 = (0_i64 as f64);
            l.v85 = ((l.v84 as i64) as u64);
            return Some(if ((l.v84 as i64) < ((0.0_f64).to_bits() as i64)) { 105 } else { 106 });
        }
        105 => {
            l.v85 = (0_i64 as u64);
            return Some(106);
        }
        106 => {
            l.v86 = (-1_i64 as u64);
            return Some(if ((l.v84 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 107 } else { 108 });
        }
        107 => {
            l.v86 = ((l.v85 as i64) as u64);
            return Some(108);
        }
        108 => {
            l.v87 = (((l.v86 as i64).wrapping_sub(0_i64)) as u64);
            return Some(if ((l.v86 as i64) < 0_i64) { 109 } else { 110 });
        }
        109 => {
            l.v87 = (0_i64 as u64);
            return Some(110);
        }
        110 => {
            return Some(if ((0_i64 != 0_i64) && ((l.v87 as i64) < 5000_i64)) { 111 } else { 112 });
        }
        111 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            return Some(126);
        }
        112 => {
            let _ = (0_i64, ((if ((l.v86 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v86 as i64))));
            l.v88 = _InterlockedExchange64(&[0_i64, 0_i64]);
            l.v346 = l.v88;
            l.v351 = ((((0_i64 as u64) >> 32) as i64) as i32);
            l.v291 = (0_i64 as u32);
            return Some(if (0_i64 > 1_i64) { 113 } else { 125 });
        }
        113 => {
            l.v292 = l.v66;
            l.v275 = l.v65;
            let _ = (l.v310, (l.v347 as i64));
            let _ = ((l.v310.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(16_i64)), (l.v348 as i64));
            let _ = ((l.v310.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(32_i64)), l.v344);
            let _ = ((l.v310.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(48_i64)), (l.v349 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v350 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v345);
            let _ = ((l.v312.wrapping_add(0_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, l.v310]);
            return Some(if (l.v88 != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = (l.v310, l.v346);
            let _ = ((l.v310.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(24_i64)), 0_i64);
            let _ = sub_30d440(&[l.v309, 0_i64, l.v310]);
            return Some(116);
        }
        115 => {
            let _ = ((l.v309.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v309.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v309.wrapping_add(2_i64)), 0_i64);
            return Some(116);
        }
        116 => {
            let _ = (l.v272, l.ptr);
            let _ = ((l.v272.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(16_i64)), (l.v293 as i64));
            let _ = ((l.v272.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(32_i64)), ((l.v293 as i64).wrapping_add(4_i64)));
            let _ = ((l.v272.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(48_i64)), (l.v351 as i64));
            let _ = ((l.v272.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(64_i64)), (l.v291 as i64));
            let _ = ((l.v272.wrapping_add(72_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(80_i64)), l.v309);
            let _ = ((l.v272.wrapping_add(88_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(48_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v312.wrapping_add(0_i64)), l.v272);
            let _ = (l.v310, 0_i64);
            let _ = ((l.v310.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v310.wrapping_add(16_i64)), 10_i64);
            let _ = ((l.v310.wrapping_add(32_i64)), 33670135_i64);
            let _ = ((l.v310.wrapping_add(40_i64)), 23_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 300647710721_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = (0_i64, 0_i64);
            return Some(118);
        }
        118 => {
            l.v90 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 119 } else { 120 });
        }
        119 => {
            l.v90 = 0_i64;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part3(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18aa17 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aab320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v90, l.v310]); 0_i64 });
            l.v66 = l.v292;
            return Some(if ((l.v309.wrapping_add(0_i64)) != 0_i64) { 121 } else { 122 });
        }
        121 => {
            let _ = free(&[(l.v309.wrapping_add(1_i64))]);
            return Some(122);
        }
        122 => {
            l.v65 = l.v275;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(124);
        }
        124 => {
            l.v27 = (l.v26.wrapping_add(16_i64));
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v91 = (l.v273 as u8);
            return Some(if (((l.v257 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 127 } else { 130 });
        }
        127 => {
            l.v247 = (sub_220540(&[l.v83]) as i8);
            l.v91 = (l.v273 as u8);
            return Some(if ((l.v247 as i64) == 0_i64) { 128 } else { 129 });
        }
        128 => {
            let _ = ((l.v26.wrapping_add(20_i64)), 1_i64);
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if (_InterlockedExchange(&[l.v27, 0_i64]) == 2_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = syscall(&[202_i64, l.v27, 129_i64, 1_i64]);
            l.v91 = (l.v273 as u8);
            return Some(132);
        }
        132 => {
            let _ = sub_1aab320(&[l.v65, (l.v91 as i64)]);
            return Some(if (_InterlockedDecrement64(&[l.v66]) == 0_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = sub_1a9fb40(&[l.v66]);
            return Some(134);
        }
        134 => {
            return Some(if (_InterlockedDecrement64(&[l.v65]) == 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = sub_1a9fae0(&[l.v65]);
            return Some(136);
        }
        136 => {
            let _ = _InterlockedIncrement(&[(l.v26.wrapping_add(360_i64))]);
            let _ = syscall(&[202_i64, (l.v26.wrapping_add(360_i64)), 129_i64, 2147483647_i64]);
            return Some(146);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(if (((l.v28 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v7]) == 0_i64))) { 141 } else { 142 });
        }
        141 => {
            let _ = ((l.v26.wrapping_add(20_i64)), 1_i64);
            return Some(142);
        }
        142 => {
            l.v76 = (_InterlockedExchange(&[l.v27, 0_i64]) as i32);
            l.v46 = (__OFSUB__(&[(l.v76 as i64), 2_i64]) != 0_i64);
            return Some(if ((l.v76 as i64) != 2_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(64);
        }
        144 => {
            return Some(145);
        }
        145 => {
            let _ = syscall(&[202_i64, (l.v26.wrapping_add(16_i64)), 129_i64, 1_i64]);
            return Some(146);
        }
        146 => {
            l.v10 = ((l.a1.wrapping_add(87576_i64)) as u64);
            l.v92 = _InterlockedIncrement64(&[(l.v10 as i64)]);
            return Some(if ((((if (l.v92 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v46 as i64)) | (if (l.v92 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(641);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(68);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(if (0_i64 != 0_i64) { 152 } else { 156 });
        }
        152 => {
            let _ = sub_18aa17(&[]);
            return Some(if (0_i64 == 2_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(200);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(160);
        }
        156 => {
            return Some(if (0_i64 == 2_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(200);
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

// split-helper 5/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part4(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18aa68 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d1b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5909e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_733080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v254 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = sub_18aa68(&[]);
            return Some(162);
        }
        162 => {
            l.v93 = 0_i64;
            l.v1 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), sub_18308d0(&[1_i64]));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v94 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v93);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v1);
            let _ = sub_18307c0(&[l.v272, 0_i64, 0_i64]);
            l.v95 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v272.wrapping_add(0_i64)) == 0_i64) { 163 } else { 164 });
        }
        163 => {
            l.v96 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v272.wrapping_add(8_i64)), 0_i64]), 0_i64]) as i128);
            l.v95 = ((({ let _d = ((1000000000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v272.wrapping_add(16_i64)).wrapping_div(_d) } }).wrapping_add(((_mm_unpackhi_pd(&[(l.v96 as i64), (l.v96 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v96 as i64).wrapping_add(0_i64)))))) as f64);
            return Some(164);
        }
        164 => {
            return Some(if (((l.v95 as i64) >= (l.v254 as i64)) && ((((l.v254 as i64).wrapping_add(1_i64)).wrapping_add((l.v254 as i64))) > (l.v95 as i64))) { 165 } else { 199 });
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v97 = (0_i64 as f64);
            l.v98 = (l.v97 as i64);
            return Some(if ((l.v97 as i64) < ((0.0_f64).to_bits() as i64)) { 167 } else { 168 });
        }
        167 => {
            l.v98 = 0_i64;
            return Some(168);
        }
        168 => {
            l.v3 = -1_i64;
            return Some(if ((l.v97 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 169 } else { 170 });
        }
        169 => {
            l.v98 = -1_i64;
            return Some(170);
        }
        170 => {
            let _ = _InterlockedCompareExchange64(&[0_i64, ((if (l.v98 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(l.v98)), 0_i64]);
            let _ = sub_5909e0(&[0_i64, 0_i64, 36_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.a1.wrapping_add(87228_i64)));
            l.v99 = (0_i64 as f64);
            l.v100 = ((l.v99 as i64) as u64);
            return Some(if ((l.v99 as i64) < ((0.0_f64).to_bits() as i64)) { 171 } else { 172 });
        }
        171 => {
            l.v100 = (0_i64 as u64);
            return Some(172);
        }
        172 => {
            return Some(if ((l.v99 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 173 } else { 174 });
        }
        173 => {
            l.v100 = (-1_i64 as u64);
            return Some(174);
        }
        174 => {
            l.v101 = (((l.v100 as i64).wrapping_sub(0_i64)) as u64);
            return Some(if ((l.v100 as i64) < 0_i64) { 175 } else { 176 });
        }
        175 => {
            l.v101 = (0_i64 as u64);
            return Some(176);
        }
        176 => {
            return Some(if ((0_i64 != 0_i64) && ((l.v101 as i64) < 5000_i64)) { 177 } else { 178 });
        }
        177 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            return Some(197);
        }
        178 => {
            let _ = (0_i64, ((if ((l.v100 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v100 as i64))));
            l.v3 = _InterlockedExchange64(&[0_i64, 0_i64]);
            let _ = ((l.v309.wrapping_add(0_i64)), l.v3);
            l.v288 = ((((((l.v288 as i64) >> 32) << 32) | (((((0_i64 as u64) >> 32) as i64) as u32) as i64))) as i128);
            l.v340 = ((((((l.v340 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            return Some(if (0_i64 > 1_i64) { 179 } else { 196 });
        }
        179 => {
            l.v102 = malloc(&[36_i64]);
            return Some(if (l.v102 == 0_i64) { 180 } else { 184 });
        }
        180 => {
            let _ = sub_16c973(&[1_i64, 36_i64]);
            return Some(181);
        }
        181 => {
            let _ = sub_16c973(&[1_i64, 15_i64]);
            return Some(182);
        }
        182 => {
            l.v252 = (sub_16c973(&[1_i64, 24_i64]) as f64);
            l._ret = (sub_2d1b50(&[(l.v252 as i64)]) as i8);
            return None;
        }
        183 => {
            return Some(184);
        }
        184 => {
            let _ = qmemcpy(&[l.v102, 0_i64, 0_i64, 36_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 36_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v102);
            let _ = ((0_i64.wrapping_add(2_i64)), 36_i64);
            return Some(if (l.v3 != 0_i64) { 185 } else { 186 });
        }
        185 => {
            let _ = (l.v272, l.v309);
            let _ = ((l.v272.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(24_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.v272]);
            return Some(187);
        }
        186 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            return Some(187);
        }
        187 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = (l.v278, (l.ptr.wrapping_add(4_i64)));
            let _ = ((l.v278.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v278.wrapping_add(16_i64)), (l.v288 as i64));
            let _ = ((l.v279 as i64), 0_i64);
            let _ = (((l.v279 as i64).wrapping_add(1_i64)), (l.v340 as i64));
            let _ = ((l.v280 as i64), 0_i64);
            let _ = (((l.v280 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v272.wrapping_add(48_i64)), 2_i64);
            let _ = ((l.v272.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(64_i64)), 10_i64);
            let _ = ((l.v272.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(88_i64)), 0_i64);
            let _ = (l.v272, 0_i64);
            let _ = ((l.v272.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(16_i64)), 10_i64);
            let _ = ((l.v272.wrapping_add(32_i64)), 33670135_i64);
            let _ = ((l.v272.wrapping_add(40_i64)), 23_i64);
            let _ = ((l.v272.wrapping_add(72_i64)), 300647710721_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 188 } else { 189 });
        }
        188 => {
            let _ = (0_i64, 0_i64);
            return Some(189);
        }
        189 => {
            l.v104 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 190 } else { 191 });
        }
        190 => {
            l.v104 = 0_i64;
            return Some(191);
        }
        191 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v104, l.v272]); 0_i64 });
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 192 } else { 193 });
        }
        192 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(193);
        }
        193 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 194 } else { 195 });
        }
        194 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v10 = (sub_733080(&[l.v6]) as u64);
            return Some(230);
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

// split-helper 6/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part5(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9ebb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa30d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5909e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if (0_i64 != 0_i64) { 201 } else { 206 });
        }
        201 => {
            l.v36 = (0_i64 as f64);
            l.v37 = 0_i64;
            return Some(if ((l.v36 as i64) >= ((0.0_f64).to_bits() as i64)) { 202 } else { 203 });
        }
        202 => {
            l.v37 = (l.v36 as i64);
            return Some(203);
        }
        203 => {
            l.v38 = -1_i64;
            return Some(if ((l.v36 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 204 } else { 205 });
        }
        204 => {
            l.v38 = l.v37;
            return Some(205);
        }
        205 => {
            let _ = (0_i64, ((if (l.v38 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(l.v38)));
            return Some(206);
        }
        206 => {
            let _ = sub_1a9ebb0(&[l.v310, ((0_i64.wrapping_add(l.a1)).wrapping_add(16_i64))]);
            return Some(if (0_i64 != 0_i64) { 207 } else { 208 });
        }
        207 => {
            let _ = (0_i64, 0_i64);
            return Some(208);
        }
        208 => {
            return Some(match l.v310 {
                0_i64 => 210, /* unrecovered variant at 0x2cd850 */
                1_i64 => 212, /* unrecovered variant at 0x2cd850 */
                2_i64 => 218, /* unrecovered variant at 0x2cd850 */
                3_i64 => 240, /* unrecovered variant at 0x2cd850 */
                4_i64 => 242, /* unrecovered variant at 0x2cd850 */
                5_i64 => 243, /* unrecovered variant at 0x2cd850 */
                6_i64 => 245, /* unrecovered variant at 0x2cd850 */
                _ => 262, /* unrecovered default arm at 0x2cd850 */
            });
        }
        209 => {
            return Some(210);
        }
        210 => {
            let _ = (0_i64, 0_i64);
            let _ = ((l.v272.wrapping_add(80_i64)), l.v312);
            let _ = ((l.v272.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(32_i64)), (l.v310.wrapping_add(40_i64)));
            let _ = ((l.v272.wrapping_add(16_i64)), (l.v310.wrapping_add(24_i64)));
            let _ = (l.v272, (l.v310.wrapping_add(8_i64)));
            l.v25 = (0_i64 as i8);
            return Some(213);
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = (0_i64, 0_i64);
            let _ = ((l.v272.wrapping_add(80_i64)), l.v312);
            let _ = ((l.v272.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(32_i64)), (l.v310.wrapping_add(40_i64)));
            let _ = ((l.v272.wrapping_add(16_i64)), (l.v310.wrapping_add(24_i64)));
            let _ = (l.v272, (l.v310.wrapping_add(8_i64)));
            let _ = ((l.a1.wrapping_add(88100_i64)), 1_i64);
            l.v25 = (1_i64 as i8);
            return Some(213);
        }
        213 => {
            l.v285 = ((l.a1.wrapping_add(88092_i64)) as i32);
            l.v284 = (l.a1.wrapping_add(88084_i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v283 as i64).wrapping_add(1_i64)), -4294967296_i64);
            l.v286 = 0_i64;
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = sub_1aa30d0(&[0_i64, (l.v272.wrapping_add(8_i64)), 0_i64]);
            l.v10 = ((l.v272.wrapping_add(8_i64)) as u64);
            l.v42 = _InterlockedIncrement64(&[(l.v272.wrapping_add(8_i64))]);
            return Some(if ((((if (l.v42 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v9 as i64)) | (if (l.v42 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 214 } else { 216 });
        }
        214 => {
            return Some(641);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v275 = l.v272;
            let _ = (((l.v254 as i64).wrapping_add(1_i64)), (l.v272.wrapping_add(24_i64)));
            l.v12 = (l.v272.wrapping_add(16_i64));
            l.v301 = (l.v272.wrapping_add(32_i64));
            l.v302 = ((l.v272.wrapping_add(40_i64)) as i32);
            l.v14 = ((l.v272.wrapping_add(44_i64)) as f64);
            l.v2 = ((l.v272.wrapping_add(52_i64)) as i32);
            l.v299 = (l.v272.wrapping_add(56_i64));
            l.v300 = ((l.v272.wrapping_add(64_i64)) as i32);
            l.v15 = ((l.v272.wrapping_add(68_i64)) as i32);
            l.v16 = (l.v272.wrapping_add(72_i64));
            l.v268 = (l.v272.wrapping_add(80_i64));
            l.v367 = ((l.v272.wrapping_add(16_i64)) as i128);
            l.v274 = (((((l.v274 as i64) >> 32) << 32) | (((l.v272.wrapping_add(36_i64)) as u32) as i64)));
            l.v290 = (((((l.v290 as i64) >> 32) << 32) | (((l.v272.wrapping_add(32_i64)) as u32) as i64)));
            l.v342 = (l.v272.wrapping_add(40_i64));
            l.v343 = ((l.v272.wrapping_add(48_i64)) as i32);
            let _ = (0_i64, (l.v272.wrapping_add(56_i64)));
            l.v41 = ((((((l.v41 as i64) >> 32) << 32) | (((l.v272.wrapping_add(88_i64)) as u32) as i64))) as u64);
            l.v273 = (((((l.v273 as i64) >> 8) << 8) | (((l.v272.wrapping_add(88_i64)) as u8) as i64)));
            let _ = ((l.v294.wrapping_add(0_i64)), (l.v272.wrapping_add(89_i64)));
            let _ = ((l.v294.wrapping_add(3_i64)), (l.v272.wrapping_add(92_i64)));
            l.v19 = (0_i64 as i128);
            l.v22 = (0_i64.wrapping_add(3_i64));
            l.v21 = (0_i64.wrapping_add(2_i64));
            l.v298 = ((l.v278.wrapping_add(8_i64)) as i32);
            l.v297 = l.v278;
            l.v23 = (l.v278.wrapping_add(12_i64));
            l.v24 = ((l.v278.wrapping_add(20_i64)) as i32);
            l.v296 = (DWORD2(&[(l.v279 as i64)]) as i32);
            l.v295 = (l.v279 as i64);
            l.v6 = (((((l.v6 as i64) >> 32) << 32) | ((((((l.v279 as i64) as u64) >> 32) as i64) as u32) as i64)));
            l.v3 = ((l.v280 as i64).wrapping_add(1_i64));
            l.v1 = (l.v280 as i64);
            l.v41 = ((((((l.v41 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v254 = ((((((l.v254 as i64) >> 32) << 32) | (((l.v272.wrapping_add(52_i64)) as u32) as i64))) as i128);
            l.v292 = (l.v10 as i64);
            return Some(76);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v39 = (0_i64 as f64);
            l.v40 = (l.v39 as i64);
            return Some(if ((l.v39 as i64) < ((0.0_f64).to_bits() as i64)) { 219 } else { 220 });
        }
        219 => {
            l.v40 = 0_i64;
            return Some(220);
        }
        220 => {
            l.v3 = -1_i64;
            return Some(if ((l.v39 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 221 } else { 222 });
        }
        221 => {
            l.v40 = -1_i64;
            return Some(222);
        }
        222 => {
            let _ = _InterlockedCompareExchange64(&[0_i64, ((if (l.v40 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(l.v40)), 0_i64]);
            let _ = sub_5909e0(&[0_i64, 0_i64, 15_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.a1.wrapping_add(87228_i64)));
            l.v14 = (0_i64 as f64);
            l.v10 = ((l.v14 as i64) as u64);
            l.v19 = (0_i64 as i128);
            return Some(if ((l.v14 as i64) < ((0.0_f64).to_bits() as i64)) { 223 } else { 224 });
        }
        223 => {
            l.v10 = (0_i64 as u64);
            return Some(224);
        }
        224 => {
            return Some(if ((l.v14 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 225 } else { 226 });
        }
        225 => {
            l.v10 = (-1_i64 as u64);
            return Some(226);
        }
        226 => {
            l.v41 = (((l.v10 as i64).wrapping_sub(0_i64)) as u64);
            return Some(if ((l.v10 as i64) < 0_i64) { 227 } else { 228 });
        }
        227 => {
            l.v41 = (0_i64 as u64);
            return Some(228);
        }
        228 => {
            return Some(if ((0_i64 != 0_i64) && ((l.v41 as i64) < 5000_i64)) { 229 } else { 232 });
        }
        229 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            return Some(230);
        }
        230 => {
            l.v24 = (-1_i64 as i32);
            return Some(75);
        }
        231 => {
            return Some(232);
        }
        232 => {
            let _ = (0_i64, ((if ((l.v10 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v10 as i64))));
            l.v3 = _InterlockedExchange64(&[0_i64, 0_i64]);
            let _ = ((l.v309.wrapping_add(0_i64)), l.v3);
            l.v288 = ((((((l.v288 as i64) >> 32) << 32) | (((((0_i64 as u64) >> 32) as i64) as u32) as i64))) as i128);
            l.v340 = ((((((l.v340 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            l.v10 = (0_i64 as u64);
            return Some(if (0_i64 <= 1_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(230);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v48 = malloc(&[15_i64]);
            return Some(if (l.v48 == 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(181);
        }
        237 => {
            return Some(238);
        }
        238 => {
            let _ = qmemcpy(&[l.v48, ("acquire Timeout".as_ptr() as i64), 15_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 15_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v48);
            let _ = ((0_i64.wrapping_add(2_i64)), 15_i64);
            return Some(262);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part6(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5909e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_733080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v10 = (sub_5909e0(&[0_i64, 0_i64, 16_i64]) as u64);
            return Some(230);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(166);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = sub_5909e0(&[0_i64, 0_i64, 18_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.a1.wrapping_add(87228_i64)));
            l.v14 = (0_i64 as f64);
            l.v43 = ((l.v14 as i64) as u64);
            l.v16 = 0_i64;
            l.v19 = (0_i64 as i128);
            return Some(if ((l.v14 as i64) < ((0.0_f64).to_bits() as i64)) { 246 } else { 247 });
        }
        246 => {
            l.v43 = (0_i64 as u64);
            return Some(247);
        }
        247 => {
            l.v10 = (-1_i64 as u64);
            return Some(if ((l.v14 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 248 } else { 249 });
        }
        248 => {
            l.v10 = ((l.v43 as i64) as u64);
            return Some(249);
        }
        249 => {
            l.v41 = (((l.v10 as i64).wrapping_sub(0_i64)) as u64);
            return Some(if ((l.v10 as i64) < 0_i64) { 250 } else { 251 });
        }
        250 => {
            l.v41 = (0_i64 as u64);
            return Some(251);
        }
        251 => {
            return Some(if ((0_i64 != 0_i64) && ((l.v41 as i64) < 5000_i64)) { 252 } else { 254 });
        }
        252 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            return Some(230);
        }
        253 => {
            return Some(254);
        }
        254 => {
            let _ = (0_i64, ((if ((l.v10 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v10 as i64))));
            l.v3 = _InterlockedExchange64(&[0_i64, 0_i64]);
            let _ = ((l.v309.wrapping_add(0_i64)), l.v3);
            l.v288 = ((((((l.v288 as i64) >> 32) << 32) | (((((0_i64 as u64) >> 32) as i64) as u32) as i64))) as i128);
            l.v340 = ((((((l.v340 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            l.v10 = (0_i64 as u64);
            return Some(if (0_i64 <= 1_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(230);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v49 = malloc(&[24_i64]);
            return Some(if (l.v49 == 0_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(182);
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = qmemcpy(&[l.v49, ("acquire Validation error".as_ptr() as i64), 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 24_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v49);
            let _ = ((0_i64.wrapping_add(2_i64)), 24_i64);
            return Some(262);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if (l.v3 != 0_i64) { 263 } else { 264 });
        }
        263 => {
            let _ = (l.v272, l.v309);
            let _ = ((l.v272.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(24_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.v272]);
            return Some(265);
        }
        264 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            return Some(265);
        }
        265 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = (l.v278, (l.ptr.wrapping_add(4_i64)));
            let _ = ((l.v278.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v278.wrapping_add(16_i64)), (l.v288 as i64));
            let _ = ((l.v279 as i64), 0_i64);
            let _ = (((l.v279 as i64).wrapping_add(1_i64)), (l.v340 as i64));
            let _ = ((l.v280 as i64), 0_i64);
            let _ = (((l.v280 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v272.wrapping_add(48_i64)), 2_i64);
            let _ = ((l.v272.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(64_i64)), 10_i64);
            let _ = ((l.v272.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(88_i64)), 0_i64);
            let _ = (l.v272, 0_i64);
            let _ = ((l.v272.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(16_i64)), 10_i64);
            let _ = ((l.v272.wrapping_add(32_i64)), 33670135_i64);
            let _ = ((l.v272.wrapping_add(40_i64)), 23_i64);
            let _ = ((l.v272.wrapping_add(72_i64)), 300647710721_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 266 } else { 267 });
        }
        266 => {
            let _ = (0_i64, 0_i64);
            return Some(267);
        }
        267 => {
            l.v51 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 268 } else { 269 });
        }
        268 => {
            l.v51 = 0_i64;
            return Some(269);
        }
        269 => {
            l.v10 = (({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v51, l.v272]); 0_i64 }) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 270 } else { 271 });
        }
        270 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(271);
        }
        271 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 272 } else { 273 });
        }
        272 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(273);
        }
        273 => {
            return Some(230);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            let _ = sub_733080(&[l.v6]);
            return Some(if ((l.a1.wrapping_add(88103_i64)) == 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(14);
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

// split-helper 8/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part7(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18aa17 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18aa68 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5909e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7337f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if (0_i64 == 0_i64) { 281 } else { 286 });
        }
        281 => {
            return Some(if (0_i64 == 2_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(316);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(288);
        }
        285 => {
            return Some(286);
        }
        286 => {
            let _ = sub_18aa17(&[]);
            return Some(if (0_i64 != 2_i64) { 287 } else { 315 });
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v256 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = sub_18aa68(&[]);
            return Some(290);
        }
        290 => {
            l.v54 = 0_i64;
            l.v55 = (0_i64 as i32);
            let _ = ((0_i64.wrapping_add(0_i64)), sub_18308d0(&[1_i64]));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v56 as i64));
            let _ = (l.v272, l.v54);
            let _ = ((l.v272.wrapping_add(8_i64)), (l.v55 as i64));
            let _ = sub_18307c0(&[l.v310, 0_i64, l.v272]);
            l.v57 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v310.wrapping_add(0_i64)) == 0_i64) { 291 } else { 292 });
        }
        291 => {
            l.v58 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v310.wrapping_add(8_i64)), 0_i64]), 0_i64]) as i128);
            l.v57 = ((({ let _d = ((1000000000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v310.wrapping_add(16_i64)).wrapping_div(_d) } }).wrapping_add(((_mm_unpackhi_pd(&[(l.v58 as i64), (l.v58 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v58 as i64).wrapping_add(0_i64)))))) as f64);
            return Some(292);
        }
        292 => {
            return Some(if (((l.v57 as i64) < (l.v256 as i64)) || ((((l.v256 as i64).wrapping_add(1_i64)).wrapping_add((l.v256 as i64))) <= (l.v57 as i64))) { 293 } else { 295 });
        }
        293 => {
            return Some(316);
        }
        294 => {
            return Some(295);
        }
        295 => {
            l.v59 = (0_i64 as f64);
            l.v60 = (l.v59 as i64);
            return Some(if ((l.v59 as i64) < ((0.0_f64).to_bits() as i64)) { 296 } else { 297 });
        }
        296 => {
            l.v60 = 0_i64;
            return Some(297);
        }
        297 => {
            l.v61 = -1_i64;
            return Some(if ((l.v59 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 298 } else { 299 });
        }
        298 => {
            l.v61 = l.v60;
            return Some(299);
        }
        299 => {
            let _ = _InterlockedCompareExchange64(&[0_i64, ((if (l.v61 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(l.v61)), 0_i64]);
            return Some(300);
        }
        300 => {
            l.v117 = (l.a1.wrapping_add(88304_i64));
            let _ = ((l.a1.wrapping_add(88304_i64)), -1_i64);
            return Some(if (l.v117 == -1_i64) { 301 } else { 304 });
        }
        301 => {
            return Some(302);
        }
        302 => {
            let _ = sub_5909e0(&[0_i64, 0_i64, 30_i64]);
            l._ret = (0_i64 as i8);
            return None;
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v118 = (0_i64.wrapping_add(l.a1));
            let _ = (l.v310, l.v117);
            let _ = ((l.v310.wrapping_add(8_i64)), (0_i64.wrapping_add(l.a1)));
            l.v119 = (l.a1.wrapping_add(88200_i64));
            l.v120 = ((l.a1.wrapping_add(88208_i64)) as u64);
            l.v121 = (l.v310.wrapping_add(16_i64));
            return Some(if ((l.v120 as i64) > (l.v117.wrapping_sub((l.v310.wrapping_add(16_i64))))) { 305 } else { 306 });
        }
        305 => {
            let _ = sub_18ae00(&[l.v310, (l.v310.wrapping_add(16_i64)), (l.v120 as i64), 8_i64, 8_i64]);
            l.v121 = (l.v310.wrapping_add(16_i64));
            return Some(313);
        }
        306 => {
            return Some(if ((l.v120 as i64) == 0_i64) { 307 } else { 312 });
        }
        307 => {
            return Some(308);
        }
        308 => {
            let _ = ((l.v310.wrapping_add(16_i64)), ((l.v120 as i64).wrapping_add(l.v121)));
            return Some(if (l.v118 != 0_i64) { 309 } else { 310 });
        }
        309 => {
            let _ = free(&[l.v119]);
            return Some(310);
        }
        310 => {
            let _ = qmemcpy(&[l.v118, l.v310, 24_i64]);
            return Some(302);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            let _ = memcpy(&[((l.v310.wrapping_add(8_i64)).wrapping_add((8_i64.wrapping_mul(l.v121)))), l.v119, (8_i64.wrapping_mul((l.v120 as i64)))]);
            return Some(308);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            let _ = (0_i64, 0_i64);
            l.v8 = ((l.a1.wrapping_add(87316_i64)) as i32);
            l.v9 = (__OFSUB__(&[(l.v8 as i64), -1_i64]) != 0_i64);
            return Some(if ((l.v8 as i64) == -1_i64) { 317 } else { 320 });
        }
        317 => {
            let _ = sub_7337f0(&[l.v6]);
            l.v8 = ((l.a1.wrapping_add(87316_i64)) as i32);
            l.v9 = (__OFSUB__(&[(l.v8 as i64), -1_i64]) != 0_i64);
            return Some(if ((l.v8 as i64) == -1_i64) { 318 } else { 319 });
        }
        318 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part8(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1197d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a726c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a96d70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa30d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_745270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7bfb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v10 = ((l.a1.wrapping_add(87272_i64)) as u64);
            l.v11 = _InterlockedIncrement64(&[(l.v10 as i64)]);
            return Some(if ((((if (l.v11 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v9 as i64)) | (if (l.v11 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(641);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v12 = (0_i64.wrapping_add(l.a1));
            l.v13 = (l.a1.wrapping_add(87288_i64));
            let _ = ((l.v310.wrapping_add(8_i64)), (0_i64.wrapping_add(l.a1)));
            let _ = (l.v310, (l.a1.wrapping_add(87296_i64)));
            l.v14 = ((l.a1.wrapping_add(87308_i64)) as f64);
            let _ = (l.v272, (l.a1.wrapping_add(87320_i64)));
            let _ = ((l.v272.wrapping_add(8_i64)), (0_i64.wrapping_add(l.a1)));
            l.v15 = ((l.a1.wrapping_add(87332_i64)) as i32);
            l.v16 = (l.a1.wrapping_add(87336_i64));
            l.v17 = (l.a1.wrapping_add(87344_i64));
            l.v18 = _InterlockedIncrement64(&[(0_i64.wrapping_add(l.a1))]);
            return Some(if ((((if (l.v18 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v9 as i64)) | (if (l.v18 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 324 } else { 326 });
        }
        324 => {
            return Some(641);
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v268 = l.v17;
            let _ = (((l.v254 as i64).wrapping_add(1_i64)), l.v13);
            l.v254 = ((((((l.v254 as i64) >> 32) << 32) | (((l.v8 as i64) as u32) as i64))) as i128);
            l.v19 = ((0_i64.wrapping_add(l.a1)) as i128);
            l.v20 = _InterlockedIncrement64(&[(l.a1.wrapping_add(87360_i64))]);
            return Some(if ((((if (l.v20 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v9 as i64)) | (if (l.v20 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 327 } else { 329 });
        }
        327 => {
            return Some(641);
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.v21 = (l.a1.wrapping_add(87368_i64));
            l.v22 = (0_i64.wrapping_add(l.a1));
            l.v298 = ((l.a1.wrapping_add(87392_i64)) as i32);
            l.v297 = (l.a1.wrapping_add(87384_i64));
            l.v23 = (l.a1.wrapping_add(87396_i64));
            l.v24 = ((l.a1.wrapping_add(87404_i64)) as i32);
            l.v296 = ((l.a1.wrapping_add(87416_i64)) as i32);
            l.v295 = (l.a1.wrapping_add(87408_i64));
            l.v6 = (((((l.v6 as i64) >> 32) << 32) | (((l.a1.wrapping_add(87420_i64)) as u32) as i64)));
            l.v1 = (0_i64.wrapping_add(l.a1));
            l.v3 = (l.a1.wrapping_add(87432_i64));
            l.v302 = ((l.v310.wrapping_add(8_i64)) as i32);
            l.v301 = l.v310;
            l.v299 = l.v272;
            l.v300 = ((l.v272.wrapping_add(8_i64)) as i32);
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v2 = (-1_i64 as i32);
            l.v25 = (0_i64 as i8);
            return Some(330);
        }
        330 => {
            let _ = (l.v310, l.v275);
            let _ = ((l.v310.wrapping_add(8_i64)), l.v292);
            let _ = ((l.v310.wrapping_add(16_i64)), (l.v367 as i64));
            let _ = ((l.v310.wrapping_add(32_i64)), l.v290);
            let _ = ((l.v310.wrapping_add(36_i64)), l.v274);
            let _ = ((l.v310.wrapping_add(40_i64)), l.v342);
            let _ = ((l.v310.wrapping_add(48_i64)), (l.v343 as i64));
            let _ = ((l.v310.wrapping_add(52_i64)), (l.v2 as i64));
            let _ = (0_i64, 0_i64);
            let _ = ((((l.v312.wrapping_add(0_i64)) as u8) as i64), l.v273);
            let _ = ((l.v312.wrapping_add(1_i64)), (l.v294.wrapping_add(0_i64)));
            let _ = (((((l.v312.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v294.wrapping_add(3_i64)));
            let _ = ((l.v312.wrapping_add(1_i64)), (l.v10 as i64));
            l.v313 = l.v12;
            l.v314 = ((l.v254 as i64).wrapping_add(1_i64));
            l.v315 = l.v301;
            l.v316 = ((l.v302 as i64) as i32);
            l.v317 = ((l.v14 as i64) as f64);
            l.v318 = ((l.v254 as i64) as i32);
            l.v319 = l.v299;
            l.v320 = ((l.v300 as i64) as i32);
            l.v321 = ((l.v15 as i64) as i32);
            l.v322 = l.v16;
            l.v323 = l.v268;
            let _ = (l.v324, (l.v19 as i64));
            l.v325 = l.v21;
            l.v326 = l.v22;
            l.v328 = ((l.v298 as i64) as i32);
            l.v327 = l.v297;
            l.v329 = l.v23;
            l.v330 = ((l.v24 as i64) as i32);
            l.v331 = l.v295;
            l.v332 = ((l.v296 as i64) as i32);
            l.v333 = (l.v6 as i32);
            l.v334 = l.v1;
            l.v335 = l.v3;
            l.v336 = ((l.v25 as i64) as i8);
            l.v337 = (l.v13 as i8);
            return Some(if ((l.a1.wrapping_add(87056_i64)) == -2_i64) { 331 } else { 332 });
        }
        331 => {
            let _ = sub_172730(&[0_i64, 3_i64, 0_i64, (l.v294.wrapping_add(3_i64)), l.v12, l.v21]);
            return Some(332);
        }
        332 => {
            l.v292 = (((((l.v292 as i64) >> 32) << 32) | ((l.v13 as u32) as i64)));
            let _ = sub_1a96d70(&[l.v309, (l.a1.wrapping_add(87768_i64)), 0_i64, 5_i64]);
            l.v307 = ((l.a1.wrapping_add(88092_i64)) as u32);
            l.v306 = (l.a1.wrapping_add(88084_i64));
            l.v105 = ((l.a1.wrapping_add(87228_i64)) as u32);
            l.v106 = ((0_i64.wrapping_add(l.a1)) as u32);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v324);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v312.wrapping_add(1_i64)));
            l.v304 = ((l.v105 as i64) as u32);
            l.v305 = ((l.v106 as i64) as u32);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v309);
            l.v107 = (0_i64.wrapping_add(l.a1));
            let _ = ((0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(l.a1)));
            l.v262 = (0_i64 as f64);
            l.v108 = (l.a1.wrapping_add(87768_i64));
            l.v258 = (l.a1.wrapping_add(87776_i64));
            l.v109 = ((l.a1.wrapping_add(57437_i64)) as i8);
            return Some(if ((l.v109 as i64) != 0_i64) { 333 } else { 336 });
        }
        333 => {
            l.v110 = (((l.v109 as i64).wrapping_sub(1_i64)) as i8);
            let _ = ((l.a1.wrapping_add(57437_i64)), (l.v110 as i64));
            return Some(if (((l.v110 as i64) == 0_i64) && ((0_i64.wrapping_add(l.a1)) != -1_i64)) { 334 } else { 335 });
        }
        334 => {
            l.v111 = (l.a1.wrapping_add(84816_i64));
            l.v112 = (l.a1.wrapping_add(84824_i64));
            let _ = (l.v272, 2_i64);
            let _ = ({ let _ = l.v111; l.v272 });
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.v113 = (((if ((l.a1.wrapping_add(83516_i64)) != -1_i64) { 1_i64 } else { 0_i64 }) | ((l.a1.wrapping_add(83549_i64)) | ((l.a1.wrapping_add(83548_i64)) ^ 1_i64))) as i8);
            return Some(if ((((if ((l.a1.wrapping_add(83516_i64)) != -1_i64) { 1_i64 } else { 0_i64 }) | (((l.a1.wrapping_add(83549_i64)) | ((l.a1.wrapping_add(83548_i64)) ^ 1_i64)) & 1_i64)) != 0_i64) && (((0_i64.wrapping_add(l.a1)) == -2_i64) || (((l.a1.wrapping_add(82196_i64)) == 0_i64) || (((l.a1.wrapping_add(82164_i64)) != -1_i64) || ((l.a1.wrapping_add(82197_i64)) != 0_i64))))) { 337 } else { 339 });
        }
        337 => {
            return Some(357);
        }
        338 => {
            return Some(339);
        }
        339 => {
            let _ = ((l.v272.wrapping_add(48_i64)), (l.v307 as i64));
            let _ = ((l.v272.wrapping_add(40_i64)), l.v306);
            let _ = (l.v272, 0_i64);
            let _ = ((l.v272.wrapping_add(8_i64)), 17_i64);
            let _ = ((l.v272.wrapping_add(16_i64)), __PAIR64__(&[(l.v106 as i64), (l.v105 as i64)]));
            let _ = ((l.v272.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(52_i64)), 17_i64);
            let _ = ((l.v272.wrapping_add(56_i64)), 4_i64);
            let _ = ((l.v272.wrapping_add(64_i64)), 0_i64);
            l.v273 = (((((l.v273 as i64) >> 32) << 32) | (((l.v106 as i64) as u32) as i64)));
            l.v275 = (((((l.v275 as i64) >> 32) << 32) | (((l.v105 as i64) as u32) as i64)));
            l.v114 = sub_1a726c0(&[(l.v108.wrapping_add(16_i64)), l.v272]);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v272.wrapping_add(16_i64)));
            let _ = (l.v278, (l.v272.wrapping_add(24_i64)));
            let _ = ((l.v278.wrapping_add(16_i64)), l.v306);
            let _ = ((l.v279 as i64), ((l.v307 as i64) | 73014444032_i64));
            l.v269 = l.v114;
            let _ = (0_i64, l.v114);
            let _ = ((l.v278.wrapping_add(4_i64)), 4294967297_i64);
            let _ = ((l.v278.wrapping_add(12_i64)), 1_i64);
            let _ = (((l.v279 as i64).wrapping_add(1_i64)), 4_i64);
            let _ = ((l.v280 as i64), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v284 = (((((l.v284 as i64) >> 32) << 32) | ((-1_i64 as u32) as i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v283 as i64).wrapping_add(1_i64)), -4294967296_i64);
            l.v286 = 0_i64;
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            let _ = sub_1aa30d0(&[l.v272, 0_i64, 0_i64]);
            let _ = sub_7bfb60(&[l.a1, l.v108, l.v258, l.v309, l.v272, 0_i64, l.v306]);
            return Some(if (((l.v113 as i64) & 1_i64) != 0_i64) { 340 } else { 368 });
        }
        340 => {
            return Some(if ((0_i64.wrapping_add(l.a1)) == -2_i64) { 341 } else { 345 });
        }
        341 => {
            l.v107 = (0_i64.wrapping_add(l.a1));
            return Some(if (_InterlockedDecrement64(&[l.v272]) == 0_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(347);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(353);
        }
        345 => {
            let _ = sub_745270(&[(0_i64.wrapping_add(l.a1)), l.v108, l.v309, 0_i64, l.v275, l.v273]);
            l.v107 = (0_i64.wrapping_add(l.a1));
            return Some(if (_InterlockedDecrement64(&[l.v272]) == 0_i64) { 346 } else { 352 });
        }
        346 => {
            return Some(347);
        }
        347 => {
            let _ = sub_1197d30(&[l.v272]);
            return Some(if (_InterlockedDecrement64(&[(l.v272.wrapping_add(8_i64))]) != 0_i64) { 348 } else { 350 });
        }
        348 => {
            return Some(355);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(363);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(if (_InterlockedDecrement64(&[(l.v272.wrapping_add(8_i64))]) != 0_i64) { 354 } else { 362 });
        }
        354 => {
            return Some(355);
        }
        355 => {
            l.v115 = l.v269;
            return Some(if (_InterlockedDecrement64(&[l.v269]) != 0_i64) { 356 } else { 359 });
        }
        356 => {
            return Some(357);
        }
        357 => {
            let _ = sub_7bfb60(&[l.a1, l.v108, l.v258, l.v309, l.v324, (l.v312.wrapping_add(1_i64)), l.v306]);
            l.v116 = (l.a1.wrapping_add(87056_i64));
            return Some(385);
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

// split-helper 10/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part9(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1197d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a679f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a6b7b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a6d6d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aad900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ab01d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b176b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_288040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_745270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = sub_1a9fb40(&[l.v115]);
            return Some(357);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            let _ = sub_1a9fb40(&[(l.v272.wrapping_add(8_i64))]);
            l.v115 = l.v269;
            return Some(if (_InterlockedDecrement64(&[l.v269]) != 0_i64) { 364 } else { 366 });
        }
        364 => {
            return Some(357);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(360);
        }
        367 => {
            return Some(368);
        }
        368 => {
            let _ = sub_745270(&[(l.a1.wrapping_add(83376_i64)), l.v108, l.v309, 0_i64, l.v275, l.v273]);
            l.v116 = (l.a1.wrapping_add(87056_i64));
            return Some(if (_InterlockedDecrement64(&[l.v272]) != 0_i64) { 369 } else { 377 });
        }
        369 => {
            l.v107 = (0_i64.wrapping_add(l.a1));
            return Some(if (_InterlockedDecrement64(&[(l.v272.wrapping_add(8_i64))]) != 0_i64) { 370 } else { 376 });
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v122 = l.v269;
            return Some(if (_InterlockedDecrement64(&[l.v269]) != 0_i64) { 372 } else { 374 });
        }
        372 => {
            return Some(385);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(383);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(381);
        }
        377 => {
            let _ = sub_1197d30(&[l.v272]);
            l.v107 = (0_i64.wrapping_add(l.a1));
            return Some(if (_InterlockedDecrement64(&[(l.v272.wrapping_add(8_i64))]) != 0_i64) { 378 } else { 380 });
        }
        378 => {
            return Some(371);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(381);
        }
        381 => {
            let _ = sub_1a9fb40(&[(l.v272.wrapping_add(8_i64))]);
            l.v122 = l.v269;
            return Some(if (_InterlockedDecrement64(&[l.v269]) == 0_i64) { 382 } else { 384 });
        }
        382 => {
            return Some(383);
        }
        383 => {
            let _ = sub_1a9fb40(&[l.v122]);
            return Some(384);
        }
        384 => {
            return Some(385);
        }
        385 => {
            let _ = ((l.a1.wrapping_add(86808_i64)), (0_i64.wrapping_sub((l.v262 as i64))));
            l.v259 = (0_i64 as f64);
            let _ = qmemcpy(&[l.v272, l.v309, 32_i64]);
            let _ = sub_1a679f0(&[(l.v340 as i64), l.v272]);
            return Some(if (0_i64 != 0_i64) { 386 } else { 391 });
        }
        386 => {
            l.v123 = (0_i64 as f64);
            l.v124 = 0_i64;
            return Some(if ((l.v123 as i64) >= ((0.0_f64).to_bits() as i64)) { 387 } else { 388 });
        }
        387 => {
            l.v124 = (l.v123 as i64);
            return Some(388);
        }
        388 => {
            l.v125 = -1_i64;
            return Some(if ((l.v123 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 389 } else { 390 });
        }
        389 => {
            l.v125 = l.v124;
            return Some(390);
        }
        390 => {
            let _ = (0_i64, ((if (l.v125 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(l.v125)));
            return Some(391);
        }
        391 => {
            l.v126 = (l.a1.wrapping_add(88184_i64));
            return Some(if (l.v126 != 0_i64) { 392 } else { 400 });
        }
        392 => {
            let _ = ((l.a1.wrapping_add(88184_i64)), 0_i64);
            l.v127 = (l.a1.wrapping_add(88176_i64));
            let _ = ((l.v272.wrapping_add(24_i64)), l.v341);
            let _ = ((l.v272.wrapping_add(8_i64)), (l.v340 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v283 = (8_i64 as i128);
            let _ = (l.v272, 1_i64);
            let _ = ((l.v272.wrapping_add(32_i64)), l.v127);
            let _ = ((l.v272.wrapping_add(40_i64)), (l.v127.wrapping_add((24_i64.wrapping_mul(l.v126)))));
            let _ = ((l.v272.wrapping_add(48_i64)), l.v107);
            let _ = ((l.v272.wrapping_add(56_i64)), l.v126);
            let _ = ((l.v272.wrapping_add(64_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(72_i64)), 0_i64);
            l.v128 = sub_1ab01d0(&[((l.a1.wrapping_add(87776_i64)).wrapping_add(16_i64)), l.v272, 0_i64, 0_i64]);
            let _ = (l.v278, (l.v283 as i64));
            let _ = (0_i64, 0_i64);
            let _ = sub_1a6d6d0(&[0_i64, (l.a1.wrapping_add(87776_i64))]);
            let _ = sub_288040(&[(l.v272.wrapping_add(32_i64))]);
            return Some(if ((l.v272 != 0_i64) && ((l.v272.wrapping_add(8_i64)) != 0_i64)) { 393 } else { 399 });
        }
        393 => {
            let _ = sub_1b176b0(&[((l.v272.wrapping_add(8_i64)).wrapping_add(16_i64)), (l.v272.wrapping_add(16_i64))]);
            return Some(if (_InterlockedDecrement64(&[(l.v272.wrapping_add(8_i64))]) == 0_i64) { 394 } else { 395 });
        }
        394 => {
            let _ = sub_1a6b7b0(&[(l.v272.wrapping_add(8_i64))]);
            return Some(395);
        }
        395 => {
            return Some(if (_InterlockedDecrement64(&[(l.v272.wrapping_add(24_i64))]) == 0_i64) { 396 } else { 398 });
        }
        396 => {
            l.v129 = (l.v272.wrapping_add(24_i64));
            return Some(397);
        }
        397 => {
            let _ = sub_1aad900(&[l.v129]);
            return Some(398);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(408);
        }
        _ => None,
    }
}

// split-helper 11/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part10(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1197d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a6b7b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a6d6d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aab320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ab01d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b176b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = ((0_i64.wrapping_add(3_i64)), l.v341);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v340 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = (l.v278, 8_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v128 = sub_1ab01d0(&[((l.a1.wrapping_add(87776_i64)).wrapping_add(16_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v272.wrapping_add(32_i64)), l.v278);
            let _ = (l.v272, 0_i64);
            let _ = sub_1a6d6d0(&[l.v272, (l.a1.wrapping_add(87776_i64))]);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 401 } else { 407 });
        }
        401 => {
            let _ = sub_1b176b0(&[((0_i64.wrapping_add(1_i64)).wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (_InterlockedDecrement64(&[(0_i64.wrapping_add(1_i64))]) == 0_i64) { 402 } else { 403 });
        }
        402 => {
            let _ = sub_1a6b7b0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(403);
        }
        403 => {
            return Some(if (_InterlockedDecrement64(&[(0_i64.wrapping_add(3_i64))]) == 0_i64) { 404 } else { 406 });
        }
        404 => {
            l.v129 = (0_i64.wrapping_add(3_i64));
            return Some(397);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(if (l.v116 == -2_i64) { 409 } else { 435 });
        }
        409 => {
            return Some(if (0_i64 != 0_i64) { 410 } else { 411 });
        }
        410 => {
            let _ = (0_i64, 0_i64);
            return Some(411);
        }
        411 => {
            return Some(if ((l.v310.wrapping_add(52_i64)) != -1_i64) { 412 } else { 417 });
        }
        412 => {
            let _ = sub_1aab320(&[l.v310, (((l.v312.wrapping_add(0_i64)) as u32) as i64)]);
            return Some(if (_InterlockedDecrement64(&[(l.v310.wrapping_add(8_i64))]) == 0_i64) { 413 } else { 414 });
        }
        413 => {
            let _ = sub_1a9fb40(&[(l.v310.wrapping_add(8_i64))]);
            return Some(414);
        }
        414 => {
            return Some(if (_InterlockedDecrement64(&[l.v310]) == 0_i64) { 415 } else { 416 });
        }
        415 => {
            let _ = sub_1a9fae0(&[l.v310]);
            return Some(416);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(if (_InterlockedDecrement64(&[(l.v312.wrapping_add(1_i64))]) != 0_i64) { 418 } else { 426 });
        }
        418 => {
            return Some(if (_InterlockedDecrement64(&[(l.v324.wrapping_add(0_i64))]) != 0_i64) { 419 } else { 425 });
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(if (_InterlockedDecrement64(&[(l.v324.wrapping_add(1_i64))]) == 0_i64) { 421 } else { 423 });
        }
        421 => {
            return Some(432);
        }
        422 => {
            return Some(423);
        }
        423 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(430);
        }
        426 => {
            let _ = sub_1a9fb40(&[(l.v312.wrapping_add(1_i64))]);
            return Some(if (_InterlockedDecrement64(&[(l.v324.wrapping_add(0_i64))]) != 0_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(420);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            let _ = sub_1197d30(&[(l.v324.wrapping_add(0_i64))]);
            return Some(if (_InterlockedDecrement64(&[(l.v324.wrapping_add(1_i64))]) == 0_i64) { 431 } else { 433 });
        }
        431 => {
            return Some(432);
        }
        432 => {
            let _ = sub_1a9fb40(&[(l.v324.wrapping_add(1_i64))]);
            return Some(433);
        }
        433 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        434 => {
            return Some(435);
        }
        435 => {
            l.v263 = l.v128;
            return Some(if ((0_i64.wrapping_add(l.a1)) != 0_i64) { 436 } else { 642 });
        }
        436 => {
            l.v130 = malloc(&[32_i64]);
            return Some(if (l.v130 == 0_i64) { 437 } else { 439 });
        }
        437 => {
            return Some(668);
        }
        438 => {
            return Some(439);
        }
        439 => {
            l.v131 = l.v130;
            let _ = (l.v130, 1_i64);
            let _ = ((l.v130.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v130.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(24_i64)), 1_i64);
            l.v132 = malloc(&[32_i64]);
            return Some(if (l.v132 == 0_i64) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part11(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_590d80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(668);
        }
        441 => {
            return Some(442);
        }
        442 => {
            let _ = (l.v132, 1_i64);
            let _ = ((l.v132.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v132.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v132.wrapping_add(24_i64)), 1_i64);
            l.v274 = l.v310;
            l.v290 = (l.v310.wrapping_add(8_i64));
            let _ = (l.v278, (l.v310.wrapping_add(48_i64)));
            let _ = (0_i64, (l.v310.wrapping_add(16_i64)));
            l.v275 = (((((l.v275 as i64) >> 32) << 32) | (((l.v310.wrapping_add(52_i64)) as u32) as i64)));
            let _ = (0_i64, 0_i64);
            l.v253 = ((l.v312.wrapping_add(0_i64)) as u8);
            let _ = (((l.v288 as i64).wrapping_add(3_i64)), ((((l.v312.wrapping_add(0_i64)) as u64) >> 32) as i64));
            l.v288 = ((((((l.v288 as i64) >> 32) << 32) | (((l.v312.wrapping_add(1_i64)) as u32) as i64))) as i128);
            l.v270 = (l.v312.wrapping_add(1_i64));
            l.v133 = (l.v324.wrapping_add(0_i64));
            l.v134 = (l.v324.wrapping_add(1_i64));
            return Some(if (_InterlockedIncrement64(&[l.v131]) > 0_i64) { 443 } else { 640 });
        }
        443 => {
            l.v273 = l.v132;
            return Some(if (_InterlockedIncrement64(&[l.v132]) > 0_i64) { 444 } else { 639 });
        }
        444 => {
            return Some(if ((l.a1.wrapping_add(88103_i64)) != 0_i64) { 445 } else { 447 });
        }
        445 => {
            return Some(646);
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(if ((l.a1.wrapping_add(87708_i64)) != -1_i64) { 449 } else { 454 });
        }
        449 => {
            l.v147 = ((l.a1.wrapping_add(87176_i64)) as u64);
            l.v148 = (l.a1.wrapping_add(87200_i64));
            return Some(if (l.v148 == (l.v147 as i64)) { 450 } else { 451 });
        }
        450 => {
            let _ = sub_18d430(&[(l.a1.wrapping_add(87176_i64))]);
            l.v147 = ((l.a1.wrapping_add(87176_i64)) as u64);
            l.v148 = (l.a1.wrapping_add(87200_i64));
            return Some(451);
        }
        451 => {
            let _ = ((l.a1.wrapping_add(87200_i64)), (l.v148.wrapping_add(1_i64)));
            l.v149 = (((l.a1.wrapping_add(87192_i64)).wrapping_add(l.v148)) as u64);
            l.v150 = (0_i64 as u64);
            return Some(if ((l.v149 as i64) >= (l.v147 as i64)) { 452 } else { 453 });
        }
        452 => {
            l.v150 = ((l.v147 as i64) as u64);
            return Some(453);
        }
        453 => {
            let _ = (((0_i64.wrapping_add(l.a1)).wrapping_add((8_i64.wrapping_mul(((l.v149 as i64).wrapping_sub((l.v150 as i64))))))), l.v128);
            return Some(454);
        }
        454 => {
            l.v308 = l.v134;
            return Some(if (l.v131 != 0_i64) { 455 } else { 474 });
        }
        455 => {
            l.v151 = l.v116;
            return Some(if (l.v151 == -1_i64) { 456 } else { 459 });
        }
        456 => {
            l.v158 = l.v131;
            return Some(if (_InterlockedDecrement64(&[l.v273]) == 0_i64) { 457 } else { 458 });
        }
        457 => {
            let _ = sub_1cf6440(&[l.v273]);
            l.v158 = l.v131;
            return Some(458);
        }
        458 => {
            return Some(473);
        }
        459 => {
            l.v152 = malloc(&[16_i64]);
            return Some(if (l.v152 == 0_i64) { 460 } else { 462 });
        }
        460 => {
            return Some(625);
        }
        461 => {
            return Some(462);
        }
        462 => {
            let _ = (l.v152, l.v273);
            let _ = ((l.v152.wrapping_add(8_i64)), 1_i64);
            l.v153 = (0_i64.wrapping_add(l.a1));
            let _ = ((l.v272.wrapping_add(24_i64)), l.v128);
            let _ = (l.v272, 1_i64);
            let _ = ((l.v272.wrapping_add(8_i64)), l.v152);
            let _ = ((l.v272.wrapping_add(16_i64)), 1_i64);
            let _ = sub_590d80(&[0_i64, l.v151, l.v153, l.v272]);
            l.v154 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 463 } else { 472 });
        }
        463 => {
            l.v276 = l.v131;
            l.v155 = (0_i64.wrapping_add(2_i64));
            l.v156 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 464 } else { 469 });
        }
        464 => {
            l.v157 = (0_i64.wrapping_add(1_i64));
            return Some(465);
        }
        465 => {
            return Some(if (_InterlockedDecrement64(&[l.v157]) == 0_i64) { 466 } else { 467 });
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v157 = (l.v157 as i64).wrapping_add(2_i64);
            l.v155 = (l.v155 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v155 != 0_i64) { 465 } else { 468 });
        }
        468 => {
            return Some(469);
        }
        469 => {
            l.v131 = l.v276;
            return Some(if (l.v154 != 0_i64) { 470 } else { 471 });
        }
        470 => {
            let _ = free(&[l.v156]);
            return Some(471);
        }
        471 => {
            return Some(472);
        }
        472 => {
            l.v158 = l.v131;
            l.v134 = l.v308;
            l.v128 = l.v263;
            return Some(473);
        }
        473 => {
            return Some(475);
        }
        474 => {
            l.v158 = 0_i64;
            return Some(475);
        }
        475 => {
            return Some(if ((l.a1.wrapping_add(87708_i64)) != -1_i64) { 476 } else { 583 });
        }
        476 => {
            l.v289 = l.v133;
            return Some(if (l.v275 == -1_i64) { 477 } else { 501 });
        }
        477 => {
            l.v178 = (((0_i64.wrapping_add(l.a1)).wrapping_add(1_i64)) as u64);
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v178 as i64));
            l.v180 = (sub_b68380(&[l.v158]) as f64);
            l.v181 = ((l.a1.wrapping_add(87528_i64)) as f64);
            return Some(if ((l.v181 as i64) <= ((0.0_f64).to_bits() as i64)) { 478 } else { 479 });
        }
        478 => {
            l.v182 = ((l.a1.wrapping_add(87536_i64)) as f64);
            return Some(480);
        }
        479 => {
            l.v182 = ((((fmin(&[((l.v180 as i64).wrapping_sub((l.v181 as i64))), ((50.0_f64).to_bits() as i64)]).wrapping_sub((l.a1.wrapping_add(87536_i64)))).wrapping_mul(((0.05_f64).to_bits() as i64))).wrapping_add((l.a1.wrapping_add(87536_i64)))) as f64);
            let _ = ((l.a1.wrapping_add(87536_i64)), (l.v182 as i64));
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part12(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18aac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa9fd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = ((l.a1.wrapping_add(87528_i64)), (l.v180 as i64));
            l.v209 = (((l.v182 as i64).wrapping_mul(((1.5_f64).to_bits() as i64))) as f64);
            l.v210 = (0_i64.wrapping_add(l.a1));
            l.v211 = (l.v210.wrapping_add(16_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v210.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 481 } else { 482 });
        }
        481 => {
            l.v266 = ((l.v209 as i64) as f64);
            let _ = sub_220730(&[(l.v210.wrapping_add(16_i64))]);
            l.v209 = ((l.v266 as i64) as f64);
            l.v211 = (l.v210.wrapping_add(16_i64));
            return Some(482);
        }
        482 => {
            l.v212 = (fmin(&[(l.v209 as i64), ((4.0_f64).to_bits() as i64)]) as f64);
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 483 } else { 484 });
        }
        483 => {
            l.v242 = l.v211;
            l.v267 = ((l.v212 as i64) as f64);
            l.v243 = (sub_220540(&[l.v179]) as i8);
            l.v212 = ((l.v267 as i64) as f64);
            l.v211 = l.v242;
            l.v213 = (((l.v243 as i64) ^ 1_i64) as i8);
            return Some(485);
        }
        484 => {
            l.v213 = (0_i64 as i8);
            return Some(485);
        }
        485 => {
            let _ = ((l.v210.wrapping_add(356_i64)), 0_i64);
            let _ = ((l.v210.wrapping_add(312_i64)), (l.v178 as i64));
            let _ = ((l.v210.wrapping_add(344_i64)), (l.v212 as i64));
            return Some(if (l.v131 != 0_i64) { 486 } else { 493 });
        }
        486 => {
            l.v214 = (l.v210.wrapping_add(56_i64));
            return Some(if (l.v214 == (l.v210.wrapping_add(40_i64))) { 487 } else { 488 });
        }
        487 => {
            let _ = sub_18aac0(&[(l.v210.wrapping_add(40_i64)), l.v211]);
            l.v211 = (l.v210.wrapping_add(16_i64));
            return Some(488);
        }
        488 => {
            l.v215 = (l.v210.wrapping_add(48_i64));
            l.v216 = (16_i64.wrapping_mul(l.v214));
            let _ = ((l.v215.wrapping_add(l.v216)), (l.v178 as i64));
            let _ = ((l.v215.wrapping_add((l.v216.wrapping_add(8_i64)))), l.v131);
            let _ = ((l.v210.wrapping_add(56_i64)), (l.v214.wrapping_add(1_i64)));
            return Some(if (l.v214 > 63_i64) { 489 } else { 492 });
        }
        489 => {
            l.v217 = (l.v210.wrapping_add(48_i64));
            l.v218 = (l.v217.wrapping_add(1_i64));
            let _ = memmove(&[l.v217, (l.v217.wrapping_add(2_i64)), ((16_i64.wrapping_mul((l.v214.wrapping_add(1_i64)))).wrapping_sub(16_i64))]);
            l.v211 = (l.v210.wrapping_add(16_i64));
            let _ = ((l.v210.wrapping_add(56_i64)), l.v214);
            return Some(if (_InterlockedDecrement64(&[l.v218]) == 0_i64) { 490 } else { 491 });
        }
        490 => {
            let _ = sub_1cf6440(&[l.v218]);
            l.v211 = (l.v210.wrapping_add(16_i64));
            return Some(491);
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(if (((l.v213 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 494 } else { 497 });
        }
        494 => {
            l.v245 = l.v211;
            l.v246 = (sub_220540(&[l.v179]) as i8);
            l.v211 = l.v245;
            return Some(if ((l.v246 as i64) == 0_i64) { 495 } else { 496 });
        }
        495 => {
            let _ = ((l.v210.wrapping_add(20_i64)), 1_i64);
            return Some(496);
        }
        496 => {
            return Some(497);
        }
        497 => {
            l.v219 = (_InterlockedExchange(&[l.v211, 0_i64]) as i32);
            l.v133 = l.v289;
            return Some(if ((l.v219 as i64) == 2_i64) { 498 } else { 499 });
        }
        498 => {
            let _ = syscall(&[202_i64, l.v211, 129_i64, 1_i64]);
            return Some(499);
        }
        499 => {
            let _ = _InterlockedIncrement(&[(l.v210.wrapping_add(360_i64))]);
            let _ = syscall(&[202_i64, (l.v210.wrapping_add(360_i64)), 129_i64, 2147483647_i64]);
            return Some(543);
        }
        500 => {
            return Some(501);
        }
        501 => {
            let _ = (l.v272, l.v274);
            let _ = ((l.v272.wrapping_add(8_i64)), l.v290);
            let _ = ((l.v272.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(48_i64)), l.v278);
            let _ = ((l.v272.wrapping_add(52_i64)), l.v275);
            let _ = ((l.v272.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(88_i64)), (l.v253 as i64));
            let _ = ((l.v272.wrapping_add(89_i64)), (l.v288 as i64));
            let _ = ((l.v272.wrapping_add(92_i64)), ((l.v288 as i64).wrapping_add(3_i64)));
            l.v275 = (l.a1.wrapping_add(87056_i64));
            let _ = sub_1aa9fd0(&[(l.a1.wrapping_add(87776_i64)), l.v272]);
            l.v161 = (((0_i64.wrapping_add(l.a1)).wrapping_add(1_i64)) as u64);
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v161 as i64));
            l.v164 = (sub_b68380(&[l.v162]) as f64);
            l.v165 = ((l.a1.wrapping_add(87528_i64)) as f64);
            return Some(if ((l.v165 as i64) <= ((0.0_f64).to_bits() as i64)) { 502 } else { 503 });
        }
        502 => {
            l.v166 = ((l.a1.wrapping_add(87536_i64)) as f64);
            return Some(504);
        }
        503 => {
            l.v166 = ((((fmin(&[((l.v164 as i64).wrapping_sub((l.v165 as i64))), ((50.0_f64).to_bits() as i64)]).wrapping_sub((l.a1.wrapping_add(87536_i64)))).wrapping_mul(((0.05_f64).to_bits() as i64))).wrapping_add((l.a1.wrapping_add(87536_i64)))) as f64);
            let _ = ((l.a1.wrapping_add(87536_i64)), (l.v166 as i64));
            return Some(504);
        }
        504 => {
            let _ = ((l.a1.wrapping_add(87528_i64)), (l.v164 as i64));
            l.v183 = (((l.v166 as i64).wrapping_mul(((1.5_f64).to_bits() as i64))) as f64);
            l.v184 = (0_i64.wrapping_add(l.a1));
            l.v185 = (l.v184.wrapping_add(16_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v184.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 505 } else { 506 });
        }
        505 => {
            let _ = (l.v274, (l.v183 as i64));
            let _ = sub_220730(&[(l.v184.wrapping_add(16_i64))]);
            l.v183 = (l.v274 as f64);
            l.v185 = (l.v184.wrapping_add(16_i64));
            return Some(506);
        }
        506 => {
            l.v186 = (fmin(&[(l.v183 as i64), ((4.0_f64).to_bits() as i64)]) as f64);
            l.v276 = l.v131;
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 507 } else { 508 });
        }
        507 => {
            l.v241 = l.v185;
            let _ = (l.v274, (l.v186 as i64));
            l.v187 = (sub_220540(&[l.v163]) as i32);
            l.v186 = (l.v274 as f64);
            l.v185 = l.v241;
            l.v187 = ((((((l.v187 as i64) >> 8) << 8) | ((((l.v187 as i64) ^ 1_i64) as u8) as i64))) as i32);
            return Some(509);
        }
        508 => {
            l.v187 = (0_i64 as i32);
            return Some(509);
        }
        509 => {
            let _ = ((l.v184.wrapping_add(344_i64)), (l.v186 as i64));
            let _ = ((l.v184.wrapping_add(355_i64)), 0_i64);
            let _ = ((l.v184.wrapping_add(320_i64)), (l.v161 as i64));
            l.v188 = (l.v184.wrapping_add(48_i64));
            l.v189 = (l.v184.wrapping_add(56_i64));
            let _ = ((l.v184.wrapping_add(56_i64)), 0_i64);
            return Some(if (l.v189 == 0_i64) { 510 } else { 512 });
        }
        510 => {
            l.v191 = 0_i64;
            l.v193 = 0_i64;
            return Some(518);
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v274 = (((((l.v274 as i64) >> 32) << 32) | (((l.v187 as i64) as u32) as i64)));
            l.v190 = malloc(&[(16_i64.wrapping_mul(l.v189))]);
            return Some(if (l.v190 != 0_i64) { 513 } else { 569 });
        }
        513 => {
            l.v191 = l.v190;
            l.v192 = (((16_i64.wrapping_mul(l.v189)).wrapping_sub(16_i64)) as u64);
            l.v163 = ((((l.v192 as i64).wrapping_shr((4_i64 as u32))).wrapping_add(1_i64)) & 3_i64);
            return Some(if ((l.v192 as i64) >= 48_i64) { 514 } else { 564 });
        }
        514 => {
            l.v195 = ((((l.v192 as i64).wrapping_shr((4_i64 as u32))).wrapping_add(1_i64)) & 2305843009213693948_i64);
            l.v196 = 0_i64;
            l.v193 = 0_i64;
            l.v185 = (l.v184.wrapping_add(16_i64));
            l.v187 = ((((((l.v187 as i64) >> 8) << 8) | ((l.v274 as u8) as i64))) as i32);
            return Some(515);
        }
        515 => {
            l.v197 = l.v196;
            let _ = ((l.v191.wrapping_add(l.v196)), (l.v188.wrapping_add((l.v196.wrapping_add(8_i64)))));
            let _ = ((l.v191.wrapping_add((l.v196.wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v191.wrapping_add((l.v196.wrapping_add(16_i64)))), (l.v188.wrapping_add((l.v196.wrapping_add(24_i64)))));
            let _ = ((l.v191.wrapping_add((l.v196.wrapping_add(24_i64)))), 0_i64);
            let _ = ((l.v191.wrapping_add((l.v196.wrapping_add(32_i64)))), (l.v188.wrapping_add((l.v196.wrapping_add(40_i64)))));
            let _ = ((l.v191.wrapping_add((l.v196.wrapping_add(40_i64)))), 0_i64);
            let _ = ((l.v191.wrapping_add((l.v196.wrapping_add(48_i64)))), (l.v188.wrapping_add((l.v196.wrapping_add(56_i64)))));
            let _ = ((l.v191.wrapping_add((l.v196.wrapping_add(56_i64)))), 0_i64);
            l.v193 = (l.v193.wrapping_add(4_i64));
            l.v196 = (l.v196 as i64).wrapping_add(64_i64);
            return Some(if (l.v195 != l.v193) { 515 } else { 516 });
        }
        516 => {
            return Some(if (l.v163 == 0_i64) { 517 } else { 563 });
        }
        517 => {
            return Some(518);
        }
        518 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v189);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v191);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v193);
            return Some(if (((l.v187 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 519 } else { 522 });
        }
        519 => {
            l.v244 = (sub_220540(&[l.v163]) as i8);
            l.v185 = (l.v184.wrapping_add(16_i64));
            return Some(if ((l.v244 as i64) == 0_i64) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part13(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18aac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_590d80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = ((l.v184.wrapping_add(20_i64)), 1_i64);
            return Some(521);
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(if (_InterlockedExchange(&[l.v185, 0_i64]) == 2_i64) { 523 } else { 524 });
        }
        523 => {
            let _ = syscall(&[202_i64, l.v185, 129_i64, 1_i64]);
            return Some(524);
        }
        524 => {
            let _ = _InterlockedIncrement(&[(l.v184.wrapping_add(360_i64))]);
            let _ = syscall(&[202_i64, (l.v184.wrapping_add(360_i64)), 129_i64, 2147483647_i64]);
            return Some(if (l.v276 != 0_i64) { 525 } else { 528 });
        }
        525 => {
            return Some(if (l.v193 == l.v189) { 526 } else { 527 });
        }
        526 => {
            let _ = sub_18aac0(&[l.ptr, l.v200]);
            l.v191 = (l.ptr.wrapping_add(1_i64));
            return Some(527);
        }
        527 => {
            l.v201 = (16_i64.wrapping_mul(l.v193));
            l.v131 = l.v276;
            let _ = ((l.v191.wrapping_add(l.v201)), l.v276);
            let _ = ((l.v191.wrapping_add((l.v201.wrapping_add(8_i64)))), 1_i64);
            l.v193 = (l.v193.wrapping_add(1_i64));
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v193);
            return Some(529);
        }
        528 => {
            l.v131 = 0_i64;
            return Some(529);
        }
        529 => {
            l.v133 = l.v289;
            return Some(if (l.v275 == -1_i64) { 530 } else { 540 });
        }
        530 => {
            l.v206 = (l.ptr.wrapping_add(1_i64));
            return Some(if (l.v193 != 0_i64) { 531 } else { 536 });
        }
        531 => {
            l.v208 = (l.ptr.wrapping_add(1_i64));
            return Some(532);
        }
        532 => {
            return Some(if (_InterlockedDecrement64(&[l.v208]) == 0_i64) { 533 } else { 534 });
        }
        533 => {
            return Some(534);
        }
        534 => {
            l.v208 = (l.v208 as i64).wrapping_add(2_i64);
            l.v193 = (l.v193.wrapping_sub(1_i64));
            return Some(if (l.v193 != 0_i64) { 532 } else { 535 });
        }
        535 => {
            return Some(536);
        }
        536 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 537 } else { 539 });
        }
        537 => {
            return Some(543);
        }
        538 => {
            return Some(539);
        }
        539 => {
            return Some(561);
        }
        540 => {
            return Some(if (l.v193 == 0_i64) { 541 } else { 548 });
        }
        541 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 542 } else { 545 });
        }
        542 => {
            return Some(543);
        }
        543 => {
            l.v134 = l.v308;
            return Some(632);
        }
        544 => {
            return Some(545);
        }
        545 => {
            l.v220 = (l.ptr.wrapping_add(1_i64));
            return Some(546);
        }
        546 => {
            let _ = free(&[l.v220]);
            return Some(543);
        }
        547 => {
            return Some(548);
        }
        548 => {
            l.v202 = (l.a1.wrapping_add(87056_i64));
            l.v203 = (0_i64.wrapping_add(l.a1));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v263);
            let _ = qmemcpy(&[0_i64, l.ptr, 24_i64]);
            let _ = sub_590d80(&[0_i64, l.v202, l.v203, 0_i64]);
            l.v204 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 549 } else { 551 });
        }
        549 => {
            return Some(543);
        }
        550 => {
            return Some(551);
        }
        551 => {
            l.v205 = (0_i64.wrapping_add(2_i64));
            l.v206 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 552 } else { 557 });
        }
        552 => {
            l.v207 = (0_i64.wrapping_add(1_i64));
            return Some(553);
        }
        553 => {
            return Some(if (_InterlockedDecrement64(&[l.v207]) == 0_i64) { 554 } else { 555 });
        }
        554 => {
            return Some(555);
        }
        555 => {
            l.v207 = (l.v207 as i64).wrapping_add(2_i64);
            l.v205 = (l.v205 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v205 != 0_i64) { 553 } else { 556 });
        }
        556 => {
            return Some(557);
        }
        557 => {
            l.v133 = l.v289;
            return Some(if (l.v204 == 0_i64) { 558 } else { 560 });
        }
        558 => {
            return Some(543);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part14(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let clock_nanosleep = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18d4b9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v220 = l.v206;
            return Some(546);
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v188 = (l.v188 as i64).wrapping_add((l.v197.wrapping_add(64_i64)));
            return Some(565);
        }
        564 => {
            l.v193 = 0_i64;
            l.v185 = (l.v184.wrapping_add(16_i64));
            l.v187 = ((((((l.v187 as i64) >> 8) << 8) | ((l.v274 as u8) as i64))) as i32);
            return Some(565);
        }
        565 => {
            l.v198 = (l.v191.wrapping_add(((16_i64.wrapping_mul(l.v193)).wrapping_add(8_i64))));
            l.v199 = (16_i64.wrapping_mul(l.v163));
            l.v193 = (l.v193.wrapping_add(l.v163));
            l.v163 = 0_i64;
            return Some(566);
        }
        566 => {
            let _ = ((l.v198.wrapping_add((l.v163.wrapping_sub(8_i64)))), (l.v188.wrapping_add((l.v163.wrapping_add(8_i64)))));
            let _ = ((l.v198.wrapping_add(l.v163)), 0_i64);
            l.v163 = (l.v163 as i64).wrapping_add(16_i64);
            return Some(if (l.v199 != l.v163) { 566 } else { 567 });
        }
        567 => {
            return Some(518);
        }
        568 => {
            return Some(569);
        }
        569 => {
            let _ = sub_16c973(&[8_i64, (16_i64.wrapping_mul(l.v189))]);
            return Some(570);
        }
        570 => {
            l.v248 = (3600_i64 as u64);
            l.v249 = 0_i64;
            return Some(571);
        }
        571 => {
            return Some(if true { 572 } else { 582 });
        }
        572 => {
            l.v250 = 9223372036854775807_i64;
            return Some(if ((l.v248 as i64) < 9223372036854775807_i64) { 573 } else { 574 });
        }
        573 => {
            l.v250 = (l.v248 as i64);
            return Some(574);
        }
        574 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v250);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v249);
            l.v248 = ((l.v248 as i64).wrapping_sub(l.v250) as u64);
            l.v251 = (clock_nanosleep(&[1_i64, 0_i64, 0_i64, 0_i64]) as i32);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v251 as i64));
            return Some(if ((l.v251 as i64) != 0_i64) { 575 } else { 578 });
        }
        575 => {
            return Some(if ((l.v251 as i64) != 4_i64) { 576 } else { 577 });
        }
        576 => {
            let _ = sub_224cf0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(577);
        }
        577 => {
            l.v248 = ((l.v248 as i64).wrapping_add((0_i64.wrapping_add(0_i64))) as u64);
            l.v249 = (0_i64.wrapping_add(1_i64));
            return Some(579);
        }
        578 => {
            l.v249 = 0_i64;
            return Some(579);
        }
        579 => {
            return Some(if (((l.v248 as i64) == 0_i64) && (l.v249 <= 0_i64)) { 580 } else { 581 });
        }
        580 => {
            l.v248 = (3600_i64 as u64);
            l.v249 = 0_i64;
            return Some(581);
        }
        581 => {
            return Some(571);
        }
        582 => {
            return Some(583);
        }
        583 => {
            return Some(if (l.v275 == -1_i64) { 584 } else { 589 });
        }
        584 => {
            l.v194 = l.v270;
            return Some(if ((l.v131 == 0_i64) || (_InterlockedDecrement64(&[l.v131]) != 0_i64)) { 585 } else { 587 });
        }
        585 => {
            return Some(634);
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(631);
        }
        588 => {
            return Some(589);
        }
        589 => {
            let _ = (l.v272, l.v274);
            let _ = ((l.v272.wrapping_add(8_i64)), l.v290);
            let _ = ((l.v272.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(48_i64)), l.v278);
            let _ = ((l.v272.wrapping_add(52_i64)), l.v275);
            let _ = ((l.v272.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v272.wrapping_add(88_i64)), (l.v253 as i64));
            let _ = ((l.v272.wrapping_add(89_i64)), (l.v288 as i64));
            let _ = ((l.v272.wrapping_add(92_i64)), ((l.v288 as i64).wrapping_add(3_i64)));
            return Some(if (0_i64 != 0_i64) { 590 } else { 595 });
        }
        590 => {
            l.v167 = (sub_b68380(&[l.v158]) as f64);
            l.v168 = 0_i64;
            return Some(if ((l.v167 as i64) >= ((0.0_f64).to_bits() as i64)) { 591 } else { 592 });
        }
        591 => {
            l.v168 = (l.v167 as i64);
            return Some(592);
        }
        592 => {
            l.v169 = -1_i64;
            return Some(if ((l.v167 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 593 } else { 594 });
        }
        593 => {
            l.v169 = l.v168;
            return Some(594);
        }
        594 => {
            let _ = (0_i64, ((if (l.v169 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(l.v169)));
            return Some(595);
        }
        595 => {
            l.v170 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (0_i64 != 0_i64) { 596 } else { 603 });
        }
        596 => {
            let _ = sub_18d4b9(&[l.v158]);
            return Some(if (0_i64 == 1_i64) { 597 } else { 602 });
        }
        597 => {
            return Some(598);
        }
        598 => {
            return Some(if ((l.v170.wrapping_add(1_i64)) > 0_i64) { 599 } else { 601 });
        }
        599 => {
            return Some(570);
        }
        _ => None,
    }
}

// split-helper 16/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part15(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1aa9fd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_590d80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(607);
        }
        603 => {
            return Some(if (0_i64 == 1_i64) { 604 } else { 606 });
        }
        604 => {
            return Some(598);
        }
        605 => {
            return Some(606);
        }
        606 => {
            return Some(607);
        }
        607 => {
            let _ = sub_1aa9fd0(&[(l.a1.wrapping_add(87776_i64)), l.v272]);
            return Some(if (l.v131 != 0_i64) { 608 } else { 627 });
        }
        608 => {
            l.v171 = (l.a1.wrapping_add(87056_i64));
            return Some(if (l.v171 != -1_i64) { 609 } else { 626 });
        }
        609 => {
            l.v172 = malloc(&[16_i64]);
            return Some(if (l.v172 != 0_i64) { 610 } else { 624 });
        }
        610 => {
            let _ = (l.v172, l.v131);
            let _ = ((l.v172.wrapping_add(8_i64)), 1_i64);
            l.v173 = (0_i64.wrapping_add(l.a1));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v128);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v172);
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            let _ = sub_590d80(&[0_i64, l.v171, l.v173, 0_i64]);
            l.v174 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 611 } else { 620 });
        }
        611 => {
            l.v289 = l.v133;
            l.v175 = (0_i64.wrapping_add(2_i64));
            l.v176 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 612 } else { 617 });
        }
        612 => {
            l.v177 = (0_i64.wrapping_add(1_i64));
            return Some(613);
        }
        613 => {
            return Some(if (_InterlockedDecrement64(&[l.v177]) == 0_i64) { 614 } else { 615 });
        }
        614 => {
            return Some(615);
        }
        615 => {
            l.v177 = (l.v177 as i64).wrapping_add(2_i64);
            l.v175 = (l.v175 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v175 != 0_i64) { 613 } else { 616 });
        }
        616 => {
            return Some(617);
        }
        617 => {
            l.v133 = l.v289;
            return Some(if (l.v174 != 0_i64) { 618 } else { 619 });
        }
        618 => {
            let _ = free(&[l.v176]);
            return Some(619);
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v134 = l.v308;
            l.v194 = l.v270;
            return Some(if (0_i64 != 0_i64) { 621 } else { 622 });
        }
        621 => {
            let _ = (0_i64, 0_i64);
            return Some(622);
        }
        622 => {
            return Some(634);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return Some(625);
        }
        625 => {
            let _ = sub_16c986(&[8_i64, 16_i64]);
            return Some(626);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(if (0_i64 != 0_i64) { 628 } else { 629 });
        }
        628 => {
            let _ = (0_i64, 0_i64);
            return Some(629);
        }
        629 => {
            l.v134 = l.v308;
            l.v194 = l.v270;
            return Some(if ((l.v131 != 0_i64) && (_InterlockedDecrement64(&[l.v131]) == 0_i64)) { 630 } else { 633 });
        }
        630 => {
            l.v158 = l.v131;
            return Some(631);
        }
        631 => {
            let _ = sub_1cf6440(&[l.v158]);
            return Some(632);
        }
        632 => {
            l.v194 = l.v270;
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(if (_InterlockedDecrement64(&[l.v194]) != 0_i64) { 635 } else { 637 });
        }
        635 => {
            return Some(685);
        }
        636 => {
            return Some(637);
        }
        637 => {
            l.v158 = l.v194;
            return Some(683);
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

// split-helper 17/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part16(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18d430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a674a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a679f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a96d70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aab320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_590b60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_590d80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            let _ = BUG(&[]);
            return Some(642);
        }
        642 => {
            l.v274 = l.v310;
            l.v290 = (l.v310.wrapping_add(8_i64));
            let _ = (l.v278, (l.v310.wrapping_add(48_i64)));
            let _ = (0_i64, (l.v310.wrapping_add(16_i64)));
            l.v275 = (((((l.v275 as i64) >> 32) << 32) | (((l.v310.wrapping_add(52_i64)) as u32) as i64)));
            let _ = (0_i64, 0_i64);
            l.v253 = ((l.v312.wrapping_add(0_i64)) as u8);
            l.v288 = ((((((l.v288 as i64) >> 32) << 32) | (((l.v312.wrapping_add(1_i64)) as u32) as i64))) as i128);
            let _ = (((l.v288 as i64).wrapping_add(3_i64)), ((((l.v312.wrapping_add(0_i64)) as u64) >> 32) as i64));
            l.v270 = (l.v312.wrapping_add(1_i64));
            l.v133 = (l.v324.wrapping_add(0_i64));
            l.v131 = 0_i64;
            l.v134 = (l.v324.wrapping_add(1_i64));
            return Some(if ((l.a1.wrapping_add(88103_i64)) == 0_i64) { 643 } else { 645 });
        }
        643 => {
            return Some(448);
        }
        644 => {
            return Some(645);
        }
        645 => {
            return Some(646);
        }
        646 => {
            return Some(if ((l.a1.wrapping_add(87316_i64)) != -1_i64) { 647 } else { 648 });
        }
        647 => {
            let _ = sub_1a96d70(&[l.v368, (l.a1.wrapping_add(87768_i64)), 0_i64, 20_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a1.wrapping_add(87272_i64)));
            let _ = memset(&[(0_i64.wrapping_add(1_i64)), 0_i64, 20_i64]);
            let _ = (l.v272, (l.a1.wrapping_add(87440_i64)));
            let _ = memset(&[(l.v272.wrapping_add(8_i64)), 0_i64, 20_i64]);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(l.a1)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a1.wrapping_add(87296_i64)));
            let _ = sub_1a674a0(&[l.v368, 0_i64, l.v272, 0_i64]);
            l.v116 = (l.a1.wrapping_add(87056_i64));
            let _ = sub_1a679f0(&[l.v272, l.v368]);
            l.v128 = sub_590b60(&[(l.a1.wrapping_add(87776_i64)), l.v272]);
            return Some(648);
        }
        648 => {
            l.v135 = ((l.a1.wrapping_add(87176_i64)) as u64);
            l.v136 = (l.a1.wrapping_add(87200_i64));
            return Some(if (l.v136 == (l.v135 as i64)) { 649 } else { 650 });
        }
        649 => {
            let _ = sub_18d430(&[(l.a1.wrapping_add(87176_i64))]);
            l.v135 = ((l.a1.wrapping_add(87176_i64)) as u64);
            l.v136 = (l.a1.wrapping_add(87200_i64));
            return Some(650);
        }
        650 => {
            let _ = ((l.a1.wrapping_add(87200_i64)), (l.v136.wrapping_add(1_i64)));
            l.v137 = (((l.a1.wrapping_add(87192_i64)).wrapping_add(l.v136)) as u64);
            l.v138 = (0_i64 as u64);
            return Some(if ((l.v137 as i64) >= (l.v135 as i64)) { 651 } else { 652 });
        }
        651 => {
            l.v138 = ((l.v135 as i64) as u64);
            return Some(652);
        }
        652 => {
            let _ = (((0_i64.wrapping_add(l.a1)).wrapping_add((8_i64.wrapping_mul(((l.v137 as i64).wrapping_sub((l.v138 as i64))))))), l.v128);
            return Some(if (l.v131 != 0_i64) { 653 } else { 674 });
        }
        653 => {
            l.v139 = l.v116;
            return Some(if (l.v139 != -1_i64) { 654 } else { 669 });
        }
        654 => {
            l.v289 = l.v133;
            l.v140 = malloc(&[32_i64]);
            return Some(if (l.v140 != 0_i64) { 655 } else { 667 });
        }
        655 => {
            let _ = (l.v140, l.v273);
            let _ = ((l.v140.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v140.wrapping_add(2_i64)), l.v131);
            let _ = ((l.v140.wrapping_add(24_i64)), 1_i64);
            l.v141 = (0_i64.wrapping_add(l.a1));
            let _ = ((l.v272.wrapping_add(24_i64)), l.v128);
            let _ = (l.v272, 2_i64);
            let _ = ((l.v272.wrapping_add(8_i64)), l.v140);
            let _ = ((l.v272.wrapping_add(16_i64)), 2_i64);
            let _ = sub_590d80(&[0_i64, l.v139, l.v141, l.v272]);
            l.v142 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 656 } else { 665 });
        }
        656 => {
            l.v143 = l.v134;
            l.v276 = l.v131;
            l.v144 = (0_i64.wrapping_add(2_i64));
            l.v145 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 657 } else { 662 });
        }
        657 => {
            l.v146 = (0_i64.wrapping_add(1_i64));
            return Some(658);
        }
        658 => {
            return Some(if (_InterlockedDecrement64(&[l.v146]) == 0_i64) { 659 } else { 660 });
        }
        659 => {
            return Some(660);
        }
        660 => {
            l.v146 = (l.v146 as i64).wrapping_add(2_i64);
            l.v144 = (l.v144 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v144 != 0_i64) { 658 } else { 661 });
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v131 = l.v276;
            l.v134 = l.v143;
            return Some(if (l.v142 != 0_i64) { 663 } else { 664 });
        }
        663 => {
            let _ = free(&[l.v145]);
            return Some(664);
        }
        664 => {
            return Some(665);
        }
        665 => {
            l.v133 = l.v289;
            return Some(675);
        }
        666 => {
            return Some(667);
        }
        667 => {
            return Some(668);
        }
        668 => {
            let _ = sub_16c986(&[8_i64, 32_i64]);
            return Some(669);
        }
        669 => {
            return Some(if (_InterlockedDecrement64(&[l.v273]) == 0_i64) { 670 } else { 671 });
        }
        670 => {
            let _ = sub_1cf6440(&[l.v273]);
            return Some(671);
        }
        671 => {
            return Some(if (_InterlockedDecrement64(&[l.v131]) == 0_i64) { 672 } else { 673 });
        }
        672 => {
            let _ = sub_1cf6440(&[l.v131]);
            return Some(673);
        }
        673 => {
            return Some(674);
        }
        674 => {
            return Some(675);
        }
        675 => {
            l.v159 = l.v274;
            return Some(if (l.v275 != -1_i64) { 676 } else { 681 });
        }
        676 => {
            let _ = sub_1aab320(&[l.v274, (l.v253 as i64)]);
            l.v160 = l.v290;
            return Some(if (_InterlockedDecrement64(&[l.v290]) == 0_i64) { 677 } else { 678 });
        }
        677 => {
            let _ = sub_1a9fb40(&[l.v160]);
            return Some(678);
        }
        678 => {
            return Some(if (_InterlockedDecrement64(&[l.v159]) == 0_i64) { 679 } else { 680 });
        }
        679 => {
            let _ = sub_1a9fae0(&[l.v159]);
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part17(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1197d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9fb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            l.v158 = l.v270;
            return Some(if (_InterlockedDecrement64(&[l.v270]) == 0_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(683);
        }
        683 => {
            let _ = sub_1a9fb40(&[l.v158]);
            return Some(684);
        }
        684 => {
            return Some(685);
        }
        685 => {
            return Some(if (_InterlockedDecrement64(&[l.v133]) == 0_i64) { 686 } else { 687 });
        }
        686 => {
            let _ = sub_1197d30(&[l.v133]);
            return Some(687);
        }
        687 => {
            return Some(if (_InterlockedDecrement64(&[l.v134]) == 0_i64) { 688 } else { 689 });
        }
        688 => {
            let _ = sub_1a9fb40(&[l.v134]);
            return Some(689);
        }
        689 => {
            l.v221 = (sub_b68380(&[l.v158]) as f64);
            let _ = ((0_i64.wrapping_add(l.a1)), ((l.v221 as i64).wrapping_sub((l.v259 as i64))));
            l.v222 = (l.a1.wrapping_add(88296_i64));
            l.v223 = (l.a1.wrapping_add(88304_i64));
            l.v224 = (0_i64.wrapping_add(l.a1));
            l.v225 = ((l.a1.wrapping_add(88320_i64)) as u64);
            let _ = ((l.a1.wrapping_add(88304_i64)), -1_i64);
            return Some(if (l.v223 == -1_i64) { 690 } else { 698 });
        }
        690 => {
            l.v234 = l.v273;
            return Some(if (l.v131 != 0_i64) { 691 } else { 696 });
        }
        691 => {
            return Some(if (_InterlockedDecrement64(&[l.v131]) == 0_i64) { 692 } else { 693 });
        }
        692 => {
            let _ = sub_1cf6440(&[l.v131]);
            return Some(693);
        }
        693 => {
            return Some(if (_InterlockedDecrement64(&[l.v234]) == 0_i64) { 694 } else { 695 });
        }
        694 => {
            let _ = sub_1cf6440(&[l.v234]);
            return Some(695);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(741);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(if (l.v131 == 0_i64) { 699 } else { 710 });
        }
        699 => {
            l.v235 = (l.a1.wrapping_add(88208_i64));
            return Some(if ((l.v225 as i64) > ((0_i64.wrapping_add(l.a1)).wrapping_sub(l.v235))) { 700 } else { 701 });
        }
        700 => {
            let _ = sub_18ae00(&[(0_i64.wrapping_add(l.a1)), (l.a1.wrapping_add(88208_i64)), (l.v225 as i64), 8_i64, 8_i64]);
            l.v235 = (l.a1.wrapping_add(88208_i64));
            return Some(705);
        }
        701 => {
            return Some(if ((l.v225 as i64) == 0_i64) { 702 } else { 704 });
        }
        702 => {
            return Some(706);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(705);
        }
        705 => {
            let _ = memcpy(&[((l.a1.wrapping_add(88200_i64)).wrapping_add((8_i64.wrapping_mul(l.v235)))), l.v224, (8_i64.wrapping_mul((l.v225 as i64)))]);
            return Some(706);
        }
        706 => {
            let _ = ((l.a1.wrapping_add(88208_i64)), ((l.v225 as i64).wrapping_add(l.v235)));
            return Some(if (l.v223 != 0_i64) { 707 } else { 708 });
        }
        707 => {
            let _ = free(&[l.v224]);
            return Some(708);
        }
        708 => {
            return Some(741);
        }
        709 => {
            return Some(710);
        }
        710 => {
            l.v226 = ((0_i64.wrapping_add(l.a1)) as u64);
            return Some(if ((l.v226 as i64) <= 256_i64) { 711 } else { 713 });
        }
        711 => {
            return Some(736);
        }
        712 => {
            return Some(713);
        }
        713 => {
            l.v227 = (l.a1.wrapping_add(88232_i64));
            l.v228 = (l.a1.wrapping_add(88224_i64));
            l.v229 = 0_i64;
            return Some(if ((l.v227.wrapping_add(1_i64)) >= (0_i64.wrapping_add(l.a1))) { 714 } else { 715 });
        }
        714 => {
            l.v229 = (0_i64.wrapping_add(l.a1));
            return Some(715);
        }
        715 => {
            let _ = ((l.a1.wrapping_add(88232_i64)), ((l.v227.wrapping_sub(l.v229)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(l.a1)), (((l.v226 as i64).wrapping_neg()).wrapping_neg()));
            l.v230 = (l.v227.wrapping_shl((6_i64 as u32)));
            l.v231 = (l.v228.wrapping_add(l.v230));
            return Some(if (l.v231 == -1_i64) { 716 } else { 718 });
        }
        716 => {
            return Some(736);
        }
        717 => {
            return Some(718);
        }
        718 => {
            l.v276 = l.v131;
            l.v232 = (l.v228.wrapping_add((l.v230.wrapping_add(24_i64))));
            l.v233 = (l.v228.wrapping_add((l.v230.wrapping_add(32_i64))));
            l.v264 = ((l.v221 as i64) as f64);
            l.v260 = l.v222;
            l.v271 = l.v233;
            return Some(if (l.v231 != 0_i64) { 719 } else { 727 });
        }
        719 => {
            let _ = free(&[(l.v230.wrapping_add((l.v228.wrapping_add(8_i64))))]);
            l.v233 = l.v271;
            l.v222 = l.v260;
            l.v221 = ((l.v264 as i64) as f64);
            return Some(if (_InterlockedDecrement64(&[l.v232]) == 0_i64) { 720 } else { 726 });
        }
        _ => None,
    }
}

// split-helper 19/19 | addr=0x2cd850 | source=crates/kr-app/src/gpu.rs:1067 | blocks=720..745
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cd850_part18(l: &mut Locals2CD850, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            let _ = sub_1cf6440(&[l.v232]);
            l.v233 = l.v271;
            l.v222 = l.v260;
            l.v221 = ((l.v264 as i64) as f64);
            return Some(if (_InterlockedDecrement64(&[l.v271]) != 0_i64) { 722 } else { 724 });
        }
        722 => {
            return Some(735);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(733);
        }
        725 => {
            return Some(726);
        }
        726 => {
            return Some(731);
        }
        727 => {
            return Some(if (_InterlockedDecrement64(&[l.v232]) == 0_i64) { 728 } else { 730 });
        }
        728 => {
            return Some(721);
        }
        729 => {
            return Some(730);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(if (_InterlockedDecrement64(&[l.v233]) == 0_i64) { 732 } else { 734 });
        }
        732 => {
            return Some(733);
        }
        733 => {
            let _ = sub_1cf6440(&[l.v233]);
            l.v222 = l.v260;
            l.v221 = ((l.v264 as i64) as f64);
            return Some(734);
        }
        734 => {
            return Some(735);
        }
        735 => {
            l.v131 = l.v276;
            return Some(736);
        }
        736 => {
            l.v236 = ((0_i64.wrapping_add(l.a1)) as u64);
            return Some(if ((l.v226 as i64) == (l.v236 as i64)) { 737 } else { 738 });
        }
        737 => {
            l.v265 = ((l.v221 as i64) as f64);
            l.v261 = l.v222;
            let _ = sub_18d580(&[(0_i64.wrapping_add(l.a1))]);
            l.v222 = l.v261;
            l.v221 = ((l.v265 as i64) as f64);
            l.v236 = ((0_i64.wrapping_add(l.a1)) as u64);
            l.v226 = ((0_i64.wrapping_add(l.a1)) as u64);
            return Some(738);
        }
        738 => {
            let _ = ((0_i64.wrapping_add(l.a1)), ((l.v226 as i64).wrapping_add(1_i64)));
            l.v237 = (((l.a1.wrapping_add(88232_i64)).wrapping_add((l.v226 as i64))) as u64);
            l.v238 = (0_i64 as u64);
            return Some(if ((l.v237 as i64) >= (l.v236 as i64)) { 739 } else { 740 });
        }
        739 => {
            l.v238 = ((l.v236 as i64) as u64);
            return Some(740);
        }
        740 => {
            l.v239 = (l.a1.wrapping_add(88224_i64));
            l.v240 = ((((l.v237 as i64).wrapping_sub((l.v238 as i64))).wrapping_shl((6_i64 as u32))) as u64);
            let _ = ((l.v239.wrapping_add((l.v240 as i64))), l.v223);
            let _ = ((l.v239.wrapping_add(((l.v240 as i64).wrapping_add(8_i64)))), l.v224);
            let _ = ((l.v239.wrapping_add(((l.v240 as i64).wrapping_add(16_i64)))), (l.v225 as i64));
            let _ = ((l.v239.wrapping_add(((l.v240 as i64).wrapping_add(24_i64)))), l.v131);
            let _ = ((l.v239.wrapping_add(((l.v240 as i64).wrapping_add(32_i64)))), l.v273);
            let _ = ((l.v239.wrapping_add(((l.v240 as i64).wrapping_add(40_i64)))), l.v222);
            let _ = ((l.v239.wrapping_add(((l.v240 as i64).wrapping_add(48_i64)))), (l.v221 as i64));
            let _ = ((l.v239.wrapping_add(((l.v240 as i64).wrapping_add(56_i64)))), l.v292);
            return Some(741);
        }
        741 => {
            return Some(if (0_i64 != 0_i64) { 742 } else { 743 });
        }
        742 => {
            let _ = (0_i64, 0_i64);
            return Some(743);
        }
        743 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        744 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2cd850 | size=17147B | source=crates/kr-app/src/gpu.rs:1067
// attributed_module=kr_app::runner | attr_crate=kr-app | attr_source=crates/kr-app/src/runner.rs:344 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_2cd850(mut a1: i64) -> i8 {
    let mut l = Locals2CD850 {
        a1,
        ptr: 0_i64,
        v1: 0_i64,
        v10: 0_u64,
        v100: 0_u64,
        v101: 0_u64,
        v102: 0_i64,
        v104: 0_i64,
        v105: 0_u32,
        v106: 0_u32,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i8,
        v11: 0_i64,
        v110: 0_i8,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i8,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0.0_f64,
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
        v135: 0_u64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_u64,
        v139: 0_i64,
        v14: 0.0_f64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_u64,
        v148: 0_i64,
        v149: 0_u64,
        v15: 0_i32,
        v150: 0_u64,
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
        v161: 0_u64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0.0_f64,
        v165: 0.0_f64,
        v166: 0.0_f64,
        v167: 0.0_f64,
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
        v178: 0_u64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0.0_f64,
        v181: 0.0_f64,
        v182: 0.0_f64,
        v183: 0.0_f64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0.0_f64,
        v187: 0_i32,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i128,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_u64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i32,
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
        v209: 0.0_f64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0.0_f64,
        v213: 0_i8,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i32,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0.0_f64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_u64,
        v226: 0_u64,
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
        v236: 0_u64,
        v237: 0_u64,
        v238: 0_u64,
        v239: 0_i64,
        v24: 0_i32,
        v240: 0_u64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i8,
        v244: 0_i8,
        v245: 0_i64,
        v246: 0_i8,
        v247: 0_i8,
        v248: 0_u64,
        v249: 0_i64,
        v25: 0_i8,
        v250: 0_i64,
        v251: 0_i32,
        v252: 0.0_f64,
        v253: 0_u8,
        v254: 0_i128,
        v255: 0_i8,
        v256: 0_i128,
        v257: 0_i8,
        v258: 0_i64,
        v259: 0.0_f64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0.0_f64,
        v263: 0_i64,
        v264: 0.0_f64,
        v265: 0.0_f64,
        v266: 0.0_f64,
        v267: 0.0_f64,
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
        v278: 0_i64,
        v279: 0_i128,
        v28: 0_i8,
        v280: 0_i128,
        v283: 0_i128,
        v284: 0_i64,
        v285: 0_i32,
        v286: 0_i64,
        v288: 0_i128,
        v289: 0_i64,
        v29: 0_u32,
        v290: 0_i64,
        v291: 0_u32,
        v292: 0_i64,
        v293: 0_u64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i32,
        v297: 0_i64,
        v298: 0_i32,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_u64,
        v300: 0_i32,
        v301: 0_i64,
        v302: 0_i32,
        v304: 0_u32,
        v305: 0_u32,
        v306: 0_i64,
        v307: 0_u32,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i32,
        v317: 0.0_f64,
        v318: 0_i32,
        v319: 0_i64,
        v32: 0.0_f64,
        v320: 0_i32,
        v321: 0_i32,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i32,
        v329: 0_i64,
        v33: 0_u64,
        v330: 0_i32,
        v331: 0_i64,
        v332: 0_i32,
        v333: 0_i32,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i8,
        v337: 0_i8,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_u64,
        v340: 0_i128,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i32,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i32,
        v348: 0_i32,
        v349: 0_u32,
        v35: 0_u64,
        v350: 0_u32,
        v351: 0_i32,
        v353: 0_i64,
        v354: 0_i32,
        v355: 0_i64,
        v356: 0_i32,
        v357: 0_i64,
        v358: 0_i32,
        v359: 0_i64,
        v36: 0.0_f64,
        v360: 0_i32,
        v361: 0_i64,
        v362: 0_i32,
        v363: 0_i64,
        v364: 0_i32,
        v365: 0_i64,
        v366: 0_i32,
        v367: 0_i128,
        v368: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0.0_f64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_i64,
        v46: false,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v51: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i32,
        v56: 0_i32,
        v57: 0.0_f64,
        v58: 0_i128,
        v59: 0.0_f64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i32,
        v63: 0_i32,
        v64: 0_i32,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i32,
        v69: 0_i128,
        v7: 0_i64,
        v70: 0_i128,
        v71: 0_i64,
        v72: 0_u32,
        v73: 0_u32,
        v74: 0_i64,
        v75: 0_u128,
        v76: 0_i32,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i32,
        v8: 0_i32,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0.0_f64,
        v85: 0_u64,
        v86: 0_u64,
        v87: 0_u64,
        v88: 0_i64,
        v9: false,
        v90: 0_i64,
        v91: 0_u8,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i32,
        v95: 0.0_f64,
        v96: 0_i128,
        v97: 0.0_f64,
        v98: 0_i64,
        v99: 0.0_f64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2cd850_part0(&mut l, _pc),
            1 => sub_2cd850_part1(&mut l, _pc),
            2 => sub_2cd850_part2(&mut l, _pc),
            3 => sub_2cd850_part3(&mut l, _pc),
            4 => sub_2cd850_part4(&mut l, _pc),
            5 => sub_2cd850_part5(&mut l, _pc),
            6 => sub_2cd850_part6(&mut l, _pc),
            7 => sub_2cd850_part7(&mut l, _pc),
            8 => sub_2cd850_part8(&mut l, _pc),
            9 => sub_2cd850_part9(&mut l, _pc),
            10 => sub_2cd850_part10(&mut l, _pc),
            11 => sub_2cd850_part11(&mut l, _pc),
            12 => sub_2cd850_part12(&mut l, _pc),
            13 => sub_2cd850_part13(&mut l, _pc),
            14 => sub_2cd850_part14(&mut l, _pc),
            15 => sub_2cd850_part15(&mut l, _pc),
            16 => sub_2cd850_part16(&mut l, _pc),
            17 => sub_2cd850_part17(&mut l, _pc),
            18 => sub_2cd850_part18(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
