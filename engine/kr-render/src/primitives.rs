// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/primitives.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1402 | chunks=36
#[allow(dead_code)]
struct Locals70C260 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    ptr: i64,
    s1: i64,
    s1a: i64,
    s1b: i32,
    s2: i64,
    v10: f64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: u64,
    v106: i64,
    v107: i32,
    v108: i8,
    v109: i64,
    v11: i32,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i128,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: u64,
    v119: u64,
    v12: i64,
    v120: i64,
    v121: i32,
    v122: i8,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i8,
    v128: i128,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: u64,
    v134: u64,
    v135: i64,
    v136: i32,
    v137: u8,
    v138: bool,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i8,
    v143: i128,
    v144: f64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: u64,
    v151: u64,
    v152: i64,
    v153: i32,
    v154: i8,
    v155: i64,
    v156: i8,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i128,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: u64,
    v167: u64,
    v168: i64,
    v169: i32,
    v17: i64,
    v170: i8,
    v171: i64,
    v172: i8,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i128,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: u64,
    v180: i64,
    v181: i64,
    v182: u64,
    v183: u64,
    v184: i64,
    v185: i32,
    v186: i8,
    v187: i64,
    v188: i8,
    v189: i64,
    v19: u64,
    v190: i64,
    v191: i64,
    v192: i128,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: u64,
    v199: u64,
    v20: i64,
    v200: i64,
    v201: i32,
    v202: i8,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: bool,
    v207: i128,
    v208: i64,
    v209: i64,
    v21: i32,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: u64,
    v214: u64,
    v215: i64,
    v216: i32,
    v217: i8,
    v218: i64,
    v219: i8,
    v22: i8,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i128,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: u64,
    v23: i64,
    v230: u64,
    v231: i64,
    v232: i32,
    v233: i8,
    v234: i64,
    v235: i64,
    v236: i8,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i8,
    v240: i128,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: u64,
    v247: u64,
    v248: i64,
    v249: i32,
    v25: i64,
    v250: i8,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: bool,
    v255: i128,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: u64,
    v262: u64,
    v263: i64,
    v264: i32,
    v265: i8,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: bool,
    v27: i64,
    v270: i128,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: u64,
    v277: u64,
    v278: i64,
    v279: i32,
    v28: i128,
    v280: i8,
    v281: i64,
    v282: i64,
    v283: i8,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i128,
    v288: i64,
    v289: i64,
    v29: i32,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: u64,
    v294: u64,
    v295: i64,
    v296: i32,
    v297: i8,
    v298: i64,
    v299: i8,
    v30: f64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i128,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: u64,
    v311: u64,
    v312: i64,
    v313: i32,
    v314: i8,
    v315: i64,
    v316: i32,
    v317: i32,
    v318: i32,
    v319: i32,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: u64,
    v326: u64,
    v327: i64,
    v328: i32,
    v329: i8,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i8,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i128,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: u64,
    v343: u64,
    v344: i64,
    v345: i32,
    v346: i8,
    v347: i64,
    v348: i8,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i128,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: u64,
    v36: u64,
    v360: u64,
    v361: i64,
    v362: i32,
    v363: i8,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: u64,
    v370: i64,
    v371: u64,
    v372: u64,
    v373: i64,
    v374: i32,
    v375: i8,
    v376: i64,
    v377: i8,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i32,
    v382: i64,
    v383: i128,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: u64,
    v389: u64,
    v39: i32,
    v390: i64,
    v391: i32,
    v392: i8,
    v393: i64,
    v394: i64,
    v395: i32,
    v396: i64,
    v397: i64,
    v398: f64,
    v399: bool,
    v40: i8,
    v400: i128,
    v401: f64,
    v402: i64,
    v403: u64,
    v404: u64,
    v405: i32,
    v406: i32,
    v407: i32,
    v408: i64,
    v409: u64,
    v41: i64,
    v410: u64,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: u64,
    v417: u64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: u64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: i8,
    v428: u64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i32,
    v432: i32,
    v433: i32,
    v434: i64,
    v435: i32,
    v436: i32,
    v437: i32,
    v438: u64,
    v439: i64,
    v44: i64,
    v440: i32,
    v441: u64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: u64,
    v447: i64,
    v448: i32,
    v449: i8,
    v45: i64,
    v450: u32,
    v451: i64,
    v452: i64,
    v453: i32,
    v454: i32,
    v455: i32,
    v456: i32,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i32,
    v460: u64,
    v461: i64,
    v462: i64,
    v463: i32,
    v464: i64,
    v465: u64,
    v466: i64,
    v467: u64,
    v468: i64,
    v469: u64,
    v47: i32,
    v470: i64,
    v471: i64,
    v472: i8,
    v473: i64,
    v474: f32,
    v475: f64,
    v476: f64,
    v477: u32,
    v478: i8,
    v479: i64,
    v48: i32,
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
    v49: i32,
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
    v50: u32,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i32,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: i8,
    v510: i64,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i64,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: i64,
    v52: i32,
    v520: i32,
    v521: i64,
    v522: i64,
    v523: i32,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i64,
    v53: i8,
    v530: i64,
    v531: i32,
    v532: i64,
    v533: i8,
    v534: i64,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: i128,
    v540: i64,
    v541: i32,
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
    v554: f32,
    v555: i8,
    v556: u32,
    v557: u32,
    v56: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i128,
    v566: i64,
    v567: i64,
    v568: f32,
    v569: i32,
    v57: i64,
    v570: i32,
    v571: i32,
    v572: i32,
    v573: i8,
    v574: i32,
    v576: i64,
    v578: i32,
    v579: f32,
    v58: i64,
    v580: i64,
    v581: i32,
    v582: i32,
    v583: i32,
    v584: i32,
    v585: u64,
    v586: i32,
    v587: i32,
    v588: u64,
    v589: i32,
    v59: u64,
    v590: i32,
    v591: i32,
    v592: i32,
    v593: i8,
    v594: i32,
    v595: i32,
    v596: u32,
    v597: i32,
    v598: i64,
    v599: i8,
    v60: u64,
    v600: i64,
    v601: i64,
    v602: i64,
    v603: i128,
    v604: i64,
    v605: i64,
    v606: i64,
    v607: i64,
    v608: i64,
    v609: i64,
    v61: i64,
    v610: i64,
    v611: i32,
    v612: i32,
    v613: i32,
    v614: i32,
    v615: i32,
    v616: i32,
    v617: i32,
    v618: i32,
    v619: i32,
    v62: i32,
    v620: i32,
    v621: f32,
    v622: i64,
    v623: i64,
    v624: i64,
    v625: i64,
    v626: i64,
    v627: i64,
    v629: i64,
    v63: i8,
    v630: i32,
    v631: i32,
    v632: i64,
    v633: i64,
    v634: i64,
    v635: i64,
    v636: i64,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: i64,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: i32,
    v646: u32,
    v647: i32,
    v648: i32,
    v649: f32,
    v65: i64,
    v650: i32,
    v651: i32,
    v652: i32,
    v653: i64,
    v654: i64,
    v655: i32,
    v656: u64,
    v657: i32,
    v658: i32,
    v659: i32,
    v66: i64,
    v660: i32,
    v661: i32,
    v662: i64,
    v663: i32,
    v664: i32,
    v665: i32,
    v666: i32,
    v667: i32,
    v668: i32,
    v669: i32,
    v67: i64,
    v670: i32,
    v671: i32,
    v672: i32,
    v673: i32,
    v674: i32,
    v675: u64,
    v676: i32,
    v677: i32,
    v678: i32,
    v679: i32,
    v68: i128,
    v680: i32,
    v681: i32,
    v682: i32,
    v683: i32,
    v684: i32,
    v685: i32,
    v686: i32,
    v687: i32,
    v688: i32,
    v689: i32,
    v69: i64,
    v690: i32,
    v691: i32,
    v692: i32,
    v693: i32,
    v694: i32,
    v695: i32,
    v696: i32,
    v697: i32,
    v698: i32,
    v699: i32,
    v7: i64,
    v70: i64,
    v700: i32,
    v701: i32,
    v702: i32,
    v703: i32,
    v704: i32,
    v705: i32,
    v706: i32,
    v707: i32,
    v708: i32,
    v709: i32,
    v71: i64,
    v710: i32,
    v711: i32,
    v712: i32,
    v713: i32,
    v714: i32,
    v715: i32,
    v716: i32,
    v717: i32,
    v718: i32,
    v719: i32,
    v72: i64,
    v720: i32,
    v721: i32,
    v722: i8,
    v723: i8,
    v724: i8,
    v725: i8,
    v726: i8,
    v727: i64,
    v728: i64,
    v729: i32,
    v73: u64,
    v730: i64,
    v731: i32,
    v732: i16,
    v733: i8,
    v734: i8,
    v735: i16,
    v736: i8,
    v737: i32,
    v738: i8,
    v739: i16,
    v74: u64,
    v740: i8,
    v741: i64,
    v742: i8,
    v743: i64,
    v744: i32,
    v745: i64,
    v746: i64,
    v747: i8,
    v748: i64,
    v749: i32,
    v75: i64,
    v76: i32,
    v77: i8,
    v78: i64,
    v79: i8,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i128,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: u64,
    v91: u64,
    v92: i64,
    v93: i32,
    v94: i64,
    v95: i64,
    v96: f64,
    v97: i8,
    v98: i128,
    v99: i128,
}

// split-helper 1/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part0(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v7 = l.a1;
            l.v8 = (l.a2.wrapping_add(1_i64));
            return Some(if ((l.v8 == 0_i64) || (((l.v8.wrapping_add(16_i64)) != 1_i64) || (({ l.a7 = ((l.v8.wrapping_add(24_i64)) as f64); (l.a7 as i64) }) != ((4.0_f64).to_bits() as i64)))) { 1 } else { 6 });
        }
        1 => {
            l.v578 = (0_i64 as i32);
            l.v580 = (((((l.v580 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v581 = (0_i64 as i32);
            l.v583 = (0_i64 as i32);
            l.v585 = ((((((l.v585 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v586 = (0_i64 as i32);
            l.v588 = ((((((l.v588 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v589 = (0_i64 as i32);
            l.v591 = (0_i64 as i32);
            let _ = memset(&[l.v598, 0_i64, 0_i64]);
            l.v597 = (-1_i64 as i32);
            l.v593 = (0_i64 as i8);
            l.v576 = -1_i64;
            l.v595 = (0_i64 as i32);
            l.v555 = (0_i64 as i8);
            l.s1 = (((((l.s1 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v478 = (0_i64 as i8);
            l.v599 = (0_i64 as i8);
            l.v13 = (l.a2.wrapping_add(2_i64));
            return Some(if (l.v13 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(1134);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(1137);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v566 = l.a2;
            // field: CFrag::base ([f32; 3] @ +208)
            l.v9 = (l.v8.wrapping_add(208_i64));
            l.v10 = (((0.0_f64).to_bits() as i64) as f64);
            // field: CFrag::base ([f32; 3] @ +208)
            l.v11 = ((l.v8.wrapping_add(208_i64)) as i32);
            return Some(if ((l.v11 as i64) == 4_i64) { 7 } else { 20 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(if true { 9 } else { 16 });
        }
        9 => {
            l.v12 = (l.v9.wrapping_add(3_i64));
            return Some(if (l.v12 != 1_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(16);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v9 = (l.v9.wrapping_add(2_i64));
            l.v11 = (l.v9 as i32);
            return Some(if ((l.v11 as i64) != 4_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(21);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(8);
        }
        16 => {
            return Some(if (l.v12 != 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v10 = (0_i64 as f64);
            return Some(19);
        }
        19 => {
            return Some(40);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(match (l.v11 as i64) {
                0_i64 => 23, /* unrecovered variant at 0x70c260 */
                1_i64 => 25, /* unrecovered variant at 0x70c260 */
                2_i64 => 27, /* unrecovered variant at 0x70c260 */
                3_i64 => 35, /* unrecovered variant at 0x70c260 */
                5_i64 => 37, /* unrecovered variant at 0x70c260 */
                _ => 39, /* unrecovered default arm at 0x70c260 */
            });
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(39);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v10 = ((l.v9.wrapping_add(1_i64)) as f64);
            return Some(39);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v26 = (l.v9.wrapping_add(1_i64));
            return Some(if (l.v26 != 0_i64) { 28 } else { 32 });
        }
        28 => {
            return Some(if (l.v26 == 1_i64) { 29 } else { 30 });
        }
        29 => {
            l.v10 = ((l.v9.wrapping_add(2_i64)) as f64);
            return Some(31);
        }
        30 => {
            l.v10 = ((l.v9.wrapping_add(2_i64)) as f64);
            return Some(31);
        }
        31 => {
            return Some(33);
        }
        32 => {
            l.v28 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v9.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v10 = (((_mm_unpackhi_pd(&[(l.v28 as i64), (l.v28 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v28 as i64).wrapping_add(0_i64)))) as f64);
            return Some(33);
        }
        33 => {
            return Some(39);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v10 = (sub_a05bb0(&[(l.v9.wrapping_add(2_i64)), (l.v9.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(39);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(18);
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

// split-helper 2/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part1(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v29 = (0_i64 as i32);
            l.v30 = (fmin(&[fmax(&[(l.v10 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as f64);
            l.v601 = (((((l.v601 as i64) >> 32) << 32) | (((l.v30 as i64) as u32) as i64)));
            return Some(if ((l.v8.wrapping_add(264_i64)) == 0_i64) { 41 } else { 43 });
        }
        41 => {
            l.v569 = (-1_i64 as i32);
            l.v45 = -1_i64;
            l.v626 = 0_i64;
            l.v625 = 0_i64;
            l.v600 = 0_i64;
            l.a3 = 0_i64;
            l.v46 = (0_i64 as i32);
            l.v573 = (0_i64 as i8);
            l.v622 = 0_i64;
            l.v623 = 0_i64;
            l.v624 = 0_i64;
            l.v604 = 0_i64;
            l.v523 = (0_i64 as i32);
            l.v47 = (0_i64 as i32);
            l.v48 = (0_i64 as i32);
            l.v49 = (0_i64 as i32);
            l.v50 = (0_i64 as u32);
            l.v51 = (0_i64 as i8);
            l.a5 = 0_i64;
            l.a6 = 0_i64;
            l.v52 = (0_i64 as i32);
            l.v53 = (0_i64 as i8);
            return Some(1132);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v506 = l.v8;
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v562 = (l.v8.wrapping_add(272_i64));
            l.v479 = l.v562;
            l.v501 = (l.v8.wrapping_add(264_i64));
            l.v31 = l.v501;
            return Some(44);
        }
        44 => {
            return Some(if (2_i64 != 0_i64) { 45 } else { 81 });
        }
        45 => {
            l.v32 = (l.v31.wrapping_add(180_i64));
            l.s1a = l.v31;
            l.v522 = (l.v31.wrapping_add(313_i64));
            l.v33 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v522))));
            l.v34 = -1_i64;
            return Some(46);
        }
        46 => {
            return Some(if (l.v33 == 0_i64) { 47 } else { 49 });
        }
        47 => {
            l.v34 = l.v522;
            return Some(76);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v35 = (l.v32.wrapping_add(12_i64));
            l.v36 = ((l.v32.wrapping_add(2_i64)) as u64);
            l.v37 = (((l.v36 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v36 as i64) >= 5_i64) { 50 } else { 51 });
        }
        50 => {
            l.v36 = (5_i64 as u64);
            return Some(51);
        }
        51 => {
            l.v38 = ((l.v37 as i64).wrapping_neg());
            l.v39 = (memcmp(&[0_i64, (l.v32.wrapping_add(1_i64)), (l.v36 as i64)]) as i32);
            return Some(if ((l.v39 as i64) != 0_i64) { 52 } else { 53 });
        }
        52 => {
            l.v38 = (l.v39 as i64);
            return Some(53);
        }
        53 => {
            l.v40 = (((if (l.v38 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v38 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v34 = (l.v34 as i64).wrapping_add(1_i64) as i64;
            l.v33 = (l.v33 as i64).wrapping_sub(24_i64);
            l.v32 = l.v35;
            return Some(if ((l.v40 as i64) == 1_i64) { 46 } else { 54 });
        }
        54 => {
            return Some(if ((l.v40 as i64) == 0_i64) { 55 } else { 75 });
        }
        55 => {
            l.v41 = (16_i64.wrapping_mul(l.v34));
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | (((((l.s1a.wrapping_add(l.v41)) as u8) as i64) as u32) as i64)));
            l.v43 = (l.s1a.wrapping_add(l.v41));
            return Some(match (((l.s1a.wrapping_add(l.v41)) as u8) as i64) {
                0_i64 => 57, /* unrecovered variant at 0x70c260 */
                1_i64 => 59, /* unrecovered variant at 0x70c260 */
                2_i64 => 61, /* unrecovered variant at 0x70c260 */
                3_i64 => 69, /* unrecovered variant at 0x70c260 */
                _ => 71, /* unrecovered default arm at 0x70c260 */
            });
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(82);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v42 = (((((l.v42 as i64) >> 32) << 32) | (((l.v43.wrapping_add(1_i64)) as u32) as i64)));
            l.v44 = l.v501;
            return Some(73);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v42 = (l.v43.wrapping_add(1_i64));
            l.v44 = l.v501;
            return Some(if (l.v42 != 0_i64) { 62 } else { 66 });
        }
        62 => {
            return Some(if (l.v42 == 1_i64) { 63 } else { 64 });
        }
        63 => {
            l.v30 = ((l.v43.wrapping_add(2_i64)) as f64);
            return Some(65);
        }
        64 => {
            l.v30 = ((l.v43.wrapping_add(2_i64)) as f64);
            return Some(65);
        }
        65 => {
            return Some(67);
        }
        66 => {
            l.v54 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v43.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v30 = (((_mm_unpackhi_pd(&[(l.v54 as i64), (l.v54 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v54 as i64).wrapping_add(0_i64)))) as f64);
            return Some(67);
        }
        67 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | (((if ((l.v30 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(73);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | (((if ((l.v43.wrapping_add(3_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v44 = l.v501;
            return Some(73);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v42 = (((((l.v42 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v44 = l.v501;
            return Some(73);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v556 = (l.v42 as u32);
            return Some(83);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(if (l.v479 != 0_i64) { 77 } else { 79 });
        }
        77 => {
            l.v479 = (l.v479 as i64).wrapping_sub(1_i64) as i64;
            l.v31 = (l.s1a.wrapping_add(((4_i64.wrapping_mul(l.v34)).wrapping_add(316_i64))));
            return Some(44);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(81);
        }
        _ => None,
    }
}

// split-helper 3/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part2(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(44);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v556 = (0_i64 as u32);
            l.v44 = l.v501;
            return Some(83);
        }
        83 => {
            l.v480 = l.v562;
            return Some(84);
        }
        84 => {
            return Some(if (2_i64 != 0_i64) { 85 } else { 121 });
        }
        85 => {
            l.v55 = (l.v44.wrapping_add(180_i64));
            l.s1 = l.v44;
            l.v524 = (l.v44.wrapping_add(313_i64));
            l.v56 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v524))));
            l.v57 = -1_i64;
            return Some(86);
        }
        86 => {
            return Some(if (l.v56 == 0_i64) { 87 } else { 89 });
        }
        87 => {
            l.v57 = l.v524;
            return Some(116);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v58 = (l.v55.wrapping_add(12_i64));
            l.v59 = ((l.v55.wrapping_add(2_i64)) as u64);
            l.v60 = (((l.v59 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v59 as i64) >= 4_i64) { 90 } else { 91 });
        }
        90 => {
            l.v59 = (4_i64 as u64);
            return Some(91);
        }
        91 => {
            l.v61 = ((l.v60 as i64).wrapping_neg());
            l.v62 = (memcmp(&[0_i64, (l.v55.wrapping_add(1_i64)), (l.v59 as i64)]) as i32);
            return Some(if ((l.v62 as i64) != 0_i64) { 92 } else { 93 });
        }
        92 => {
            l.v61 = (l.v62 as i64);
            return Some(93);
        }
        93 => {
            l.v63 = (((if (l.v61 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v61 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v57 = (l.v57 as i64).wrapping_add(1_i64) as i64;
            l.v56 = (l.v56 as i64).wrapping_sub(24_i64);
            l.v55 = l.v58;
            return Some(if ((l.v63 as i64) == 1_i64) { 86 } else { 94 });
        }
        94 => {
            return Some(if ((l.v63 as i64) == 0_i64) { 95 } else { 115 });
        }
        95 => {
            l.v64 = (16_i64.wrapping_mul(l.v57));
            l.v65 = (((((l.v65 as i64) >> 32) << 32) | (((((l.s1.wrapping_add(l.v64)) as u8) as i64) as u32) as i64)));
            l.v66 = (l.s1.wrapping_add(l.v64));
            return Some(match (((l.s1.wrapping_add(l.v64)) as u8) as i64) {
                0_i64 => 97, /* unrecovered variant at 0x70c260 */
                1_i64 => 99, /* unrecovered variant at 0x70c260 */
                2_i64 => 101, /* unrecovered variant at 0x70c260 */
                3_i64 => 109, /* unrecovered variant at 0x70c260 */
                _ => 111, /* unrecovered default arm at 0x70c260 */
            });
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(122);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v65 = (((((l.v65 as i64) >> 32) << 32) | (((l.v66.wrapping_add(1_i64)) as u32) as i64)));
            l.v67 = l.v501;
            return Some(113);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v65 = (l.v66.wrapping_add(1_i64));
            l.v67 = l.v501;
            return Some(if (l.v65 != 0_i64) { 102 } else { 106 });
        }
        102 => {
            return Some(if (l.v65 == 1_i64) { 103 } else { 104 });
        }
        103 => {
            l.v30 = ((l.v66.wrapping_add(2_i64)) as f64);
            return Some(105);
        }
        104 => {
            l.v30 = ((l.v66.wrapping_add(2_i64)) as f64);
            return Some(105);
        }
        105 => {
            return Some(107);
        }
        106 => {
            l.v68 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v66.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v30 = (((_mm_unpackhi_pd(&[(l.v68 as i64), (l.v68 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v68 as i64).wrapping_add(0_i64)))) as f64);
            return Some(107);
        }
        107 => {
            l.v65 = (((((l.v65 as i64) >> 8) << 8) | (((if ((l.v30 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(113);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v65 = (((((l.v65 as i64) >> 8) << 8) | (((if ((l.v66.wrapping_add(3_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v67 = l.v501;
            return Some(113);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v65 = (((((l.v65 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v67 = l.v501;
            return Some(113);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.s1b = (l.v65 as i32);
            return Some(123);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if (l.v480 != 0_i64) { 117 } else { 119 });
        }
        117 => {
            l.v480 = (l.v480 as i64).wrapping_sub(1_i64) as i64;
            l.v44 = (l.s1.wrapping_add(((4_i64.wrapping_mul(l.v57)).wrapping_add(316_i64))));
            return Some(84);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part3(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(84);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.s1b = (0_i64 as i32);
            l.v67 = l.v501;
            return Some(123);
        }
        123 => {
            l.v572 = (0_i64 as i32);
            l.v525 = l.v562;
            return Some(124);
        }
        124 => {
            return Some(if (2_i64 != 0_i64) { 125 } else { 182 });
        }
        125 => {
            l.v69 = (l.v67.wrapping_add(180_i64));
            l.v481 = l.v67;
            l.v534 = (l.v67.wrapping_add(313_i64));
            l.v70 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v534))));
            l.v71 = -1_i64;
            return Some(126);
        }
        126 => {
            return Some(if (l.v70 == 0_i64) { 127 } else { 129 });
        }
        127 => {
            l.v71 = l.v534;
            return Some(177);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v72 = (l.v69.wrapping_add(12_i64));
            l.v73 = ((l.v69.wrapping_add(2_i64)) as u64);
            l.v74 = (((l.v73 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v73 as i64) >= 7_i64) { 130 } else { 131 });
        }
        130 => {
            l.v73 = (7_i64 as u64);
            return Some(131);
        }
        131 => {
            l.v75 = ((l.v74 as i64).wrapping_neg());
            l.v76 = (memcmp(&[0_i64, (l.v69.wrapping_add(1_i64)), (l.v73 as i64)]) as i32);
            return Some(if ((l.v76 as i64) != 0_i64) { 132 } else { 133 });
        }
        132 => {
            l.v75 = (l.v76 as i64);
            return Some(133);
        }
        133 => {
            l.v77 = (((if (l.v75 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v75 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v71 = (l.v71 as i64).wrapping_add(1_i64) as i64;
            l.v70 = (l.v70 as i64).wrapping_sub(24_i64);
            l.v69 = l.v72;
            return Some(if ((l.v77 as i64) == 1_i64) { 126 } else { 134 });
        }
        134 => {
            return Some(if ((l.v77 as i64) == 0_i64) { 135 } else { 176 });
        }
        135 => {
            l.v78 = (16_i64.wrapping_mul(l.v71));
            l.v79 = ((l.v481.wrapping_add(l.v78)) as i8);
            return Some(if ((l.v79 as i64) != 0_i64) { 136 } else { 173 });
        }
        136 => {
            l.v80 = (l.v481.wrapping_add(l.v78));
            l.v30 = (((0.0_f64).to_bits() as i64) as f64);
            l.v81 = l.v501;
            return Some(if ((l.v79 as i64) != 4_i64) { 137 } else { 159 });
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(match (l.v79 as i64) {
                0_i64 => 140, /* unrecovered variant at 0x70c260 */
                1_i64 => 142, /* unrecovered variant at 0x70c260 */
                2_i64 => 144, /* unrecovered variant at 0x70c260 */
                3_i64 => 152, /* unrecovered variant at 0x70c260 */
                4_i64 => 154, /* unrecovered variant at 0x70c260 */
                5_i64 => 156, /* unrecovered variant at 0x70c260 */
                _ => 158, /* unrecovered default arm at 0x70c260 */
            });
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(172);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v30 = ((l.v80.wrapping_add(1_i64)) as f64);
            return Some(172);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v83 = (l.v80.wrapping_add(1_i64));
            return Some(if (l.v83 != 0_i64) { 145 } else { 149 });
        }
        145 => {
            return Some(if (l.v83 == 1_i64) { 146 } else { 147 });
        }
        146 => {
            l.v30 = ((l.v80.wrapping_add(2_i64)) as f64);
            return Some(148);
        }
        147 => {
            l.v30 = ((l.v80.wrapping_add(2_i64)) as f64);
            return Some(148);
        }
        148 => {
            return Some(150);
        }
        149 => {
            l.v99 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v80.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v30 = (((_mm_unpackhi_pd(&[(l.v99 as i64), (l.v99 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v99 as i64).wrapping_add(0_i64)))) as f64);
            return Some(150);
        }
        150 => {
            return Some(172);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v30 = (sub_a05bb0(&[(l.v80.wrapping_add(2_i64)), (l.v80.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(172);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            let _ = BUG(&[]);
            return Some(156);
        }
        156 => {
            return Some(170);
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

// split-helper 5/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part4(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if true { 161 } else { 168 });
        }
        161 => {
            l.v82 = (l.v80.wrapping_add(3_i64));
            return Some(if (l.v82 != 1_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(168);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v80 = (l.v80.wrapping_add(2_i64));
            l.v79 = (l.v80 as i8);
            return Some(if (l.v80 != 4_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(138);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(160);
        }
        168 => {
            return Some(if (l.v82 != 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v30 = (0_i64 as f64);
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v572 = (1_i64 as i32);
            return Some(174);
        }
        173 => {
            l.v572 = (0_i64 as i32);
            l.v81 = l.v501;
            return Some(174);
        }
        174 => {
            return Some(183);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(if (l.v525 != 0_i64) { 178 } else { 180 });
        }
        178 => {
            l.v525 = (l.v525 as i64).wrapping_sub(1_i64) as i64;
            l.v67 = (l.v481.wrapping_add(((4_i64.wrapping_mul(l.v71)).wrapping_add(316_i64))));
            return Some(124);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(182);
        }
        181 => {
            return Some(124);
        }
        182 => {
            l.v81 = l.v501;
            return Some(183);
        }
        183 => {
            let _ = ((l.v30 as i64), (l.v30 as i64));
            l.v621 = ((l.v30 as i64) as f32);
            l.v526 = l.v562;
            return Some(184);
        }
        184 => {
            return Some(if (2_i64 != 0_i64) { 185 } else { 221 });
        }
        185 => {
            l.v100 = (l.v81.wrapping_add(180_i64));
            l.v482 = l.v81;
            l.v535 = (l.v81.wrapping_add(313_i64));
            l.v101 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v535))));
            l.v102 = -1_i64;
            return Some(186);
        }
        186 => {
            return Some(if (l.v101 == 0_i64) { 187 } else { 189 });
        }
        187 => {
            l.v102 = l.v535;
            return Some(216);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v103 = (l.v100.wrapping_add(12_i64));
            l.v104 = ((l.v100.wrapping_add(2_i64)) as u64);
            l.v105 = (((l.v104 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v104 as i64) >= 10_i64) { 190 } else { 191 });
        }
        190 => {
            l.v104 = (10_i64 as u64);
            return Some(191);
        }
        191 => {
            l.v106 = ((l.v105 as i64).wrapping_neg());
            l.v107 = (memcmp(&[0_i64, (l.v100.wrapping_add(1_i64)), (l.v104 as i64)]) as i32);
            return Some(if ((l.v107 as i64) != 0_i64) { 192 } else { 193 });
        }
        192 => {
            l.v106 = (l.v107 as i64);
            return Some(193);
        }
        193 => {
            l.v108 = (((if (l.v106 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v106 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v102 = (l.v102 as i64).wrapping_add(1_i64) as i64;
            l.v101 = (l.v101 as i64).wrapping_sub(24_i64);
            l.v100 = l.v103;
            return Some(if ((l.v108 as i64) == 1_i64) { 186 } else { 194 });
        }
        194 => {
            return Some(if ((l.v108 as i64) == 0_i64) { 195 } else { 215 });
        }
        195 => {
            l.v109 = (16_i64.wrapping_mul(l.v102));
            l.v110 = (((l.v482.wrapping_add(l.v109)) as u8) as i64);
            l.v111 = (l.v482.wrapping_add(l.v109));
            return Some(match (((l.v482.wrapping_add(l.v109)) as u8) as i64) {
                0_i64 => 197, /* unrecovered variant at 0x70c260 */
                1_i64 => 199, /* unrecovered variant at 0x70c260 */
                2_i64 => 201, /* unrecovered variant at 0x70c260 */
                3_i64 => 209, /* unrecovered variant at 0x70c260 */
                _ => 211, /* unrecovered default arm at 0x70c260 */
            });
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(222);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v110 = (l.v111.wrapping_add(1_i64));
            l.v112 = l.v501;
            return Some(213);
        }
        _ => None,
    }
}

// split-helper 6/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part5(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v110 = (l.v111.wrapping_add(1_i64));
            l.v112 = l.v501;
            return Some(if (l.v110 != 0_i64) { 202 } else { 206 });
        }
        202 => {
            return Some(if (l.v110 == 1_i64) { 203 } else { 204 });
        }
        203 => {
            l.v30 = ((l.v111.wrapping_add(2_i64)) as f64);
            return Some(205);
        }
        204 => {
            l.v30 = ((l.v111.wrapping_add(2_i64)) as f64);
            return Some(205);
        }
        205 => {
            return Some(207);
        }
        206 => {
            l.v113 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v111.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v30 = (((_mm_unpackhi_pd(&[(l.v113 as i64), (l.v113 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v113 as i64).wrapping_add(0_i64)))) as f64);
            return Some(207);
        }
        207 => {
            l.v110 = (((((l.v110 as i64) >> 8) << 8) | (((if ((l.v30 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(213);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v110 = (((((l.v110 as i64) >> 8) << 8) | (((if ((l.v111.wrapping_add(3_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v112 = l.v501;
            return Some(213);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v110 = (((((l.v110 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v112 = l.v501;
            return Some(213);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v600 = l.v110;
            return Some(223);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(if (l.v526 != 0_i64) { 217 } else { 219 });
        }
        217 => {
            l.v526 = (l.v526 as i64).wrapping_sub(1_i64) as i64;
            l.v81 = (l.v482.wrapping_add(((4_i64.wrapping_mul(l.v102)).wrapping_add(316_i64))));
            return Some(184);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(221);
        }
        220 => {
            return Some(184);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v600 = 0_i64;
            l.v112 = l.v501;
            return Some(223);
        }
        223 => {
            l.v527 = l.v562;
            return Some(224);
        }
        224 => {
            return Some(if (2_i64 != 0_i64) { 225 } else { 261 });
        }
        225 => {
            l.v114 = (l.v112.wrapping_add(180_i64));
            l.v483 = l.v112;
            l.v536 = (l.v112.wrapping_add(313_i64));
            l.v115 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v536))));
            l.v116 = -1_i64;
            return Some(226);
        }
        226 => {
            return Some(if (l.v115 == 0_i64) { 227 } else { 229 });
        }
        227 => {
            l.v116 = l.v536;
            return Some(256);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v117 = (l.v114.wrapping_add(12_i64));
            l.v118 = ((l.v114.wrapping_add(2_i64)) as u64);
            l.v119 = (((l.v118 as i64).wrapping_sub(11_i64)) as u64);
            return Some(if ((l.v118 as i64) >= 11_i64) { 230 } else { 231 });
        }
        230 => {
            l.v118 = (11_i64 as u64);
            return Some(231);
        }
        231 => {
            l.v120 = ((l.v119 as i64).wrapping_neg());
            l.v121 = (memcmp(&[0_i64, (l.v114.wrapping_add(1_i64)), (l.v118 as i64)]) as i32);
            return Some(if ((l.v121 as i64) != 0_i64) { 232 } else { 233 });
        }
        232 => {
            l.v120 = (l.v121 as i64);
            return Some(233);
        }
        233 => {
            l.v122 = (((if (l.v120 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v120 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v116 = (l.v116 as i64).wrapping_add(1_i64) as i64;
            l.v115 = (l.v115 as i64).wrapping_sub(24_i64);
            l.v114 = l.v117;
            return Some(if ((l.v122 as i64) == 1_i64) { 226 } else { 234 });
        }
        234 => {
            return Some(if ((l.v122 as i64) == 0_i64) { 235 } else { 255 });
        }
        235 => {
            l.v123 = (16_i64.wrapping_mul(l.v116));
            l.v124 = (l.v483.wrapping_add(l.v123));
            return Some(match (((l.v483.wrapping_add(l.v123)) as u8) as i64) {
                0_i64 => 237, /* unrecovered variant at 0x70c260 */
                1_i64 => 239, /* unrecovered variant at 0x70c260 */
                2_i64 => 241, /* unrecovered variant at 0x70c260 */
                3_i64 => 249, /* unrecovered variant at 0x70c260 */
                _ => 251, /* unrecovered default arm at 0x70c260 */
            });
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(262);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v127 = ((l.v124.wrapping_add(1_i64)) as i8);
            l.v125 = l.v501;
            return Some(253);
        }
        _ => None,
    }
}

// split-helper 7/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part6(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v126 = (l.v124.wrapping_add(1_i64));
            l.v125 = l.v501;
            return Some(if (l.v126 != 0_i64) { 242 } else { 246 });
        }
        242 => {
            return Some(if (l.v126 == 1_i64) { 243 } else { 244 });
        }
        243 => {
            l.v30 = ((l.v124.wrapping_add(2_i64)) as f64);
            return Some(245);
        }
        244 => {
            l.v30 = ((l.v124.wrapping_add(2_i64)) as f64);
            return Some(245);
        }
        245 => {
            return Some(247);
        }
        246 => {
            l.v128 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v124.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v30 = (((_mm_unpackhi_pd(&[(l.v128 as i64), (l.v128 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v128 as i64).wrapping_add(0_i64)))) as f64);
            return Some(247);
        }
        247 => {
            l.v127 = ((if ((l.v30 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(253);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v127 = ((if ((l.v124.wrapping_add(3_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            l.v125 = l.v501;
            return Some(253);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v127 = (1_i64 as i8);
            l.v125 = l.v501;
            return Some(253);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v573 = ((l.v127 as i64) as i8);
            return Some(263);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(if (l.v527 != 0_i64) { 257 } else { 259 });
        }
        257 => {
            l.v527 = (l.v527 as i64).wrapping_sub(1_i64) as i64;
            l.v112 = (l.v483.wrapping_add(((4_i64.wrapping_mul(l.v116)).wrapping_add(316_i64))));
            return Some(224);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(261);
        }
        260 => {
            return Some(224);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v573 = (0_i64 as i8);
            l.v125 = l.v501;
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(if (2_i64 != 0_i64) { 265 } else { 322 });
        }
        265 => {
            l.v129 = (l.v125.wrapping_add(180_i64));
            l.v484 = l.v125;
            l.v528 = (l.v125.wrapping_add(313_i64));
            l.v130 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v528))));
            l.v131 = -1_i64;
            return Some(266);
        }
        266 => {
            return Some(if (l.v130 == 0_i64) { 267 } else { 269 });
        }
        267 => {
            l.v131 = l.v528;
            return Some(317);
        }
        268 => {
            return Some(269);
        }
        269 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v132 = (l.v129.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v133 = ((l.v129.wrapping_add(16_i64)) as u64);
            l.v134 = (((l.v133 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v133 as i64) >= 6_i64) { 270 } else { 271 });
        }
        270 => {
            l.v133 = (6_i64 as u64);
            return Some(271);
        }
        271 => {
            l.v135 = ((l.v134 as i64).wrapping_neg());
            l.v136 = (memcmp(&[0_i64, (l.v129.wrapping_add(8_i64)), (l.v133 as i64)]) as i32);
            return Some(if ((l.v136 as i64) != 0_i64) { 272 } else { 273 });
        }
        272 => {
            l.v135 = (l.v136 as i64);
            return Some(273);
        }
        273 => {
            l.v137 = (((if (l.v135 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v135 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8);
            l.v131 = (l.v131 as i64).wrapping_add(1_i64) as i64;
            l.v130 = (l.v130 as i64).wrapping_sub(24_i64);
            l.v129 = l.v132;
            return Some(if ((l.v137 as i64) == 1_i64) { 266 } else { 274 });
        }
        274 => {
            l.v129 = (l.v137 as i64);
            return Some(if ((l.v137 as i64) == 0_i64) { 275 } else { 316 });
        }
        275 => {
            l.v139 = (16_i64.wrapping_mul(l.v131));
            l.v129 = (((l.v484.wrapping_add(l.v139)) as u8) as i64);
            return Some(if (l.v129 != 0_i64) { 276 } else { 313 });
        }
        276 => {
            l.v140 = (l.v484.wrapping_add(l.v139));
            l.v30 = (((0.0_f64).to_bits() as i64) as f64);
            l.v141 = l.v506;
            return Some(if (l.v129 != 4_i64) { 277 } else { 299 });
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v129 = l.v129;
            return Some(match l.v129 {
                0_i64 => 280, /* unrecovered variant at 0x70c260 */
                1_i64 => 282, /* unrecovered variant at 0x70c260 */
                2_i64 => 284, /* unrecovered variant at 0x70c260 */
                3_i64 => 292, /* unrecovered variant at 0x70c260 */
                4_i64 => 294, /* unrecovered variant at 0x70c260 */
                5_i64 => 296, /* unrecovered variant at 0x70c260 */
                _ => 298, /* unrecovered default arm at 0x70c260 */
            });
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part7(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(312);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v129 = (l.v140.wrapping_add(1_i64));
            l.v30 = (l.v129 as f64);
            return Some(312);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v129 = (l.v140.wrapping_add(1_i64));
            return Some(if (l.v129 != 0_i64) { 285 } else { 289 });
        }
        285 => {
            return Some(if (l.v129 == 1_i64) { 286 } else { 287 });
        }
        286 => {
            l.v30 = ((l.v140.wrapping_add(2_i64)) as f64);
            return Some(288);
        }
        287 => {
            l.v30 = ((l.v140.wrapping_add(2_i64)) as f64);
            return Some(288);
        }
        288 => {
            return Some(290);
        }
        289 => {
            l.v143 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v140.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v30 = (((_mm_unpackhi_pd(&[(l.v143 as i64), (l.v143 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v143 as i64).wrapping_add(0_i64)))) as f64);
            return Some(290);
        }
        290 => {
            return Some(312);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v30 = (sub_a05bb0(&[(l.v140.wrapping_add(2_i64)), (l.v140.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(312);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(155);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(310);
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
            return Some(if true { 301 } else { 308 });
        }
        301 => {
            l.v129 = (l.v140.wrapping_add(3_i64));
            return Some(if (l.v129 != 1_i64) { 302 } else { 304 });
        }
        302 => {
            return Some(308);
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v140 = (l.v140.wrapping_add(2_i64));
            l.v129 = (((((l.v129 as i64) >> 8) << 8) | ((l.v140 as u8) as i64)));
            return Some(if (l.v140 != 4_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(278);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(300);
        }
        308 => {
            return Some(if (l.v129 != 0_i64) { 309 } else { 311 });
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v30 = (0_i64 as f64);
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            l.v142 = (1_i64 as i8);
            return Some(314);
        }
        313 => {
            l.v142 = (0_i64 as i8);
            l.v141 = l.v506;
            return Some(314);
        }
        314 => {
            return Some(323);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v138 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v138 as i64) != 0_i64)) { 318 } else { 320 });
        }
        318 => {
            l.v125 = (l.v484.wrapping_add(((4_i64.wrapping_mul(l.v131)).wrapping_add(316_i64))));
            return Some(264);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part8(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(322);
        }
        321 => {
            return Some(264);
        }
        322 => {
            l.v141 = l.v506;
            l.v142 = (0_i64 as i8);
            return Some(323);
        }
        323 => {
            l.v129 = (((((l.v129 as i64) >> 8) << 8) | ((((l.v142 as i64) & (if ((l.v30 as i64) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            l.v626 = l.v129;
            l.v144 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v30 as i64)])]) as f64);
            l.v625 = (l.v144 as i64);
            l.v571 = (0_i64 as i32);
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v564 = (l.v141.wrapping_add(272_i64));
            l.v529 = l.v564;
            l.v145 = l.v501;
            return Some(324);
        }
        324 => {
            l.v146 = (l.v145.wrapping_add(180_i64));
            l.v485 = l.v145;
            l.v537 = (l.v145.wrapping_add(313_i64));
            l.v147 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v537))));
            l.v148 = -1_i64;
            return Some(325);
        }
        325 => {
            return Some(if (l.v147 == 0_i64) { 326 } else { 332 });
        }
        326 => {
            l.v148 = l.v537;
            return Some(327);
        }
        327 => {
            return Some(if (l.v529 == 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(380);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v529 = (l.v529 as i64).wrapping_sub(1_i64) as i64;
            l.v145 = (l.v485.wrapping_add(((4_i64.wrapping_mul(l.v148)).wrapping_add(316_i64))));
            return Some(324);
        }
        331 => {
            return Some(332);
        }
        332 => {
            l.v149 = (l.v146.wrapping_add(12_i64));
            l.v150 = ((l.v146.wrapping_add(2_i64)) as u64);
            l.v151 = (((l.v150 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v150 as i64) >= 6_i64) { 333 } else { 334 });
        }
        333 => {
            l.v150 = (6_i64 as u64);
            return Some(334);
        }
        334 => {
            l.v152 = ((l.v151 as i64).wrapping_neg());
            l.v153 = (memcmp(&[0_i64, (l.v146.wrapping_add(1_i64)), (l.v150 as i64)]) as i32);
            return Some(if ((l.v153 as i64) != 0_i64) { 335 } else { 336 });
        }
        335 => {
            l.v152 = (l.v153 as i64);
            return Some(336);
        }
        336 => {
            l.v154 = (((if (l.v152 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v152 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v148 = (l.v148 as i64).wrapping_add(1_i64) as i64;
            l.v147 = (l.v147 as i64).wrapping_sub(24_i64);
            l.v146 = l.v149;
            return Some(if ((l.v154 as i64) == 1_i64) { 325 } else { 337 });
        }
        337 => {
            return Some(if ((l.v154 as i64) != 0_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(327);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v155 = (16_i64.wrapping_mul(l.v148));
            l.v156 = ((l.v485.wrapping_add(l.v155)) as i8);
            return Some(if ((l.v156 as i64) != 0_i64) { 341 } else { 378 });
        }
        341 => {
            l.v157 = (l.v485.wrapping_add(l.v155));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v156 as i64) != 4_i64) { 342 } else { 364 });
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(match (l.v156 as i64) {
                0_i64 => 345, /* unrecovered variant at 0x70c260 */
                1_i64 => 347, /* unrecovered variant at 0x70c260 */
                2_i64 => 349, /* unrecovered variant at 0x70c260 */
                3_i64 => 357, /* unrecovered variant at 0x70c260 */
                4_i64 => 359, /* unrecovered variant at 0x70c260 */
                5_i64 => 361, /* unrecovered variant at 0x70c260 */
                _ => 363, /* unrecovered default arm at 0x70c260 */
            });
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(377);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v144 = ((l.v157.wrapping_add(1_i64)) as f64);
            return Some(377);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v159 = (l.v157.wrapping_add(1_i64));
            return Some(if (l.v159 != 0_i64) { 350 } else { 354 });
        }
        350 => {
            return Some(if (l.v159 == 1_i64) { 351 } else { 352 });
        }
        351 => {
            l.v144 = ((l.v157.wrapping_add(2_i64)) as f64);
            return Some(353);
        }
        352 => {
            l.v144 = ((l.v157.wrapping_add(2_i64)) as f64);
            return Some(353);
        }
        353 => {
            return Some(355);
        }
        354 => {
            l.v160 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v157.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v160 as i64), (l.v160 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v160 as i64).wrapping_add(0_i64)))) as f64);
            return Some(355);
        }
        355 => {
            return Some(377);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v144 = (sub_a05bb0(&[(l.v157.wrapping_add(2_i64)), (l.v157.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(377);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(155);
        }
        _ => None,
    }
}

// split-helper 10/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part9(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(375);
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
            return Some(if true { 366 } else { 373 });
        }
        366 => {
            l.v158 = (l.v157.wrapping_add(3_i64));
            return Some(if (l.v158 != 1_i64) { 367 } else { 369 });
        }
        367 => {
            return Some(373);
        }
        368 => {
            return Some(369);
        }
        369 => {
            l.v157 = (l.v157.wrapping_add(2_i64));
            l.v156 = (l.v157 as i8);
            return Some(if (l.v157 != 4_i64) { 370 } else { 372 });
        }
        370 => {
            return Some(343);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(365);
        }
        373 => {
            return Some(if (l.v158 != 0_i64) { 374 } else { 376 });
        }
        374 => {
            return Some(375);
        }
        375 => {
            l.v144 = (0_i64 as f64);
            return Some(376);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v571 = (1_i64 as i32);
            return Some(379);
        }
        378 => {
            l.v571 = (0_i64 as i32);
            return Some(379);
        }
        379 => {
            return Some(380);
        }
        380 => {
            let _ = ((l.v144 as i64), (l.v144 as i64));
            l.v620 = ((((l.v144 as i64) as u32) as i64) as i32);
            l.v570 = (0_i64 as i32);
            l.v530 = l.v564;
            l.v161 = l.v501;
            return Some(381);
        }
        381 => {
            l.v162 = (l.v161.wrapping_add(180_i64));
            l.v486 = l.v161;
            l.v538 = (l.v161.wrapping_add(313_i64));
            l.v163 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v538))));
            l.v164 = -1_i64;
            return Some(382);
        }
        382 => {
            return Some(if (l.v163 == 0_i64) { 383 } else { 389 });
        }
        383 => {
            l.v164 = l.v538;
            return Some(384);
        }
        384 => {
            return Some(if (l.v530 == 0_i64) { 385 } else { 387 });
        }
        385 => {
            return Some(437);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v530 = (l.v530 as i64).wrapping_sub(1_i64) as i64;
            l.v161 = (l.v486.wrapping_add(((4_i64.wrapping_mul(l.v164)).wrapping_add(316_i64))));
            return Some(381);
        }
        388 => {
            return Some(389);
        }
        389 => {
            l.v165 = (l.v162.wrapping_add(12_i64));
            l.v166 = ((l.v162.wrapping_add(2_i64)) as u64);
            l.v167 = (((l.v166 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v166 as i64) >= 4_i64) { 390 } else { 391 });
        }
        390 => {
            l.v166 = (4_i64 as u64);
            return Some(391);
        }
        391 => {
            l.v168 = ((l.v167 as i64).wrapping_neg());
            l.v169 = (memcmp(&[0_i64, (l.v162.wrapping_add(1_i64)), (l.v166 as i64)]) as i32);
            return Some(if ((l.v169 as i64) != 0_i64) { 392 } else { 393 });
        }
        392 => {
            l.v168 = (l.v169 as i64);
            return Some(393);
        }
        393 => {
            l.v170 = (((if (l.v168 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v168 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v164 = (l.v164 as i64).wrapping_add(1_i64) as i64;
            l.v163 = (l.v163 as i64).wrapping_sub(24_i64);
            l.v162 = l.v165;
            return Some(if ((l.v170 as i64) == 1_i64) { 382 } else { 394 });
        }
        394 => {
            return Some(if ((l.v170 as i64) != 0_i64) { 395 } else { 397 });
        }
        395 => {
            return Some(384);
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v171 = (16_i64.wrapping_mul(l.v164));
            l.v172 = ((l.v486.wrapping_add(l.v171)) as i8);
            return Some(if ((l.v172 as i64) != 0_i64) { 398 } else { 435 });
        }
        398 => {
            l.v173 = (l.v486.wrapping_add(l.v171));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v172 as i64) != 4_i64) { 399 } else { 421 });
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part10(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(match (l.v172 as i64) {
                0_i64 => 402, /* unrecovered variant at 0x70c260 */
                1_i64 => 404, /* unrecovered variant at 0x70c260 */
                2_i64 => 406, /* unrecovered variant at 0x70c260 */
                3_i64 => 414, /* unrecovered variant at 0x70c260 */
                4_i64 => 416, /* unrecovered variant at 0x70c260 */
                5_i64 => 418, /* unrecovered variant at 0x70c260 */
                _ => 420, /* unrecovered default arm at 0x70c260 */
            });
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(434);
        }
        403 => {
            return Some(404);
        }
        404 => {
            l.v144 = ((l.v173.wrapping_add(1_i64)) as f64);
            return Some(434);
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v175 = (l.v173.wrapping_add(1_i64));
            return Some(if (l.v175 != 0_i64) { 407 } else { 411 });
        }
        407 => {
            return Some(if (l.v175 == 1_i64) { 408 } else { 409 });
        }
        408 => {
            l.v144 = ((l.v173.wrapping_add(2_i64)) as f64);
            return Some(410);
        }
        409 => {
            l.v144 = ((l.v173.wrapping_add(2_i64)) as f64);
            return Some(410);
        }
        410 => {
            return Some(412);
        }
        411 => {
            l.v176 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v173.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v176 as i64), (l.v176 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v176 as i64).wrapping_add(0_i64)))) as f64);
            return Some(412);
        }
        412 => {
            return Some(434);
        }
        413 => {
            return Some(414);
        }
        414 => {
            l.v144 = (sub_a05bb0(&[(l.v173.wrapping_add(2_i64)), (l.v173.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(434);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(155);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(432);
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
            return Some(if true { 423 } else { 430 });
        }
        423 => {
            l.v174 = (l.v173.wrapping_add(3_i64));
            return Some(if (l.v174 != 1_i64) { 424 } else { 426 });
        }
        424 => {
            return Some(430);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v173 = (l.v173.wrapping_add(2_i64));
            l.v172 = (l.v173 as i8);
            return Some(if (l.v173 != 4_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(400);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(422);
        }
        430 => {
            return Some(if (l.v174 != 0_i64) { 431 } else { 433 });
        }
        431 => {
            return Some(432);
        }
        432 => {
            l.v144 = (0_i64 as f64);
            return Some(433);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v570 = (1_i64 as i32);
            return Some(436);
        }
        435 => {
            l.v570 = (0_i64 as i32);
            return Some(436);
        }
        436 => {
            return Some(437);
        }
        437 => {
            let _ = ((l.v144 as i64), (l.v144 as i64));
            l.v619 = ((((l.v144 as i64) as u32) as i64) as i32);
            l.v523 = (0_i64 as i32);
            l.v539 = l.v564;
            l.v177 = l.v501;
            return Some(438);
        }
        438 => {
            l.v178 = (l.v177.wrapping_add(180_i64));
            l.v487 = l.v177;
            l.v507 = (l.v177.wrapping_add(313_i64));
            l.v179 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v507))));
            l.v180 = -1_i64;
            return Some(439);
        }
        439 => {
            return Some(if (l.v179 == 0_i64) { 440 } else { 446 });
        }
        _ => None,
    }
}

// split-helper 12/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part11(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v180 = l.v507;
            return Some(441);
        }
        441 => {
            return Some(if (l.v539 == 0_i64) { 442 } else { 444 });
        }
        442 => {
            return Some(494);
        }
        443 => {
            return Some(444);
        }
        444 => {
            l.v539 = (l.v539 as i64).wrapping_sub(1_i64) as i64;
            l.v177 = (l.v487.wrapping_add(((4_i64.wrapping_mul(l.v180)).wrapping_add(316_i64))));
            return Some(438);
        }
        445 => {
            return Some(446);
        }
        446 => {
            l.v181 = (l.v178.wrapping_add(12_i64));
            l.v182 = ((l.v178.wrapping_add(2_i64)) as u64);
            l.v183 = (((l.v182 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v182 as i64) >= 4_i64) { 447 } else { 448 });
        }
        447 => {
            l.v182 = (4_i64 as u64);
            return Some(448);
        }
        448 => {
            l.v184 = ((l.v183 as i64).wrapping_neg());
            l.v185 = (memcmp(&[0_i64, (l.v178.wrapping_add(1_i64)), (l.v182 as i64)]) as i32);
            return Some(if ((l.v185 as i64) != 0_i64) { 449 } else { 450 });
        }
        449 => {
            l.v184 = (l.v185 as i64);
            return Some(450);
        }
        450 => {
            l.v186 = (((if (l.v184 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v184 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v180 = (l.v180 as i64).wrapping_add(1_i64) as i64;
            l.v179 = (l.v179 as i64).wrapping_sub(24_i64);
            l.v178 = l.v181;
            return Some(if ((l.v186 as i64) == 1_i64) { 439 } else { 451 });
        }
        451 => {
            return Some(if ((l.v186 as i64) != 0_i64) { 452 } else { 454 });
        }
        452 => {
            return Some(441);
        }
        453 => {
            return Some(454);
        }
        454 => {
            l.v187 = (16_i64.wrapping_mul(l.v180));
            l.v188 = ((l.v487.wrapping_add(l.v187)) as i8);
            return Some(if ((l.v188 as i64) != 0_i64) { 455 } else { 492 });
        }
        455 => {
            l.v189 = (l.v487.wrapping_add(l.v187));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v188 as i64) != 4_i64) { 456 } else { 478 });
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(match (l.v188 as i64) {
                0_i64 => 459, /* unrecovered variant at 0x70c260 */
                1_i64 => 461, /* unrecovered variant at 0x70c260 */
                2_i64 => 463, /* unrecovered variant at 0x70c260 */
                3_i64 => 471, /* unrecovered variant at 0x70c260 */
                4_i64 => 473, /* unrecovered variant at 0x70c260 */
                5_i64 => 475, /* unrecovered variant at 0x70c260 */
                _ => 477, /* unrecovered default arm at 0x70c260 */
            });
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(491);
        }
        460 => {
            return Some(461);
        }
        461 => {
            l.v144 = ((l.v189.wrapping_add(1_i64)) as f64);
            return Some(491);
        }
        462 => {
            return Some(463);
        }
        463 => {
            l.v191 = (l.v189.wrapping_add(1_i64));
            return Some(if (l.v191 != 0_i64) { 464 } else { 468 });
        }
        464 => {
            return Some(if (l.v191 == 1_i64) { 465 } else { 466 });
        }
        465 => {
            l.v144 = ((l.v189.wrapping_add(2_i64)) as f64);
            return Some(467);
        }
        466 => {
            l.v144 = ((l.v189.wrapping_add(2_i64)) as f64);
            return Some(467);
        }
        467 => {
            return Some(469);
        }
        468 => {
            l.v192 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v189.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v192 as i64), (l.v192 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v192 as i64).wrapping_add(0_i64)))) as f64);
            return Some(469);
        }
        469 => {
            return Some(491);
        }
        470 => {
            return Some(471);
        }
        471 => {
            l.v144 = (sub_a05bb0(&[(l.v189.wrapping_add(2_i64)), (l.v189.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(491);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(155);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(489);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(if true { 480 } else { 487 });
        }
        _ => None,
    }
}

// split-helper 13/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part12(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v190 = (l.v189.wrapping_add(3_i64));
            return Some(if (l.v190 != 1_i64) { 481 } else { 483 });
        }
        481 => {
            return Some(487);
        }
        482 => {
            return Some(483);
        }
        483 => {
            l.v189 = (l.v189.wrapping_add(2_i64));
            l.v188 = (l.v189 as i8);
            return Some(if (l.v189 != 4_i64) { 484 } else { 486 });
        }
        484 => {
            return Some(457);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(479);
        }
        487 => {
            return Some(if (l.v190 != 0_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(489);
        }
        489 => {
            l.v144 = (0_i64 as f64);
            return Some(490);
        }
        490 => {
            return Some(491);
        }
        491 => {
            l.v523 = (1_i64 as i32);
            return Some(493);
        }
        492 => {
            l.v523 = (0_i64 as i32);
            return Some(493);
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v618 = (fmin(&[fmax(&[(l.v144 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v540 = l.v564;
            l.v193 = l.v501;
            return Some(495);
        }
        495 => {
            return Some(if (2_i64 != 0_i64) { 496 } else { 533 });
        }
        496 => {
            l.v194 = (l.v193.wrapping_add(180_i64));
            l.v488 = l.v193;
            l.v508 = (l.v193.wrapping_add(313_i64));
            l.v195 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v508))));
            l.v196 = -1_i64;
            return Some(497);
        }
        497 => {
            return Some(if (l.v195 == 0_i64) { 498 } else { 500 });
        }
        498 => {
            l.v196 = l.v508;
            return Some(528);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v197 = (l.v194.wrapping_add(12_i64));
            l.v198 = ((l.v194.wrapping_add(2_i64)) as u64);
            l.v199 = (((l.v198 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v198 as i64) >= 3_i64) { 501 } else { 502 });
        }
        501 => {
            l.v198 = (3_i64 as u64);
            return Some(502);
        }
        502 => {
            l.v200 = ((l.v199 as i64).wrapping_neg());
            l.v201 = (memcmp(&[0_i64, (l.v194.wrapping_add(1_i64)), (l.v198 as i64)]) as i32);
            return Some(if ((l.v201 as i64) != 0_i64) { 503 } else { 504 });
        }
        503 => {
            l.v200 = (l.v201 as i64);
            return Some(504);
        }
        504 => {
            l.v202 = (((if (l.v200 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v200 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v196 = (l.v196 as i64).wrapping_add(1_i64) as i64;
            l.v195 = (l.v195 as i64).wrapping_sub(24_i64);
            l.v194 = l.v197;
            return Some(if ((l.v202 as i64) == 1_i64) { 497 } else { 505 });
        }
        505 => {
            return Some(if ((l.v202 as i64) == 0_i64) { 506 } else { 527 });
        }
        506 => {
            l.v203 = (16_i64.wrapping_mul(l.v196));
            l.v204 = (((l.v488.wrapping_add(l.v203)) as u8) as i64);
            l.v205 = (l.v488.wrapping_add(l.v203));
            return Some(match (((l.v488.wrapping_add(l.v203)) as u8) as i64) {
                0_i64 => 508, /* unrecovered variant at 0x70c260 */
                1_i64 => 510, /* unrecovered variant at 0x70c260 */
                2_i64 => 512, /* unrecovered variant at 0x70c260 */
                3_i64 => 520, /* unrecovered variant at 0x70c260 */
                _ => 523, /* unrecovered default arm at 0x70c260 */
            });
        }
        507 => {
            return Some(508);
        }
        508 => {
            return Some(534);
        }
        509 => {
            return Some(510);
        }
        510 => {
            l.v204 = (l.v205.wrapping_add(1_i64));
            return Some(525);
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v204 = (l.v205.wrapping_add(1_i64));
            return Some(if (l.v204 != 0_i64) { 513 } else { 517 });
        }
        513 => {
            return Some(if (l.v204 == 1_i64) { 514 } else { 515 });
        }
        514 => {
            l.v144 = ((l.v205.wrapping_add(2_i64)) as f64);
            return Some(516);
        }
        515 => {
            l.v144 = ((l.v205.wrapping_add(2_i64)) as f64);
            return Some(516);
        }
        516 => {
            return Some(518);
        }
        517 => {
            l.v207 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v205.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v207 as i64), (l.v207 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v207 as i64).wrapping_add(0_i64)))) as f64);
            return Some(518);
        }
        518 => {
            l.v206 = ((if ((l.v144 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(521);
        }
        519 => {
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part13(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v206 = ((if ((l.v205.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(521);
        }
        521 => {
            l.v204 = (((((l.v204 as i64) >> 8) << 8) | (((if (l.v206 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(525);
        }
        522 => {
            return Some(523);
        }
        523 => {
            l.v204 = (((((l.v204 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(525);
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v604 = l.v204;
            return Some(535);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(if (l.v540 != 0_i64) { 529 } else { 531 });
        }
        529 => {
            l.v540 = (l.v540 as i64).wrapping_sub(1_i64) as i64;
            l.v193 = (l.v488.wrapping_add(((4_i64.wrapping_mul(l.v196)).wrapping_add(316_i64))));
            return Some(495);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(533);
        }
        532 => {
            return Some(495);
        }
        533 => {
            return Some(534);
        }
        534 => {
            l.v604 = 0_i64;
            return Some(535);
        }
        535 => {
            l.v541 = (0_i64 as i32);
            l.v509 = l.v564;
            l.v208 = l.v501;
            return Some(536);
        }
        536 => {
            l.v209 = (l.v208.wrapping_add(180_i64));
            l.v489 = l.v208;
            l.v543 = (l.v208.wrapping_add(313_i64));
            l.v210 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v543))));
            l.v211 = -1_i64;
            return Some(537);
        }
        537 => {
            return Some(if (l.v210 == 0_i64) { 538 } else { 544 });
        }
        538 => {
            l.v211 = l.v543;
            return Some(539);
        }
        539 => {
            return Some(if (l.v509 == 0_i64) { 540 } else { 542 });
        }
        540 => {
            return Some(592);
        }
        541 => {
            return Some(542);
        }
        542 => {
            l.v509 = (l.v509 as i64).wrapping_sub(1_i64) as i64;
            l.v208 = (l.v489.wrapping_add(((4_i64.wrapping_mul(l.v211)).wrapping_add(316_i64))));
            return Some(536);
        }
        543 => {
            return Some(544);
        }
        544 => {
            l.v212 = (l.v209.wrapping_add(12_i64));
            l.v213 = ((l.v209.wrapping_add(2_i64)) as u64);
            l.v214 = (((l.v213 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v213 as i64) >= 4_i64) { 545 } else { 546 });
        }
        545 => {
            l.v213 = (4_i64 as u64);
            return Some(546);
        }
        546 => {
            l.v215 = ((l.v214 as i64).wrapping_neg());
            l.v216 = (memcmp(&[0_i64, (l.v209.wrapping_add(1_i64)), (l.v213 as i64)]) as i32);
            return Some(if ((l.v216 as i64) != 0_i64) { 547 } else { 548 });
        }
        547 => {
            l.v215 = (l.v216 as i64);
            return Some(548);
        }
        548 => {
            l.v217 = (((if (l.v215 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v215 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v211 = (l.v211 as i64).wrapping_add(1_i64) as i64;
            l.v210 = (l.v210 as i64).wrapping_sub(24_i64);
            l.v209 = l.v212;
            return Some(if ((l.v217 as i64) == 1_i64) { 537 } else { 549 });
        }
        549 => {
            return Some(if ((l.v217 as i64) != 0_i64) { 550 } else { 552 });
        }
        550 => {
            return Some(539);
        }
        551 => {
            return Some(552);
        }
        552 => {
            l.v218 = (16_i64.wrapping_mul(l.v211));
            l.v219 = ((l.v489.wrapping_add(l.v218)) as i8);
            return Some(if ((l.v219 as i64) != 0_i64) { 553 } else { 590 });
        }
        553 => {
            l.v220 = (l.v489.wrapping_add(l.v218));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v219 as i64) != 4_i64) { 554 } else { 576 });
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(match (l.v219 as i64) {
                0_i64 => 557, /* unrecovered variant at 0x70c260 */
                1_i64 => 559, /* unrecovered variant at 0x70c260 */
                2_i64 => 561, /* unrecovered variant at 0x70c260 */
                3_i64 => 569, /* unrecovered variant at 0x70c260 */
                4_i64 => 571, /* unrecovered variant at 0x70c260 */
                5_i64 => 573, /* unrecovered variant at 0x70c260 */
                _ => 575, /* unrecovered default arm at 0x70c260 */
            });
        }
        556 => {
            return Some(557);
        }
        557 => {
            return Some(589);
        }
        558 => {
            return Some(559);
        }
        559 => {
            l.v144 = ((l.v220.wrapping_add(1_i64)) as f64);
            return Some(589);
        }
        _ => None,
    }
}

// split-helper 15/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part14(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v222 = (l.v220.wrapping_add(1_i64));
            return Some(if (l.v222 != 0_i64) { 562 } else { 566 });
        }
        562 => {
            return Some(if (l.v222 == 1_i64) { 563 } else { 564 });
        }
        563 => {
            l.v144 = ((l.v220.wrapping_add(2_i64)) as f64);
            return Some(565);
        }
        564 => {
            l.v144 = ((l.v220.wrapping_add(2_i64)) as f64);
            return Some(565);
        }
        565 => {
            return Some(567);
        }
        566 => {
            l.v223 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v220.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v223 as i64), (l.v223 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v223 as i64).wrapping_add(0_i64)))) as f64);
            return Some(567);
        }
        567 => {
            return Some(589);
        }
        568 => {
            return Some(569);
        }
        569 => {
            l.v144 = (sub_a05bb0(&[(l.v220.wrapping_add(2_i64)), (l.v220.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(589);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(155);
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(587);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(576);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(if true { 578 } else { 585 });
        }
        578 => {
            l.v221 = (l.v220.wrapping_add(3_i64));
            return Some(if (l.v221 != 1_i64) { 579 } else { 581 });
        }
        579 => {
            return Some(585);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v220 = (l.v220.wrapping_add(2_i64));
            l.v219 = (l.v220 as i8);
            return Some(if (l.v220 != 4_i64) { 582 } else { 584 });
        }
        582 => {
            return Some(555);
        }
        583 => {
            return Some(584);
        }
        584 => {
            return Some(577);
        }
        585 => {
            return Some(if (l.v221 != 0_i64) { 586 } else { 588 });
        }
        586 => {
            return Some(587);
        }
        587 => {
            l.v144 = (0_i64 as f64);
            return Some(588);
        }
        588 => {
            return Some(589);
        }
        589 => {
            l.v541 = (1_i64 as i32);
            return Some(591);
        }
        590 => {
            l.v541 = (0_i64 as i32);
            return Some(591);
        }
        591 => {
            return Some(592);
        }
        592 => {
            let _ = ((l.v144 as i64), (l.v144 as i64));
            l.v617 = ((((l.v144 as i64) as u32) as i64) as i32);
            l.v510 = l.v564;
            l.v224 = l.v501;
            return Some(593);
        }
        593 => {
            l.v225 = (l.v224.wrapping_add(180_i64));
            l.v490 = l.v224;
            l.v544 = (l.v224.wrapping_add(313_i64));
            l.v226 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v544))));
            l.v227 = -1_i64;
            return Some(594);
        }
        594 => {
            return Some(if (l.v226 == 0_i64) { 595 } else { 601 });
        }
        595 => {
            l.v227 = l.v544;
            return Some(596);
        }
        596 => {
            l.v234 = 0_i64;
            return Some(if (l.v510 == 0_i64) { 597 } else { 599 });
        }
        597 => {
            return Some(649);
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.v510 = (l.v510 as i64).wrapping_sub(1_i64) as i64;
            l.v224 = (l.v490.wrapping_add(((4_i64.wrapping_mul(l.v227)).wrapping_add(316_i64))));
            return Some(593);
        }
        _ => None,
    }
}

// split-helper 16/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part15(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            l.v228 = (l.v225.wrapping_add(12_i64));
            l.v229 = ((l.v225.wrapping_add(2_i64)) as u64);
            l.v230 = (((l.v229 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v229 as i64) >= 4_i64) { 602 } else { 603 });
        }
        602 => {
            l.v229 = (4_i64 as u64);
            return Some(603);
        }
        603 => {
            l.v231 = ((l.v230 as i64).wrapping_neg());
            l.v232 = (memcmp(&[0_i64, (l.v225.wrapping_add(1_i64)), (l.v229 as i64)]) as i32);
            return Some(if ((l.v232 as i64) != 0_i64) { 604 } else { 605 });
        }
        604 => {
            l.v231 = (l.v232 as i64);
            return Some(605);
        }
        605 => {
            l.v233 = (((if (l.v231 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v231 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v227 = (l.v227 as i64).wrapping_add(1_i64) as i64;
            l.v226 = (l.v226 as i64).wrapping_sub(24_i64);
            l.v225 = l.v228;
            return Some(if ((l.v233 as i64) == 1_i64) { 594 } else { 606 });
        }
        606 => {
            return Some(if ((l.v233 as i64) != 0_i64) { 607 } else { 609 });
        }
        607 => {
            return Some(596);
        }
        608 => {
            return Some(609);
        }
        609 => {
            l.v235 = (16_i64.wrapping_mul(l.v227));
            l.v236 = ((l.v490.wrapping_add(l.v235)) as i8);
            return Some(if ((l.v236 as i64) != 0_i64) { 610 } else { 647 });
        }
        610 => {
            l.v237 = (l.v490.wrapping_add(l.v235));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v236 as i64) != 4_i64) { 611 } else { 633 });
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(match (l.v236 as i64) {
                0_i64 => 614, /* unrecovered variant at 0x70c260 */
                1_i64 => 616, /* unrecovered variant at 0x70c260 */
                2_i64 => 618, /* unrecovered variant at 0x70c260 */
                3_i64 => 626, /* unrecovered variant at 0x70c260 */
                4_i64 => 628, /* unrecovered variant at 0x70c260 */
                5_i64 => 630, /* unrecovered variant at 0x70c260 */
                _ => 632, /* unrecovered default arm at 0x70c260 */
            });
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(646);
        }
        615 => {
            return Some(616);
        }
        616 => {
            l.v144 = ((l.v237.wrapping_add(1_i64)) as f64);
            return Some(646);
        }
        617 => {
            return Some(618);
        }
        618 => {
            l.v239 = (l.v237.wrapping_add(1_i64));
            return Some(if (l.v239 != 0_i64) { 619 } else { 623 });
        }
        619 => {
            return Some(if (l.v239 == 1_i64) { 620 } else { 621 });
        }
        620 => {
            l.v144 = ((l.v237.wrapping_add(2_i64)) as f64);
            return Some(622);
        }
        621 => {
            l.v144 = ((l.v237.wrapping_add(2_i64)) as f64);
            return Some(622);
        }
        622 => {
            return Some(624);
        }
        623 => {
            l.v240 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v237.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v240 as i64), (l.v240 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v240 as i64).wrapping_add(0_i64)))) as f64);
            return Some(624);
        }
        624 => {
            return Some(646);
        }
        625 => {
            return Some(626);
        }
        626 => {
            l.v144 = (sub_a05bb0(&[(l.v237.wrapping_add(2_i64)), (l.v237.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(646);
        }
        627 => {
            return Some(628);
        }
        628 => {
            return Some(155);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(644);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(if true { 635 } else { 642 });
        }
        635 => {
            l.v238 = (l.v237.wrapping_add(3_i64));
            return Some(if (l.v238 != 1_i64) { 636 } else { 638 });
        }
        636 => {
            return Some(642);
        }
        637 => {
            return Some(638);
        }
        638 => {
            l.v237 = (l.v237.wrapping_add(2_i64));
            l.v236 = (l.v237 as i8);
            return Some(if (l.v237 != 4_i64) { 639 } else { 641 });
        }
        639 => {
            return Some(612);
        }
        _ => None,
    }
}

// split-helper 17/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part16(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            return Some(634);
        }
        642 => {
            return Some(if (l.v238 != 0_i64) { 643 } else { 645 });
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v144 = (0_i64 as f64);
            return Some(645);
        }
        645 => {
            return Some(646);
        }
        646 => {
            l.v234 = 1_i64;
            return Some(648);
        }
        647 => {
            l.v234 = 0_i64;
            return Some(648);
        }
        648 => {
            return Some(649);
        }
        649 => {
            l.v609 = l.v234;
            l.v616 = (fmin(&[fmax(&[(l.v144 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v511 = l.v564;
            l.v241 = l.v501;
            return Some(650);
        }
        650 => {
            return Some(if (2_i64 != 0_i64) { 651 } else { 688 });
        }
        651 => {
            l.v242 = (l.v241.wrapping_add(180_i64));
            l.v491 = l.v241;
            l.v545 = (l.v241.wrapping_add(313_i64));
            l.v243 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v545))));
            l.v244 = -1_i64;
            return Some(652);
        }
        652 => {
            return Some(if (l.v243 == 0_i64) { 653 } else { 655 });
        }
        653 => {
            l.v244 = l.v545;
            return Some(683);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v245 = (l.v242.wrapping_add(12_i64));
            l.v246 = ((l.v242.wrapping_add(2_i64)) as u64);
            l.v247 = (((l.v246 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v246 as i64) >= 8_i64) { 656 } else { 657 });
        }
        656 => {
            l.v246 = (8_i64 as u64);
            return Some(657);
        }
        657 => {
            l.v248 = ((l.v247 as i64).wrapping_neg());
            l.v249 = (memcmp(&[0_i64, (l.v242.wrapping_add(1_i64)), (l.v246 as i64)]) as i32);
            return Some(if ((l.v249 as i64) != 0_i64) { 658 } else { 659 });
        }
        658 => {
            l.v248 = (l.v249 as i64);
            return Some(659);
        }
        659 => {
            l.v250 = (((if (l.v248 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v248 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v244 = (l.v244 as i64).wrapping_add(1_i64) as i64;
            l.v243 = (l.v243 as i64).wrapping_sub(24_i64);
            l.v242 = l.v245;
            return Some(if ((l.v250 as i64) == 1_i64) { 652 } else { 660 });
        }
        660 => {
            return Some(if ((l.v250 as i64) == 0_i64) { 661 } else { 682 });
        }
        661 => {
            l.v251 = (16_i64.wrapping_mul(l.v244));
            l.v252 = (((l.v491.wrapping_add(l.v251)) as u8) as i64);
            l.v253 = (l.v491.wrapping_add(l.v251));
            return Some(match (((l.v491.wrapping_add(l.v251)) as u8) as i64) {
                0_i64 => 663, /* unrecovered variant at 0x70c260 */
                1_i64 => 665, /* unrecovered variant at 0x70c260 */
                2_i64 => 667, /* unrecovered variant at 0x70c260 */
                3_i64 => 675, /* unrecovered variant at 0x70c260 */
                _ => 678, /* unrecovered default arm at 0x70c260 */
            });
        }
        662 => {
            return Some(663);
        }
        663 => {
            return Some(689);
        }
        664 => {
            return Some(665);
        }
        665 => {
            l.v252 = (l.v253.wrapping_add(1_i64));
            return Some(690);
        }
        666 => {
            return Some(667);
        }
        667 => {
            l.v252 = (l.v253.wrapping_add(1_i64));
            return Some(if (l.v252 != 0_i64) { 668 } else { 672 });
        }
        668 => {
            return Some(if (l.v252 == 1_i64) { 669 } else { 670 });
        }
        669 => {
            l.v144 = ((l.v253.wrapping_add(2_i64)) as f64);
            return Some(671);
        }
        670 => {
            l.v144 = ((l.v253.wrapping_add(2_i64)) as f64);
            return Some(671);
        }
        671 => {
            return Some(673);
        }
        672 => {
            l.v255 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v253.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v255 as i64), (l.v255 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v255 as i64).wrapping_add(0_i64)))) as f64);
            return Some(673);
        }
        673 => {
            l.v254 = ((if ((l.v144 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(676);
        }
        674 => {
            return Some(675);
        }
        675 => {
            l.v254 = ((if ((l.v253.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(676);
        }
        676 => {
            l.v252 = (((((l.v252 as i64) >> 8) << 8) | (((if (l.v254 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(680);
        }
        677 => {
            return Some(678);
        }
        678 => {
            l.v252 = (((((l.v252 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(680);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part17(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(690);
        }
        681 => {
            return Some(682);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(if (l.v511 != 0_i64) { 684 } else { 686 });
        }
        684 => {
            l.v511 = (l.v511 as i64).wrapping_sub(1_i64) as i64;
            l.v241 = (l.v491.wrapping_add(((4_i64.wrapping_mul(l.v244)).wrapping_add(316_i64))));
            return Some(650);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(688);
        }
        687 => {
            return Some(650);
        }
        688 => {
            return Some(689);
        }
        689 => {
            l.v252 = 0_i64;
            return Some(690);
        }
        690 => {
            l.v608 = l.v252;
            l.v512 = l.v564;
            l.v256 = l.v501;
            return Some(691);
        }
        691 => {
            return Some(if (2_i64 != 0_i64) { 692 } else { 729 });
        }
        692 => {
            l.v257 = (l.v256.wrapping_add(180_i64));
            l.v492 = l.v256;
            l.v546 = (l.v256.wrapping_add(313_i64));
            l.v258 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v546))));
            l.v259 = -1_i64;
            return Some(693);
        }
        693 => {
            return Some(if (l.v258 == 0_i64) { 694 } else { 696 });
        }
        694 => {
            l.v259 = l.v546;
            return Some(724);
        }
        695 => {
            return Some(696);
        }
        696 => {
            l.v260 = (l.v257.wrapping_add(12_i64));
            l.v261 = ((l.v257.wrapping_add(2_i64)) as u64);
            l.v262 = (((l.v261 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v261 as i64) >= 4_i64) { 697 } else { 698 });
        }
        697 => {
            l.v261 = (4_i64 as u64);
            return Some(698);
        }
        698 => {
            l.v263 = ((l.v262 as i64).wrapping_neg());
            l.v264 = (memcmp(&[0_i64, (l.v257.wrapping_add(1_i64)), (l.v261 as i64)]) as i32);
            return Some(if ((l.v264 as i64) != 0_i64) { 699 } else { 700 });
        }
        699 => {
            l.v263 = (l.v264 as i64);
            return Some(700);
        }
        700 => {
            l.v265 = (((if (l.v263 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v263 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v259 = (l.v259 as i64).wrapping_add(1_i64) as i64;
            l.v258 = (l.v258 as i64).wrapping_sub(24_i64);
            l.v257 = l.v260;
            return Some(if ((l.v265 as i64) == 1_i64) { 693 } else { 701 });
        }
        701 => {
            return Some(if ((l.v265 as i64) == 0_i64) { 702 } else { 723 });
        }
        702 => {
            l.v266 = (16_i64.wrapping_mul(l.v259));
            l.v267 = (((l.v492.wrapping_add(l.v266)) as u8) as i64);
            l.v268 = (l.v492.wrapping_add(l.v266));
            return Some(match (((l.v492.wrapping_add(l.v266)) as u8) as i64) {
                0_i64 => 704, /* unrecovered variant at 0x70c260 */
                1_i64 => 706, /* unrecovered variant at 0x70c260 */
                2_i64 => 708, /* unrecovered variant at 0x70c260 */
                3_i64 => 716, /* unrecovered variant at 0x70c260 */
                _ => 719, /* unrecovered default arm at 0x70c260 */
            });
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(730);
        }
        705 => {
            return Some(706);
        }
        706 => {
            l.v267 = (l.v268.wrapping_add(1_i64));
            return Some(731);
        }
        707 => {
            return Some(708);
        }
        708 => {
            l.v267 = (l.v268.wrapping_add(1_i64));
            return Some(if (l.v267 != 0_i64) { 709 } else { 713 });
        }
        709 => {
            return Some(if (l.v267 == 1_i64) { 710 } else { 711 });
        }
        710 => {
            l.v144 = ((l.v268.wrapping_add(2_i64)) as f64);
            return Some(712);
        }
        711 => {
            l.v144 = ((l.v268.wrapping_add(2_i64)) as f64);
            return Some(712);
        }
        712 => {
            return Some(714);
        }
        713 => {
            l.v270 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v268.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v270 as i64), (l.v270 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v270 as i64).wrapping_add(0_i64)))) as f64);
            return Some(714);
        }
        714 => {
            l.v269 = ((if ((l.v144 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(717);
        }
        715 => {
            return Some(716);
        }
        716 => {
            l.v269 = ((if ((l.v268.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(717);
        }
        717 => {
            l.v267 = (((((l.v267 as i64) >> 8) << 8) | (((if (l.v269 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(721);
        }
        718 => {
            return Some(719);
        }
        719 => {
            l.v267 = (((((l.v267 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(721);
        }
        _ => None,
    }
}

// split-helper 19/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part18(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            return Some(731);
        }
        722 => {
            return Some(723);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(if (l.v512 != 0_i64) { 725 } else { 727 });
        }
        725 => {
            l.v512 = (l.v512 as i64).wrapping_sub(1_i64) as i64;
            l.v256 = (l.v492.wrapping_add(((4_i64.wrapping_mul(l.v259)).wrapping_add(316_i64))));
            return Some(691);
        }
        726 => {
            return Some(727);
        }
        727 => {
            return Some(729);
        }
        728 => {
            return Some(691);
        }
        729 => {
            return Some(730);
        }
        730 => {
            l.v267 = 0_i64;
            return Some(731);
        }
        731 => {
            l.v624 = l.v267;
            l.v513 = l.v564;
            l.v271 = l.v501;
            return Some(732);
        }
        732 => {
            l.v272 = (l.v271.wrapping_add(180_i64));
            l.v493 = l.v271;
            l.v547 = (l.v271.wrapping_add(313_i64));
            l.v273 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v547))));
            l.v274 = -1_i64;
            return Some(733);
        }
        733 => {
            return Some(if (l.v273 == 0_i64) { 734 } else { 740 });
        }
        734 => {
            l.v274 = l.v547;
            return Some(735);
        }
        735 => {
            l.v281 = 0_i64;
            return Some(if (l.v513 == 0_i64) { 736 } else { 738 });
        }
        736 => {
            return Some(788);
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v513 = (l.v513 as i64).wrapping_sub(1_i64) as i64;
            l.v271 = (l.v493.wrapping_add(((4_i64.wrapping_mul(l.v274)).wrapping_add(316_i64))));
            return Some(732);
        }
        739 => {
            return Some(740);
        }
        740 => {
            l.v275 = (l.v272.wrapping_add(12_i64));
            l.v276 = ((l.v272.wrapping_add(2_i64)) as u64);
            l.v277 = (((l.v276 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v276 as i64) >= 5_i64) { 741 } else { 742 });
        }
        741 => {
            l.v276 = (5_i64 as u64);
            return Some(742);
        }
        742 => {
            l.v278 = ((l.v277 as i64).wrapping_neg());
            l.v279 = (memcmp(&[0_i64, (l.v272.wrapping_add(1_i64)), (l.v276 as i64)]) as i32);
            return Some(if ((l.v279 as i64) != 0_i64) { 743 } else { 744 });
        }
        743 => {
            l.v278 = (l.v279 as i64);
            return Some(744);
        }
        744 => {
            l.v280 = (((if (l.v278 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v278 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v274 = (l.v274 as i64).wrapping_add(1_i64) as i64;
            l.v273 = (l.v273 as i64).wrapping_sub(24_i64);
            l.v272 = l.v275;
            return Some(if ((l.v280 as i64) == 1_i64) { 733 } else { 745 });
        }
        745 => {
            return Some(if ((l.v280 as i64) != 0_i64) { 746 } else { 748 });
        }
        746 => {
            return Some(735);
        }
        747 => {
            return Some(748);
        }
        748 => {
            l.v282 = (16_i64.wrapping_mul(l.v274));
            l.v283 = ((l.v493.wrapping_add(l.v282)) as i8);
            return Some(if ((l.v283 as i64) != 0_i64) { 749 } else { 786 });
        }
        749 => {
            l.v284 = (l.v493.wrapping_add(l.v282));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v283 as i64) != 4_i64) { 750 } else { 772 });
        }
        750 => {
            return Some(751);
        }
        751 => {
            return Some(match (l.v283 as i64) {
                0_i64 => 753, /* unrecovered variant at 0x70c260 */
                1_i64 => 755, /* unrecovered variant at 0x70c260 */
                2_i64 => 757, /* unrecovered variant at 0x70c260 */
                3_i64 => 765, /* unrecovered variant at 0x70c260 */
                4_i64 => 767, /* unrecovered variant at 0x70c260 */
                5_i64 => 769, /* unrecovered variant at 0x70c260 */
                _ => 771, /* unrecovered default arm at 0x70c260 */
            });
        }
        752 => {
            return Some(753);
        }
        753 => {
            return Some(785);
        }
        754 => {
            return Some(755);
        }
        755 => {
            l.v144 = ((l.v284.wrapping_add(1_i64)) as f64);
            return Some(785);
        }
        756 => {
            return Some(757);
        }
        757 => {
            l.v286 = (l.v284.wrapping_add(1_i64));
            return Some(if (l.v286 != 0_i64) { 758 } else { 762 });
        }
        758 => {
            return Some(if (l.v286 == 1_i64) { 759 } else { 760 });
        }
        759 => {
            l.v144 = ((l.v284.wrapping_add(2_i64)) as f64);
            return Some(761);
        }
        _ => None,
    }
}

// split-helper 20/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part19(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v144 = ((l.v284.wrapping_add(2_i64)) as f64);
            return Some(761);
        }
        761 => {
            return Some(763);
        }
        762 => {
            l.v287 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v284.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v287 as i64), (l.v287 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v287 as i64).wrapping_add(0_i64)))) as f64);
            return Some(763);
        }
        763 => {
            return Some(785);
        }
        764 => {
            return Some(765);
        }
        765 => {
            l.v144 = (sub_a05bb0(&[(l.v284.wrapping_add(2_i64)), (l.v284.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(785);
        }
        766 => {
            return Some(767);
        }
        767 => {
            return Some(155);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(783);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            return Some(773);
        }
        773 => {
            return Some(if true { 774 } else { 781 });
        }
        774 => {
            l.v285 = (l.v284.wrapping_add(3_i64));
            return Some(if (l.v285 != 1_i64) { 775 } else { 777 });
        }
        775 => {
            return Some(781);
        }
        776 => {
            return Some(777);
        }
        777 => {
            l.v284 = (l.v284.wrapping_add(2_i64));
            l.v283 = (l.v284 as i8);
            return Some(if (l.v284 != 4_i64) { 778 } else { 780 });
        }
        778 => {
            return Some(751);
        }
        779 => {
            return Some(780);
        }
        780 => {
            return Some(773);
        }
        781 => {
            return Some(if (l.v285 != 0_i64) { 782 } else { 784 });
        }
        782 => {
            return Some(783);
        }
        783 => {
            l.v144 = (0_i64 as f64);
            return Some(784);
        }
        784 => {
            return Some(785);
        }
        785 => {
            l.v281 = 1_i64;
            return Some(787);
        }
        786 => {
            l.v281 = 0_i64;
            return Some(787);
        }
        787 => {
            return Some(788);
        }
        788 => {
            l.v607 = l.v281;
            let _ = ((l.v144 as i64), (l.v144 as i64));
            l.v615 = ((((l.v144 as i64) as u32) as i64) as i32);
            l.v514 = l.v564;
            l.v288 = l.v501;
            return Some(789);
        }
        789 => {
            return Some(if (2_i64 != 0_i64) { 790 } else { 847 });
        }
        790 => {
            l.v289 = (l.v288.wrapping_add(180_i64));
            l.v494 = l.v288;
            l.v548 = (l.v288.wrapping_add(313_i64));
            l.v290 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v548))));
            l.v291 = -1_i64;
            return Some(791);
        }
        791 => {
            return Some(if (l.v290 == 0_i64) { 792 } else { 794 });
        }
        792 => {
            l.v291 = l.v548;
            return Some(842);
        }
        793 => {
            return Some(794);
        }
        794 => {
            l.v292 = (l.v289.wrapping_add(12_i64));
            l.v293 = ((l.v289.wrapping_add(2_i64)) as u64);
            l.v294 = (((l.v293 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v293 as i64) >= 5_i64) { 795 } else { 796 });
        }
        795 => {
            l.v293 = (5_i64 as u64);
            return Some(796);
        }
        796 => {
            l.v295 = ((l.v294 as i64).wrapping_neg());
            l.v296 = (memcmp(&[0_i64, (l.v289.wrapping_add(1_i64)), (l.v293 as i64)]) as i32);
            return Some(if ((l.v296 as i64) != 0_i64) { 797 } else { 798 });
        }
        797 => {
            l.v295 = (l.v296 as i64);
            return Some(798);
        }
        798 => {
            l.v297 = (((if (l.v295 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v295 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v291 = (l.v291 as i64).wrapping_add(1_i64) as i64;
            l.v290 = (l.v290 as i64).wrapping_sub(24_i64);
            l.v289 = l.v292;
            return Some(if ((l.v297 as i64) == 1_i64) { 791 } else { 799 });
        }
        799 => {
            return Some(if ((l.v297 as i64) == 0_i64) { 800 } else { 841 });
        }
        _ => None,
    }
}

// split-helper 21/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part20(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v298 = (16_i64.wrapping_mul(l.v291));
            l.v299 = ((l.v494.wrapping_add(l.v298)) as i8);
            return Some(if ((l.v299 as i64) != 0_i64) { 801 } else { 838 });
        }
        801 => {
            l.v300 = (l.v494.wrapping_add(l.v298));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v299 as i64) != 4_i64) { 802 } else { 824 });
        }
        802 => {
            return Some(803);
        }
        803 => {
            return Some(match (l.v299 as i64) {
                0_i64 => 805, /* unrecovered variant at 0x70c260 */
                1_i64 => 807, /* unrecovered variant at 0x70c260 */
                2_i64 => 809, /* unrecovered variant at 0x70c260 */
                3_i64 => 817, /* unrecovered variant at 0x70c260 */
                4_i64 => 819, /* unrecovered variant at 0x70c260 */
                5_i64 => 821, /* unrecovered variant at 0x70c260 */
                _ => 823, /* unrecovered default arm at 0x70c260 */
            });
        }
        804 => {
            return Some(805);
        }
        805 => {
            return Some(837);
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v144 = ((l.v300.wrapping_add(1_i64)) as f64);
            return Some(837);
        }
        808 => {
            return Some(809);
        }
        809 => {
            l.v303 = (l.v300.wrapping_add(1_i64));
            return Some(if (l.v303 != 0_i64) { 810 } else { 814 });
        }
        810 => {
            return Some(if (l.v303 == 1_i64) { 811 } else { 812 });
        }
        811 => {
            l.v144 = ((l.v300.wrapping_add(2_i64)) as f64);
            return Some(813);
        }
        812 => {
            l.v144 = ((l.v300.wrapping_add(2_i64)) as f64);
            return Some(813);
        }
        813 => {
            return Some(815);
        }
        814 => {
            l.v304 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v300.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v304 as i64), (l.v304 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v304 as i64).wrapping_add(0_i64)))) as f64);
            return Some(815);
        }
        815 => {
            return Some(837);
        }
        816 => {
            return Some(817);
        }
        817 => {
            l.v144 = (sub_a05bb0(&[(l.v300.wrapping_add(2_i64)), (l.v300.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(837);
        }
        818 => {
            return Some(819);
        }
        819 => {
            return Some(155);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(835);
        }
        822 => {
            return Some(823);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(825);
        }
        825 => {
            return Some(if true { 826 } else { 833 });
        }
        826 => {
            l.v301 = (l.v300.wrapping_add(3_i64));
            return Some(if (l.v301 != 1_i64) { 827 } else { 829 });
        }
        827 => {
            return Some(833);
        }
        828 => {
            return Some(829);
        }
        829 => {
            l.v300 = (l.v300.wrapping_add(2_i64));
            l.v299 = (l.v300 as i8);
            return Some(if (l.v300 != 4_i64) { 830 } else { 832 });
        }
        830 => {
            return Some(803);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(825);
        }
        833 => {
            return Some(if (l.v301 != 0_i64) { 834 } else { 836 });
        }
        834 => {
            return Some(835);
        }
        835 => {
            l.v144 = (0_i64 as f64);
            return Some(836);
        }
        836 => {
            return Some(837);
        }
        837 => {
            l.v302 = 1_i64;
            return Some(839);
        }
        838 => {
            l.v302 = 0_i64;
            return Some(839);
        }
        839 => {
            return Some(848);
        }
        _ => None,
    }
}

// split-helper 22/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part21(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            return Some(842);
        }
        842 => {
            return Some(if (l.v514 != 0_i64) { 843 } else { 845 });
        }
        843 => {
            l.v514 = (l.v514 as i64).wrapping_sub(1_i64) as i64;
            l.v288 = (l.v494.wrapping_add(((4_i64.wrapping_mul(l.v291)).wrapping_add(316_i64))));
            return Some(789);
        }
        844 => {
            return Some(845);
        }
        845 => {
            return Some(847);
        }
        846 => {
            return Some(789);
        }
        847 => {
            l.v302 = 0_i64;
            return Some(848);
        }
        848 => {
            l.v606 = l.v302;
            let _ = ((l.v144 as i64), (l.v144 as i64));
            l.v614 = ((((l.v144 as i64) as u32) as i64) as i32);
            l.v515 = l.v564;
            l.v305 = l.v501;
            return Some(849);
        }
        849 => {
            l.v306 = (l.v305.wrapping_add(180_i64));
            l.v495 = l.v305;
            l.v549 = (l.v305.wrapping_add(313_i64));
            l.v307 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v549))));
            l.v308 = -1_i64;
            return Some(850);
        }
        850 => {
            return Some(if (l.v307 == 0_i64) { 851 } else { 857 });
        }
        851 => {
            l.v308 = l.v549;
            return Some(852);
        }
        852 => {
            return Some(if (l.v515 != 0_i64) { 853 } else { 855 });
        }
        853 => {
            l.v515 = (l.v515 as i64).wrapping_sub(1_i64) as i64;
            l.v305 = (l.v495.wrapping_add(((4_i64.wrapping_mul(l.v308)).wrapping_add(316_i64))));
            return Some(849);
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(867);
        }
        856 => {
            return Some(857);
        }
        857 => {
            l.v309 = (l.v306.wrapping_add(12_i64));
            l.v310 = ((l.v306.wrapping_add(2_i64)) as u64);
            l.v311 = (((l.v310 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v310 as i64) >= 6_i64) { 858 } else { 859 });
        }
        858 => {
            l.v310 = (6_i64 as u64);
            return Some(859);
        }
        859 => {
            l.v312 = ((l.v311 as i64).wrapping_neg());
            l.v313 = (memcmp(&[0_i64, (l.v306.wrapping_add(1_i64)), (l.v310 as i64)]) as i32);
            return Some(if ((l.v313 as i64) != 0_i64) { 860 } else { 861 });
        }
        860 => {
            l.v312 = (l.v313 as i64);
            return Some(861);
        }
        861 => {
            l.v314 = (((if (l.v312 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v312 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v308 = (l.v308 as i64).wrapping_add(1_i64) as i64;
            l.v307 = (l.v307 as i64).wrapping_sub(24_i64);
            l.v306 = l.v309;
            return Some(if ((l.v314 as i64) == 1_i64) { 850 } else { 862 });
        }
        862 => {
            return Some(if ((l.v314 as i64) != 0_i64) { 863 } else { 865 });
        }
        863 => {
            return Some(852);
        }
        864 => {
            return Some(865);
        }
        865 => {
            l.v315 = (16_i64.wrapping_mul(l.v308));
            return Some(if ((((l.v495.wrapping_add(l.v315)) as u8) as i64) == 0_i64) { 866 } else { 869 });
        }
        866 => {
            return Some(867);
        }
        867 => {
            l.v569 = (-1_i64 as i32);
            return Some(883);
        }
        868 => {
            return Some(869);
        }
        869 => {
            let _ = sub_a06f70(&[l.v627, (l.v495.wrapping_add(l.v315))]);
            return Some(if (l.v629 != 0_i64) { 870 } else { 879 });
        }
        870 => {
            l.v316 = (l.ptr as i32);
            return Some(if (((l.v316 as i64) & 128_i64) != 0_i64) { 871 } else { 878 });
        }
        871 => {
            l.v317 = (((l.v316 as i64) & 31_i64) as i32);
            l.v318 = (((l.ptr.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v316 as i64) <= 223_i64) { 872 } else { 873 });
        }
        872 => {
            l.v316 = (((l.v318 as i64) | ((l.v317 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(877);
        }
        873 => {
            l.v319 = ((((l.v318 as i64).wrapping_shl((6_i64 as u32))) | ((l.ptr.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v316 as i64) < 240_i64) { 874 } else { 875 });
        }
        874 => {
            l.v316 = ((((l.v317 as i64).wrapping_shl((12_i64 as u32))) | (l.v319 as i64)) as i32);
            return Some(876);
        }
        875 => {
            l.v316 = (((((l.v316 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v319 as i64).wrapping_shl((6_i64 as u32))) | ((l.ptr.wrapping_add(3_i64)) & 63_i64))) as i32);
            return Some(876);
        }
        876 => {
            return Some(877);
        }
        877 => {
            return Some(878);
        }
        878 => {
            return Some(880);
        }
        879 => {
            l.v316 = (-1_i64 as i32);
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part22(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(if (l.v627 != 0_i64) { 881 } else { 882 });
        }
        881 => {
            let _ = free(&[l.ptr]);
            return Some(882);
        }
        882 => {
            l.v569 = ((l.v316 as i64) as i32);
            return Some(883);
        }
        883 => {
            l.v516 = l.v564;
            l.v320 = l.v501;
            return Some(884);
        }
        884 => {
            l.v321 = (l.v320.wrapping_add(180_i64));
            l.v496 = l.v320;
            l.v550 = (l.v320.wrapping_add(313_i64));
            l.v322 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v550))));
            l.v323 = -1_i64;
            return Some(885);
        }
        885 => {
            return Some(if (l.v322 == 0_i64) { 886 } else { 892 });
        }
        886 => {
            l.v323 = l.v550;
            return Some(887);
        }
        887 => {
            l.v330 = 0_i64;
            return Some(if (l.v516 == 0_i64) { 888 } else { 890 });
        }
        888 => {
            return Some(940);
        }
        889 => {
            return Some(890);
        }
        890 => {
            l.v516 = (l.v516 as i64).wrapping_sub(1_i64) as i64;
            l.v320 = (l.v496.wrapping_add(((4_i64.wrapping_mul(l.v323)).wrapping_add(316_i64))));
            return Some(884);
        }
        891 => {
            return Some(892);
        }
        892 => {
            l.v324 = (l.v321.wrapping_add(12_i64));
            l.v325 = ((l.v321.wrapping_add(2_i64)) as u64);
            l.v326 = (((l.v325 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v325 as i64) >= 9_i64) { 893 } else { 894 });
        }
        893 => {
            l.v325 = (9_i64 as u64);
            return Some(894);
        }
        894 => {
            l.v327 = ((l.v326 as i64).wrapping_neg());
            l.v328 = (memcmp(&[0_i64, (l.v321.wrapping_add(1_i64)), (l.v325 as i64)]) as i32);
            return Some(if ((l.v328 as i64) != 0_i64) { 895 } else { 896 });
        }
        895 => {
            l.v327 = (l.v328 as i64);
            return Some(896);
        }
        896 => {
            l.v329 = (((if (l.v327 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v327 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v323 = (l.v323 as i64).wrapping_add(1_i64) as i64;
            l.v322 = (l.v322 as i64).wrapping_sub(24_i64);
            l.v321 = l.v324;
            return Some(if ((l.v329 as i64) == 1_i64) { 885 } else { 897 });
        }
        897 => {
            return Some(if ((l.v329 as i64) != 0_i64) { 898 } else { 900 });
        }
        898 => {
            return Some(887);
        }
        899 => {
            return Some(900);
        }
        900 => {
            l.v331 = (16_i64.wrapping_mul(l.v323));
            l.v332 = ((l.v496.wrapping_add(l.v331)) as i8);
            return Some(if ((l.v332 as i64) != 0_i64) { 901 } else { 938 });
        }
        901 => {
            l.v333 = (l.v496.wrapping_add(l.v331));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v332 as i64) != 4_i64) { 902 } else { 924 });
        }
        902 => {
            return Some(903);
        }
        903 => {
            return Some(match (l.v332 as i64) {
                0_i64 => 905, /* unrecovered variant at 0x70c260 */
                1_i64 => 907, /* unrecovered variant at 0x70c260 */
                2_i64 => 909, /* unrecovered variant at 0x70c260 */
                3_i64 => 917, /* unrecovered variant at 0x70c260 */
                4_i64 => 919, /* unrecovered variant at 0x70c260 */
                5_i64 => 921, /* unrecovered variant at 0x70c260 */
                _ => 923, /* unrecovered default arm at 0x70c260 */
            });
        }
        904 => {
            return Some(905);
        }
        905 => {
            return Some(937);
        }
        906 => {
            return Some(907);
        }
        907 => {
            l.v144 = ((l.v333.wrapping_add(1_i64)) as f64);
            return Some(937);
        }
        908 => {
            return Some(909);
        }
        909 => {
            l.v335 = (l.v333.wrapping_add(1_i64));
            return Some(if (l.v335 != 0_i64) { 910 } else { 914 });
        }
        910 => {
            return Some(if (l.v335 == 1_i64) { 911 } else { 912 });
        }
        911 => {
            l.v144 = ((l.v333.wrapping_add(2_i64)) as f64);
            return Some(913);
        }
        912 => {
            l.v144 = ((l.v333.wrapping_add(2_i64)) as f64);
            return Some(913);
        }
        913 => {
            return Some(915);
        }
        914 => {
            l.v336 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v333.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v336 as i64), (l.v336 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v336 as i64).wrapping_add(0_i64)))) as f64);
            return Some(915);
        }
        915 => {
            return Some(937);
        }
        916 => {
            return Some(917);
        }
        917 => {
            l.v144 = (sub_a05bb0(&[(l.v333.wrapping_add(2_i64)), (l.v333.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(937);
        }
        918 => {
            return Some(919);
        }
        919 => {
            return Some(155);
        }
        _ => None,
    }
}

// split-helper 24/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part23(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            return Some(935);
        }
        922 => {
            return Some(923);
        }
        923 => {
            return Some(924);
        }
        924 => {
            return Some(925);
        }
        925 => {
            return Some(if true { 926 } else { 933 });
        }
        926 => {
            l.v334 = (l.v333.wrapping_add(3_i64));
            return Some(if (l.v334 != 1_i64) { 927 } else { 929 });
        }
        927 => {
            return Some(933);
        }
        928 => {
            return Some(929);
        }
        929 => {
            l.v333 = (l.v333.wrapping_add(2_i64));
            l.v332 = (l.v333 as i8);
            return Some(if (l.v333 != 4_i64) { 930 } else { 932 });
        }
        930 => {
            return Some(903);
        }
        931 => {
            return Some(932);
        }
        932 => {
            return Some(925);
        }
        933 => {
            return Some(if (l.v334 != 0_i64) { 934 } else { 936 });
        }
        934 => {
            return Some(935);
        }
        935 => {
            l.v144 = (0_i64 as f64);
            return Some(936);
        }
        936 => {
            return Some(937);
        }
        937 => {
            l.v330 = 1_i64;
            return Some(939);
        }
        938 => {
            l.v330 = 0_i64;
            return Some(939);
        }
        939 => {
            return Some(940);
        }
        940 => {
            l.v623 = l.v330;
            let _ = ((l.v144 as i64), (l.v144 as i64));
            l.v613 = ((((l.v144 as i64) as u32) as i64) as i32);
            l.v517 = l.v564;
            l.v337 = l.v501;
            return Some(941);
        }
        941 => {
            return Some(if (2_i64 != 0_i64) { 942 } else { 999 });
        }
        942 => {
            l.v338 = (l.v337.wrapping_add(180_i64));
            l.v497 = l.v337;
            l.v551 = (l.v337.wrapping_add(313_i64));
            l.v339 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v551))));
            l.v340 = -1_i64;
            return Some(943);
        }
        943 => {
            return Some(if (l.v339 == 0_i64) { 944 } else { 946 });
        }
        944 => {
            l.v340 = l.v551;
            return Some(994);
        }
        945 => {
            return Some(946);
        }
        946 => {
            l.v341 = (l.v338.wrapping_add(12_i64));
            l.v342 = ((l.v338.wrapping_add(2_i64)) as u64);
            l.v343 = (((l.v342 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v342 as i64) >= 3_i64) { 947 } else { 948 });
        }
        947 => {
            l.v342 = (3_i64 as u64);
            return Some(948);
        }
        948 => {
            l.v344 = ((l.v343 as i64).wrapping_neg());
            l.v345 = (memcmp(&[0_i64, (l.v338.wrapping_add(1_i64)), (l.v342 as i64)]) as i32);
            return Some(if ((l.v345 as i64) != 0_i64) { 949 } else { 950 });
        }
        949 => {
            l.v344 = (l.v345 as i64);
            return Some(950);
        }
        950 => {
            l.v346 = (((if (l.v344 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v344 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v340 = (l.v340 as i64).wrapping_add(1_i64) as i64;
            l.v339 = (l.v339 as i64).wrapping_sub(24_i64);
            l.v338 = l.v341;
            return Some(if ((l.v346 as i64) == 1_i64) { 943 } else { 951 });
        }
        951 => {
            return Some(if ((l.v346 as i64) == 0_i64) { 952 } else { 993 });
        }
        952 => {
            l.v347 = (16_i64.wrapping_mul(l.v340));
            l.v348 = ((l.v497.wrapping_add(l.v347)) as i8);
            return Some(if ((l.v348 as i64) != 0_i64) { 953 } else { 990 });
        }
        953 => {
            l.v349 = (l.v497.wrapping_add(l.v347));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v348 as i64) != 4_i64) { 954 } else { 976 });
        }
        954 => {
            return Some(955);
        }
        955 => {
            return Some(match (l.v348 as i64) {
                0_i64 => 957, /* unrecovered variant at 0x70c260 */
                1_i64 => 959, /* unrecovered variant at 0x70c260 */
                2_i64 => 961, /* unrecovered variant at 0x70c260 */
                3_i64 => 969, /* unrecovered variant at 0x70c260 */
                4_i64 => 971, /* unrecovered variant at 0x70c260 */
                5_i64 => 973, /* unrecovered variant at 0x70c260 */
                _ => 975, /* unrecovered default arm at 0x70c260 */
            });
        }
        956 => {
            return Some(957);
        }
        957 => {
            return Some(989);
        }
        958 => {
            return Some(959);
        }
        959 => {
            l.v144 = ((l.v349.wrapping_add(1_i64)) as f64);
            return Some(989);
        }
        _ => None,
    }
}

// split-helper 25/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part24(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            l.v352 = (l.v349.wrapping_add(1_i64));
            return Some(if (l.v352 != 0_i64) { 962 } else { 966 });
        }
        962 => {
            return Some(if (l.v352 == 1_i64) { 963 } else { 964 });
        }
        963 => {
            l.v144 = ((l.v349.wrapping_add(2_i64)) as f64);
            return Some(965);
        }
        964 => {
            l.v144 = ((l.v349.wrapping_add(2_i64)) as f64);
            return Some(965);
        }
        965 => {
            return Some(967);
        }
        966 => {
            l.v353 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v349.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v353 as i64), (l.v353 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v353 as i64).wrapping_add(0_i64)))) as f64);
            return Some(967);
        }
        967 => {
            return Some(989);
        }
        968 => {
            return Some(969);
        }
        969 => {
            l.v144 = (sub_a05bb0(&[(l.v349.wrapping_add(2_i64)), (l.v349.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(989);
        }
        970 => {
            return Some(971);
        }
        971 => {
            return Some(155);
        }
        972 => {
            return Some(973);
        }
        973 => {
            return Some(987);
        }
        974 => {
            return Some(975);
        }
        975 => {
            return Some(976);
        }
        976 => {
            return Some(977);
        }
        977 => {
            return Some(if true { 978 } else { 985 });
        }
        978 => {
            l.v350 = (l.v349.wrapping_add(3_i64));
            return Some(if (l.v350 != 1_i64) { 979 } else { 981 });
        }
        979 => {
            return Some(985);
        }
        980 => {
            return Some(981);
        }
        981 => {
            l.v349 = (l.v349.wrapping_add(2_i64));
            l.v348 = (l.v349 as i8);
            return Some(if (l.v349 != 4_i64) { 982 } else { 984 });
        }
        982 => {
            return Some(955);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(977);
        }
        985 => {
            return Some(if (l.v350 != 0_i64) { 986 } else { 988 });
        }
        986 => {
            return Some(987);
        }
        987 => {
            l.v144 = (0_i64 as f64);
            return Some(988);
        }
        988 => {
            return Some(989);
        }
        989 => {
            l.v351 = 1_i64;
            return Some(991);
        }
        990 => {
            l.v351 = 0_i64;
            return Some(991);
        }
        991 => {
            return Some(1000);
        }
        992 => {
            return Some(993);
        }
        993 => {
            return Some(994);
        }
        994 => {
            return Some(if (l.v517 != 0_i64) { 995 } else { 997 });
        }
        995 => {
            l.v517 = (l.v517 as i64).wrapping_sub(1_i64) as i64;
            l.v337 = (l.v497.wrapping_add(((4_i64.wrapping_mul(l.v340)).wrapping_add(316_i64))));
            return Some(941);
        }
        996 => {
            return Some(997);
        }
        997 => {
            return Some(999);
        }
        998 => {
            return Some(941);
        }
        999 => {
            l.v351 = 0_i64;
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part25(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            l.v622 = l.v351;
            let _ = ((l.v144 as i64), (l.v144 as i64));
            l.v612 = ((((l.v144 as i64) as u32) as i64) as i32);
            l.v518 = l.v564;
            l.v354 = l.v501;
            return Some(1001);
        }
        1001 => {
            return Some(if (2_i64 != 0_i64) { 1002 } else { 1025 });
        }
        1002 => {
            l.v355 = (l.v354.wrapping_add(180_i64));
            l.v498 = l.v354;
            l.v552 = (l.v354.wrapping_add(313_i64));
            l.v356 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v552))));
            l.v357 = -1_i64;
            return Some(1003);
        }
        1003 => {
            return Some(if (2_i64 != 0_i64) { 1004 } else { 1016 });
        }
        1004 => {
            return Some(if (l.v356 == 0_i64) { 1005 } else { 1007 });
        }
        1005 => {
            l.v357 = l.v552;
            return Some(1018);
        }
        1006 => {
            return Some(1007);
        }
        1007 => {
            l.v358 = (l.v355.wrapping_add(12_i64));
            l.v359 = ((l.v355.wrapping_add(2_i64)) as u64);
            l.v360 = (((l.v359 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v359 as i64) >= 3_i64) { 1008 } else { 1009 });
        }
        1008 => {
            l.v359 = (3_i64 as u64);
            return Some(1009);
        }
        1009 => {
            l.v361 = ((l.v360 as i64).wrapping_neg());
            l.v362 = (memcmp(&[0_i64, (l.v355.wrapping_add(1_i64)), (l.v359 as i64)]) as i32);
            return Some(if ((l.v362 as i64) != 0_i64) { 1010 } else { 1011 });
        }
        1010 => {
            l.v361 = (l.v362 as i64);
            return Some(1011);
        }
        1011 => {
            l.v363 = (((if (l.v361 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v361 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v357 = (l.v357 as i64).wrapping_add(1_i64) as i64;
            l.v356 = (l.v356 as i64).wrapping_sub(24_i64);
            l.v355 = l.v358;
            return Some(if ((l.v363 as i64) == 1_i64) { 1012 } else { 1014 });
        }
        1012 => {
            return Some(1003);
        }
        1013 => {
            return Some(1014);
        }
        1014 => {
            return Some(1016);
        }
        1015 => {
            return Some(1003);
        }
        1016 => {
            return Some(if ((l.v363 as i64) != 0_i64) { 1017 } else { 1023 });
        }
        1017 => {
            return Some(1018);
        }
        1018 => {
            return Some(if (l.v518 != 0_i64) { 1019 } else { 1021 });
        }
        1019 => {
            l.v518 = (l.v518 as i64).wrapping_sub(1_i64) as i64;
            l.v354 = (l.v498.wrapping_add(((4_i64.wrapping_mul(l.v357)).wrapping_add(316_i64))));
            return Some(1001);
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            return Some(1029);
        }
        1022 => {
            return Some(1023);
        }
        1023 => {
            return Some(1025);
        }
        1024 => {
            return Some(1001);
        }
        1025 => {
            l.v364 = (16_i64.wrapping_mul(l.v357));
            return Some(if ((((l.v498.wrapping_add(l.v364)) as u8) as i64) != 0_i64) { 1026 } else { 1028 });
        }
        1026 => {
            let _ = sub_a06f70(&[l.v602, (l.v498.wrapping_add(l.v364))]);
            l.v365 = (l.v602.wrapping_add(0_i64));
            return Some(1030);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            l.v365 = -1_i64;
            return Some(1030);
        }
        1030 => {
            l.v605 = l.v365;
            l.v519 = l.v564;
            l.v366 = l.v501;
            return Some(1031);
        }
        1031 => {
            return Some(if (2_i64 != 0_i64) { 1032 } else { 1089 });
        }
        1032 => {
            l.v367 = (l.v366.wrapping_add(180_i64));
            l.v499 = l.v366;
            l.v553 = (l.v366.wrapping_add(313_i64));
            l.v368 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v553))));
            l.v369 = -1_i64;
            return Some(1033);
        }
        1033 => {
            return Some(if (l.v368 == 0_i64) { 1034 } else { 1036 });
        }
        1034 => {
            l.v369 = l.v553;
            return Some(1084);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            l.v370 = (l.v367.wrapping_add(12_i64));
            l.v371 = ((l.v367.wrapping_add(2_i64)) as u64);
            l.v372 = (((l.v371 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v371 as i64) >= 5_i64) { 1037 } else { 1038 });
        }
        1037 => {
            l.v371 = (5_i64 as u64);
            return Some(1038);
        }
        1038 => {
            l.v373 = ((l.v372 as i64).wrapping_neg());
            l.v374 = (memcmp(&[0_i64, (l.v367.wrapping_add(1_i64)), (l.v371 as i64)]) as i32);
            return Some(if ((l.v374 as i64) != 0_i64) { 1039 } else { 1040 });
        }
        1039 => {
            l.v373 = (l.v374 as i64);
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part26(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            l.v375 = (((if (l.v373 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v373 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v369 = (l.v369 as i64).wrapping_add(1_i64) as i64;
            l.v368 = (l.v368 as i64).wrapping_sub(24_i64);
            l.v367 = l.v370;
            return Some(if ((l.v375 as i64) == 1_i64) { 1033 } else { 1041 });
        }
        1041 => {
            return Some(if ((l.v375 as i64) == 0_i64) { 1042 } else { 1083 });
        }
        1042 => {
            l.v376 = (16_i64.wrapping_mul(l.v369));
            l.v377 = ((l.v499.wrapping_add(l.v376)) as i8);
            return Some(if ((l.v377 as i64) != 0_i64) { 1043 } else { 1080 });
        }
        1043 => {
            l.v378 = (l.v499.wrapping_add(l.v376));
            l.v144 = (((0.0_f64).to_bits() as i64) as f64);
            l.v379 = l.v501;
            return Some(if ((l.v377 as i64) != 4_i64) { 1044 } else { 1066 });
        }
        1044 => {
            return Some(1045);
        }
        1045 => {
            return Some(match (l.v377 as i64) {
                0_i64 => 1047, /* unrecovered variant at 0x70c260 */
                1_i64 => 1049, /* unrecovered variant at 0x70c260 */
                2_i64 => 1051, /* unrecovered variant at 0x70c260 */
                3_i64 => 1059, /* unrecovered variant at 0x70c260 */
                4_i64 => 1061, /* unrecovered variant at 0x70c260 */
                5_i64 => 1063, /* unrecovered variant at 0x70c260 */
                _ => 1065, /* unrecovered default arm at 0x70c260 */
            });
        }
        1046 => {
            return Some(1047);
        }
        1047 => {
            return Some(1079);
        }
        1048 => {
            return Some(1049);
        }
        1049 => {
            l.v144 = ((l.v378.wrapping_add(1_i64)) as f64);
            return Some(1079);
        }
        1050 => {
            return Some(1051);
        }
        1051 => {
            l.v382 = (l.v378.wrapping_add(1_i64));
            return Some(if (l.v382 != 0_i64) { 1052 } else { 1056 });
        }
        1052 => {
            return Some(if (l.v382 == 1_i64) { 1053 } else { 1054 });
        }
        1053 => {
            l.v144 = ((l.v378.wrapping_add(2_i64)) as f64);
            return Some(1055);
        }
        1054 => {
            l.v144 = ((l.v378.wrapping_add(2_i64)) as f64);
            return Some(1055);
        }
        1055 => {
            return Some(1057);
        }
        1056 => {
            l.v383 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v378.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v383 as i64), (l.v383 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v383 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1057);
        }
        1057 => {
            return Some(1079);
        }
        1058 => {
            return Some(1059);
        }
        1059 => {
            l.v144 = (sub_a05bb0(&[(l.v378.wrapping_add(2_i64)), (l.v378.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(1079);
        }
        1060 => {
            return Some(1061);
        }
        1061 => {
            return Some(155);
        }
        1062 => {
            return Some(1063);
        }
        1063 => {
            return Some(1077);
        }
        1064 => {
            return Some(1065);
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            return Some(1067);
        }
        1067 => {
            return Some(if true { 1068 } else { 1075 });
        }
        1068 => {
            l.v380 = (l.v378.wrapping_add(3_i64));
            return Some(if (l.v380 != 1_i64) { 1069 } else { 1071 });
        }
        1069 => {
            return Some(1075);
        }
        1070 => {
            return Some(1071);
        }
        1071 => {
            l.v378 = (l.v378.wrapping_add(2_i64));
            l.v377 = (l.v378 as i8);
            return Some(if (l.v378 != 4_i64) { 1072 } else { 1074 });
        }
        1072 => {
            return Some(1045);
        }
        1073 => {
            return Some(1074);
        }
        1074 => {
            return Some(1067);
        }
        1075 => {
            return Some(if (l.v380 != 0_i64) { 1076 } else { 1078 });
        }
        1076 => {
            return Some(1077);
        }
        1077 => {
            l.v144 = (0_i64 as f64);
            return Some(1078);
        }
        1078 => {
            return Some(1079);
        }
        1079 => {
            l.v381 = (1_i64 as i32);
            return Some(1081);
        }
        _ => None,
    }
}

// split-helper 28/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part27(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            l.v381 = (0_i64 as i32);
            l.v379 = l.v501;
            return Some(1081);
        }
        1081 => {
            return Some(1090);
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            return Some(1084);
        }
        1084 => {
            return Some(if (l.v519 != 0_i64) { 1085 } else { 1087 });
        }
        1085 => {
            l.v519 = (l.v519 as i64).wrapping_sub(1_i64) as i64;
            l.v366 = (l.v499.wrapping_add(((4_i64.wrapping_mul(l.v369)).wrapping_add(316_i64))));
            return Some(1031);
        }
        1086 => {
            return Some(1087);
        }
        1087 => {
            return Some(1089);
        }
        1088 => {
            return Some(1031);
        }
        1089 => {
            l.v379 = l.v501;
            l.v381 = (0_i64 as i32);
            return Some(1090);
        }
        1090 => {
            l.v520 = ((l.v381 as i64) as i32);
            l.v477 = (fmin(&[fmax(&[(l.v144 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as u32);
            return Some(1091);
        }
        1091 => {
            return Some(if (2_i64 != 0_i64) { 1092 } else { 1129 });
        }
        1092 => {
            l.v384 = (l.v379.wrapping_add(180_i64));
            l.v503 = (l.v379.wrapping_add(313_i64));
            l.v385 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v503))));
            l.v386 = -1_i64;
            return Some(1093);
        }
        1093 => {
            return Some(if (l.v385 == 0_i64) { 1094 } else { 1096 });
        }
        1094 => {
            l.v386 = l.v503;
            return Some(1124);
        }
        1095 => {
            return Some(1096);
        }
        1096 => {
            l.v387 = (l.v384.wrapping_add(12_i64));
            l.v388 = ((l.v384.wrapping_add(2_i64)) as u64);
            l.v389 = (((l.v388 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v388 as i64) >= 10_i64) { 1097 } else { 1098 });
        }
        1097 => {
            l.v388 = (10_i64 as u64);
            return Some(1098);
        }
        1098 => {
            l.v390 = ((l.v389 as i64).wrapping_neg());
            l.v391 = (memcmp(&[0_i64, (l.v384.wrapping_add(1_i64)), (l.v388 as i64)]) as i32);
            return Some(if ((l.v391 as i64) != 0_i64) { 1099 } else { 1100 });
        }
        1099 => {
            l.v390 = (l.v391 as i64);
            return Some(1100);
        }
        1100 => {
            l.v392 = (((if (l.v390 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v390 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v386 = (l.v386 as i64).wrapping_add(1_i64) as i64;
            l.v385 = (l.v385 as i64).wrapping_sub(24_i64);
            l.v384 = l.v387;
            return Some(if ((l.v392 as i64) == 1_i64) { 1093 } else { 1101 });
        }
        1101 => {
            return Some(if ((l.v392 as i64) == 0_i64) { 1102 } else { 1123 });
        }
        1102 => {
            l.v393 = (16_i64.wrapping_mul(l.v386));
            l.v394 = (((l.v379.wrapping_add(l.v393)) as u8) as i64);
            l.v395 = ((l.v541 as i64) as i32);
            l.v396 = (l.v379.wrapping_add(l.v393));
            l.v7 = l.a1;
            return Some(match l.v394 {
                0_i64 => 1104, /* unrecovered variant at 0x70c260 */
                1_i64 => 1106, /* unrecovered variant at 0x70c260 */
                2_i64 => 1108, /* unrecovered variant at 0x70c260 */
                3_i64 => 1116, /* unrecovered variant at 0x70c260 */
                _ => 1119, /* unrecovered default arm at 0x70c260 */
            });
        }
        1103 => {
            return Some(1104);
        }
        1104 => {
            l.v53 = (0_i64 as i8);
            return Some(1130);
        }
        1105 => {
            return Some(1106);
        }
        1106 => {
            l.v49 = ((l.v541 as i64) as i32);
            l.v53 = ((l.v396.wrapping_add(1_i64)) as i8);
            return Some(1121);
        }
        1107 => {
            return Some(1108);
        }
        1108 => {
            l.v397 = (l.v396.wrapping_add(1_i64));
            l.v49 = ((l.v541 as i64) as i32);
            return Some(if (l.v397 != 0_i64) { 1109 } else { 1113 });
        }
        1109 => {
            return Some(if (l.v397 == 1_i64) { 1110 } else { 1111 });
        }
        1110 => {
            l.v398 = ((l.v396.wrapping_add(2_i64)) as f64);
            return Some(1112);
        }
        1111 => {
            l.v398 = ((l.v396.wrapping_add(2_i64)) as f64);
            return Some(1112);
        }
        1112 => {
            return Some(1114);
        }
        1113 => {
            l.v400 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v396.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v398 = (((_mm_unpackhi_pd(&[(l.v400 as i64), (l.v400 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v400 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1114);
        }
        1114 => {
            l.v399 = ((if ((l.v398 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1117);
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            l.v49 = ((l.v541 as i64) as i32);
            l.v399 = ((if ((l.v396.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1117);
        }
        1117 => {
            l.v53 = ((if (l.v399 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(1121);
        }
        1118 => {
            return Some(1119);
        }
        1119 => {
            l.v49 = ((l.v541 as i64) as i32);
            l.v53 = (1_i64 as i8);
            l.v7 = l.a1;
            return Some(1121);
        }
        _ => None,
    }
}

// split-helper 29/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part28(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1121);
        }
        1121 => {
            l.v29 = ((l.v572 as i64) as i32);
            l.v47 = ((l.v571 as i64) as i32);
            l.v48 = ((l.v570 as i64) as i32);
            l.v46 = ((l.s1b as i64) as i32);
            l.a3 = (l.v556 as i64);
            return Some(1131);
        }
        1122 => {
            return Some(1123);
        }
        1123 => {
            return Some(1124);
        }
        1124 => {
            l.v395 = ((l.v541 as i64) as i32);
            l.v138 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v138 as i64) != 0_i64)) { 1125 } else { 1127 });
        }
        1125 => {
            l.v379 = (l.v379.wrapping_add(((4_i64.wrapping_mul(l.v386)).wrapping_add(316_i64))));
            return Some(1091);
        }
        1126 => {
            return Some(1127);
        }
        1127 => {
            return Some(1129);
        }
        1128 => {
            return Some(1091);
        }
        1129 => {
            l.v53 = (0_i64 as i8);
            l.v7 = l.a1;
            return Some(1130);
        }
        1130 => {
            l.v46 = ((l.s1b as i64) as i32);
            l.a3 = (l.v556 as i64);
            l.v49 = ((l.v395 as i64) as i32);
            l.v29 = ((l.v572 as i64) as i32);
            l.v47 = ((l.v571 as i64) as i32);
            l.v48 = ((l.v570 as i64) as i32);
            return Some(1131);
        }
        1131 => {
            l.v50 = (l.v609 as u32);
            l.v51 = (l.v608 as i8);
            l.a5 = l.v607;
            l.a6 = l.v606;
            l.v45 = l.v605;
            l.v52 = ((l.v520 as i64) as i32);
            return Some(1132);
        }
        1132 => {
            let _ = (l.v598, l.v601);
            l.v555 = (l.a3 as i8);
            let _ = ((l.v598.wrapping_add(4_i64)), l.a3);
            l.s1 = (((((l.s1 as i64) >> 32) << 32) | (((l.v46 as i64) as u32) as i64)));
            let _ = ((l.v598.wrapping_add(5_i64)), (l.v46 as i64));
            l.v578 = ((l.v29 as i64) as i32);
            l.v579 = ((l.v621 as i64) as f32);
            let _ = ((l.v598.wrapping_add(6_i64)), l.v600);
            let _ = ((l.v598.wrapping_add(7_i64)), (l.v573 as i64));
            l.v580 = (((((l.v580 as i64) >> 32) << 32) | ((l.v626 as u32) as i64)));
            l.v580 = (((l.v580 as u32) as i64) | (l.v625.wrapping_shl(32)));
            l.v581 = ((l.v47 as i64) as i32);
            l.v582 = ((l.v620 as i64) as i32);
            l.v583 = ((l.v48 as i64) as i32);
            l.v584 = ((l.v619 as i64) as i32);
            l.v585 = (__PAIR64__(&[(l.v618 as i64), (l.v523 as i64)]) as u64);
            let _ = ((l.v598.wrapping_add(8_i64)), l.v604);
            l.v586 = ((l.v49 as i64) as i32);
            l.v587 = ((l.v617 as i64) as i32);
            l.v588 = (__PAIR64__(&[(l.v616 as i64), (l.v50 as i64)]) as u64);
            let _ = ((l.v598.wrapping_add(9_i64)), (l.v51 as i64));
            let _ = ((l.v598.wrapping_add(10_i64)), l.v624);
            l.v589 = (l.a5 as i32);
            l.v590 = ((l.v615 as i64) as i32);
            l.v591 = (l.a6 as i32);
            l.v592 = ((l.v614 as i64) as i32);
            l.v597 = ((l.v569 as i64) as i32);
            l.v593 = (l.v623 as i8);
            l.v594 = ((l.v613 as i64) as i32);
            l.a7 = ((l.v602.wrapping_add(1_i64)) as f64);
            l.v576 = l.v45;
            let _ = (l.s2, (l.v602.wrapping_add(1_i64)));
            l.v595 = ((l.v52 as i64) as i32);
            l.a4 = (l.v477 as i64);
            l.v596 = ((l.v477 as i64) as u32);
            l.a4 = (((((l.a4 as i64) >> 8) << 8) | (((if ((l.v45.wrapping_sub(1_i64)) < -2_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v478 = (l.a4 as i8);
            l.a2 = l.v566;
            l.v599 = ((l.v53 as i64) as i8);
            l.v13 = (l.v566.wrapping_add(2_i64));
            return Some(if (l.v13 == 0_i64) { 1133 } else { 1136 });
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            l.v505 = (2_i64 as i32);
            l.v533 = (2_i64 as i8);
            return Some(1238);
        }
        1135 => {
            return Some(1136);
        }
        1136 => {
            return Some(1137);
        }
        1137 => {
            l.a4 = (l.v13.wrapping_add(264_i64));
            return Some(if (l.a4 != 0_i64) { 1138 } else { 1236 });
        }
        1138 => {
            l.v567 = l.a2;
            l.v505 = (0_i64 as i32);
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v521 = (l.v13.wrapping_add(272_i64));
            l.v532 = l.v521;
            l.v500 = (l.v13.wrapping_add(264_i64));
            return Some(1139);
        }
        1139 => {
            l.v14 = (l.a4.wrapping_add(360_i64));
            l.v561 = l.a4;
            l.v542 = (l.a4.wrapping_add(626_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v542))));
            l.v16 = -1_i64;
            return Some(1140);
        }
        1140 => {
            return Some(if (l.v15 == 0_i64) { 1141 } else { 1147 });
        }
        1141 => {
            l.v16 = l.v542;
            return Some(1142);
        }
        1142 => {
            return Some(if (l.v532 == 0_i64) { 1143 } else { 1145 });
        }
        1143 => {
            return Some(1195);
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            l.v532 = (l.v532 as i64).wrapping_sub(1_i64) as i64;
            l.a4 = (l.v561.wrapping_add(((8_i64.wrapping_mul(l.v16)).wrapping_add(632_i64))));
            return Some(1139);
        }
        1146 => {
            return Some(1147);
        }
        1147 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v17 = (l.v14.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v18 = ((l.v14.wrapping_add(16_i64)) as u64);
            l.v19 = (((l.v18 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v18 as i64) >= 5_i64) { 1148 } else { 1149 });
        }
        1148 => {
            l.v18 = (5_i64 as u64);
            return Some(1149);
        }
        1149 => {
            l.v20 = ((l.v19 as i64).wrapping_neg());
            l.v21 = (memcmp(&[0_i64, (l.v14.wrapping_add(8_i64)), (l.v18 as i64)]) as i32);
            return Some(if ((l.v21 as i64) != 0_i64) { 1150 } else { 1151 });
        }
        1150 => {
            l.v20 = (l.v21 as i64);
            return Some(1151);
        }
        1151 => {
            l.v22 = (((if (l.v20 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v20 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v14 = l.v17;
            return Some(if ((l.v22 as i64) == 1_i64) { 1140 } else { 1152 });
        }
        1152 => {
            return Some(if ((l.v22 as i64) != 0_i64) { 1153 } else { 1155 });
        }
        1153 => {
            return Some(1142);
        }
        1154 => {
            return Some(1155);
        }
        1155 => {
            l.v23 = (32_i64.wrapping_mul(l.v16));
            l.a3 = l.v561;
            l.v24 = ((l.v561.wrapping_add(l.v23)) as i8);
            return Some(if ((l.v24 as i64) != 0_i64) { 1156 } else { 1193 });
        }
        1156 => {
            l.a3 = (l.v23.wrapping_add(l.v561));
            l.a7 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v24 as i64) != 4_i64) { 1157 } else { 1179 });
        }
        1157 => {
            return Some(1158);
        }
        1158 => {
            return Some(match (l.v24 as i64) {
                0_i64 => 1160, /* unrecovered variant at 0x70c260 */
                1_i64 => 1162, /* unrecovered variant at 0x70c260 */
                2_i64 => 1164, /* unrecovered variant at 0x70c260 */
                3_i64 => 1172, /* unrecovered variant at 0x70c260 */
                4_i64 => 1174, /* unrecovered variant at 0x70c260 */
                5_i64 => 1176, /* unrecovered variant at 0x70c260 */
                _ => 1178, /* unrecovered default arm at 0x70c260 */
            });
        }
        1159 => {
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part29(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1192);
        }
        1161 => {
            return Some(1162);
        }
        1162 => {
            l.a7 = ((l.a3.wrapping_add(1_i64)) as f64);
            return Some(1192);
        }
        1163 => {
            return Some(1164);
        }
        1164 => {
            l.v27 = (l.a3.wrapping_add(8_i64));
            return Some(if (l.v27 != 0_i64) { 1165 } else { 1169 });
        }
        1165 => {
            return Some(if (l.v27 == 1_i64) { 1166 } else { 1167 });
        }
        1166 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.a7 = ((l.a3.wrapping_add(16_i64)) as f64);
            return Some(1168);
        }
        1167 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.a7 = ((l.a3.wrapping_add(16_i64)) as f64);
            return Some(1168);
        }
        1168 => {
            return Some(1170);
        }
        1169 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v84 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.a3.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.a7 = (((_mm_unpackhi_pd(&[(l.v84 as i64), (l.v84 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v84 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1170);
        }
        1170 => {
            return Some(1192);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.a7 = (sub_a05bb0(&[(l.a3.wrapping_add(16_i64)), (l.a3.wrapping_add(24_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(1192);
        }
        1173 => {
            return Some(1174);
        }
        1174 => {
            return Some(155);
        }
        1175 => {
            return Some(1176);
        }
        1176 => {
            return Some(1190);
        }
        1177 => {
            return Some(1178);
        }
        1178 => {
            return Some(1179);
        }
        1179 => {
            return Some(1180);
        }
        1180 => {
            return Some(if true { 1181 } else { 1188 });
        }
        1181 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v25 = (l.a3.wrapping_add(24_i64));
            return Some(if (l.v25 != 1_i64) { 1182 } else { 1184 });
        }
        1182 => {
            return Some(1188);
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.a3 = (l.a3.wrapping_add(16_i64));
            l.v24 = (l.a3 as i8);
            return Some(if (l.a3 != 4_i64) { 1185 } else { 1187 });
        }
        1185 => {
            return Some(1158);
        }
        1186 => {
            return Some(1187);
        }
        1187 => {
            return Some(1180);
        }
        1188 => {
            return Some(if (l.v25 != 0_i64) { 1189 } else { 1191 });
        }
        1189 => {
            return Some(1190);
        }
        1190 => {
            l.a7 = (0_i64 as f64);
            return Some(1191);
        }
        1191 => {
            return Some(1192);
        }
        1192 => {
            l.v505 = (1_i64 as i32);
            return Some(1194);
        }
        1193 => {
            l.v505 = (0_i64 as i32);
            return Some(1194);
        }
        1194 => {
            return Some(1195);
        }
        1195 => {
            l.v600 = (((((l.v600 as i64) >> 32) << 32) | ((fmin(&[fmax(&[(l.a7 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as u32) as i64)));
            l.v85 = l.v500;
            return Some(1196);
        }
        1196 => {
            return Some(if (2_i64 != 0_i64) { 1197 } else { 1234 });
        }
        1197 => {
            l.v86 = (l.v85.wrapping_add(360_i64));
            l.v502 = l.v85;
            l.v563 = (l.v85.wrapping_add(626_i64));
            l.v87 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v563))));
            l.v88 = -1_i64;
            return Some(1198);
        }
        1198 => {
            return Some(if (l.v87 == 0_i64) { 1199 } else { 1201 });
        }
        1199 => {
            l.v88 = l.v563;
            return Some(1229);
        }
        _ => None,
    }
}

// split-helper 31/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part30(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            return Some(1201);
        }
        1201 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v89 = (l.v86.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v90 = ((l.v86.wrapping_add(16_i64)) as u64);
            l.v91 = (((l.v90 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v90 as i64) >= 10_i64) { 1202 } else { 1203 });
        }
        1202 => {
            l.v90 = (10_i64 as u64);
            return Some(1203);
        }
        1203 => {
            l.v92 = ((l.v91 as i64).wrapping_neg());
            l.v93 = (memcmp(&[0_i64, (l.v86.wrapping_add(8_i64)), (l.v90 as i64)]) as i32);
            return Some(if ((l.v93 as i64) != 0_i64) { 1204 } else { 1205 });
        }
        1204 => {
            l.v92 = (l.v93 as i64);
            return Some(1205);
        }
        1205 => {
            l.a4 = (((((l.a4 as i64) >> 8) << 8) | ((((if (l.v92 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v92 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.v88 = (l.v88 as i64).wrapping_add(1_i64) as i64;
            l.v87 = (l.v87 as i64).wrapping_sub(24_i64);
            l.v86 = l.v89;
            return Some(if (l.a4 == 1_i64) { 1198 } else { 1206 });
        }
        1206 => {
            return Some(if (l.a4 == 0_i64) { 1207 } else { 1228 });
        }
        1207 => {
            l.v94 = (32_i64.wrapping_mul(l.v88));
            l.a3 = (l.v94.wrapping_add(l.v502));
            l.v7 = l.a1;
            return Some(match (l.v502.wrapping_add(l.v94)) {
                0_i64 => 1209, /* unrecovered variant at 0x70c260 */
                1_i64 => 1211, /* unrecovered variant at 0x70c260 */
                2_i64 => 1213, /* unrecovered variant at 0x70c260 */
                3_i64 => 1221, /* unrecovered variant at 0x70c260 */
                _ => 1224, /* unrecovered default arm at 0x70c260 */
            });
        }
        1208 => {
            return Some(1209);
        }
        1209 => {
            l.v533 = (0_i64 as i8);
            l.a2 = l.v567;
            return Some(1238);
        }
        1210 => {
            return Some(1211);
        }
        1211 => {
            l.v97 = ((l.a3.wrapping_add(1_i64)) as i8);
            return Some(1222);
        }
        1212 => {
            return Some(1213);
        }
        1213 => {
            l.v95 = (l.a3.wrapping_add(8_i64));
            l.a2 = l.v567;
            return Some(if (l.v95 != 0_i64) { 1214 } else { 1218 });
        }
        1214 => {
            return Some(if (l.v95 == 1_i64) { 1215 } else { 1216 });
        }
        1215 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v96 = ((l.a3.wrapping_add(16_i64)) as f64);
            return Some(1217);
        }
        1216 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v96 = ((l.a3.wrapping_add(16_i64)) as f64);
            return Some(1217);
        }
        1217 => {
            return Some(1219);
        }
        1218 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v98 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.a3.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v96 = (((_mm_unpackhi_pd(&[(l.v98 as i64), (l.v98 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v98 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1219);
        }
        1219 => {
            l.v533 = ((if ((l.v96 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(1238);
        }
        1220 => {
            return Some(1221);
        }
        1221 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v97 = ((if ((l.a3.wrapping_add(24_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(1222);
        }
        1222 => {
            l.v533 = ((l.v97 as i64) as i8);
            l.a2 = l.v567;
            return Some(1226);
        }
        1223 => {
            return Some(1224);
        }
        1224 => {
            l.a3 = l.v502;
            l.v533 = (1_i64 as i8);
            return Some(1235);
        }
        1225 => {
            return Some(1226);
        }
        1226 => {
            return Some(1238);
        }
        1227 => {
            return Some(1228);
        }
        1228 => {
            return Some(1229);
        }
        1229 => {
            l.a4 = l.v502;
            return Some(if (l.v521 != 0_i64) { 1230 } else { 1232 });
        }
        1230 => {
            l.v521 = (l.v521 as i64).wrapping_sub(1_i64) as i64;
            l.v85 = (l.v502.wrapping_add(((8_i64.wrapping_mul(l.v88)).wrapping_add(632_i64))));
            return Some(1196);
        }
        1231 => {
            return Some(1232);
        }
        1232 => {
            return Some(1234);
        }
        1233 => {
            return Some(1196);
        }
        1234 => {
            l.v533 = (0_i64 as i8);
            return Some(1235);
        }
        1235 => {
            l.v7 = l.a1;
            l.a2 = l.v567;
            return Some(1237);
        }
        1236 => {
            l.v533 = (0_i64 as i8);
            l.v505 = (0_i64 as i32);
            return Some(1237);
        }
        1237 => {
            return Some(1238);
        }
        1238 => {
            l.v565 = ((l.a2.wrapping_add(3_i64)) as i128);
            l.v531 = ((l.a2.wrapping_add(8_i64)) as i32);
            l.v554 = ((l.a2.wrapping_add(9_i64)) as f32);
            let _ = ((l.v401 as i64), (l.a2.wrapping_add(10_i64)));
            l.v568 = ((l.a2.wrapping_add(10_i64)) as f32);
            l.v402 = l.a2;
            l.v403 = ((l.v7.wrapping_add(4536_i64)) as u64);
            return Some(if ((l.v403 as i64) == 0_i64) { 1239 } else { 1267 });
        }
        1239 => {
            return Some(1240);
        }
        _ => None,
    }
}

// split-helper 32/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part31(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1bb180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1f780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            return Some(if (l.s1 != 0_i64) { 1241 } else { 1248 });
        }
        1241 => {
            let _ = (l.v627, l.v598);
            l.ptr = 0_i64;
            let _ = sub_30d440(&[l.v602, 0_i64, l.v627]);
            return Some(if ((l.v593 as i64) != 0_i64) { 1242 } else { 1243 });
        }
        1242 => {
            l.v405 = ((l.v594 as i64) as i32);
            return Some(1244);
        }
        1243 => {
            l.v405 = (0_i64 as i32);
            return Some(1244);
        }
        1244 => {
            let _ = qmemcpy(&[l.v633, l.v602, 0_i64]);
            l.v634 = -1_i64;
            l.v645 = (0_i64 as i32);
            l.v732 = (0_i64 as i16);
            l.v733 = (0_i64 as i8);
            l.v635 = -1_i64;
            l.v734 = ((l.v555 as i64) as i8);
            l.v735 = (0_i64 as i16);
            l.v647 = (0_i64 as i32);
            l.v636 = -1_i64;
            l.v648 = ((l.v578 as i64) as i32);
            l.v649 = ((l.v579 as i64) as f32);
            l.v650 = (0_i64 as i32);
            l.v651 = (0_i64 as i32);
            l.v652 = (((l.v598.wrapping_add(9_i64)) | (l.v598.wrapping_add(10_i64))) as i32);
            l.v653 = 4575657222473777152_i64;
            l.v654 = 1065353216_i64;
            l.v736 = (((l.v598.wrapping_add(9_i64)) | (l.v598.wrapping_add(10_i64))) as i8);
            l.v637 = -1_i64;
            l.v656 = ((((((l.v656 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v657 = (0_i64 as i32);
            l.v727 = 0_i64;
            l.v638 = -1_i64;
            l.v658 = (0_i64 as i32);
            l.v659 = ((l.v589 as i64) as i32);
            l.v660 = ((l.v590 as i64) as i32);
            l.v661 = (0_i64 as i32);
            l.v737 = (0_i64 as i32);
            l.v722 = (-1_i64 as i8);
            l.v662 = l.v580;
            l.v663 = ((l.v581 as i64) as i32);
            l.v664 = ((l.v582 as i64) as i32);
            l.v738 = (0_i64 as i8);
            l.v665 = ((l.v591 as i64) as i32);
            l.v666 = ((l.v592 as i64) as i32);
            l.v729 = ((l.v597 as i64) as i32);
            l.v667 = (0_i64 as i32);
            l.v668 = (0_i64 as i32);
            l.v669 = (0_i64 as i32);
            l.v670 = (0_i64 as i32);
            let _ = (l.v746, (0_i64.wrapping_add(78_i64)));
            l.v671 = (0_i64 as i32);
            l.v639 = -1_i64;
            l.v640 = -1_i64;
            l.v739 = (0_i64 as i16);
            l.v641 = -1_i64;
            l.v672 = (0_i64 as i32);
            l.v740 = ((l.v598.wrapping_add(8_i64)) as i8);
            l.v673 = ((l.v586 as i64) as i32);
            l.v674 = ((l.v587 as i64) as i32);
            l.v675 = ((l.v588 as i64) as u64);
            l.v676 = (0_i64 as i32);
            l.v677 = (0_i64 as i32);
            l.v678 = (0_i64 as i32);
            l.v679 = (0_i64 as i32);
            l.v680 = (0_i64 as i32);
            l.v681 = (0_i64 as i32);
            l.v682 = (0_i64 as i32);
            l.v683 = (0_i64 as i32);
            let _ = ((l.v746.wrapping_add(9_i64)), (2_i64.wrapping_mul((l.v598.wrapping_add(6_i64)))));
            let _ = ((l.v746.wrapping_add(10_i64)), -1_i64);
            let _ = memset(&[l.v741, 0_i64, 0_i64]);
            let _ = (l.v627, 0_i64);
            l.v723 = (-1_i64 as i8);
            l.v629 = 0_i64;
            l.v724 = (-1_i64 as i8);
            l.v725 = (-1_i64 as i8);
            l.v726 = (-1_i64 as i8);
            let _ = ((l.v746.wrapping_add(4_i64)), 258_i64);
            l.v684 = (0_i64 as i32);
            let _ = ((l.v746.wrapping_add(6_i64)), ((if ((l.v579 as i64) != ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | ((l.v598.wrapping_add(7_i64)) | ((l.v578 as i64) ^ 1_i64))));
            l.v685 = (1_i64 as i32);
            l.v686 = ((l.v405 as i64) as i32);
            l.v742 = ((l.v598.wrapping_add(9_i64)) as i8);
            l.v687 = (0_i64 as i32);
            l.v688 = (0_i64 as i32);
            l.v689 = (0_i64 as i32);
            l.v690 = (0_i64 as i32);
            l.v691 = (0_i64 as i32);
            let _ = ((l.v746.wrapping_add(7_i64)), 514_i64);
            l.v692 = (0_i64 as i32);
            l.v693 = (0_i64 as i32);
            l.v694 = (0_i64 as i32);
            l.v695 = (0_i64 as i32);
            let _ = (l.v743, 1099511627776_i64);
            l.v696 = (0_i64 as i32);
            l.v642 = -1_i64;
            l.v697 = (0_i64 as i32);
            l.v632 = 0_i64;
            l.v698 = (0_i64 as i32);
            let _ = ((l.v743.wrapping_add(8_i64)), 0_i64);
            l.v699 = (0_i64 as i32);
            l.v643 = -1_i64;
            let _ = ((l.v743.wrapping_add(12_i64)), 0_i64);
            l.v644 = -1_i64;
            l.v700 = (0_i64 as i32);
            l.v701 = (0_i64 as i32);
            l.v744 = (0_i64 as i32);
            l.v747 = (-1_i64 as i8);
            l.v702 = (0_i64 as i32);
            l.v703 = (0_i64 as i32);
            l.v704 = (0_i64 as i32);
            l.v705 = (0_i64 as i32);
            l.v706 = (0_i64 as i32);
            l.v707 = (0_i64 as i32);
            l.v708 = (0_i64 as i32);
            l.v728 = 0_i64;
            l.v709 = (0_i64 as i32);
            l.v710 = (0_i64 as i32);
            l.v711 = (0_i64 as i32);
            l.v712 = (0_i64 as i32);
            l.v713 = (0_i64 as i32);
            l.v714 = (0_i64 as i32);
            l.v715 = (0_i64 as i32);
            l.v716 = (0_i64 as i32);
            l.v717 = (0_i64 as i32);
            l.v730 = 0_i64;
            l.v731 = (0_i64 as i32);
            l.v718 = (0_i64 as i32);
            l.v719 = (0_i64 as i32);
            l.v720 = (0_i64 as i32);
            l.v721 = (0_i64 as i32);
            let _ = memset(&[l.v745, 0_i64, 0_i64]);
            let _ = _mm_storel_ps(&[((l.v603 as i64).wrapping_add(4_i64)), 3266576384_i64]);
            l.v603 = ((((l.v603 as u32) as i64) | (0_i64.wrapping_shl(32))) as i128);
            l.v603 = ((((((l.v603 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as i128);
            let _ = ((((l.v602.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            let _ = sub_c1f780(&[l.v610, l.v7, l.v627, (l.v603 as i64), l.v602, 0_i64, 0_i64]);
            let _ = sub_bb8970(&[l.v627]);
            l.v404 = ((l.v7.wrapping_add(4536_i64)) as u64);
            return Some(if ((l.v404 as i64) != (l.v7.wrapping_add(4520_i64))) { 1245 } else { 1247 });
        }
        1245 => {
            return Some(1262);
        }
        1246 => {
            return Some(1247);
        }
        1247 => {
            return Some(1265);
        }
        1248 => {
            l.v406 = (sub_bb7110(&[l.v7, (l.v403 as i64), l.a3, l.a4, l.a5, (l.v401 as i64)]) as i32);
            l.v409 = (0_i64 as u64);
            return Some(if ((l.v7.wrapping_add(11376_i64)) != 0_i64) { 1249 } else { 1250 });
        }
        1249 => {
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v409 = ((l.v7.wrapping_add(11380_i64)) as u64);
            return Some(1250);
        }
        1250 => {
            l.v410 = ((l.v7.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v410 as i64) <= (l.v409 as i64)) { 1251 } else { 1253 });
        }
        1251 => {
            return Some(1384);
        }
        1252 => {
            return Some(1253);
        }
        1253 => {
            l.v411 = (l.v7.wrapping_add(11256_i64));
            l.v412 = (296_i64.wrapping_mul((l.v409 as i64)));
            return Some(if ((l.v411.wrapping_add((296_i64.wrapping_mul((l.v409 as i64))))) == -1_i64) { 1254 } else { 1256 });
        }
        1254 => {
            return Some(1387);
        }
        1255 => {
            return Some(1256);
        }
        1256 => {
            l.v413 = (l.v412.wrapping_add(l.v411));
            let _ = _mm_storel_ps(&[(l.v627.wrapping_add(1_i64)), (l.v7.wrapping_add(11448_i64))]);
            l.v629 = -1_i64;
            l.v630 = ((l.v406 as i64) as i32);
            l.v631 = ((l.v407 as i64) as i32);
            let _ = ((l.v627.wrapping_add(0_i64)), 1_i64);
            let _ = sub_bb7810(&[l.v610, l.v413, l.v627]);
            l.v416 = ((l.v610.wrapping_add(0_i64)) as u64);
            l.v417 = ((l.v413.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v417 as i64) <= (l.v610.wrapping_add(0_i64))) { 1257 } else { 1258 });
        }
        1257 => {
            let _ = sub_172658(&[(l.v610.wrapping_add(0_i64)), (l.v417 as i64), 0_i64]);
            return Some(1258);
        }
        1258 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v418 = (l.v413.wrapping_add(32_i64));
            l.v419 = (432_i64.wrapping_mul((l.v610.wrapping_add(0_i64))));
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = ((l.v418.wrapping_add((l.v419.wrapping_add(352_i64)))), 4715268810954768384_i64);
            let _ = ((l.v418.wrapping_add((l.v419.wrapping_add(360_i64)))), 1065353216_i64);
            let _ = ((l.v418.wrapping_add((l.v419.wrapping_add(412_i64)))), 1_i64);
            l.v420 = ((l.v413.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v420 as i64) <= (l.v416 as i64)) { 1259 } else { 1260 });
        }
        1259 => {
            let _ = sub_172658(&[(l.v416 as i64), (l.v420 as i64), 0_i64]);
            return Some(1260);
        }
        1260 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = (((l.v413.wrapping_add(32_i64)).wrapping_add((l.v419.wrapping_add(407_i64)))), 1_i64);
            let _ = ((l.v627.wrapping_add(0_i64)), 0_i64);
            let _ = sub_bb7bc0(&[l.v7, l.v627, l.v610, 0_i64, l.v414, l.v415]);
            l.v404 = ((l.v7.wrapping_add(4536_i64)) as u64);
            return Some(if ((l.v404 as i64) != (l.v7.wrapping_add(4520_i64))) { 1261 } else { 1264 });
        }
        1261 => {
            return Some(1262);
        }
        1262 => {
            l.v424 = (l.v7.wrapping_add(4528_i64));
            l.v425 = (48_i64.wrapping_mul((l.v404 as i64)));
            let _ = ((l.v424.wrapping_add(l.v425)), -1_i64);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = ((l.v424.wrapping_add((l.v425.wrapping_add(24_i64)))), l.v402);
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = ((l.v424.wrapping_add((l.v425.wrapping_add(32_i64)))), l.v610);
            let _ = ((l.v424.wrapping_add((l.v425.wrapping_add(40_i64)))), (l.v611 as i64));
            // field: CSurf::has_normal (bool @ +44)
            let _ = ((l.v424.wrapping_add((l.v425.wrapping_add(44_i64)))), l.s1);
            l.v403 = (((l.v404 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v7.wrapping_add(4536_i64)), ((l.v404 as i64).wrapping_add(1_i64)));
            return Some(1274);
        }
        1263 => {
            return Some(1264);
        }
        1264 => {
            return Some(1265);
        }
        1265 => {
            let _ = sub_1bb180(&[(l.v7.wrapping_add(4520_i64)), l.v423, l.v421, l.v422]);
            return Some(1262);
        }
        1266 => {
            return Some(1267);
        }
        1267 => {
            l.a4 = (48_i64.wrapping_mul((l.v403 as i64)));
            l.v404 = (0_i64 as u64);
            l.a3 = 0_i64;
            return Some(1268);
        }
        1268 => {
            return Some(if (((l.v7.wrapping_add(4528_i64)).wrapping_add((l.a3.wrapping_add(24_i64)))) != l.v402) { 1269 } else { 1273 });
        }
        1269 => {
            l.v404 = (l.v404 as i64).wrapping_add(1_i64) as u64;
            l.a3 = (l.a3 as i64).wrapping_add(48_i64);
            return Some(if (l.a4 == l.a3) { 1270 } else { 1272 });
        }
        1270 => {
            return Some(1240);
        }
        1271 => {
            return Some(1272);
        }
        1272 => {
            return Some(1268);
        }
        1273 => {
            return Some(1274);
        }
        1274 => {
            return Some(if ((l.v404 as i64) >= (l.v403 as i64)) { 1275 } else { 1276 });
        }
        1275 => {
            let _ = sub_172658(&[(l.v404 as i64), (l.v403 as i64), 0_i64]);
            return Some(1276);
        }
        1276 => {
            l.v504 = (48_i64.wrapping_mul((l.v404 as i64)));
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v426 = ((l.v7.wrapping_add(4528_i64)).wrapping_add((48_i64.wrapping_mul((l.v404 as i64)))));
            // field: CSurf::has_normal (bool @ +44)
            l.v427 = ((l.v426.wrapping_add(44_i64)) as i8);
            return Some(if (l.v426 == -1_i64) { 1277 } else { 1281 });
        }
        1277 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v431 = ((l.v426.wrapping_add(32_i64)) as i32);
            // field: MeshOut::flags (u32 @ +36)
            l.v432 = ((l.v426.wrapping_add(36_i64)) as i32);
            return Some(if ((l.v427 as i64) != 0_i64) { 1278 } else { 1280 });
        }
        1278 => {
            l.v433 = ((l.v426.wrapping_add(40_i64)) as i32);
            l.v434 = l.v576;
            return Some(1328);
        }
        1279 => {
            return Some(1280);
        }
        _ => None,
    }
}

// split-helper 33/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part32(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c17e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1f780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v557 = ((l.v426.wrapping_add(32_i64)) as u32);
            // field: MeshOut::flags (u32 @ +36)
            l.v574 = ((l.v426.wrapping_add(36_i64)) as i32);
            l.v601 = -1_i64;
            return Some(1342);
        }
        1281 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v428 = ((l.v426.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v428 as i64) != 0_i64) { 1282 } else { 1334 });
        }
        1282 => {
            l.v429 = (l.v426.wrapping_add(8_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v430 = malloc(&[(l.v426.wrapping_add(16_i64))]);
            return Some(if (l.v430 == 0_i64) { 1283 } else { 1285 });
        }
        1283 => {
            let _ = sub_16c973(&[1_i64, (l.v428 as i64)]);
            return Some(1317);
        }
        1284 => {
            return Some(1285);
        }
        1285 => {
            l.s1 = l.v430;
            let _ = memcpy(&[l.v430, l.v429, (l.v428 as i64)]);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v431 = ((l.v426.wrapping_add(32_i64)) as i32);
            // field: MeshOut::flags (u32 @ +36)
            l.v432 = ((l.v426.wrapping_add(36_i64)) as i32);
            return Some(if ((l.v427 as i64) != 0_i64) { 1286 } else { 1333 });
        }
        1286 => {
            l.v433 = ((l.v426.wrapping_add(40_i64)) as i32);
            l.v434 = l.v576;
            return Some(if ((l.v428 as i64) != -1_i64) { 1287 } else { 1327 });
        }
        1287 => {
            return Some(if (l.v576 == -1_i64) { 1288 } else { 1318 });
        }
        1288 => {
            return Some(1289);
        }
        1289 => {
            l.v438 = ((l.v428 as i64) as u64);
            let _ = ((l.v627.wrapping_add(0_i64)), (l.v431 as i64));
            let _ = ((l.v627.wrapping_add(1_i64)), (l.v432 as i64));
            l.ptr = (((((l.ptr as i64) >> 32) << 32) | (((l.v433 as i64) as u32) as i64)));
            let _ = sub_c17e20(&[l.v7, l.v627]);
            l.v439 = (l.v598.wrapping_add(4_i64));
            let _ = (l.v627, l.v598);
            l.ptr = 0_i64;
            let _ = sub_30d440(&[l.v602, 0_i64, l.v627]);
            return Some(if ((l.v593 as i64) != 0_i64) { 1290 } else { 1291 });
        }
        1290 => {
            l.v440 = ((l.v594 as i64) as i32);
            return Some(1292);
        }
        1291 => {
            l.v440 = (0_i64 as i32);
            return Some(1292);
        }
        1292 => {
            let _ = qmemcpy(&[l.v633, l.v602, 0_i64]);
            l.v634 = -1_i64;
            l.v645 = (0_i64 as i32);
            l.v732 = (0_i64 as i16);
            l.v733 = (0_i64 as i8);
            l.v635 = -1_i64;
            l.v734 = (l.v439 as i8);
            l.v735 = (0_i64 as i16);
            l.v647 = (0_i64 as i32);
            l.v636 = -1_i64;
            l.v648 = ((l.v578 as i64) as i32);
            l.v649 = ((l.v579 as i64) as f32);
            l.v650 = (0_i64 as i32);
            l.v651 = (0_i64 as i32);
            l.v652 = (((l.v598.wrapping_add(9_i64)) | (l.v598.wrapping_add(10_i64))) as i32);
            l.v653 = 4575657222473777152_i64;
            l.v654 = 1065353216_i64;
            l.v736 = (((l.v598.wrapping_add(9_i64)) | (l.v598.wrapping_add(10_i64))) as i8);
            l.v637 = -1_i64;
            l.v656 = ((((((l.v656 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v657 = (0_i64 as i32);
            l.v727 = 0_i64;
            l.v638 = -1_i64;
            l.v658 = (0_i64 as i32);
            l.v659 = ((l.v589 as i64) as i32);
            l.v660 = ((l.v590 as i64) as i32);
            l.v661 = (0_i64 as i32);
            l.v737 = (0_i64 as i32);
            l.v722 = (-1_i64 as i8);
            l.v662 = l.v580;
            l.v663 = ((l.v581 as i64) as i32);
            l.v664 = ((l.v582 as i64) as i32);
            l.v738 = (0_i64 as i8);
            l.v665 = ((l.v591 as i64) as i32);
            l.v666 = ((l.v592 as i64) as i32);
            l.v729 = ((l.v597 as i64) as i32);
            l.v667 = (0_i64 as i32);
            l.v668 = (0_i64 as i32);
            l.v669 = (0_i64 as i32);
            l.v670 = (0_i64 as i32);
            let _ = (l.v746, (0_i64.wrapping_add(78_i64)));
            l.v671 = (0_i64 as i32);
            l.v639 = -1_i64;
            l.v640 = -1_i64;
            l.v739 = (0_i64 as i16);
            l.v641 = -1_i64;
            l.v672 = (0_i64 as i32);
            l.v740 = ((l.v598.wrapping_add(8_i64)) as i8);
            l.v673 = ((l.v586 as i64) as i32);
            l.v674 = ((l.v587 as i64) as i32);
            l.v675 = ((l.v588 as i64) as u64);
            l.v676 = (0_i64 as i32);
            l.v677 = (0_i64 as i32);
            l.v678 = (0_i64 as i32);
            l.v679 = (0_i64 as i32);
            l.v680 = (0_i64 as i32);
            l.v681 = (0_i64 as i32);
            l.v682 = (0_i64 as i32);
            l.v683 = (0_i64 as i32);
            let _ = ((l.v746.wrapping_add(9_i64)), (2_i64.wrapping_mul((l.v598.wrapping_add(6_i64)))));
            let _ = ((l.v746.wrapping_add(10_i64)), -1_i64);
            let _ = memset(&[l.v741, 0_i64, 0_i64]);
            let _ = (l.v627, 0_i64);
            l.v723 = (-1_i64 as i8);
            l.v629 = 0_i64;
            l.v724 = (-1_i64 as i8);
            l.v725 = (-1_i64 as i8);
            l.v726 = (-1_i64 as i8);
            let _ = ((l.v746.wrapping_add(4_i64)), 258_i64);
            l.v684 = (0_i64 as i32);
            let _ = ((l.v746.wrapping_add(6_i64)), ((if ((l.v579 as i64) != ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | ((l.v598.wrapping_add(7_i64)) | ((l.v578 as i64) ^ 1_i64))));
            l.v685 = (1_i64 as i32);
            l.v686 = ((l.v440 as i64) as i32);
            l.v742 = ((l.v598.wrapping_add(9_i64)) as i8);
            l.v687 = (0_i64 as i32);
            l.v688 = (0_i64 as i32);
            l.v689 = (0_i64 as i32);
            l.v690 = (0_i64 as i32);
            l.v691 = (0_i64 as i32);
            let _ = ((l.v746.wrapping_add(7_i64)), 514_i64);
            l.v692 = (0_i64 as i32);
            l.v693 = (0_i64 as i32);
            l.v694 = (0_i64 as i32);
            l.v695 = (0_i64 as i32);
            let _ = (l.v743, 1099511627776_i64);
            l.v696 = (0_i64 as i32);
            l.v642 = -1_i64;
            l.v697 = (0_i64 as i32);
            l.v632 = 0_i64;
            l.v698 = (0_i64 as i32);
            let _ = ((l.v743.wrapping_add(8_i64)), 0_i64);
            l.v699 = (0_i64 as i32);
            l.v643 = -1_i64;
            let _ = ((l.v743.wrapping_add(12_i64)), 0_i64);
            l.v644 = -1_i64;
            l.v700 = (0_i64 as i32);
            l.v701 = (0_i64 as i32);
            l.v744 = (0_i64 as i32);
            l.v747 = (-1_i64 as i8);
            l.v702 = (0_i64 as i32);
            l.v703 = (0_i64 as i32);
            l.v704 = (0_i64 as i32);
            l.v705 = (0_i64 as i32);
            l.v706 = (0_i64 as i32);
            l.v707 = (0_i64 as i32);
            l.v708 = (0_i64 as i32);
            l.v728 = 0_i64;
            l.v709 = (0_i64 as i32);
            l.v710 = (0_i64 as i32);
            l.v711 = (0_i64 as i32);
            l.v712 = (0_i64 as i32);
            l.v713 = (0_i64 as i32);
            l.v714 = (0_i64 as i32);
            l.v715 = (0_i64 as i32);
            l.v716 = (0_i64 as i32);
            l.v717 = (0_i64 as i32);
            l.v730 = 0_i64;
            l.v731 = (0_i64 as i32);
            l.v718 = (0_i64 as i32);
            l.v719 = (0_i64 as i32);
            l.v720 = (0_i64 as i32);
            l.v721 = (0_i64 as i32);
            let _ = memset(&[l.v745, 0_i64, 0_i64]);
            l.v603 = (1_i64 as i128);
            l.v7 = l.a1;
            let _ = ((((l.v602.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            let _ = sub_c1f780(&[l.v748, l.a1, l.v627, (l.v603 as i64), l.v602, 0_i64, 0_i64]);
            l.v441 = ((l.a1.wrapping_add(4536_i64)) as u64);
            return Some(if ((l.v404 as i64) < (l.v441 as i64)) { 1293 } else { 1316 });
        }
        1293 => {
            l.v442 = (l.a1.wrapping_add(4528_i64));
            l.v443 = (48_i64.wrapping_mul((l.v404 as i64)));
            let _ = ((l.v442.wrapping_add((l.v504.wrapping_add(40_i64)))), (l.v749 as i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = ((l.v442.wrapping_add((l.v504.wrapping_add(32_i64)))), l.v748);
            return Some(if (l.v576 == -1_i64) { 1294 } else { 1298 });
        }
        1294 => {
            l.v444 = -1_i64;
            l.v446 = ((l.a1.wrapping_add(4536_i64)) as u64);
            return Some(if ((l.v404 as i64) >= (l.v446 as i64)) { 1295 } else { 1297 });
        }
        1295 => {
            return Some(1304);
        }
        1296 => {
            return Some(1297);
        }
        1297 => {
            return Some(1311);
        }
        1298 => {
            l.v444 = (l.s2.wrapping_add(1_i64));
            return Some(if ((l.s2.wrapping_add(1_i64)) != 0_i64) { 1299 } else { 1307 });
        }
        1299 => {
            l.v445 = malloc(&[(l.s2.wrapping_add(1_i64))]);
            return Some(if (l.v445 != 0_i64) { 1300 } else { 1305 });
        }
        1300 => {
            l.v439 = l.v445;
            let _ = memcpy(&[l.v445, (l.s2.wrapping_add(0_i64)), (l.s2.wrapping_add(1_i64))]);
            l.v443 = (48_i64.wrapping_mul((l.v404 as i64)));
            l.v446 = ((l.a1.wrapping_add(4536_i64)) as u64);
            return Some(if ((l.v404 as i64) < (l.v446 as i64)) { 1301 } else { 1303 });
        }
        1301 => {
            return Some(1312);
        }
        1302 => {
            return Some(1303);
        }
        1303 => {
            return Some(1304);
        }
        1304 => {
            let _ = sub_172658(&[(l.v404 as i64), (l.v446 as i64), 0_i64]);
            return Some(1305);
        }
        1305 => {
            let _ = sub_16c973(&[1_i64, (l.s2.wrapping_add(1_i64))]);
            return Some(1306);
        }
        1306 => {
            let _ = sub_172658(&[l.v459, (l.v460 as i64), 0_i64]);
            return Some(1307);
        }
        1307 => {
            l.v439 = 1_i64;
            l.v444 = 0_i64;
            l.v446 = ((l.a1.wrapping_add(4536_i64)) as u64);
            return Some(if ((l.v404 as i64) >= (l.v446 as i64)) { 1308 } else { 1310 });
        }
        1308 => {
            return Some(1304);
        }
        1309 => {
            return Some(1310);
        }
        1310 => {
            return Some(1311);
        }
        1311 => {
            return Some(1312);
        }
        1312 => {
            l.v447 = ((l.a1.wrapping_add(4528_i64)).wrapping_add(l.v443));
            return Some(if (l.v447 > 0_i64) { 1313 } else { 1314 });
        }
        1313 => {
            let _ = free(&[(l.v447.wrapping_add(8_i64))]);
            return Some(1314);
        }
        1314 => {
            let _ = (l.v447, l.v444);
            let _ = ((l.v447.wrapping_add(8_i64)), l.v439);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v447.wrapping_add(16_i64)), l.v444);
            let _ = sub_bb8970(&[l.v627]);
            l.v428 = ((l.v438 as i64) as u64);
            return Some(1378);
        }
        1315 => {
            return Some(1316);
        }
        1316 => {
            return Some(1317);
        }
        1317 => {
            let _ = sub_172658(&[(l.v404 as i64), (l.v441 as i64), 0_i64]);
            return Some(1318);
        }
        1318 => {
            return Some(1319);
        }
        1319 => {
            return Some(if ((l.v428 as i64) != (l.s2.wrapping_add(1_i64))) { 1320 } else { 1322 });
        }
        _ => None,
    }
}

// split-helper 34/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part33(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bbbfa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            return Some(1289);
        }
        1321 => {
            return Some(1322);
        }
        1322 => {
            l.v435 = ((l.v432 as i64) as i32);
            l.v436 = ((l.v431 as i64) as i32);
            l.v437 = (bcmp(&[l.s1, (l.s2.wrapping_add(0_i64)), (l.v428 as i64)]) as i32);
            l.v431 = ((l.v436 as i64) as i32);
            l.v432 = ((l.v435 as i64) as i32);
            return Some(if ((l.v437 as i64) != 0_i64) { 1323 } else { 1325 });
        }
        1323 => {
            return Some(1289);
        }
        1324 => {
            return Some(1325);
        }
        1325 => {
            return Some(1378);
        }
        1326 => {
            return Some(1327);
        }
        1327 => {
            return Some(1328);
        }
        1328 => {
            l.v428 = (-1_i64 as u64);
            return Some(if (l.v434 != -1_i64) { 1329 } else { 1331 });
        }
        1329 => {
            return Some(1289);
        }
        1330 => {
            return Some(1331);
        }
        1331 => {
            return Some(1378);
        }
        1332 => {
            return Some(1333);
        }
        1333 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v557 = ((l.v426.wrapping_add(32_i64)) as u32);
            // field: MeshOut::flags (u32 @ +36)
            l.v574 = ((l.v426.wrapping_add(36_i64)) as i32);
            return Some(1341);
        }
        1334 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v431 = ((l.v426.wrapping_add(32_i64)) as i32);
            // field: MeshOut::flags (u32 @ +36)
            l.v432 = ((l.v426.wrapping_add(36_i64)) as i32);
            return Some(if ((l.v427 as i64) != 0_i64) { 1335 } else { 1340 });
        }
        1335 => {
            l.v433 = ((l.v426.wrapping_add(40_i64)) as i32);
            l.s1 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v576 == -1_i64) { 1336 } else { 1338 });
        }
        1336 => {
            return Some(1289);
        }
        1337 => {
            return Some(1338);
        }
        1338 => {
            return Some(1319);
        }
        1339 => {
            return Some(1340);
        }
        1340 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v557 = ((l.v426.wrapping_add(32_i64)) as u32);
            // field: MeshOut::flags (u32 @ +36)
            l.v574 = ((l.v426.wrapping_add(36_i64)) as i32);
            l.s1 = (0_i64.wrapping_add(1_i64));
            return Some(1341);
        }
        1341 => {
            l.v601 = (l.v428 as i64);
            return Some(1342);
        }
        1342 => {
            l.v448 = ((l.v505 as i64) as i32);
            return Some(if ((l.v505 as i64) == 2_i64) { 1343 } else { 1344 });
        }
        1343 => {
            l.v448 = ((l.v595 as i64) as i32);
            return Some(1344);
        }
        1344 => {
            l.v449 = ((l.v599 as i64) as i8);
            return Some(if ((l.v505 as i64) != 2_i64) { 1345 } else { 1346 });
        }
        1345 => {
            l.v449 = ((l.v533 as i64) as i8);
            return Some(1346);
        }
        1346 => {
            l.v450 = (l.v600 as u32);
            return Some(if ((l.v505 as i64) == 2_i64) { 1347 } else { 1348 });
        }
        1347 => {
            l.v450 = ((l.v596 as i64) as u32);
            return Some(1348);
        }
        1348 => {
            let _ = ((l.v633.wrapping_add(0_i64)), -1_i64);
            l.v634 = -1_i64;
            let _ = ((l.v746.wrapping_add(12_i64)), -1_i64);
            l.v645 = ((l.v448 as i64) as i32);
            l.v646 = ((l.v450 as i64) as u32);
            l.v732 = (0_i64 as i16);
            l.v733 = (0_i64 as i8);
            l.v635 = -1_i64;
            l.v734 = ((l.v598.wrapping_add(4_i64)) as i8);
            l.v735 = (0_i64 as i16);
            l.v647 = (0_i64 as i32);
            l.v636 = -1_i64;
            l.v648 = ((l.v578 as i64) as i32);
            l.v649 = ((l.v579 as i64) as f32);
            l.v650 = (0_i64 as i32);
            l.v651 = (0_i64 as i32);
            l.v652 = (((l.v598.wrapping_add(9_i64)) | (l.v598.wrapping_add(10_i64))) as i32);
            l.v653 = 4575657222473777152_i64;
            l.v654 = (((((l.v654 as i64) >> 32) << 32) | ((1065353216_i64 as u32) as i64)));
            l.v736 = (((l.v598.wrapping_add(9_i64)) | (l.v598.wrapping_add(10_i64))) as i8);
            l.v637 = -1_i64;
            l.v654 = (((l.v654 as u32) as i64) | ((l.v583 as i64).wrapping_shl(32)));
            l.v655 = ((l.v584 as i64) as i32);
            l.v656 = ((l.v585 as i64) as u64);
            l.v657 = (0_i64 as i32);
            l.v727 = 0_i64;
            l.v638 = -1_i64;
            l.v658 = (0_i64 as i32);
            l.v659 = ((l.v589 as i64) as i32);
            l.v660 = ((l.v590 as i64) as i32);
            l.v661 = (0_i64 as i32);
            l.v737 = (0_i64 as i32);
            l.v722 = (-1_i64 as i8);
            l.v662 = l.v580;
            l.v663 = ((l.v581 as i64) as i32);
            l.v664 = ((l.v582 as i64) as i32);
            l.v738 = (0_i64 as i8);
            l.v665 = ((l.v591 as i64) as i32);
            l.v666 = ((l.v592 as i64) as i32);
            l.v729 = ((l.v597 as i64) as i32);
            l.v667 = (0_i64 as i32);
            l.v668 = (0_i64 as i32);
            l.v669 = (0_i64 as i32);
            l.v670 = (0_i64 as i32);
            l.v671 = (0_i64 as i32);
            l.v639 = -1_i64;
            l.v640 = -1_i64;
            l.v739 = (0_i64 as i16);
            l.v641 = -1_i64;
            l.v672 = (0_i64 as i32);
            l.v740 = ((l.v598.wrapping_add(8_i64)) as i8);
            l.v673 = ((l.v586 as i64) as i32);
            l.v674 = ((l.v587 as i64) as i32);
            l.v675 = ((l.v588 as i64) as u64);
            l.v676 = (0_i64 as i32);
            l.v677 = (0_i64 as i32);
            l.v678 = (0_i64 as i32);
            let _ = ((l.v741.wrapping_add(0_i64)), 0_i64);
            l.v679 = (0_i64 as i32);
            l.v680 = (0_i64 as i32);
            l.v681 = (0_i64 as i32);
            l.v682 = (0_i64 as i32);
            l.v683 = (0_i64 as i32);
            let _ = ((l.v741.wrapping_add(1_i64)), (l.v449 as i64));
            let _ = (l.v627, 0_i64);
            l.v723 = (-1_i64 as i8);
            l.v629 = 0_i64;
            l.v724 = (-1_i64 as i8);
            l.v725 = (-1_i64 as i8);
            l.v726 = (-1_i64 as i8);
            l.v684 = (0_i64 as i32);
            let _ = ((l.v741.wrapping_add(2_i64)), 0_i64);
            l.v685 = (0_i64 as i32);
            l.v742 = ((l.v598.wrapping_add(9_i64)) as i8);
            let _ = (l.v743, 0_i64);
            l.v687 = (0_i64 as i32);
            l.v688 = (0_i64 as i32);
            l.v689 = (0_i64 as i32);
            l.v690 = (0_i64 as i32);
            l.v691 = (0_i64 as i32);
            let _ = (l.v746, 144398870699311618_i64);
            l.v692 = (0_i64 as i32);
            l.v693 = (0_i64 as i32);
            l.v694 = (0_i64 as i32);
            l.v695 = (0_i64 as i32);
            let _ = ((l.v746.wrapping_add(8_i64)), -254_i64);
            l.v696 = (0_i64 as i32);
            let _ = ((l.v743.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v743.wrapping_add(5_i64)), 0_i64);
            l.v642 = -1_i64;
            l.v697 = (0_i64 as i32);
            l.v632 = 0_i64;
            l.v698 = (0_i64 as i32);
            l.v699 = (0_i64 as i32);
            l.v643 = -1_i64;
            l.v644 = -1_i64;
            l.v700 = (0_i64 as i32);
            l.v701 = (0_i64 as i32);
            l.v744 = (0_i64 as i32);
            l.v747 = (-1_i64 as i8);
            l.v702 = (0_i64 as i32);
            l.v703 = (0_i64 as i32);
            l.v704 = (0_i64 as i32);
            l.v705 = (0_i64 as i32);
            l.v706 = (0_i64 as i32);
            l.v707 = (0_i64 as i32);
            l.v708 = (0_i64 as i32);
            l.v728 = 0_i64;
            l.v709 = (0_i64 as i32);
            l.v710 = (0_i64 as i32);
            l.v711 = (0_i64 as i32);
            l.v712 = (0_i64 as i32);
            l.v713 = (0_i64 as i32);
            l.v714 = (0_i64 as i32);
            l.v715 = (0_i64 as i32);
            l.v716 = (0_i64 as i32);
            l.v717 = (0_i64 as i32);
            l.v730 = 0_i64;
            l.v731 = (0_i64 as i32);
            l.v718 = (0_i64 as i32);
            l.v719 = (0_i64 as i32);
            l.v720 = (0_i64 as i32);
            l.v721 = (0_i64 as i32);
            let _ = memset(&[l.v745, 0_i64, 0_i64]);
            let _ = ((l.v603 as i64), l.v598);
            let _ = (((l.v603 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v602, 0_i64, (l.v603 as i64)]);
            l.v451 = (l.v602.wrapping_add(1_i64));
            l.v452 = (l.v602.wrapping_add(0_i64));
            let _ = sub_bbbfa0(&[l.v7, (l.v602.wrapping_add(1_i64)), (l.v602.wrapping_add(2_i64)), l.v627]);
            l.v454 = ((l.v453 as i64) as i32);
            l.v456 = ((l.v455 as i64) as i32);
            return Some(if (l.v452 != 0_i64) { 1349 } else { 1350 });
        }
        1349 => {
            let _ = free(&[l.v451]);
            return Some(1350);
        }
        1350 => {
            l.v409 = (0_i64 as u64);
            return Some(if ((l.v7.wrapping_add(11376_i64)) != 0_i64) { 1351 } else { 1352 });
        }
        1351 => {
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v409 = ((l.v7.wrapping_add(11380_i64)) as u64);
            return Some(1352);
        }
        1352 => {
            l.v410 = ((l.v7.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v410 as i64) <= (l.v409 as i64)) { 1353 } else { 1355 });
        }
        1353 => {
            return Some(1384);
        }
        1354 => {
            return Some(1355);
        }
        1355 => {
            l.v457 = (l.v7.wrapping_add(11256_i64));
            l.v412 = (296_i64.wrapping_mul((l.v409 as i64)));
            return Some(if ((l.v457.wrapping_add((296_i64.wrapping_mul((l.v409 as i64))))) == -1_i64) { 1356 } else { 1358 });
        }
        1356 => {
            return Some(1387);
        }
        1357 => {
            return Some(1358);
        }
        1358 => {
            l.v458 = (l.v412.wrapping_add(l.v457));
            l.v459 = (l.v557 as i64);
            return Some(if (((l.v458.wrapping_add(8_i64)) > (l.v557 as i64)) && (((l.v458.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v557 as i64))))) == (l.v574 as i64))) { 1359 } else { 1377 });
        }
        1359 => {
            l.v460 = ((l.v458.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v460 as i64) <= (l.v557 as i64)) { 1360 } else { 1362 });
        }
        _ => None,
    }
}

// split-helper 35/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part34(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            return Some(1306);
        }
        1361 => {
            return Some(1362);
        }
        1362 => {
            l.v461 = (l.v458.wrapping_add(4_i64));
            return Some(if ((l.v461.wrapping_add(((432_i64.wrapping_mul((l.v557 as i64))).wrapping_add(416_i64)))) != 0_i64) { 1363 } else { 1376 });
        }
        1363 => {
            l.v462 = ((432_i64.wrapping_mul((l.v557 as i64))).wrapping_add(l.v461));
            // field: CFrag::base ([f32; 3] @ +208)
            l.v463 = ((l.v462.wrapping_add(208_i64)) as i32);
            return Some(match (l.v463 as i64) {
                3_i64 => 1365, /* unrecovered variant at 0x70c260 */
                2_i64 => 1367, /* unrecovered variant at 0x70c260 */
                1_i64 => 1369, /* unrecovered variant at 0x70c260 */
                _ => 1373, /* unrecovered default arm at 0x70c260 */
            });
        }
        1364 => {
            return Some(1365);
        }
        1365 => {
            l.v464 = (l.v462.wrapping_add(216_i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = ((l.v464.wrapping_add(32_i64)), (l.v454 as i64));
            // field: MeshOut::flags (u32 @ +36)
            let _ = ((l.v464.wrapping_add(36_i64)), (l.v456 as i64));
            return Some(1375);
        }
        1366 => {
            return Some(1367);
        }
        1367 => {
            let _ = ((l.v462.wrapping_add(212_i64)), (l.v454 as i64));
            let _ = ((l.v462.wrapping_add(216_i64)), (l.v456 as i64));
            return Some(1375);
        }
        1368 => {
            return Some(1369);
        }
        1369 => {
            return Some(if ((l.v462.wrapping_add(224_i64)) > 0_i64) { 1370 } else { 1371 });
        }
        1370 => {
            let _ = free(&[(l.v462.wrapping_add(232_i64))]);
            return Some(1371);
        }
        1371 => {
            // field: CFrag::vcolor ([f32; 4] @ +224)
            let _ = ((l.v462.wrapping_add(224_i64)), -1_i64);
            let _ = ((l.v462.wrapping_add(232_i64)), (l.v454 as i64));
            let _ = ((l.v462.wrapping_add(236_i64)), (l.v456 as i64));
            return Some(1375);
        }
        1372 => {
            return Some(1373);
        }
        1373 => {
            return Some(1375);
        }
        1374 => {
            return Some(1375);
        }
        1375 => {
            return Some(1376);
        }
        1376 => {
            return Some(1377);
        }
        1377 => {
            let _ = sub_bb8970(&[l.v627]);
            l.v428 = (l.v601 as u64);
            return Some(1378);
        }
        1378 => {
            l.v465 = ((l.v7.wrapping_add(4536_i64)) as u64);
            return Some(if ((l.v404 as i64) >= (l.v465 as i64)) { 1379 } else { 1380 });
        }
        1379 => {
            let _ = sub_172658(&[(l.v404 as i64), (l.v465 as i64), 0_i64]);
            return Some(1380);
        }
        1380 => {
            l.v409 = (0_i64 as u64);
            return Some(if ((l.v7.wrapping_add(11376_i64)) != 0_i64) { 1381 } else { 1382 });
        }
        1381 => {
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v409 = ((l.v7.wrapping_add(11380_i64)) as u64);
            return Some(1382);
        }
        1382 => {
            l.v410 = ((l.v7.wrapping_add(11264_i64)) as u64);
            l.v408 = (48_i64.wrapping_mul((l.v404 as i64)));
            return Some(if ((l.v410 as i64) <= (l.v409 as i64)) { 1383 } else { 1385 });
        }
        1383 => {
            return Some(1384);
        }
        1384 => {
            let _ = sub_172658(&[(l.v409 as i64), (l.v410 as i64), 0_i64]);
            return Some(1385);
        }
        1385 => {
            l.v412 = (l.v7.wrapping_add(11256_i64));
            return Some(if ((l.v412.wrapping_add((296_i64.wrapping_mul((l.v409 as i64))))) == -1_i64) { 1386 } else { 1388 });
        }
        1386 => {
            return Some(1387);
        }
        1387 => {
            let _ = sub_172730(&[0_i64, 5_i64, 0_i64, l.v412, l.v408, l.a6]);
            return Some(1388);
        }
        1388 => {
            l.v466 = (l.v7.wrapping_add(4528_i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v467 = ((l.v466.wrapping_add((l.v504.wrapping_add(32_i64)))) as u64);
            l.v468 = ((296_i64.wrapping_mul((l.v409 as i64))).wrapping_add(l.v412));
            return Some(if (((l.v468.wrapping_add(8_i64)) > (l.v467 as i64)) && (((l.v468.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v467 as i64))))) == (l.v466.wrapping_add((l.v504.wrapping_add(36_i64)))))) { 1389 } else { 1397 });
        }
        1389 => {
            l.v469 = ((l.v468.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v469 as i64) <= (l.v467 as i64)) { 1390 } else { 1391 });
        }
        1390 => {
            let _ = sub_172658(&[(l.v467 as i64), (l.v469 as i64), 0_i64]);
            return Some(1391);
        }
        1391 => {
            l.v470 = (l.v468.wrapping_add(4_i64));
            l.v471 = (432_i64.wrapping_mul((l.v467 as i64)));
            return Some(if ((l.v470.wrapping_add((l.v471.wrapping_add(416_i64)))) == 1_i64) { 1392 } else { 1396 });
        }
        1392 => {
            // field: CSurf::has_normal (bool @ +44)
            l.v472 = ((l.v466.wrapping_add((l.v504.wrapping_add(44_i64)))) as i8);
            l.v473 = (l.v471.wrapping_add(l.v470));
            let _ = _mm_storel_ps(&[(l.v473.wrapping_add(328_i64)), (l.v565 as i64)]);
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = ((l.v473.wrapping_add(336_i64)), (l.v531 as i64));
            let _ = ((l.v473.wrapping_add(412_i64)), 1_i64);
            l.v474 = (((0.0_f64).to_bits() as i64) as f32);
            l.v475 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v472 as i64) != 0_i64) { 1393 } else { 1394 });
        }
        1393 => {
            l.v474 = (((-90.0_f64).to_bits() as i64) as f32);
            return Some(1395);
        }
        1394 => {
            let _ = ((l.v475 as i64), (((l.v568 as i64) as u32) as i64));
            let _ = ((l.v475 as i64), ((l.v568 as i64).wrapping_mul(((0.017453292_f64).to_bits() as i64))));
            return Some(1395);
        }
        1395 => {
            let _ = ((l.v476 as i64), (((l.v554 as i64) as u32) as i64));
            let _ = ((l.v476 as i64), (((l.v554 as i64).wrapping_add((l.v474 as i64))).wrapping_mul(((0.017453292_f64).to_bits() as i64))));
            let _ = sub_bb7a10(&[l.v473, (l.v475 as i64), (l.v476 as i64), (l.v473.wrapping_add(348_i64))]);
            return Some(1396);
        }
        1396 => {
            return Some(1397);
        }
        1397 => {
            return Some(if (((l.v428 as i64).wrapping_sub(1_i64)) <= -3_i64) { 1398 } else { 1399 });
        }
        1398 => {
            let _ = free(&[l.s1]);
            return Some(1399);
        }
        1399 => {
            return Some(if ((l.v478 as i64) != 0_i64) { 1400 } else { 1401 });
        }
        _ => None,
    }
}

// split-helper 36/36 | addr=0x70c260 | source=crates/kr-render/src/primitives.rs:322 | blocks=1400..1402
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_70c260_part35(l: &mut Locals70C260, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            let _ = free(&[(l.s2.wrapping_add(0_i64))]);
            return Some(1401);
        }
        1401 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x70c260 | size=18245B | source=crates/kr-render/src/primitives.rs:322
// attributed_module=kr_render::primitives | attr_crate=kr-render | attr_source=crates/kr-render/src/primitives.rs:306 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_70c260(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64) {
    let mut l = Locals70C260 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0_i32,
        s2: 0_i64,
        v10: 0.0_f64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_i8,
        v109: 0_i64,
        v11: 0_i32,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i128,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i32,
        v122: 0_i8,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i8,
        v128: 0_i128,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_u64,
        v134: 0_u64,
        v135: 0_i64,
        v136: 0_i32,
        v137: 0_u8,
        v138: false,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i8,
        v143: 0_i128,
        v144: 0.0_f64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_u64,
        v151: 0_u64,
        v152: 0_i64,
        v153: 0_i32,
        v154: 0_i8,
        v155: 0_i64,
        v156: 0_i8,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_u64,
        v167: 0_u64,
        v168: 0_i64,
        v169: 0_i32,
        v17: 0_i64,
        v170: 0_i8,
        v171: 0_i64,
        v172: 0_i8,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i128,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_u64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_u64,
        v183: 0_u64,
        v184: 0_i64,
        v185: 0_i32,
        v186: 0_i8,
        v187: 0_i64,
        v188: 0_i8,
        v189: 0_i64,
        v19: 0_u64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_u64,
        v199: 0_u64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i32,
        v202: 0_i8,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: false,
        v207: 0_i128,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i32,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_u64,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_i32,
        v217: 0_i8,
        v218: 0_i64,
        v219: 0_i8,
        v22: 0_i8,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i128,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_u64,
        v23: 0_i64,
        v230: 0_u64,
        v231: 0_i64,
        v232: 0_i32,
        v233: 0_i8,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i8,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i8,
        v240: 0_i128,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_u64,
        v247: 0_u64,
        v248: 0_i64,
        v249: 0_i32,
        v25: 0_i64,
        v250: 0_i8,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: false,
        v255: 0_i128,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_u64,
        v262: 0_u64,
        v263: 0_i64,
        v264: 0_i32,
        v265: 0_i8,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: false,
        v27: 0_i64,
        v270: 0_i128,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_u64,
        v277: 0_u64,
        v278: 0_i64,
        v279: 0_i32,
        v28: 0_i128,
        v280: 0_i8,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i8,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i128,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i32,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_u64,
        v294: 0_u64,
        v295: 0_i64,
        v296: 0_i32,
        v297: 0_i8,
        v298: 0_i64,
        v299: 0_i8,
        v30: 0.0_f64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i128,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_u64,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_i32,
        v314: 0_i8,
        v315: 0_i64,
        v316: 0_i32,
        v317: 0_i32,
        v318: 0_i32,
        v319: 0_i32,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_u64,
        v326: 0_u64,
        v327: 0_i64,
        v328: 0_i32,
        v329: 0_i8,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i8,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i128,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_u64,
        v343: 0_u64,
        v344: 0_i64,
        v345: 0_i32,
        v346: 0_i8,
        v347: 0_i64,
        v348: 0_i8,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i128,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_u64,
        v36: 0_u64,
        v360: 0_u64,
        v361: 0_i64,
        v362: 0_i32,
        v363: 0_i8,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_u64,
        v370: 0_i64,
        v371: 0_u64,
        v372: 0_u64,
        v373: 0_i64,
        v374: 0_i32,
        v375: 0_i8,
        v376: 0_i64,
        v377: 0_i8,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i32,
        v382: 0_i64,
        v383: 0_i128,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_u64,
        v389: 0_u64,
        v39: 0_i32,
        v390: 0_i64,
        v391: 0_i32,
        v392: 0_i8,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i32,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0.0_f64,
        v399: false,
        v40: 0_i8,
        v400: 0_i128,
        v401: 0.0_f64,
        v402: 0_i64,
        v403: 0_u64,
        v404: 0_u64,
        v405: 0_i32,
        v406: 0_i32,
        v407: 0_i32,
        v408: 0_i64,
        v409: 0_u64,
        v41: 0_i64,
        v410: 0_u64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_u64,
        v417: 0_u64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_u64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i8,
        v428: 0_u64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i32,
        v432: 0_i32,
        v433: 0_i32,
        v434: 0_i64,
        v435: 0_i32,
        v436: 0_i32,
        v437: 0_i32,
        v438: 0_u64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i32,
        v441: 0_u64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_u64,
        v447: 0_i64,
        v448: 0_i32,
        v449: 0_i8,
        v45: 0_i64,
        v450: 0_u32,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i32,
        v454: 0_i32,
        v455: 0_i32,
        v456: 0_i32,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i32,
        v460: 0_u64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i32,
        v464: 0_i64,
        v465: 0_u64,
        v466: 0_i64,
        v467: 0_u64,
        v468: 0_i64,
        v469: 0_u64,
        v47: 0_i32,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i8,
        v473: 0_i64,
        v474: 0.0_f32,
        v475: 0.0_f64,
        v476: 0.0_f64,
        v477: 0_u32,
        v478: 0_i8,
        v479: 0_i64,
        v48: 0_i32,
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
        v49: 0_i32,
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
        v50: 0_u32,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i32,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i8,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i32,
        v520: 0_i32,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i32,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i8,
        v530: 0_i64,
        v531: 0_i32,
        v532: 0_i64,
        v533: 0_i8,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i128,
        v540: 0_i64,
        v541: 0_i32,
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
        v554: 0.0_f32,
        v555: 0_i8,
        v556: 0_u32,
        v557: 0_u32,
        v56: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i128,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0.0_f32,
        v569: 0_i32,
        v57: 0_i64,
        v570: 0_i32,
        v571: 0_i32,
        v572: 0_i32,
        v573: 0_i8,
        v574: 0_i32,
        v576: 0_i64,
        v578: 0_i32,
        v579: 0.0_f32,
        v58: 0_i64,
        v580: 0_i64,
        v581: 0_i32,
        v582: 0_i32,
        v583: 0_i32,
        v584: 0_i32,
        v585: 0_u64,
        v586: 0_i32,
        v587: 0_i32,
        v588: 0_u64,
        v589: 0_i32,
        v59: 0_u64,
        v590: 0_i32,
        v591: 0_i32,
        v592: 0_i32,
        v593: 0_i8,
        v594: 0_i32,
        v595: 0_i32,
        v596: 0_u32,
        v597: 0_i32,
        v598: 0_i64,
        v599: 0_i8,
        v60: 0_u64,
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i64,
        v603: 0_i128,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i64,
        v609: 0_i64,
        v61: 0_i64,
        v610: 0_i64,
        v611: 0_i32,
        v612: 0_i32,
        v613: 0_i32,
        v614: 0_i32,
        v615: 0_i32,
        v616: 0_i32,
        v617: 0_i32,
        v618: 0_i32,
        v619: 0_i32,
        v62: 0_i32,
        v620: 0_i32,
        v621: 0.0_f32,
        v622: 0_i64,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v629: 0_i64,
        v63: 0_i8,
        v630: 0_i32,
        v631: 0_i32,
        v632: 0_i64,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i64,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_i32,
        v646: 0_u32,
        v647: 0_i32,
        v648: 0_i32,
        v649: 0.0_f32,
        v65: 0_i64,
        v650: 0_i32,
        v651: 0_i32,
        v652: 0_i32,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_i32,
        v656: 0_u64,
        v657: 0_i32,
        v658: 0_i32,
        v659: 0_i32,
        v66: 0_i64,
        v660: 0_i32,
        v661: 0_i32,
        v662: 0_i64,
        v663: 0_i32,
        v664: 0_i32,
        v665: 0_i32,
        v666: 0_i32,
        v667: 0_i32,
        v668: 0_i32,
        v669: 0_i32,
        v67: 0_i64,
        v670: 0_i32,
        v671: 0_i32,
        v672: 0_i32,
        v673: 0_i32,
        v674: 0_i32,
        v675: 0_u64,
        v676: 0_i32,
        v677: 0_i32,
        v678: 0_i32,
        v679: 0_i32,
        v68: 0_i128,
        v680: 0_i32,
        v681: 0_i32,
        v682: 0_i32,
        v683: 0_i32,
        v684: 0_i32,
        v685: 0_i32,
        v686: 0_i32,
        v687: 0_i32,
        v688: 0_i32,
        v689: 0_i32,
        v69: 0_i64,
        v690: 0_i32,
        v691: 0_i32,
        v692: 0_i32,
        v693: 0_i32,
        v694: 0_i32,
        v695: 0_i32,
        v696: 0_i32,
        v697: 0_i32,
        v698: 0_i32,
        v699: 0_i32,
        v7: 0_i64,
        v70: 0_i64,
        v700: 0_i32,
        v701: 0_i32,
        v702: 0_i32,
        v703: 0_i32,
        v704: 0_i32,
        v705: 0_i32,
        v706: 0_i32,
        v707: 0_i32,
        v708: 0_i32,
        v709: 0_i32,
        v71: 0_i64,
        v710: 0_i32,
        v711: 0_i32,
        v712: 0_i32,
        v713: 0_i32,
        v714: 0_i32,
        v715: 0_i32,
        v716: 0_i32,
        v717: 0_i32,
        v718: 0_i32,
        v719: 0_i32,
        v72: 0_i64,
        v720: 0_i32,
        v721: 0_i32,
        v722: 0_i8,
        v723: 0_i8,
        v724: 0_i8,
        v725: 0_i8,
        v726: 0_i8,
        v727: 0_i64,
        v728: 0_i64,
        v729: 0_i32,
        v73: 0_u64,
        v730: 0_i64,
        v731: 0_i32,
        v732: 0_i16,
        v733: 0_i8,
        v734: 0_i8,
        v735: 0_i16,
        v736: 0_i8,
        v737: 0_i32,
        v738: 0_i8,
        v739: 0_i16,
        v74: 0_u64,
        v740: 0_i8,
        v741: 0_i64,
        v742: 0_i8,
        v743: 0_i64,
        v744: 0_i32,
        v745: 0_i64,
        v746: 0_i64,
        v747: 0_i8,
        v748: 0_i64,
        v749: 0_i32,
        v75: 0_i64,
        v76: 0_i32,
        v77: 0_i8,
        v78: 0_i64,
        v79: 0_i8,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_u64,
        v92: 0_i64,
        v93: 0_i32,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0.0_f64,
        v97: 0_i8,
        v98: 0_i128,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_70c260_part0(&mut l, _pc),
            1 => sub_70c260_part1(&mut l, _pc),
            2 => sub_70c260_part2(&mut l, _pc),
            3 => sub_70c260_part3(&mut l, _pc),
            4 => sub_70c260_part4(&mut l, _pc),
            5 => sub_70c260_part5(&mut l, _pc),
            6 => sub_70c260_part6(&mut l, _pc),
            7 => sub_70c260_part7(&mut l, _pc),
            8 => sub_70c260_part8(&mut l, _pc),
            9 => sub_70c260_part9(&mut l, _pc),
            10 => sub_70c260_part10(&mut l, _pc),
            11 => sub_70c260_part11(&mut l, _pc),
            12 => sub_70c260_part12(&mut l, _pc),
            13 => sub_70c260_part13(&mut l, _pc),
            14 => sub_70c260_part14(&mut l, _pc),
            15 => sub_70c260_part15(&mut l, _pc),
            16 => sub_70c260_part16(&mut l, _pc),
            17 => sub_70c260_part17(&mut l, _pc),
            18 => sub_70c260_part18(&mut l, _pc),
            19 => sub_70c260_part19(&mut l, _pc),
            20 => sub_70c260_part20(&mut l, _pc),
            21 => sub_70c260_part21(&mut l, _pc),
            22 => sub_70c260_part22(&mut l, _pc),
            23 => sub_70c260_part23(&mut l, _pc),
            24 => sub_70c260_part24(&mut l, _pc),
            25 => sub_70c260_part25(&mut l, _pc),
            26 => sub_70c260_part26(&mut l, _pc),
            27 => sub_70c260_part27(&mut l, _pc),
            28 => sub_70c260_part28(&mut l, _pc),
            29 => sub_70c260_part29(&mut l, _pc),
            30 => sub_70c260_part30(&mut l, _pc),
            31 => sub_70c260_part31(&mut l, _pc),
            32 => sub_70c260_part32(&mut l, _pc),
            33 => sub_70c260_part33(&mut l, _pc),
            34 => sub_70c260_part34(&mut l, _pc),
            35 => sub_70c260_part35(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=1134 | chunks=29
#[allow(dead_code)]
struct Locals7A7780 {
    a1: i64,
    a2: i64,
    a3: i64,
    cosx: u32,
    dest: i64,
    i: i64,
    j: i64,
    k: u64,
    m: u64,
    n: u64,
    s: i64,
    s1: i64,
    si128: i128,
    sinx: u32,
    size: u64,
    src: i128,
    v10: u64,
    v100: i64,
    v1000: i128,
    v1002: i64,
    v1003: i128,
    v1005: i128,
    v1006: i128,
    v1007: i128,
    v1008: i64,
    v1009: i128,
    v101: f32,
    v1010: i64,
    v1011: i64,
    v1012: i32,
    v1013: i128,
    v1014: i128,
    v1016: i64,
    v1018: i64,
    v1019: i64,
    v102: f32,
    v1020: u64,
    v1021: i64,
    v1022: u64,
    v1023: i128,
    v1024: i128,
    v1026: i128,
    v1027: i128,
    v1028: i128,
    v1029: i128,
    v103: f32,
    v1030: i64,
    v1031: i64,
    v1032: f32,
    v1033: f32,
    v1034: u32,
    v1035: u32,
    v1036: u32,
    v1037: u32,
    v1038: u32,
    v1039: u32,
    v104: f32,
    v1040: u32,
    v1041: u32,
    v1042: u32,
    v1043: u32,
    v1044: u32,
    v1045: u32,
    v1048: i128,
    v1049: i128,
    v105: f32,
    v1050: i128,
    v1051: i64,
    v1052: u32,
    v1053: i128,
    v1054: i128,
    v1055: u64,
    v1058: i64,
    v1059: i32,
    v106: f32,
    v1060: i128,
    v1062: i128,
    v1065: u64,
    v1067: i64,
    v1068: u64,
    v1069: i64,
    v107: f32,
    v1070: i64,
    v1073: i64,
    v1075: i32,
    v1076: f32,
    v1077: i32,
    v1078: i32,
    v1079: i32,
    v108: f32,
    v1080: i64,
    v1081: i32,
    v1082: i32,
    v1083: f32,
    v1084: i32,
    v1085: f32,
    v1086: i8,
    v1087: u32,
    v1088: i8,
    v1089: u32,
    v109: f32,
    v1090: i8,
    v1091: u32,
    v1092: i32,
    v1093: i32,
    v1094: i32,
    v1095: i32,
    v1096: i8,
    v1097: i8,
    v1098: i8,
    v1099: i8,
    v11: u64,
    v110: f32,
    v1100: i8,
    v1101: u8,
    v1102: i64,
    v1103: u64,
    v1104: i64,
    v1105: u64,
    v1106: i64,
    v1107: i128,
    v1108: i64,
    v1109: i128,
    v111: f32,
    v1110: u64,
    v1111: i128,
    v1112: i128,
    v1113: i64,
    v1114: u64,
    v1115: i128,
    v1116: i128,
    v1117: i64,
    v1118: u64,
    v1119: i128,
    v112: i128,
    v1120: i128,
    v1121: i64,
    v1122: i64,
    v1123: i64,
    v1124: i128,
    v1125: i64,
    v1126: i64,
    v1127: i128,
    v1128: i64,
    v1129: i128,
    v113: i128,
    v1130: i64,
    v1131: i128,
    v1132: i64,
    v1133: i64,
    v1134: i32,
    v1135: i8,
    v1136: i64,
    v114: i128,
    v115: f32,
    v116: f32,
    v117: f32,
    v118: i64,
    v119: f32,
    v12: i64,
    v120: f32,
    v121: f32,
    v122: f64,
    v123: f64,
    v124: f32,
    v125: f32,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: u64,
    v130: i64,
    v131: f64,
    v132: u32,
    v133: u32,
    v134: u32,
    v135: u32,
    v136: u32,
    v137: i64,
    v138: i64,
    v139: u64,
    v14: u64,
    v140: u64,
    v141: i64,
    v143: f64,
    v144: i64,
    v145: i64,
    v146: u64,
    v147: u64,
    v148: i64,
    v149: i64,
    v15: u64,
    v150: u64,
    v151: f32,
    v152: i64,
    v153: i128,
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i64,
    v158: i128,
    v159: i128,
    v16: u64,
    v160: i128,
    v161: f32,
    v162: i128,
    v163: f32,
    v164: f32,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: i128,
    v169: f64,
    v17: i64,
    v170: u64,
    v171: f32,
    v172: i64,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: i64,
    v178: i128,
    v179: i128,
    v18: u64,
    v180: i128,
    v181: f32,
    v182: i128,
    v183: f32,
    v184: f32,
    v185: i128,
    v186: i128,
    v187: i128,
    v188: i128,
    v189: f64,
    v19: i64,
    v190: u64,
    v191: f32,
    v192: i128,
    v193: i128,
    v194: i128,
    v195: i128,
    v196: i64,
    v197: i128,
    v198: i128,
    v199: i128,
    v20: i64,
    v200: f32,
    v201: i128,
    v202: f32,
    v203: f32,
    v204: i128,
    v205: i128,
    v206: i128,
    v207: i128,
    v208: f64,
    v209: i64,
    v21: u64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i32,
    v218: i32,
    v219: i32,
    v22: u64,
    v220: f32,
    v221: f32,
    v222: f32,
    v223: f32,
    v224: f32,
    v225: f32,
    v226: f32,
    v227: f32,
    v228: u64,
    v229: u64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: f64,
    v236: u32,
    v237: u32,
    v238: u32,
    v239: u32,
    v24: f64,
    v240: u32,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: u64,
    v245: f32,
    v246: i64,
    v247: i64,
    v248: u64,
    v249: f32,
    v25: i64,
    v250: i64,
    v251: u64,
    v252: f64,
    v253: f64,
    v254: f64,
    v255: f64,
    v256: f32,
    v257: f32,
    v258: f32,
    v259: f32,
    v26: i64,
    v260: i128,
    v261: u8,
    v262: f32,
    v263: f32,
    v264: i64,
    v266: f32,
    v267: f32,
    v268: f32,
    v269: i64,
    v27: u64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: f64,
    v275: u32,
    v276: u32,
    v277: u32,
    v278: u32,
    v279: u32,
    v28: u64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: u64,
    v284: f32,
    v285: f32,
    v286: f32,
    v287: i64,
    v288: i64,
    v289: u64,
    v29: u64,
    v290: f64,
    v291: f64,
    v292: f64,
    v293: f32,
    v294: f32,
    v295: f32,
    v296: f64,
    v297: f32,
    v298: f32,
    v299: f32,
    v30: i64,
    v300: f32,
    v301: i128,
    v302: i128,
    v303: i128,
    v304: i128,
    v305: i128,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: u64,
    v310: i64,
    v311: f64,
    v312: u32,
    v313: u32,
    v314: u32,
    v315: u32,
    v316: u32,
    v317: i64,
    v318: i64,
    v319: f32,
    v32: i64,
    v320: f32,
    v321: i64,
    v322: u64,
    v323: i64,
    v324: i64,
    v325: f32,
    v326: u64,
    v327: i64,
    v328: u64,
    v329: i64,
    v330: i128,
    v331: i128,
    v332: i128,
    v333: i128,
    v334: i64,
    v335: i128,
    v336: i128,
    v337: i128,
    v338: f32,
    v339: i128,
    v34: i64,
    v340: f32,
    v341: f32,
    v342: i128,
    v343: i128,
    v344: i128,
    v345: i128,
    v346: f64,
    v347: u64,
    v348: i64,
    v349: f32,
    v35: u64,
    v350: i128,
    v351: i128,
    v352: i128,
    v353: i128,
    v354: i64,
    v355: i128,
    v356: i128,
    v357: i128,
    v358: f32,
    v359: i128,
    v36: u64,
    v360: f32,
    v361: f32,
    v362: i128,
    v363: i128,
    v364: i128,
    v365: i128,
    v366: f64,
    v367: u64,
    v368: f32,
    v369: i64,
    v37: i64,
    v370: i128,
    v371: i128,
    v372: i128,
    v373: i128,
    v374: i64,
    v375: i128,
    v376: i128,
    v377: i128,
    v378: f32,
    v379: i128,
    v38: u64,
    v380: f32,
    v381: f32,
    v382: i128,
    v383: i128,
    v384: i128,
    v385: i128,
    v386: f64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i128,
    v393: f32,
    v394: f32,
    v395: i128,
    v396: i128,
    v397: i128,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: u64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: f64,
    v404: u32,
    v405: u32,
    v406: u32,
    v407: u32,
    v408: u32,
    v409: i64,
    v41: u64,
    v410: i64,
    v411: i64,
    v412: u64,
    v413: u64,
    v414: i64,
    v415: i64,
    v416: i32,
    v417: u64,
    v418: f32,
    v419: i64,
    v42: i64,
    v420: u64,
    v421: f64,
    v422: f64,
    v423: f64,
    v424: i64,
    v425: u64,
    v426: i64,
    v427: i64,
    v428: i64,
    v429: u64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i32,
    v435: i8,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: u64,
    v440: i64,
    v441: i64,
    v442: u64,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: f32,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i64,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: f32,
    v455: i32,
    v456: i32,
    v457: i32,
    v458: i32,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: f64,
    v465: f64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i128,
    v47: i64,
    v470: i128,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: f32,
    v476: i64,
    v477: f32,
    v478: i64,
    v48: i64,
    v480: i64,
    v481: f32,
    v482: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: u64,
    v488: u64,
    v49: u64,
    v490: i64,
    v491: i64,
    v492: i128,
    v493: i128,
    v495: u64,
    v496: i128,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: u64,
    v500: i64,
    v501: i64,
    v502: f64,
    v503: i32,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i128,
    v509: i64,
    v51: i128,
    v510: i64,
    v511: i128,
    v512: f32,
    v513: i64,
    v514: i64,
    v515: i64,
    v516: i64,
    v517: i128,
    v518: f32,
    v519: u64,
    v520: f32,
    v521: f32,
    v522: f32,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i32,
    v53: i64,
    v530: i32,
    v531: f32,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i128,
    v536: i128,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: i64,
    v540: i128,
    v541: f32,
    v542: i64,
    v543: i64,
    v544: i32,
    v545: i32,
    v546: i32,
    v547: i32,
    v548: i32,
    v549: i32,
    v55: i64,
    v550: i32,
    v551: i32,
    v552: i32,
    v553: i32,
    v554: i32,
    v555: i32,
    v556: u64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: u64,
    v560: u64,
    v561: i128,
    v562: i32,
    v563: i32,
    v564: i64,
    v565: i64,
    v566: u64,
    v567: i64,
    v568: i32,
    v569: i64,
    v57: u64,
    v570: i64,
    v571: i64,
    v572: i64,
    v573: u64,
    v574: u64,
    v575: i64,
    v576: i64,
    v577: i128,
    v578: i128,
    v579: i32,
    v58: i64,
    v580: i64,
    v581: i64,
    v582: i128,
    v583: i128,
    v584: i128,
    v585: i32,
    v586: i128,
    v587: i128,
    v588: i128,
    v589: i128,
    v59: i64,
    v590: i64,
    v591: u64,
    v592: i128,
    v593: i128,
    v594: i128,
    v595: i64,
    v596: i64,
    v597: i128,
    v598: i128,
    v599: f32,
    v6: i64,
    v60: i64,
    v600: i64,
    v601: i128,
    v602: i128,
    v603: i128,
    v604: i64,
    v605: i8,
    v606: i64,
    v607: u32,
    v608: u32,
    v609: u32,
    v61: i64,
    v610: u32,
    v611: u32,
    v612: i64,
    v613: i32,
    v614: i32,
    v615: i64,
    v616: i64,
    v617: u64,
    v618: i32,
    v619: i64,
    v62: i64,
    v620: i64,
    v621: f32,
    v622: u64,
    v623: i64,
    v624: u64,
    v625: i64,
    v626: i128,
    v627: i128,
    v628: i128,
    v629: i128,
    v630: i64,
    v631: i128,
    v632: i128,
    v633: i128,
    v634: f32,
    v635: i128,
    v636: f32,
    v637: f32,
    v638: i128,
    v639: i128,
    v64: i64,
    v640: i128,
    v641: i128,
    v642: f64,
    v643: i64,
    v644: i64,
    v645: i64,
    v646: i64,
    v647: i64,
    v648: u64,
    v650: u64,
    v651: i64,
    v652: i64,
    v653: i64,
    v654: i64,
    v655: i128,
    v656: i128,
    v658: i128,
    v66: i64,
    v660: u64,
    v661: i64,
    v662: i32,
    v663: i64,
    v664: u16,
    v667: bool,
    v668: i64,
    v669: i64,
    v67: u64,
    v670: i64,
    v671: i64,
    v672: u64,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: i128,
    v677: u64,
    v678: i64,
    v679: i128,
    v68: u64,
    v680: i64,
    v681: i64,
    v682: f64,
    v683: u32,
    v684: i64,
    v685: i64,
    v686: i64,
    v687: i64,
    v688: f64,
    v689: u32,
    v69: u64,
    v690: u32,
    v691: i64,
    v692: i64,
    v693: i64,
    v694: i64,
    v695: i64,
    v696: i64,
    v697: i64,
    v698: i8,
    v699: u64,
    v7: u64,
    v70: u64,
    v700: i64,
    v701: i64,
    v702: i128,
    v703: i128,
    v705: u64,
    v706: i128,
    v708: i64,
    v709: i32,
    v71: i64,
    v710: i64,
    v711: i64,
    v712: u64,
    v713: u64,
    v714: i64,
    v715: i64,
    v716: i64,
    v717: i64,
    v718: i64,
    v719: u64,
    v72: i64,
    v720: i64,
    v721: i64,
    v722: i64,
    v723: i64,
    v724: i64,
    v725: i64,
    v726: u64,
    v727: u64,
    v728: i64,
    v729: i64,
    v73: i128,
    v730: i64,
    v731: i64,
    v732: i64,
    v733: i64,
    v735: i64,
    v736: i64,
    v737: i64,
    v738: f64,
    v739: f64,
    v74: i128,
    v740: u64,
    v741: i64,
    v742: i128,
    v743: i128,
    v744: i64,
    v746: u64,
    v747: i128,
    v749: u64,
    v75: i64,
    v750: i64,
    v752: bool,
    v753: i8,
    v754: i64,
    v755: u64,
    v756: i64,
    v757: i64,
    v758: i64,
    v759: i64,
    v76: i64,
    v760: i64,
    v761: i64,
    v762: i64,
    v763: i64,
    v764: i64,
    v765: i64,
    v768: i64,
    v769: i64,
    v77: f64,
    v770: i64,
    v771: i64,
    v772: i64,
    v773: i64,
    v774: i64,
    v775: u64,
    v777: i64,
    v779: u64,
    v78: i64,
    v780: i64,
    v781: i64,
    v783: i128,
    v784: i64,
    v785: u64,
    v786: u64,
    v787: i64,
    v788: i64,
    v789: i64,
    v79: u64,
    v790: i64,
    v791: f64,
    v792: f64,
    v793: u64,
    v794: i64,
    v795: u64,
    v796: i64,
    v797: f64,
    v798: i64,
    v799: u64,
    v8: i64,
    v80: f64,
    v800: u32,
    v801: i128,
    v802: i128,
    v803: f64,
    v804: f64,
    v805: i32,
    v806: i128,
    v807: i128,
    v808: i128,
    v809: i128,
    v81: i64,
    v810: i128,
    v811: u32,
    v812: i128,
    v813: i128,
    v814: i128,
    v815: i128,
    v816: i128,
    v817: i128,
    v818: i128,
    v819: i128,
    v82: u64,
    v820: i128,
    v821: f64,
    v822: i128,
    v823: i128,
    v824: i64,
    v825: f32,
    v826: f32,
    v827: i64,
    v828: i64,
    v829: i64,
    v83: u64,
    v830: i64,
    v831: i64,
    v832: i64,
    v833: i64,
    v834: f32,
    v835: f32,
    v836: f32,
    v837: f32,
    v838: f32,
    v839: i32,
    v84: f64,
    v840: i32,
    v841: i32,
    v842: i32,
    v843: f32,
    v844: i32,
    v845: i32,
    v846: i128,
    v847: i64,
    v848: i64,
    v849: u64,
    v85: i64,
    v850: u64,
    v851: u64,
    v852: f64,
    v853: u64,
    v854: f64,
    v855: f32,
    v856: f64,
    v857: f64,
    v858: f64,
    v859: i32,
    v86: i64,
    v860: i32,
    v861: u64,
    v862: f32,
    v863: f64,
    v864: f64,
    v865: f64,
    v866: u32,
    v867: u64,
    v868: i64,
    v869: i64,
    v87: u64,
    v870: f32,
    v871: i128,
    v872: u32,
    v873: u32,
    v874: i64,
    v875: i64,
    v876: i128,
    v877: i64,
    v878: i64,
    v879: i64,
    v88: i64,
    v880: i64,
    v881: i64,
    v882: i64,
    v883: i64,
    v884: i64,
    v885: i64,
    v886: i64,
    v887: u64,
    v888: i64,
    v889: i64,
    v89: i64,
    v890: i64,
    v891: i64,
    v892: u64,
    v893: u64,
    v894: i64,
    v895: i64,
    v896: u64,
    v897: i64,
    v898: i64,
    v899: i64,
    v9: i64,
    v90: f64,
    v900: i64,
    v901: i64,
    v902: f64,
    v903: i128,
    v904: i64,
    v905: i64,
    v906: u64,
    v907: u64,
    v908: i64,
    v91: u64,
    v910: u64,
    v911: i64,
    v912: i64,
    v913: i64,
    v914: i64,
    v915: i128,
    v916: i128,
    v917: i32,
    v918: i128,
    v919: f32,
    v92: bool,
    v920: f32,
    v921: f32,
    v922: f32,
    v923: i128,
    v924: i128,
    v925: f32,
    v926: u64,
    v927: f32,
    v928: f32,
    v929: f32,
    v93: i64,
    v930: f32,
    v931: f32,
    v932: f32,
    v933: f32,
    v934: f32,
    v935: f32,
    v936: f32,
    v937: i64,
    v938: i128,
    v939: f32,
    v94: f64,
    v940: i64,
    v941: u32,
    v942: i32,
    v943: i64,
    v944: f32,
    v945: i64,
    v946: f32,
    v947: i64,
    v948: f32,
    v949: i64,
    v95: f32,
    v950: f32,
    v951: f32,
    v952: f32,
    v953: f32,
    v954: f32,
    v955: f32,
    v956: f32,
    v957: f32,
    v958: f32,
    v959: f32,
    v96: f64,
    v960: i64,
    v961: u64,
    v962: i64,
    v963: i64,
    v965: i64,
    v966: i64,
    v967: i64,
    v968: i64,
    v969: i64,
    v97: f64,
    v970: f64,
    v971: i64,
    v972: i64,
    v973: i64,
    v974: i128,
    v975: f64,
    v976: f64,
    v977: i64,
    v978: i64,
    v979: i64,
    v98: f64,
    v980: i64,
    v981: u64,
    v982: u64,
    v984: i64,
    v985: i128,
    v986: i64,
    v987: u64,
    v988: i128,
    v99: f64,
    v990: i64,
    v991: i64,
    v992: i32,
    v993: i128,
    v994: i128,
    v995: i64,
    v996: i32,
    v997: i64,
    v998: i32,
    v999: i64,
    x: i64,
    _ret: i64,
}

// split-helper 1/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part0(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m64 v964;
            // __m256i v1001;
            // __m256i v1004;
            // __m256i v1015;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m256i v1025;
            // __m256i v1063;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = (((l.v974 as i64).wrapping_add(1_i64)), 0_i64);
            l.v4 = (l.a2.wrapping_add(1169_i64));
            l.v5 = (l.a2.wrapping_add(1170_i64));
            l.v6 = (52_i64.wrapping_mul(l.v5));
            l.v7 = ((l.a2.wrapping_add(1172_i64)) as u64);
            l.v8 = (l.a2.wrapping_add(1173_i64));
            l.v9 = (48_i64.wrapping_mul(l.v8));
            l.v10 = ((l.a2.wrapping_add(1178_i64)) as u64);
            l.v11 = ((l.a2.wrapping_add(1179_i64)) as u64);
            l.v12 = (l.a2.wrapping_add(1163_i64));
            l.v13 = ((l.a2.wrapping_add(1164_i64)) as u64);
            let _ = (l.v972, l.a2);
            let _ = ((l.s.wrapping_add(0_i64)), (l.v13 as i64));
            return Some(if (l.v5 != 0_i64) { 1 } else { 9 });
        }
        1 => {
            // field: PVOut::mode (f32 @ +52)
            l.v14 = ((l.v4.wrapping_add(52_i64)) as u64);
            let _ = ((((l.v1002.wrapping_add(1_i64)) as u32) as i64), (l.v4.wrapping_add(8_i64)));
            let _ = ((l.v1002.wrapping_add(0_i64)), l.v4);
            l.v13 = (((l.v6.wrapping_sub(52_i64)).wrapping_shr((2_i64 as u32))) as u64);
            l.v15 = ((l.v8.wrapping_add((5675921253449092805_i64.wrapping_mul((l.v13 as i64))))) as u64);
            let _ = ((l.v978.wrapping_add(0_i64)), (l.v7 as i64));
            return Some(2);
        }
        2 => {
            l.v16 = (((l.v11 as i64).wrapping_add((l.v15 as i64))) as u64);
            l.v17 = 3_i64;
            return Some(if ((l.v16 as i64) >= 4_i64) { 3 } else { 4 });
        }
        3 => {
            l.v17 = (l.v16 as i64);
            return Some(4);
        }
        4 => {
            return Some(if ((l.v16 as i64) > 768614336404564649_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(897);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), (48_i64.wrapping_mul(l.v8)));
            let _ = ((l.v973.wrapping_add(0_i64)), l.v6);
            let _ = ((l.v976 as i64), (l.v14 as i64));
            l.v18 = ((l.v7 as i64) as u64);
            l.v913 = l.v4;
            let _ = (((l.v985 as i64).wrapping_add(0_i64)), (136_i64.wrapping_mul((l.v11 as i64))));
            l.v971 = (l.v11 as i64);
            l.x = l.a3;
            l.v1031 = l.a1;
            l.v19 = ((4_i64.wrapping_mul(l.v17)).wrapping_add(4_i64));
            l.v20 = (l.v17.wrapping_add(1_i64));
            l.v21 = ((3_i64.wrapping_mul(l.v19)) as u64);
            l.v19 = (((((l.v19 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v970 = (l.v19 as f64);
            let _ = ((l.v969.wrapping_add(0_i64)), 1_i64);
            l.v22 = ((l.v10 as i64) as u64);
            l.v943 = l.v12;
            return Some(23);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(if (l.v8 != 0_i64) { 10 } else { 12 });
        }
        10 => {
            // field: SceneSlot::generations (Vec<u32> @ +48)
            let _ = ((l.v978.wrapping_add(0_i64)), ((l.v7 as i64).wrapping_add(48_i64)));
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = ((((l.v1002.wrapping_add(1_i64)) as u32) as i64), ((l.v7 as i64).wrapping_add(24_i64)));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v1002.wrapping_add(0_i64)), ((l.v7 as i64).wrapping_add(16_i64)));
            l.v15 = ((-6148914691236517205_i64.wrapping_mul(((l.v9.wrapping_sub(48_i64)).wrapping_shr((4_i64 as u32))))) as u64);
            l.v14 = (0_i64 as u64);
            return Some(2);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v1031 = l.a1;
            l.x = l.a3;
            return Some(if ((l.v11 as i64) == ((0.0_f64).to_bits() as i64)) { 13 } else { 19 });
        }
        13 => {
            l.v58 = l.a2;
            let _ = (0_i64, (-144_i64.wrapping_mul((l.v13 as i64))));
            l.v787 = 0_i64;
            l.v788 = l.v12;
            return Some(14);
        }
        14 => {
            return Some(if (0_i64 == l.v787) { 15 } else { 17 });
        }
        15 => {
            return Some(107);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v787 = (l.v787 as i64).wrapping_sub(144_i64);
            l.v752 = ((if (((l.v788.wrapping_add(16_i64)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((((l.v1002.wrapping_add(1_i64)) as u32) as i64), (l.v788.wrapping_add(7_i64)));
            // field: MeshIn::flags (u32 @ +20)
            l.v789 = (l.v788.wrapping_add(20_i64));
            l.v788 = (l.v788 as i64).wrapping_add(144_i64);
            let _ = ((l.v1002.wrapping_add(0_i64)), l.v789);
            return Some(if ((l.v752 as i64) != 0_i64) { 14 } else { 18 });
        }
        18 => {
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), l.v9);
            let _ = ((l.v973.wrapping_add(0_i64)), l.v6);
            l.v913 = l.v4;
            let _ = (((l.v985 as i64).wrapping_add(0_i64)), (136_i64.wrapping_mul((l.v11 as i64))));
            let _ = (l.v971, ((0.0_f64).to_bits() as i64));
            l.v943 = (l.v12.wrapping_add((l.v787.wrapping_neg())));
            let _ = ((l.v969.wrapping_add(0_i64)), 2_i64);
            l.v20 = 4_i64;
            l.v21 = (48_i64 as u64);
            l.v976 = (((0.0_f64).to_bits() as i64) as f64);
            l.v22 = ((l.v10 as i64) as u64);
            l.v18 = ((l.v7 as i64) as u64);
            let _ = ((l.v978.wrapping_add(0_i64)), (l.v7 as i64));
            l.v970 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(22);
        }
        19 => {
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), (48_i64.wrapping_mul(l.v8)));
            let _ = ((l.v973.wrapping_add(0_i64)), 0_i64);
            l.v913 = l.v4;
            l.v971 = (l.v11 as i64);
            l.v22 = (((l.v10 as i64).wrapping_add(136_i64)) as u64);
            let _ = ((((l.v1002.wrapping_add(1_i64)) as u32) as i64), ((l.v10 as i64).wrapping_add(84_i64)));
            let _ = ((l.v1002.wrapping_add(0_i64)), ((l.v10 as i64).wrapping_add(76_i64)));
            let _ = (((l.v985 as i64).wrapping_add(0_i64)), (136_i64.wrapping_mul((l.v11 as i64))));
            l.v69 = ((((136_i64.wrapping_mul((l.v11 as i64))).wrapping_sub(136_i64)).wrapping_shr((3_i64 as u32))) as u64);
            l.v70 = (3_i64 as u64);
            return Some(if ((-1085102592571150095_i64.wrapping_mul((l.v69 as i64))) >= 4_i64) { 20 } else { 21 });
        }
        20 => {
            l.v70 = ((-1085102592571150095_i64.wrapping_mul((l.v69 as i64))) as u64);
            return Some(21);
        }
        21 => {
            l.v71 = ((4_i64.wrapping_mul((l.v70 as i64))).wrapping_add(4_i64));
            l.v20 = ((l.v70 as i64).wrapping_add(1_i64));
            l.v21 = ((3_i64.wrapping_mul(l.v71)) as u64);
            l.v71 = (((((l.v71 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v970 = (l.v71 as f64);
            l.v976 = (((0.0_f64).to_bits() as i64) as f64);
            l.v943 = l.v12;
            l.v18 = ((l.v7 as i64) as u64);
            let _ = ((l.v978.wrapping_add(0_i64)), (l.v7 as i64));
            let _ = ((l.v969.wrapping_add(0_i64)), 0_i64);
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v23 = malloc(&[(l.v21 as i64)]);
            return Some(if (l.v23 == 0_i64) { 24 } else { 27 });
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_16c973(&[4_i64, (l.v21 as i64)]);
            return Some(90);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v25 = ((l.v973.wrapping_add(0_i64)).wrapping_add(l.v913));
            l.v26 = (((l.v974 as i64).wrapping_add(0_i64)).wrapping_add((l.v18 as i64)));
            l.v27 = (((l.v10 as i64).wrapping_add(((l.v985 as i64).wrapping_add(0_i64)))) as u64);
            l.v28 = ((l.v12.wrapping_add((144_i64.wrapping_mul((l.s.wrapping_add(0_i64)))))) as u64);
            let _ = ((l.v23.wrapping_add(2_i64)), (l.v1002.wrapping_add(1_i64)));
            let _ = (l.v23, (l.v1002.wrapping_add(0_i64)));
            let _ = ((l.v1014 as i64), l.v20);
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), l.v23);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            l.v29 = ((l.v969.wrapping_add(0_i64)) as u64);
            let _ = (((l.src as i64).wrapping_add(0_i64)), (l.v969.wrapping_add(0_i64)));
            l.v30 = (l.v976 as i64);
            let _ = (((l.src as i64).wrapping_add(1_i64)), (l.v976 as i64));
            l.v1065 = (l.v25 as u64);
            l.v31 = ((l.v978.wrapping_add(0_i64)) as u64);
            let _ = (0_i64, (l.v978.wrapping_add(0_i64)));
            l.v1067 = l.v26;
            l.v1068 = ((l.v22 as i64) as u64);
            l.v1069 = (l.v27 as i64);
            l.v1070 = l.v943;
            l.size = ((l.v28 as i64) as u64);
            let _ = (((l.v985 as i64).wrapping_add(0_i64)), (l.v27 as i64));
            return Some(if ((l.v969.wrapping_add(0_i64)) != 0_i64) { 28 } else { 59 });
        }
        28 => {
            return Some(if ((((l.v969.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 29 } else { 34 });
        }
        29 => {
            l.v32 = 1_i64;
            l.i = l.v943;
            return Some(if (l.v943 != (l.v28 as i64)) { 30 } else { 32 });
        }
        30 => {
            return Some(71);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(86);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v975 = ((l.v28 as i64) as f64);
            l.v29 = ((((((l.v29 as i64) >> 8) << 8) | ((((((l.v970 as i64) as u8) as i64) & (l.v969.wrapping_add(0_i64))) as u8) as i64))) as u64);
            l.v34 = 0_i64;
            l.v752 = ((if ((((l.v970 as i64) as u8) as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v35 = (0_i64 as u64);
            let _ = ((l.v970 as i64), (-1085102592571150095_i64.wrapping_mul((((l.v27 as i64).wrapping_sub((l.v22 as i64))).wrapping_shr((3_i64 as u32))))));
            return Some(if (!((l.v752 as i64) != 0_i64)) { 35 } else { 36 });
        }
        35 => {
            l.v35 = ((-1085102592571150095_i64.wrapping_mul((((l.v27 as i64).wrapping_sub((l.v22 as i64))).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(36);
        }
        36 => {
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), (l.v35 as i64));
            l.v32 = 1_i64;
            let _ = ((l.s.wrapping_add(0_i64)), (l.v976 as i64));
            l.v36 = ((l.v978.wrapping_add(0_i64)) as u64);
            l.v37 = (l.v976 as i64);
            l.v914 = l.v25;
            let _ = ((l.v973.wrapping_add(0_i64)), l.v26);
            let _ = ((l.v969.wrapping_add(0_i64)), (l.v29 as i64));
            return Some(37);
        }
        37 => {
            return Some(if true { 38 } else { 58 });
        }
        38 => {
            return Some(if (l.v37 != 0_i64) { 39 } else { 43 });
        }
        39 => {
            return Some(if (l.v37 != l.v25) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part1(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1b97a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            // field: PVOut::mode (f32 @ +52)
            l.v30 = (l.v37.wrapping_add(52_i64));
            l.v38 = (l.v37 as u64);
            // field: PVOut::mode (f32 @ +52)
            let _ = ((l.s.wrapping_add(0_i64)), (l.v37.wrapping_add(52_i64)));
            l.v37 = (l.v37 as i64).wrapping_add(52_i64);
            return Some(50);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v30 = 0_i64;
            let _ = ((l.s.wrapping_add(0_i64)), 0_i64);
            return Some(43);
        }
        43 => {
            return Some(if ((l.v36 as i64) == l.v26) { 44 } else { 49 });
        }
        44 => {
            let _ = (((l.src as i64).wrapping_add(1_i64)), l.v30);
            let _ = (0_i64, (l.v31 as i64));
            let _ = ((l.v28 as i64), (l.v975 as i64));
            return Some(if ((l.v22 as i64) != (l.v27 as i64)) { 45 } else { 47 });
        }
        45 => {
            return Some(61);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(67);
        }
        48 => {
            return Some(49);
        }
        49 => {
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v31 = (((l.v36 as i64).wrapping_add(48_i64)) as u64);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v38 = (((l.v36 as i64).wrapping_add(16_i64)) as u64);
            l.v36 = ((l.v36 as i64).wrapping_add(48_i64) as u64);
            l.v37 = 0_i64;
            return Some(50);
        }
        50 => {
            l.v39 = (l.v38 as i64);
            let _ = ((((l.dest.wrapping_add(1_i64)) as u32) as i64), ((l.v38 as i64).wrapping_add(8_i64)));
            let _ = ((l.dest.wrapping_add(0_i64)), l.v39);
            return Some(if (l.v32 == (l.v1014 as i64)) { 51 } else { 57 });
        }
        51 => {
            let _ = ((l.v976 as i64), l.v30);
            l.v40 = (((l.v974 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v29 as i64) != 0_i64) { 52 } else { 56 });
        }
        52 => {
            return Some(if ((l.s.wrapping_add(0_i64)) != 0_i64) { 53 } else { 54 });
        }
        53 => {
            l.v41 = (((5675921253449092805_i64.wrapping_mul(((l.v25.wrapping_sub((l.s.wrapping_add(0_i64)))).wrapping_shr((2_i64 as u32))))).wrapping_sub((6148914691236517205_i64.wrapping_mul(((l.v26.wrapping_sub((l.v31 as i64))).wrapping_shr((4_i64 as u32))))))) as u64);
            return Some(55);
        }
        54 => {
            l.v41 = ((-6148914691236517205_i64.wrapping_mul(((l.v26.wrapping_sub((l.v31 as i64))).wrapping_shr((4_i64 as u32))))) as u64);
            return Some(55);
        }
        55 => {
            l.v40 = (((l.v970 as i64).wrapping_add((l.v41 as i64))) as u64);
            return Some(56);
        }
        56 => {
            let _ = ((l.v978.wrapping_add(0_i64)), (l.v31 as i64));
            let _ = sub_1b97a0(&[(l.v1014 as i64), l.v32, ((l.v40 as i64).wrapping_add(1_i64)), 4_i64, 12_i64]);
            l.v29 = ((((((l.v29 as i64) >> 8) << 8) | (((l.v969.wrapping_add(0_i64)) as u8) as i64))) as u64);
            l.v31 = ((l.v978.wrapping_add(0_i64)) as u64);
            l.v26 = (l.v973.wrapping_add(0_i64));
            l.v25 = l.v914;
            l.v23 = ((l.v1014 as i64).wrapping_add(1_i64));
            l.v27 = (((l.v985 as i64).wrapping_add(0_i64)) as u64);
            l.v30 = (l.v976 as i64);
            return Some(57);
        }
        57 => {
            // field: MeshIn::flags (u32 @ +20)
            let _ = ((l.v23.wrapping_add((l.v34.wrapping_add(20_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v23.wrapping_add((l.v34.wrapping_add(12_i64)))), (l.dest.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v34 = (l.v34 as i64).wrapping_add(12_i64);
            return Some(37);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v32 = 1_i64;
            return Some(if ((l.v22 as i64) != (l.v27 as i64)) { 60 } else { 66 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v42 = (l.v1014 as i64);
            l.v43 = (12_i64.wrapping_mul(l.v32));
            l.v44 = (((l.v27 as i64).wrapping_sub(((l.v22 as i64).wrapping_sub(136_i64)))) as u64);
            return Some(62);
        }
        62 => {
            let _ = ((((l.dest.wrapping_add(1_i64)) as u32) as i64), ((l.v22 as i64).wrapping_add(84_i64)));
            let _ = ((l.dest.wrapping_add(0_i64)), ((l.v22 as i64).wrapping_add(76_i64)));
            return Some(if (l.v32 == l.v42) { 63 } else { 64 });
        }
        63 => {
            let _ = sub_1b97a0(&[(l.v1014 as i64), l.v42, ({ let _ = ((-1085102592571150095_i64.wrapping_mul(((l.v44 as i64).wrapping_shr((3_i64 as u32))))).wrapping_add(1_i64)); ({ let _ = 4_i64; 12_i64 }) })]);
            l.v27 = (((l.v985 as i64).wrapping_add(0_i64)) as u64);
            l.v23 = ((l.v1014 as i64).wrapping_add(1_i64));
            l.v42 = (l.v1014 as i64);
            return Some(64);
        }
        64 => {
            l.v22 = ((l.v22 as i64).wrapping_add(136_i64) as u64);
            let _ = ((l.v23.wrapping_add((l.v43.wrapping_add(8_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v23.wrapping_add(l.v43)), (l.dest.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v43 = (l.v43 as i64).wrapping_add(12_i64);
            l.v44 = ((l.v44 as i64).wrapping_sub(136_i64) as u64);
            return Some(if ((l.v22 as i64) != (l.v27 as i64)) { 62 } else { 65 });
        }
        65 => {
            l.v1068 = ((l.v27 as i64) as u64);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = (((l.src as i64).wrapping_add(0_i64)), 2_i64);
            l.i = l.v943;
            return Some(68);
        }
        68 => {
            return Some(if (l.i != (l.v28 as i64)) { 69 } else { 85 });
        }
        69 => {
            return Some(71);
        }
        70 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v32);
            return Some(68);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if true { 73 } else { 80 });
        }
        73 => {
            l.v752 = ((if (((l.i.wrapping_add(16_i64)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((((l.dest.wrapping_add(1_i64)) as u32) as i64), (l.i.wrapping_add(7_i64)));
            // field: MeshIn::flags (u32 @ +20)
            l.v45 = (l.i.wrapping_add(20_i64));
            l.i = (l.i as i64).wrapping_add(144_i64);
            let _ = ((l.dest.wrapping_add(0_i64)), l.v45);
            return Some(if (!((l.v752 as i64) != 0_i64)) { 74 } else { 76 });
        }
        74 => {
            return Some(80);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(if (l.i == (l.v28 as i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(86);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(72);
        }
        _ => None,
    }
}

// split-helper 3/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part2(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b97a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb9f10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c65340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v1070 = l.i;
            return Some(if (l.v32 == (l.v1014 as i64)) { 81 } else { 84 });
        }
        81 => {
            let _ = sub_c65340(&[l.v1106, (l.src as i64)]);
            l.v47 = ((l.v1106.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if ((l.v1106.wrapping_add(0_i64)) == -1_i64) { 82 } else { 83 });
        }
        82 => {
            l.v47 = -1_i64;
            return Some(83);
        }
        83 => {
            let _ = sub_1b97a0(&[(l.v1014 as i64), l.v32, l.v47, 4_i64, 12_i64]);
            l.v23 = ((l.v1014 as i64).wrapping_add(1_i64));
            return Some(84);
        }
        84 => {
            l.v46 = (3_i64.wrapping_mul(l.v32));
            let _ = ((l.v23.wrapping_add((l.v46.wrapping_add(2_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v23.wrapping_add((4_i64.wrapping_mul(l.v46)))), (l.dest.wrapping_add(0_i64)));
            l.v32 = (l.v32 as i64).wrapping_add(1_i64) as i64;
            return Some(68);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v48 = l.v972;
            l.v49 = (0_i64 as u64);
            return Some(if ((l.v972.wrapping_add(11376_i64)) != 0_i64) { 87 } else { 88 });
        }
        87 => {
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v49 = ((l.v972.wrapping_add(11380_i64)) as u64);
            return Some(88);
        }
        88 => {
            l.v50 = ((l.v972.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v50 as i64) <= (l.v49 as i64)) { 89 } else { 91 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            let _ = sub_172658(&[(l.v49 as i64), (l.v50 as i64), 0_i64]);
            return Some(91);
        }
        91 => {
            l.v51 = ((l.v1014 as i64) as i128);
            let _ = (0_i64, (3_i64.wrapping_mul(l.v32)));
            l.v53 = (((l.v1014 as i64).wrapping_add(1_i64)).wrapping_add((12_i64.wrapping_mul(l.v32))));
            l.v54 = ((l.v972.wrapping_add(11256_i64)).wrapping_add((296_i64.wrapping_mul((l.v49 as i64)))));
            l.v55 = ((l.v1014 as i64).wrapping_add(1_i64));
            return Some(92);
        }
        92 => {
            return Some(if (l.v54 == -1_i64) { 93 } else { 94 });
        }
        93 => {
            let _ = sub_172730(&[0_i64, 5_i64, 0_i64, l.v48, (l.v31 as i64), l.v25]);
            return Some(94);
        }
        94 => {
            l.v56 = (l.v55 as u64);
            return Some(if ((l.v54.wrapping_add(8_i64)) > (l.v56 as i64)) { 95 } else { 103 });
        }
        95 => {
            let _ = (0_i64, (l.v54.wrapping_add(7_i64)));
            return Some(if ((0_i64.wrapping_add((4_i64.wrapping_mul((l.v56 as i64))))) == (l.v55.wrapping_add(1_i64))) { 96 } else { 102 });
        }
        96 => {
            l.v57 = ((l.v54.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v57 as i64) <= (l.v56 as i64)) { 97 } else { 99 });
        }
        97 => {
            return Some(923);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = (0_i64, (l.v54.wrapping_add(4_i64)));
            l.v48 = (432_i64.wrapping_mul((l.v56 as i64)));
            return Some(if ((0_i64.wrapping_add(((432_i64.wrapping_mul((l.v56 as i64))).wrapping_add(416_i64)))) == 1_i64) { 100 } else { 101 });
        }
        100 => {
            let _ = ((((0_i64 as u64) >> 32) as i64), (sub_bb9f10(&[(l.v24 as i64)]).wrapping_shr((32_i64 as u32))));
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v55 = (l.v55 as i64).wrapping_add(3_i64);
            return Some(if (l.v55 != l.v53) { 92 } else { 104 });
        }
        104 => {
            l.v58 = l.v972;
            l.v11 = (l.v971 as u64);
            return Some(if ((l.v51 as i64) != 0_i64) { 105 } else { 106 });
        }
        105 => {
            let _ = free(&[((l.v51 as i64).wrapping_add(1_i64))]);
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = ((l.v58.wrapping_add(9312_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(9360_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(9384_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(9432_i64)), 0_i64);
            return Some(if ((l.v11 as i64) != ((0.0_f64).to_bits() as i64)) { 108 } else { 113 });
        }
        108 => {
            l.v59 = ((l.v10 as i64).wrapping_add(56_i64));
            return Some(109);
        }
        109 => {
            return Some(if ((l.v59.wrapping_sub(1_i64)) > 0_i64) { 110 } else { 111 });
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v59 = (l.v59 as i64).wrapping_add(17_i64);
            l.v11 = (l.v11 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v11 as i64) != ((0.0_f64).to_bits() as i64)) { 109 } else { 112 });
        }
        112 => {
            return Some(113);
        }
        113 => {
            let _ = ((l.v58.wrapping_add(9336_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(9528_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(9552_i64)), 0_i64);
            l.v60 = (l.v58.wrapping_add(9680_i64));
            return Some(if (l.v60 != 0_i64) { 114 } else { 128 });
        }
        114 => {
            l.v61 = (l.v58.wrapping_add(9656_i64));
            l.v62 = (l.v61.wrapping_add(1_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v61])])));
            let _ = ((l.v11 as i64), 0_i64);
            l.v64 = l.v61;
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if (0_i64 == 0_i64) { 117 } else { 119 });
        }
        117 => {
            l.si128 = (_mm_load_si128(&[l.v62]) as i128);
            l.v64 = (l.v64 as i64).wrapping_sub(48_i64);
            l.v62 = (l.v62 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.si128 as i64)]));
            return Some(116);
        }
        118 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(116);
        }
        119 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v66 = (-3_i64.wrapping_mul(0_i64));
            return Some(if (((l.v64.wrapping_add((l.v66.wrapping_sub(3_i64)))).wrapping_add(0_i64)) != 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part3(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18d620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60cae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7a1020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb40a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c17ce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1bdd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2a464 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = free(&[((l.v64.wrapping_add((l.v66.wrapping_sub(2_i64)))).wrapping_sub(1_i64))]);
            return Some(121);
        }
        121 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v60 = (l.v60 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v60 != 0_i64) { 115 } else { 122 });
        }
        122 => {
            l.v58 = l.v972;
            l.v67 = ((l.v972.wrapping_add(9664_i64)) as u64);
            return Some(if ((l.v67 as i64) != 0_i64) { 123 } else { 126 });
        }
        123 => {
            let _ = memset(&[l.v61, 255_i64, ((l.v67 as i64).wrapping_add(17_i64))]);
            l.v68 = (((((l.v67 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v67 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v67 as i64) < 8_i64) { 124 } else { 125 });
        }
        124 => {
            l.v68 = ((l.v67 as i64) as u64);
            return Some(125);
        }
        125 => {
            return Some(127);
        }
        126 => {
            l.v68 = (0_i64 as u64);
            return Some(127);
        }
        127 => {
            let _ = ((l.v972.wrapping_add(9680_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(9672_i64)), (l.v68 as i64));
            return Some(128);
        }
        128 => {
            let _ = sub_c17ce0(&[l.v58]);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v75 = (l.x.wrapping_add(16_i64));
            return Some(if (l.v75 == 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(137);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v76 = (48_i64.wrapping_mul(l.v75));
            l.v77 = (malloc(&[(48_i64.wrapping_mul(l.v75))]) as f64);
            return Some(if ((l.v77 as i64) == ((0.0_f64).to_bits() as i64)) { 132 } else { 135 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = sub_16c973(&[8_i64, l.v76]);
            return Some(134);
        }
        134 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v283 as i64), 0_i64]);
            return Some(135);
        }
        135 => {
            let _ = ((l.v11 as i64), (l.v77 as i64));
            let _ = ((l.v999.wrapping_add(0_i64)), l.v75);
            let _ = ((l.v999.wrapping_add(1_i64)), (l.v77 as i64));
            let _ = ((l.v999.wrapping_add(2_i64)), 0_i64);
            l.v78 = malloc(&[(16_i64.wrapping_mul(l.v75))]);
            return Some(if (l.v78 == 0_i64) { 136 } else { 138 });
        }
        136 => {
            let _ = ((l.v73 as i64), sub_16c973(&[4_i64, (16_i64.wrapping_mul(l.v75))]));
            return Some(137);
        }
        137 => {
            let _ = ((l.v999.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v999.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v999.wrapping_add(2_i64)), 0_i64);
            l.v78 = 0_i64;
            l.v11 = (8_i64 as u64);
            return Some(138);
        }
        138 => {
            let _ = ((l.v1009 as i64), l.v75);
            let _ = (((l.v1009 as i64).wrapping_add(1_i64)), l.v78);
            l.v1010 = 0_i64;
            let _ = ((l.v1054 as i64), 0_i64);
            let _ = (((l.v1054 as i64).wrapping_add(1_i64)), 8_i64);
            l.v1055 = (0_i64 as u64);
            return Some(if (l.v75 != 0_i64) { 139 } else { 750 });
        }
        139 => {
            l.v79 = ((l.x.wrapping_add(8_i64)) as u64);
            let _ = ((l.v80 as i64), ((l.v79 as i64).wrapping_add((1320_i64.wrapping_mul(l.v75)))));
            l.v984 = (l.v58.wrapping_add(2832_i64));
            let _ = (((l.v1053 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(3120_i64)));
            let _ = (((l.v985 as i64).wrapping_add(0_i64)), 8_i64);
            let _ = ((l.v978.wrapping_add(0_i64)), 0_i64);
            l.v81 = 0_i64;
            let _ = ((l.s.wrapping_add(0_i64)), 0_i64);
            l.v976 = ((l.v80 as i64) as f64);
            return Some(140);
        }
        140 => {
            return Some(if true { 141 } else { 749 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(if (((l.v79 as i64).wrapping_add(1313_i64)) == 12_i64) { 143 } else { 153 });
        }
        143 => {
            let _ = sub_7a1020(&[(l.src as i64), (l.v79 as i64)]);
            l.v82 = ((l.v978.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v978.wrapping_add(0_i64)) == (l.v1054 as i64)) { 144 } else { 145 });
        }
        144 => {
            let _ = sub_18d8c0(&[(l.v1054 as i64)]);
            let _ = (((l.v985 as i64).wrapping_add(0_i64)), ((l.v1054 as i64).wrapping_add(1_i64)));
            return Some(145);
        }
        145 => {
            l.v83 = (((l.v985 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((((l.v985 as i64).wrapping_add(0_i64)).wrapping_add((1328_i64.wrapping_mul((l.v82 as i64))))), (l.s.wrapping_add(0_i64)));
            let _ = memcpy(&[((l.v83 as i64).wrapping_add(((1328_i64.wrapping_mul((l.v82 as i64))).wrapping_add(8_i64)))), (l.src as i64), 1320_i64]);
            let _ = ((l.v978.wrapping_add(0_i64)), ((l.v82 as i64).wrapping_add(1_i64)));
            l.v1055 = (((l.v82 as i64).wrapping_add(1_i64)) as u64);
            l.v85 = (l.v999.wrapping_add(2_i64));
            return Some(if ((l.v999.wrapping_add(2_i64)) == (l.v999.wrapping_add(0_i64))) { 146 } else { 147 });
        }
        146 => {
            let _ = sub_18d620(&[l.v999, (l.v73 as i64), (l.v74 as i64), (l.v84 as i64)]);
            return Some(147);
        }
        147 => {
            l.v11 = ((l.v999.wrapping_add(1_i64)) as u64);
            // field: SceneSlot::generations (Vec<u32> @ +48)
            let _ = (((l.v999.wrapping_add(1_i64)).wrapping_add((48_i64.wrapping_mul(l.v85)))), -2_i64);
            l.v81 = (l.v85.wrapping_add(1_i64));
            let _ = ((l.v999.wrapping_add(2_i64)), l.v81);
            l.v86 = l.v1010;
            return Some(if (l.v1010 == (l.v1009 as i64)) { 148 } else { 149 });
        }
        148 => {
            let _ = sub_d2a464(&[(l.v1009 as i64)]);
            return Some(149);
        }
        149 => {
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((((l.v1009 as i64).wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul(l.v86)))), 0_i64);
            l.v1010 = (l.v86.wrapping_add(1_i64));
            l.v79 = ((l.v79 as i64).wrapping_add(1320_i64) as u64);
            let _ = (0_i64.wrapping_add(0_i64));
            return Some(if ((l.v79 as i64) == (l.v80 as i64)) { 150 } else { 152 });
        }
        150 => {
            return Some(751);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(142);
        }
        153 => {
            let _ = sub_60cae0(&[l.v1106, (l.v79 as i64), l.v72, (l.v73 as i64), (l.v74 as i64)]);
            l.v91 = (((l.v79 as i64).wrapping_add(1192_i64)) as u64);
            l.v92 = ((if ((l.v91 as i64) < 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v93 = ((l.v91 as i64).wrapping_sub(2_i64));
            return Some(if ((l.v92 as i64) != 0_i64) { 154 } else { 155 });
        }
        154 => {
            l.v93 = 8_i64;
            return Some(155);
        }
        155 => {
            l.v986 = l.v81;
            return Some(match l.v93 {
                0_i64 => 157, /* unrecovered variant at 0x7a7780 */
                1_i64 => 159, /* unrecovered variant at 0x7a7780 */
                2_i64 => 406, /* unrecovered variant at 0x7a7780 */
                3_i64 => 494, /* unrecovered variant at 0x7a7780 */
                4_i64 => 496, /* unrecovered variant at 0x7a7780 */
                5_i64 => 498, /* unrecovered variant at 0x7a7780 */
                6_i64 => 555, /* unrecovered variant at 0x7a7780 */
                7_i64 => 605, /* unrecovered variant at 0x7a7780 */
                8_i64 => 679, /* unrecovered variant at 0x7a7780 */
                9_i64 => 726, /* unrecovered variant at 0x7a7780 */
                10_i64 => 731, /* unrecovered variant at 0x7a7780 */
                11_i64 => 736, /* unrecovered variant at 0x7a7780 */
                12_i64 => 742, /* unrecovered variant at 0x7a7780 */
                _ => 748, /* unrecovered default arm at 0x7a7780 */
            });
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v94 = (((l.v79 as i64).wrapping_add(1200_i64)) as f64);
            let _ = ((l.v94 as i64), (l.v94 as i64));
            l.v95 = (((l.v79 as i64).wrapping_add(1208_i64)) as f32);
            l.v96 = (((l.v79 as i64).wrapping_add(1216_i64)) as f64);
            let _ = ((l.v96 as i64), (l.v96 as i64));
            l.v97 = (((l.v79 as i64).wrapping_add(1224_i64)) as f64);
            let _ = ((l.v97 as i64), (l.v97 as i64));
            l.v98 = (((l.v79 as i64).wrapping_add(1232_i64)) as f64);
            let _ = ((l.v98 as i64), (l.v98 as i64));
            l.v99 = (((l.v79 as i64).wrapping_add(1240_i64)) as f64);
            let _ = ((l.v99 as i64), (l.v99 as i64));
            let _ = sub_c1bdd0(&[(l.v1000 as i64), l.v58, ({ let _ = ((((l.v79 as i64).wrapping_add(1252_i64)).wrapping_shl((40_i64 as u32))).wrapping_add(((((l.v79 as i64).wrapping_add(1248_i64)).wrapping_shl((8_i64 as u32))).wrapping_add(1_i64)))); ({ let _ = l.v1106; ({ let _ = (l.v94 as i64); ({ let _ = (l.v95 as i64); ({ let _ = (l.v96 as i64); ({ let _ = (l.v97 as i64); ({ let _ = (l.v98 as i64); (l.v99 as i64) }) }) }) }) }) }) })]);
            return Some(608);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v255 = (((l.v79 as i64).wrapping_add(1208_i64)) as f64);
            l.v256 = (((l.v79 as i64).wrapping_add(1200_i64)) as f32);
            let _ = (((l.v1050 as i64).wrapping_add(0_i64)), (l.v256 as i64));
            l.v257 = ((l.v255 as i64) as f32);
            let _ = (((l.v1049 as i64).wrapping_add(0_i64)), (l.v257 as i64));
            l.v258 = (((l.v79 as i64).wrapping_add(1216_i64)) as f32);
            let _ = ((l.v1013 as i64), (l.v258 as i64));
            l.v259 = (((l.v79 as i64).wrapping_add(1232_i64)) as f32);
            let _ = ((l.v987 as i64), (l.v259 as i64));
            let _ = (((l.v260 as i64).wrapping_add(0_i64)), ((l.v79 as i64).wrapping_add(1240_i64)));
            let _ = (((l.v260 as i64).wrapping_add(1_i64)), ((l.v79 as i64).wrapping_add(1224_i64)));
            let _ = (l.v990, _mm_cvtpd_ps(&[(l.v260 as i64)]));
            l.v919 = ((_mm_shuffle_ps(&[l.v990, l.v990, 85_i64]).wrapping_add(0_i64)) as f32);
            let _ = ((l.v260 as i64), ((l.v79 as i64).wrapping_add(1248_i64)));
            let _ = (((l.v1048 as i64).wrapping_add(0_i64)), ((((l.v260 as i64).wrapping_add(0_i64)) as u32) as i64));
            let _ = ((l.v969.wrapping_add(0_i64)), ((l.v79 as i64).wrapping_add(1256_i64)));
            let _ = sub_bb40a0(&[(l.src as i64), l.v1106]);
            l.v982 = ((l.v11 as i64) as u64);
            l.v977 = (l.v79 as i64);
            return Some(if ((l.v1098 as i64) != 0_i64) { 160 } else { 376 });
        }
        _ => None,
    }
}

// split-helper 5/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part4(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa2470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bbbc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v261 = ((l.v1082 as i64) as u8);
            l.v262 = ((l.v1083 as i64) as f32);
            l.v1029 = ((((l.v1083 as i64) as u32) as i64) as i128);
            l.v1008 = (((((l.v1008 as i64) >> 32) << 32) | (((l.v1082 as i64) as u32) as i64)));
            return Some(if (((l.v1082 as i64) != 1_i64) || ((l.v1083 as i64) == ((0.0_f64).to_bits() as i64))) { 161 } else { 162 });
        }
        161 => {
            let _ = ((l.v979.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v979.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v979.wrapping_add(2_i64)), 0_i64);
            return Some(177);
        }
        162 => {
            let _ = (l.v991, (l.v919 as i64));
            l.v263 = (sub_1fa2470(&[(l.v919 as i64)]) as f32);
            return Some(if ((fabs(&[(l.v919 as i64)]) < ((9.9999999e14_f64).to_bits() as i64)) && (((l.v919 as i64).wrapping_sub((l.v263 as i64))) == ((0.0_f64).to_bits() as i64))) { 163 } else { 166 });
        }
        163 => {
            l.v264 = (l.v919 as i64);
            return Some(if ((l.v919 as i64) > ((9.2233715e18_f64).to_bits() as i64)) { 164 } else { 165 });
        }
        164 => {
            l.v264 = 9223372036854775807_i64;
            return Some(165);
        }
        165 => {
            let _ = ((l.dest.wrapping_add(0_i64)), l.v264);
            let _ = ((l.v1014 as i64), l.dest);
            let _ = (0_i64, 0_i64);
            return Some(167);
        }
        166 => {
            let _ = ((l.v1014 as i64), l.v991);
            let _ = (0_i64, 0_i64);
            return Some(167);
        }
        167 => {
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v1002, 0_i64, (l.v1014 as i64)]);
            let _ = ((((l.v979.wrapping_add(0_i64)) as u32) as i64), (l.v990.wrapping_add(0_i64)));
            l.v475 = (sub_1fa2470(&[l.v990]) as f32);
            return Some(if ((fabs(&[l.v990]) < ((9.9999999e14_f64).to_bits() as i64)) && ((l.v990.wrapping_sub((l.v475 as i64))) == ((0.0_f64).to_bits() as i64))) { 168 } else { 171 });
        }
        168 => {
            l.v476 = l.v990;
            return Some(if (l.v990 > ((9.2233715e18_f64).to_bits() as i64)) { 169 } else { 170 });
        }
        169 => {
            l.v476 = 9223372036854775807_i64;
            return Some(170);
        }
        170 => {
            let _ = ((l.v991.wrapping_add(0_i64)), l.v476);
            let _ = ((l.v1014 as i64), l.v991);
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.dest, 0_i64, (l.v1014 as i64)]);
            return Some(172);
        }
        171 => {
            let _ = ((l.v1014 as i64), l.v979);
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.dest, 0_i64, (l.v1014 as i64)]);
            return Some(172);
        }
        172 => {
            let _ = ((l.v1014 as i64), l.v1002);
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.dest);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v991, 0_i64, (l.v1014 as i64)]);
            return Some(if ((l.dest.wrapping_add(0_i64)) != 0_i64) { 173 } else { 174 });
        }
        173 => {
            let _ = free(&[(l.dest.wrapping_add(1_i64))]);
            return Some(174);
        }
        174 => {
            return Some(if ((l.v1002.wrapping_add(0_i64)) != 0_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = free(&[(l.v1002.wrapping_add(1_i64))]);
            return Some(176);
        }
        176 => {
            let _ = qmemcpy(&[l.v979, l.v991, 24_i64]);
            l.v261 = (l.v1008 as u8);
            l.v262 = (((l.v1029 as i64).wrapping_add(0_i64)) as f32);
            return Some(177);
        }
        177 => {
            return Some(if (((if ((l.v262 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & (l.v261 as i64)) != 0_i64) { 178 } else { 184 });
        }
        178 => {
            let _ = (l.v1002, (l.v262 as i64));
            l.v477 = (sub_1fa2470(&[(l.v262 as i64)]) as f32);
            return Some(if ((fabs(&[((l.v1029 as i64).wrapping_add(0_i64))]) < ((9.9999999e14_f64).to_bits() as i64)) && ((((l.v1029 as i64).wrapping_add(0_i64)).wrapping_sub((l.v477 as i64))) == ((0.0_f64).to_bits() as i64))) { 179 } else { 182 });
        }
        179 => {
            l.v478 = ((l.v1029 as i64).wrapping_add(0_i64));
            return Some(if (((l.v1029 as i64).wrapping_add(0_i64)) > ((9.2233715e18_f64).to_bits() as i64)) { 180 } else { 181 });
        }
        180 => {
            l.v478 = 9223372036854775807_i64;
            return Some(181);
        }
        181 => {
            let _ = ((l.dest.wrapping_add(0_i64)), l.v478);
            let _ = ((l.v1014 as i64), l.dest);
            let _ = (0_i64, 0_i64);
            return Some(183);
        }
        182 => {
            let _ = ((l.v1014 as i64), l.v1002);
            let _ = (0_i64, 0_i64);
            return Some(183);
        }
        183 => {
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v991, 0_i64, (l.v1014 as i64)]);
            return Some(189);
        }
        184 => {
            l.v480 = malloc(&[1_i64]);
            return Some(if (l.v480 == 0_i64) { 185 } else { 188 });
        }
        185 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            return Some(186);
        }
        186 => {
            let _ = sub_16c973(&[1_i64, 2_i64]);
            return Some(187);
        }
        187 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v566 as i64), 0_i64]);
            return Some(188);
        }
        188 => {
            let _ = (l.v480, 115_i64);
            let _ = ((l.v991.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v991.wrapping_add(1_i64)), l.v480);
            let _ = ((l.v991.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(189);
        }
        189 => {
            let _ = sub_bbbc10(&[l.v1002, (l.v1079 as i64), 0_i64, 1_i64]);
            l.v1030 = (((((l.v1030 as i64) >> 32) << 32) | (((l.v1084 as i64) as u32) as i64)));
            l.v1060 = ((((l.v1085 as i64) as u32) as i64) as i128);
            return Some(if (((l.v1084 as i64) != 1_i64) || ((l.v1085 as i64) == ((0.0_f64).to_bits() as i64))) { 190 } else { 194 });
        }
        190 => {
            l.v484 = malloc(&[2_i64]);
            return Some(if (l.v484 == 0_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(186);
        }
        192 => {
            return Some(193);
        }
        193 => {
            let _ = (l.v484, 28019_i64);
            let _ = ((l.dest.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.dest.wrapping_add(1_i64)), l.v484);
            let _ = ((l.dest.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            return Some(200);
        }
        194 => {
            let _ = (l.s1, (l.v1085 as i64));
            l.v481 = (sub_1fa2470(&[(l.v1085 as i64)]) as f32);
            return Some(if ((fabs(&[((l.v1060 as i64).wrapping_add(0_i64))]) < ((9.9999999e14_f64).to_bits() as i64)) && ((((l.v1060 as i64).wrapping_add(0_i64)).wrapping_sub((l.v481 as i64))) == ((0.0_f64).to_bits() as i64))) { 195 } else { 198 });
        }
        195 => {
            l.v482 = ((l.v1060 as i64).wrapping_add(0_i64));
            return Some(if (((l.v1060 as i64).wrapping_add(0_i64)) > ((9.2233715e18_f64).to_bits() as i64)) { 196 } else { 197 });
        }
        196 => {
            l.v482 = 9223372036854775807_i64;
            return Some(197);
        }
        197 => {
            let _ = ((l.v980.wrapping_add(0_i64)), l.v482);
            let _ = ((l.v1014 as i64), l.v980);
            let _ = (0_i64, 0_i64);
            return Some(199);
        }
        198 => {
            let _ = ((l.v1014 as i64), l.s1);
            let _ = (0_i64, 0_i64);
            return Some(199);
        }
        199 => {
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.dest, 0_i64, (l.v1014 as i64)]);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part5(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1f540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = ((l.v1014 as i64), l.v979);
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v991);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v1002);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            l.v1016 = l.dest;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v980, 0_i64, (l.v1014 as i64)]);
            return Some(if ((l.dest.wrapping_add(0_i64)) != 0_i64) { 201 } else { 202 });
        }
        201 => {
            let _ = free(&[(l.dest.wrapping_add(1_i64))]);
            return Some(202);
        }
        202 => {
            return Some(if ((l.v1002.wrapping_add(0_i64)) != 0_i64) { 203 } else { 204 });
        }
        203 => {
            let _ = free(&[(l.v1002.wrapping_add(1_i64))]);
            return Some(204);
        }
        204 => {
            return Some(if ((l.v991.wrapping_add(0_i64)) != 0_i64) { 205 } else { 206 });
        }
        205 => {
            let _ = free(&[(l.v991.wrapping_add(1_i64))]);
            return Some(206);
        }
        206 => {
            return Some(if ((l.v979.wrapping_add(0_i64)) != 0_i64) { 207 } else { 208 });
        }
        207 => {
            let _ = free(&[(l.v979.wrapping_add(1_i64))]);
            return Some(208);
        }
        208 => {
            let _ = (l.s1, _mm_loadu_si128(&[l.v980]));
            l.n = ((l.v981 as i64) as u64);
            return Some(if ((l.v58.wrapping_add(3144_i64)) != 0_i64) { 209 } else { 235 });
        }
        209 => {
            l.v485 = l.v972;
            l.v486 = (l.s1.wrapping_add(1_i64));
            l.v487 = ((l.n as i64) as u64);
            l.v488 = (sub_a15f70(&[(l.v972.wrapping_add(3152_i64)), (l.v972.wrapping_add(3160_i64)), (l.s1.wrapping_add(1_i64)), (l.n as i64)]) as u64);
            let _ = (0_i64, ((l.v488 as i64).wrapping_shr((57_i64 as u32))));
            l.v490 = (l.v485.wrapping_add(3120_i64));
            l.v491 = (l.v485.wrapping_add(3128_i64));
            l.v492 = (_mm_cvtsi32_si128(&[((l.v488 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v493 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v492 as i64), (l.v492 as i64)]), 0_i64]), 68_i64]) as i128);
            l.j = 0_i64;
            return Some(210);
        }
        210 => {
            return Some(if true { 211 } else { 220 });
        }
        211 => {
            l.v495 = ((l.v491 & (l.v488 as i64)) as u64);
            l.v496 = (_mm_loadu_si128(&[(l.v490.wrapping_add((l.v495 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v496 as i64), (l.v493 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 213 } else { 215 });
        }
        212 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(210);
        }
        213 => {
            return Some(220);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v496 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(236);
        }
        218 => {
            return Some(219);
        }
        219 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v488 = ((l.j.wrapping_add(((l.v495 as i64).wrapping_add(16_i64)))) as u64);
            return Some(210);
        }
        220 => {
            l.v926 = ((l.v495 as i64) as u64);
            let _ = (l.v969, (l.v493 as i64));
            l.v949 = l.j;
            let _ = (l.v973, (l.v496 as i64));
            return Some(221);
        }
        221 => {
            return Some(if true { 222 } else { 229 });
        }
        222 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v491 & ((l.v495 as i64).wrapping_add(0_i64))))));
            l.v498 = (l.v490.wrapping_sub(0_i64));
            return Some(if (((l.v487 as i64) == (l.v490.wrapping_sub((0_i64.wrapping_sub(16_i64))))) && (bcmp(&[l.v486, (l.v498.wrapping_sub(24_i64)), (l.v487 as i64)]) == 0_i64)) { 223 } else { 225 });
        }
        223 => {
            return Some(229);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v503 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v503 = ((((((l.v503 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v752 = ((if ((l.v503 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v503 as i64));
            l.v495 = ((l.v926 as i64) as u64);
            l.v493 = (_mm_load_si128(&[l.v969]) as i128);
            l.j = l.v949;
            l.v496 = (_mm_load_si128(&[l.v973]) as i128);
            return Some(if ((l.v752 as i64) != 0_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(216);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(221);
        }
        229 => {
            return Some(if (_InterlockedIncrement64(&[(l.v498.wrapping_sub(8_i64))]) <= 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(323);
        }
        231 => {
            return Some(232);
        }
        232 => {
            l.v306 = (l.v498.wrapping_sub(8_i64));
            l.v58 = l.v972;
            return Some(if ((l.s1.wrapping_add(0_i64)) != 0_i64) { 233 } else { 234 });
        }
        233 => {
            let _ = free(&[l.v486]);
            return Some(234);
        }
        234 => {
            return Some(327);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(if ((l.v1079 as i64) == 0_i64) { 237 } else { 238 });
        }
        237 => {
            l.v1079 = (1_i64 as i32);
            l.v1080 = 4575657222473777152_i64;
            l.v1081 = (1065353216_i64 as i32);
            return Some(238);
        }
        238 => {
            l.v1059 = ((l.v1081 as i64) as i32);
            l.v1058 = l.v1080;
            let _ = (l.v991, 0_i64);
            let _ = _mm_storel_ps(&[(l.v991.wrapping_add(2_i64)), 1065353216_i64]);
            l.v992 = (1065353216_i64 as i32);
            l.v993 = (0_i64 as i128);
            l.v994 = (0_i64 as i128);
            let _ = _mm_storel_ps(&[l.v995, 1065353216_i64]);
            l.v996 = (1065353216_i64 as i32);
            let _ = ((l.v980.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v980.wrapping_add(1_i64)), 0_i64);
            l.v981 = (0_i64 as u64);
            let _ = ((l.v979.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v979.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v979.wrapping_add(2_i64)), 0_i64);
            let _ = sub_c1f540(&[l.v991, 2_i64, 0_i64, 1_i64, l.v980, l.v979]);
            let _ = sub_c1f540(&[l.v991, 4_i64, 3_i64, 5_i64, l.v980, l.v979]);
            l.v504 = (l.v980.wrapping_add(0_i64));
            l.v505 = (l.v981 as i64);
            l.v14 = ((12_i64.wrapping_mul((l.v981 as i64))) as u64);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            l.v506 = (l.v996 as i64);
            l.v507 = 0_i64;
            l.v508 = (1065353216_i64 as i128);
            let _ = ((l.v975 as i64), (12_i64.wrapping_mul((l.v981 as i64))));
            return Some(239);
        }
        239 => {
            l.v510 = l.a1;
            return Some(if (l.v507 == 144_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part6(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1936e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v510 = 2_i64;
            return Some(241);
        }
        241 => {
            l.v511 = ((l.v506.wrapping_sub(11_i64)) as i128);
            l.v512 = ((l.v506.wrapping_sub(9_i64)) as f32);
            return Some(if (l.v505 == l.v504) { 242 } else { 243 });
        }
        242 => {
            l.v545 = (l.a1 as i32);
            l.v951 = ((l.v506.wrapping_sub(9_i64)) as f32);
            l.v974 = ((l.v506.wrapping_sub(11_i64)) as i128);
            let _ = sub_1936e0(&[l.v980]);
            l.v511 = ((l.v974 as i64) as i128);
            l.v512 = ((l.v951 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | (((l.v545 as i64) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v504 = (l.v980.wrapping_add(0_i64));
            return Some(243);
        }
        243 => {
            l.v513 = (l.v980.wrapping_add(1_i64));
            l.v514 = ((l.v980.wrapping_add(1_i64)).wrapping_add((l.v14 as i64)));
            let _ = _mm_storel_ps(&[((l.v980.wrapping_add(1_i64)).wrapping_add(((l.v14 as i64).wrapping_add(l.v507)))), (l.v511 as i64)]);
            let _ = ((l.v514.wrapping_add((l.v507.wrapping_add(8_i64)))), (l.v512 as i64));
            l.v515 = (l.v505.wrapping_add(1_i64));
            l.v981 = (l.v515 as u64);
            l.v516 = (3_i64.wrapping_mul(l.v510));
            l.v517 = ((l.v991.wrapping_add((4_i64.wrapping_mul(l.v516)))) as i128);
            l.v518 = (((l.v991.wrapping_add(1_i64)).wrapping_add(l.v516)) as f32);
            return Some(if (l.v515 == l.v504) { 244 } else { 245 });
        }
        244 => {
            l.v546 = (l.a1 as i32);
            let _ = (l.v969, (l.v991.wrapping_add((4_i64.wrapping_mul(l.v516)))));
            l.v952 = ((l.v512 as i64) as f32);
            let _ = (l.v973, (l.v518 as i64));
            l.v974 = ((l.v511 as i64) as i128);
            let _ = sub_1936e0(&[l.v980]);
            l.v511 = ((l.v974 as i64) as i128);
            l.v518 = (l.v973 as f32);
            l.v512 = ((l.v952 as i64) as f32);
            l.v517 = (l.v969 as i128);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | (((l.v546 as i64) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v504 = (l.v980.wrapping_add(0_i64));
            l.v513 = (l.v980.wrapping_add(1_i64));
            return Some(245);
        }
        245 => {
            let _ = _mm_storel_ps(&[(l.v513.wrapping_add(((l.v14 as i64).wrapping_add((12_i64.wrapping_add(l.v507)))))), (l.v517 as i64)]);
            // field: MeshIn::flags (u32 @ +20)
            let _ = ((l.v513.wrapping_add(((l.v14 as i64).wrapping_add((20_i64.wrapping_add(l.v507)))))), (l.v518 as i64));
            l.v519 = ((l.v515.wrapping_add(1_i64)) as u64);
            l.v981 = ((l.v519 as i64) as u64);
            l.v520 = ((l.v506.wrapping_sub(2_i64)) as f32);
            l.v521 = ((l.v506.wrapping_sub(1_i64)) as f32);
            l.v522 = (l.v506 as f32);
            return Some(if ((l.v519 as i64) == l.v504) { 246 } else { 247 });
        }
        246 => {
            l.v547 = (l.a1 as i32);
            l.v928 = ((l.v506.wrapping_sub(2_i64)) as f32);
            let _ = (l.v969, (l.v517 as i64));
            l.v953 = ((l.v512 as i64) as f32);
            let _ = (l.v973, (l.v518 as i64));
            l.v974 = ((l.v511 as i64) as i128);
            let _ = (l.v971, (l.v522 as i64));
            let _ = sub_1936e0(&[l.v980]);
            l.v522 = (l.v971 as f32);
            l.v511 = ((l.v974 as i64) as i128);
            l.v518 = (l.v973 as f32);
            l.v512 = ((l.v953 as i64) as f32);
            l.v517 = (l.v969 as i128);
            l.v520 = ((l.v928 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | (((l.v547 as i64) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v513 = (l.v980.wrapping_add(1_i64));
            return Some(247);
        }
        247 => {
            l.v523 = (l.v513.wrapping_add((l.v14 as i64)));
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = ((l.v523.wrapping_add((l.v507.wrapping_add(24_i64)))), (l.v520 as i64));
            let _ = ((l.v523.wrapping_add((l.v507.wrapping_add(28_i64)))), (l.v521 as i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = ((l.v523.wrapping_add((l.v507.wrapping_add(32_i64)))), (l.v522 as i64));
            l.v524 = ((l.v519 as i64).wrapping_add(1_i64));
            l.v981 = (l.v524 as u64);
            l.v504 = (l.v980.wrapping_add(0_i64));
            return Some(if (l.v524 == (l.v980.wrapping_add(0_i64))) { 248 } else { 249 });
        }
        248 => {
            l.v548 = (l.a1 as i32);
            l.v929 = ((l.v520 as i64) as f32);
            let _ = (l.v969, (l.v517 as i64));
            l.v954 = ((l.v512 as i64) as f32);
            let _ = (l.v973, (l.v518 as i64));
            l.v974 = ((l.v511 as i64) as i128);
            let _ = (l.v971, (l.v522 as i64));
            let _ = sub_1936e0(&[l.v980]);
            l.v522 = (l.v971 as f32);
            l.v511 = ((l.v974 as i64) as i128);
            l.v518 = (l.v973 as f32);
            l.v512 = ((l.v954 as i64) as f32);
            l.v517 = (l.v969 as i128);
            l.v520 = ((l.v929 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | (((l.v548 as i64) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v504 = (l.v980.wrapping_add(0_i64));
            return Some(249);
        }
        249 => {
            l.v525 = (l.v991.wrapping_add((4_i64.wrapping_mul(l.v516))));
            l.v526 = (l.v980.wrapping_add(1_i64));
            l.v527 = ((l.v980.wrapping_add(1_i64)).wrapping_add((l.v14 as i64)));
            // field: MeshOut::flags (u32 @ +36)
            let _ = _mm_storel_ps(&[((l.v980.wrapping_add(1_i64)).wrapping_add(((l.v14 as i64).wrapping_add((l.v507.wrapping_add(36_i64)))))), (l.v517 as i64)]);
            // field: CSurf::has_normal (bool @ +44)
            let _ = ((l.v527.wrapping_add((l.v507.wrapping_add(44_i64)))), (l.v518 as i64));
            l.v528 = (l.v524.wrapping_add(1_i64));
            l.v981 = (l.v528 as u64);
            l.v529 = ((l.v525.wrapping_add(9_i64)) as i32);
            l.v530 = ((l.v525.wrapping_add(10_i64)) as i32);
            l.v531 = ((l.v525.wrapping_add(11_i64)) as f32);
            return Some(if (l.v528 == l.v504) { 250 } else { 251 });
        }
        250 => {
            let _ = (((l.v988 as i64).wrapping_add(0_i64)), l.a1);
            l.v930 = ((l.v520 as i64) as f32);
            let _ = (l.v969, (l.v517 as i64));
            l.v955 = ((l.v512 as i64) as f32);
            let _ = (l.v973, (l.v518 as i64));
            l.v974 = ((l.v511 as i64) as i128);
            let _ = (l.v971, (l.v522 as i64));
            let _ = ((l.v970 as i64), (l.v531 as i64));
            l.v549 = ((l.v529 as i64) as i32);
            let _ = sub_1936e0(&[l.v980]);
            l.v529 = ((l.v549 as i64) as i32);
            l.v531 = ((l.v970 as i64) as f32);
            l.v522 = (l.v971 as f32);
            l.v511 = ((l.v974 as i64) as i128);
            l.v518 = (l.v973 as f32);
            l.v512 = ((l.v955 as i64) as f32);
            l.v517 = (l.v969 as i128);
            l.v520 = ((l.v930 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | ((((l.v988 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v504 = (l.v980.wrapping_add(0_i64));
            l.v526 = (l.v980.wrapping_add(1_i64));
            return Some(251);
        }
        251 => {
            l.v532 = (l.v526.wrapping_add((l.v14 as i64)));
            // field: SceneSlot::generations (Vec<u32> @ +48)
            let _ = ((l.v532.wrapping_add((l.v507.wrapping_add(48_i64)))), (l.v529 as i64));
            // field: PVOut::mode (f32 @ +52)
            let _ = ((l.v532.wrapping_add((l.v507.wrapping_add(52_i64)))), (l.v530 as i64));
            let _ = ((l.v532.wrapping_add((l.v507.wrapping_add(56_i64)))), (l.v531 as i64));
            l.v533 = (l.v528.wrapping_add(1_i64));
            l.v981 = (l.v533 as u64);
            return Some(if (l.v533 == l.v504) { 252 } else { 253 });
        }
        252 => {
            let _ = (((l.v988 as i64).wrapping_add(0_i64)), l.a1);
            l.v931 = ((l.v520 as i64) as f32);
            let _ = (l.v969, (l.v517 as i64));
            l.v956 = ((l.v512 as i64) as f32);
            let _ = (l.v973, (l.v518 as i64));
            l.v974 = ((l.v511 as i64) as i128);
            let _ = (l.v971, (l.v522 as i64));
            let _ = ((l.v970 as i64), (l.v531 as i64));
            l.v550 = ((l.v529 as i64) as i32);
            let _ = sub_1936e0(&[l.v980]);
            l.v529 = ((l.v550 as i64) as i32);
            l.v531 = ((l.v970 as i64) as f32);
            l.v522 = (l.v971 as f32);
            l.v511 = ((l.v974 as i64) as i128);
            l.v518 = (l.v973 as f32);
            l.v512 = ((l.v956 as i64) as f32);
            l.v517 = (l.v969 as i128);
            l.v520 = ((l.v931 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | ((((l.v988 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v504 = (l.v980.wrapping_add(0_i64));
            l.v526 = (l.v980.wrapping_add(1_i64));
            return Some(253);
        }
        253 => {
            l.v534 = (l.v526.wrapping_add((l.v14 as i64)));
            let _ = ((l.v534.wrapping_add((l.v507.wrapping_add(60_i64)))), (l.v520 as i64));
            // field: Material::specular ([f32; 4] @ +64)
            let _ = ((l.v534.wrapping_add((l.v507.wrapping_add(64_i64)))), (l.v521 as i64));
            // field: Pulled::idx (u32 @ +68)
            let _ = ((l.v534.wrapping_add((l.v507.wrapping_add(68_i64)))), (l.v522 as i64));
            l.v505 = (l.v533.wrapping_add(1_i64));
            l.v981 = (l.v505 as u64);
            l.v535 = (_mm_shuffle_ps(&[(l.v517 as i64), (l.v517 as i64), 85_i64]) as i128);
            l.v536 = (_mm_shuffle_ps(&[(l.v511 as i64), (l.v511 as i64), 85_i64]) as i128);
            return Some(if (fabs(&[(((l.v511 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v517 as i64).wrapping_add(0_i64))))]) <= fabs(&[(((l.v536 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v535 as i64).wrapping_add(0_i64))))])) { 254 } else { 255 });
        }
        254 => {
            l.v511 = ((l.v536 as i64) as i128);
            l.v517 = ((l.v535 as i64) as i128);
            l.v529 = ((l.v530 as i64) as i32);
            l.v520 = ((l.v521 as i64) as f32);
            return Some(255);
        }
        255 => {
            l.v537 = (l.v979.wrapping_add(0_i64));
            l.v538 = (l.v979.wrapping_add(2_i64));
            return Some(if ((l.v979.wrapping_add(2_i64)) == (l.v979.wrapping_add(0_i64))) { 256 } else { 257 });
        }
        256 => {
            let _ = (((l.v988 as i64).wrapping_add(0_i64)), l.a1);
            l.v932 = ((l.v520 as i64) as f32);
            let _ = (l.v969, (l.v517 as i64));
            l.v957 = ((l.v512 as i64) as f32);
            let _ = (l.v973, (l.v518 as i64));
            l.v974 = ((l.v511 as i64) as i128);
            let _ = (l.v971, (l.v522 as i64));
            let _ = ((l.v970 as i64), (l.v531 as i64));
            l.v551 = ((l.v529 as i64) as i32);
            let _ = sub_193590(&[l.v979]);
            l.v529 = ((l.v551 as i64) as i32);
            l.v531 = ((l.v970 as i64) as f32);
            l.v522 = (l.v971 as f32);
            let _ = (((l.v511 as i64).wrapping_add(0_i64)), ((l.v974 as i64).wrapping_add(0_i64)));
            l.v518 = (l.v973 as f32);
            l.v512 = ((l.v957 as i64) as f32);
            l.v517 = (l.v969 as i128);
            l.v520 = ((l.v932 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | ((((l.v988 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v537 = (l.v979.wrapping_add(0_i64));
            return Some(257);
        }
        257 => {
            l.v539 = (l.v979.wrapping_add(1_i64));
            let _ = (((l.v979.wrapping_add(1_i64)).wrapping_add((2_i64.wrapping_mul(l.v538)))), ((l.v511 as i64).wrapping_add(0_i64)));
            let _ = ((l.v539.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(1_i64)))), ((l.v508 as i64).wrapping_sub((l.v512 as i64))));
            let _ = ((l.v979.wrapping_add(2_i64)), (l.v538.wrapping_add(1_i64)));
            return Some(if ((l.v538.wrapping_add(1_i64)) == l.v537) { 258 } else { 259 });
        }
        258 => {
            let _ = (((l.v988 as i64).wrapping_add(0_i64)), l.a1);
            l.v933 = ((l.v520 as i64) as f32);
            let _ = (l.v969, (l.v517 as i64));
            let _ = (l.v973, (l.v518 as i64));
            let _ = (l.v971, (l.v522 as i64));
            let _ = ((l.v970 as i64), (l.v531 as i64));
            l.v552 = ((l.v529 as i64) as i32);
            let _ = sub_193590(&[l.v979]);
            l.v529 = ((l.v552 as i64) as i32);
            l.v531 = ((l.v970 as i64) as f32);
            l.v522 = (l.v971 as f32);
            l.v518 = (l.v973 as f32);
            l.v517 = (l.v969 as i128);
            l.v520 = ((l.v933 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | ((((l.v988 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v537 = (l.v979.wrapping_add(0_i64));
            l.v539 = (l.v979.wrapping_add(1_i64));
            return Some(259);
        }
        259 => {
            l.v540 = ((l.v508 as i64) as i128);
            let _ = ((l.v540 as i64), ((l.v508 as i64).wrapping_sub((l.v518 as i64))));
            let _ = ((l.v539.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(2_i64)))), ((l.v517 as i64).wrapping_add(0_i64)));
            let _ = ((l.v539.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(3_i64)))), ((l.v508 as i64).wrapping_sub((l.v518 as i64))));
            let _ = ((l.v979.wrapping_add(2_i64)), (l.v538.wrapping_add(2_i64)));
            return Some(if ((l.v538.wrapping_add(2_i64)) == l.v537) { 260 } else { 261 });
        }
        260 => {
            l.v553 = (l.a1 as i32);
            l.v934 = ((l.v520 as i64) as f32);
            let _ = (l.v969, (l.v517 as i64));
            let _ = (l.v971, (l.v522 as i64));
            let _ = ((l.v970 as i64), (l.v531 as i64));
            let _ = ((((l.v973.wrapping_add(0_i64)) as u32) as i64), (l.v529 as i64));
            l.v974 = ((l.v540 as i64) as i128);
            let _ = sub_193590(&[l.v979]);
            l.v540 = ((l.v974 as i64) as i128);
            l.v529 = ((l.v973.wrapping_add(0_i64)) as i32);
            l.v531 = ((l.v970 as i64) as f32);
            l.v522 = (l.v971 as f32);
            l.v517 = (l.v969 as i128);
            l.v520 = ((l.v934 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | (((l.v553 as i64) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v539 = (l.v979.wrapping_add(1_i64));
            return Some(261);
        }
        261 => {
            l.v541 = (((l.v508 as i64).wrapping_sub((l.v522 as i64))) as f32);
            let _ = ((l.v539.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(4_i64)))), (l.v520 as i64));
            let _ = ((l.v539.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(5_i64)))), ((l.v508 as i64).wrapping_sub((l.v522 as i64))));
            let _ = ((l.v979.wrapping_add(2_i64)), (l.v538.wrapping_add(3_i64)));
            l.v542 = (l.v979.wrapping_add(0_i64));
            return Some(if ((l.v538.wrapping_add(3_i64)) == (l.v979.wrapping_add(0_i64))) { 262 } else { 263 });
        }
        262 => {
            let _ = (((l.v988 as i64).wrapping_add(0_i64)), l.a1);
            l.v935 = ((l.v520 as i64) as f32);
            let _ = (l.v969, (l.v517 as i64));
            let _ = ((l.v970 as i64), (l.v531 as i64));
            l.v554 = ((l.v529 as i64) as i32);
            l.v958 = (((l.v508 as i64).wrapping_sub((l.v522 as i64))) as f32);
            l.v974 = ((l.v540 as i64) as i128);
            let _ = sub_193590(&[l.v979]);
            l.v540 = ((((((l.v540 as i64) >> 32) << 32) | ((((l.v974 as i64).wrapping_add(0_i64)) as u32) as i64))) as i128);
            l.v541 = ((l.v958 as i64) as f32);
            l.v529 = ((l.v554 as i64) as i32);
            l.v531 = ((l.v970 as i64) as f32);
            let _ = (((l.v517 as i64).wrapping_add(0_i64)), (l.v969.wrapping_add(0_i64)));
            l.v520 = ((l.v935 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | ((((l.v988 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v542 = (l.v979.wrapping_add(0_i64));
            return Some(263);
        }
        263 => {
            l.v543 = (l.v979.wrapping_add(1_i64));
            let _ = (((l.v979.wrapping_add(1_i64)).wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(6_i64)))), ((l.v517 as i64).wrapping_add(0_i64)));
            let _ = ((l.v543.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(7_i64)))), (l.v540 as i64));
            let _ = ((l.v979.wrapping_add(2_i64)), (l.v538.wrapping_add(4_i64)));
            return Some(if ((l.v538.wrapping_add(4_i64)) == l.v542) { 264 } else { 265 });
        }
        264 => {
            l.v555 = (l.a1 as i32);
            l.v936 = ((l.v520 as i64) as f32);
            let _ = ((l.v970 as i64), (l.v531 as i64));
            let _ = ((((l.v973.wrapping_add(0_i64)) as u32) as i64), (l.v529 as i64));
            l.v959 = ((l.v541 as i64) as f32);
            let _ = sub_193590(&[l.v979]);
            l.v541 = ((l.v959 as i64) as f32);
            l.v529 = ((l.v973.wrapping_add(0_i64)) as i32);
            l.v531 = ((l.v970 as i64) as f32);
            l.v520 = ((l.v936 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | (((l.v555 as i64) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v542 = (l.v979.wrapping_add(0_i64));
            l.v543 = (l.v979.wrapping_add(1_i64));
            return Some(265);
        }
        265 => {
            let _ = ((l.v543.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(8_i64)))), (l.v529 as i64));
            let _ = ((l.v543.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(9_i64)))), ((l.v508 as i64).wrapping_sub((l.v531 as i64))));
            l.v13 = ((l.v538.wrapping_add(5_i64)) as u64);
            let _ = ((l.v979.wrapping_add(2_i64)), (l.v538.wrapping_add(5_i64)));
            return Some(if ((l.v538.wrapping_add(5_i64)) == l.v542) { 266 } else { 267 });
        }
        266 => {
            l.v544 = (l.a1 as i32);
            l.v927 = ((l.v520 as i64) as f32);
            l.v950 = ((l.v541 as i64) as f32);
            let _ = sub_193590(&[l.v979]);
            l.v541 = ((l.v950 as i64) as f32);
            l.v520 = ((l.v927 as i64) as f32);
            l.a1 = (((((l.a1 as i64) >> 32) << 32) | (((l.v544 as i64) as u32) as i64)));
            l.v14 = ((l.v975 as i64) as u64);
            l.v508 = (1065353216_i64 as i128);
            l.v543 = (l.v979.wrapping_add(1_i64));
            return Some(267);
        }
        267 => {
            let _ = ((l.v543.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(10_i64)))), (l.v520 as i64));
            let _ = ((l.v543.wrapping_add(((2_i64.wrapping_mul(l.v538)).wrapping_add(11_i64)))), (l.v541 as i64));
            l.v509 = (l.v538.wrapping_add(6_i64));
            let _ = ((l.v979.wrapping_add(2_i64)), l.v509);
            l.v507 = (l.v507 as i64).wrapping_add(72_i64);
            l.a1 = (l.a1.wrapping_sub(1_i64));
            l.v506 = (l.v506 as i64).wrapping_sub(3_i64);
            return Some(if (l.v507 != 216_i64) { 239 } else { 268 });
        }
        268 => {
            l.v556 = ((l.v981 as i64) as u64);
            return Some(if (l.v509 < (l.v981 as i64)) { 269 } else { 270 });
        }
        269 => {
            l.v556 = (l.v509 as u64);
            return Some(270);
        }
        270 => {
            return Some(if ((l.v556 as i64) >= 192153584101141163_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(897);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v557 = (l.v980.wrapping_add(1_i64));
            l.v558 = (l.v979.wrapping_add(1_i64));
            l.v21 = ((48_i64.wrapping_mul((l.v556 as i64))) as u64);
            return Some(if ((48_i64.wrapping_mul((l.v556 as i64))) != 0_i64) { 274 } else { 278 });
        }
        274 => {
            l.v559 = malloc(&[(48_i64.wrapping_mul((l.v556 as i64)))]);
            l.v560 = ((l.v556 as i64) as u64);
            l.v58 = l.v972;
            l.v561 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if (l.v559 == 0_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(25);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(279);
        }
        278 => {
            l.v559 = 0_i64;
            l.v560 = (0_i64 as u64);
            l.v58 = l.v972;
            l.v561 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(279);
        }
        279 => {
            return Some(if ((l.v556 as i64) != 0_i64) { 280 } else { 283 });
        }
        _ => None,
    }
}

// split-helper 8/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part7(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bdc280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c14ca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v569 = (l.v559.wrapping_add(32_i64));
            l.v570 = 0_i64;
            l.v571 = 0_i64;
            return Some(281);
        }
        281 => {
            l.v572 = (l.v558.wrapping_add(0_i64));
            let _ = ((l.v569.wrapping_add(((4_i64.wrapping_mul(l.v570)).wrapping_sub(24_i64)))), (l.v557.wrapping_add((l.v570.wrapping_add(8_i64)))));
            let _ = ((l.v559.wrapping_add((4_i64.wrapping_mul(l.v570)))), (l.v557.wrapping_add(l.v570)));
            let _ = ((l.v569.wrapping_add(((4_i64.wrapping_mul(l.v570)).wrapping_sub(20_i64)))), 0_i64);
            let _ = ((l.v569.wrapping_add(((4_i64.wrapping_mul(l.v570)).wrapping_sub(12_i64)))), 1065353216_i64);
            let _ = ((l.v569.wrapping_add(((4_i64.wrapping_mul(l.v570)).wrapping_sub(8_i64)))), l.v572);
            let _ = ((l.v569.wrapping_add((4_i64.wrapping_mul(l.v570)))), (l.v561 as i64));
            l.v570 = (l.v570 as i64).wrapping_add(12_i64);
            return Some(if ((l.v556 as i64) != l.v571) { 281 } else { 282 });
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v1020 = ((l.v560 as i64) as u64);
            l.v937 = l.v559;
            l.v1021 = l.v559;
            l.v1022 = ((l.v556 as i64) as u64);
            let _ = ((l.v1023 as i64), 0_i64);
            let _ = (((l.v1023 as i64).wrapping_add(1_i64)), 4_i64);
            l.v1024 = (0_i64 as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v1018 = -1_i64;
            let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
            l.v1026 = (0_i64 as i128);
            let _ = (((l.v1028 as i64).wrapping_add(0_i64)), 0_i64);
            l.v1019 = -1_i64;
            l.v1027 = (8_i64 as i128);
            let _ = (((l.v1028 as i64).wrapping_add(4_i64)), 0_i64);
            let _ = sub_c14ca0(&[(l.v1014 as i64)]);
            let _ = memcpy(&[l.dest, (l.v1014 as i64), 240_i64]);
            let _ = (l.v1002, (l.v1023 as i64));
            l.v1003 = ((l.v1024 as i64) as i128);
            let _ = (0_i64, 0_i64);
            l.v1005 = ((l.v1026 as i64) as i128);
            l.v1006 = ((l.v1027 as i64) as i128);
            l.v1007 = ((l.v1028 as i64) as i128);
            return Some(if ((l.v979.wrapping_add(0_i64)) != 0_i64) { 284 } else { 285 });
        }
        284 => {
            let _ = free(&[l.v558]);
            return Some(285);
        }
        285 => {
            return Some(if ((l.v980.wrapping_add(0_i64)) != 0_i64) { 286 } else { 287 });
        }
        286 => {
            let _ = free(&[l.v557]);
            return Some(287);
        }
        287 => {
            return Some(if ((l.v556 as i64) != 0_i64) { 288 } else { 317 });
        }
        288 => {
            l.v573 = (((l.v21 as i64).wrapping_sub(48_i64)) as u64);
            l.v574 = (((-6148914691236517205_i64.wrapping_mul(((l.v21 as i64).wrapping_sub(48_i64)))).wrapping_shr((64_i64 as u32))) as u64);
            l.v575 = l.v937;
            return Some(if (((l.v574 as i64) & 32_i64) == 0_i64) { 289 } else { 290 });
        }
        289 => {
            l.v575 = (l.v937.wrapping_add(6_i64));
            let _ = _mm_storel_ps(&[l.v937, _mm_add_ps(&[l.v937, 0_i64])]);
            let _ = ((l.v937.wrapping_add(2_i64)), ((l.v937.wrapping_add(2_i64)).wrapping_add(((-0.5_f64).to_bits() as i64))));
            return Some(290);
        }
        290 => {
            l.v576 = (l.v937.wrapping_add((l.v21 as i64)));
            return Some(if ((l.v573 as i64) >= 48_i64) { 291 } else { 294 });
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v577 = ((l.v575.wrapping_add(6_i64)) as i128);
            let _ = _mm_storel_ps(&[l.v575, _mm_add_ps(&[l.v575, 0_i64])]);
            let _ = ((l.v575.wrapping_add(2_i64)), ((l.v575.wrapping_add(2_i64)).wrapping_add(((-0.5_f64).to_bits() as i64))));
            let _ = _mm_storel_ps(&[(l.v575.wrapping_add(6_i64)), _mm_add_ps(&[(l.v577 as i64), 0_i64])]);
            let _ = ((l.v575.wrapping_add(14_i64)), ((l.v575.wrapping_add(14_i64)).wrapping_add(((-0.5_f64).to_bits() as i64))));
            l.v575 = (l.v575 as i64).wrapping_add(12_i64);
            return Some(if (l.v575 != l.v576) { 292 } else { 293 });
        }
        293 => {
            return Some(294);
        }
        294 => {
            let _ = sub_bdc280(&[(l.v1014 as i64), l.v984, l.v1058, 1_i64, ((1.0_f64).to_bits() as i64)]);
            l.v578 = ((l.v1014 as i64) as i128);
            l.v579 = (DWORD2(&[(l.v1014 as i64)]) as i32);
            l.v580 = l.v937;
            l.v581 = ((((l.v574 as i64).wrapping_shr((5_i64 as u32))).wrapping_add(1_i64)) & 3_i64);
            return Some(if (l.v581 != 0_i64) { 295 } else { 298 });
        }
        295 => {
            l.v582 = (0_i64 as i128);
            let _ = (((l.v582 as i64).wrapping_add(0_i64)), ((l.v1014 as i64).wrapping_add(2_i64)));
            l.v583 = (_mm_movelh_ps(&[(l.v1014 as i64), (l.v582 as i64)]) as i128);
            l.v580 = l.v937;
            return Some(296);
        }
        296 => {
            let _ = ((l.v580.wrapping_add(2_i64)), (l.v583 as i64));
            l.v580 = (l.v580 as i64).wrapping_add(6_i64);
            l.v581 = (l.v581 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v581 != 0_i64) { 296 } else { 297 });
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v584 = (l.v990 as i128);
            l.v585 = (l.v1008 as i32);
            l.v586 = ((l.v1060 as i64) as i128);
            return Some(if ((l.v573 as i64) >= 144_i64) { 299 } else { 302 });
        }
        299 => {
            return Some(300);
        }
        300 => {
            let _ = _mm_storel_ps(&[(l.v580.wrapping_add(4_i64)), (l.v578 as i64)]);
            let _ = ((l.v580.wrapping_add(10_i64)), (l.v579 as i64));
            let _ = ((l.v580.wrapping_add(11_i64)), 1065353216_i64);
            let _ = _mm_storel_ps(&[(l.v580.wrapping_add(10_i64)), (l.v578 as i64)]);
            let _ = ((l.v580.wrapping_add(22_i64)), (l.v579 as i64));
            let _ = ((l.v580.wrapping_add(23_i64)), 1065353216_i64);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = _mm_storel_ps(&[(l.v580.wrapping_add(16_i64)), (l.v578 as i64)]);
            let _ = ((l.v580.wrapping_add(34_i64)), (l.v579 as i64));
            let _ = ((l.v580.wrapping_add(35_i64)), 1065353216_i64);
            let _ = _mm_storel_ps(&[(l.v580.wrapping_add(22_i64)), (l.v578 as i64)]);
            let _ = ((l.v580.wrapping_add(46_i64)), (l.v579 as i64));
            let _ = ((l.v580.wrapping_add(47_i64)), 1065353216_i64);
            l.v580 = (l.v580 as i64).wrapping_add(24_i64);
            return Some(if (l.v580 != l.v576) { 300 } else { 301 });
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(if (l.v1030 == 0_i64) { 303 } else { 304 });
        }
        303 => {
            l.v586 = ((l.v1029 as i64) as i128);
            return Some(304);
        }
        304 => {
            return Some(if (((l.v1030 | (l.v585 as i64)) == 1_i64) && (((l.v586 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64))) { 305 } else { 316 });
        }
        305 => {
            l.v587 = (_mm_div_ps(&[(l.v584 as i64), 0_i64]) as i128);
            l.v588 = ((l.v587 as i64) as i128);
            let _ = (((l.v588 as i64).wrapping_add(0_i64)), ((((l.v587 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v586 as i64).wrapping_add(0_i64)))).wrapping_mul(((0.5_f64).to_bits() as i64))));
            l.v589 = (_mm_shuffle_ps(&[(l.v587 as i64), (l.v587 as i64), 85_i64]) as i128);
            l.v590 = l.v937;
            return Some(if ((l.v573 as i64) < 144_i64) { 306 } else { 308 });
        }
        306 => {
            return Some(312);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v591 = ((({ let _d = 48_i64; if _d == 0 { 0_i64 } else { (l.v573 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)) as u64);
            l.v590 = (l.v937.wrapping_add((6_i64.wrapping_mul(((l.v591 as i64) & 1152921504606846972_i64)))));
            l.v592 = (_mm_shuffle_ps(&[(l.v587 as i64), (l.v587 as i64), 0_i64]) as i128);
            l.v593 = (_mm_shuffle_ps(&[(l.v588 as i64), (l.v588 as i64), 0_i64]) as i128);
            l.v594 = (_mm_shuffle_ps(&[(l.v586 as i64), (l.v586 as i64), 0_i64]) as i128);
            l.v595 = (l.v937.wrapping_add(3_i64));
            l.v596 = ((l.v591 as i64) & 1152921504606846972_i64);
            return Some(309);
        }
        309 => {
            l.v597 = (_mm_mul_ps(&[_mm_mul_ps(&[_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v595.wrapping_add(1_i64)), (l.v595.wrapping_add(13_i64))]), _mm_unpacklo_ps(&[(l.v595.wrapping_add(25_i64)), (l.v595.wrapping_add(37_i64))])]), (l.v589 as i64)]), (l.v594 as i64)]) as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v598 = (_mm_sub_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_movelh_ps(&[_mm_unpacklo_ps(&[l.v595, (l.v595.wrapping_add(12_i64))]), _mm_unpacklo_ps(&[(l.v595.wrapping_add(24_i64)), (l.v595.wrapping_add(36_i64))])]), (l.v592 as i64)]), (l.v594 as i64)]), 0_i64]), (l.v593 as i64)]) as i128);
            let _ = (l.v595, ((l.v598 as i64).wrapping_add(0_i64)));
            let _ = ((l.v595.wrapping_add(1_i64)), ((l.v597 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[(l.v595.wrapping_add(6_i64)), _mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v597 as i64), (l.v598 as i64), 17_i64]), (l.v598 as i64), 226_i64])]);
            let _ = _mm_storel_ps(&[(l.v595.wrapping_add(12_i64)), _mm_unpackhi_ps(&[(l.v598 as i64), (l.v597 as i64)])]);
            let _ = _mm_storel_ps(&[(l.v595.wrapping_add(18_i64)), _mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v597 as i64), (l.v598 as i64), 255_i64]), (l.v598 as i64), 226_i64])]);
            l.v595 = (l.v595 as i64).wrapping_add(24_i64);
            l.v596 = (l.v596 as i64).wrapping_sub(4_i64);
            return Some(if (l.v596 != 0_i64) { 309 } else { 310 });
        }
        310 => {
            return Some(if ((l.v591 as i64) != ((l.v591 as i64) & 1152921504606846972_i64)) { 311 } else { 315 });
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v599 = ((((l.v590.wrapping_add(7_i64)).wrapping_mul(((l.v589 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v586 as i64).wrapping_add(0_i64)))) as f32);
            let _ = ((l.v590.wrapping_add(6_i64)), (((((l.v590.wrapping_add(6_i64)).wrapping_mul(((l.v587 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v586 as i64).wrapping_add(0_i64)))).wrapping_add(((0.5_f64).to_bits() as i64))).wrapping_sub(((l.v588 as i64).wrapping_add(0_i64)))));
            let _ = ((l.v590.wrapping_add(7_i64)), (l.v599 as i64));
            l.v590 = (l.v590 as i64).wrapping_add(6_i64);
            return Some(if (l.v590 != l.v576) { 313 } else { 314 });
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(318);
        }
        317 => {
            let _ = sub_bdc280(&[(l.v1014 as i64), l.v984, l.v1058, 1_i64, ((1.0_f64).to_bits() as i64)]);
            return Some(318);
        }
        318 => {
            l.v600 = malloc(&[384_i64]);
            return Some(if (l.v600 == 0_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part8(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincosf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_98dec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c14380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c6d7b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = sub_16c986(&[16_i64, 384_i64]);
            return Some(321);
        }
        321 => {
            l.v306 = l.v600;
            let _ = (l.v600, 1_i64);
            let _ = ((l.v600.wrapping_add(1_i64)), 1_i64);
            let _ = memcpy(&[(l.v600.wrapping_add(2_i64)), l.dest, 240_i64]);
            // field: Frame::cam_pos ([f32; 4] @ +256)
            let _ = ((l.v306.wrapping_add(256_i64)), l.v937);
            let _ = ((l.v306.wrapping_add(264_i64)), (l.v556 as i64));
            l.v601 = (_mm_load_si128(&[(l.v1003 as i64)]) as i128);
            l.v602 = (_mm_load_si128(&[0_i64]) as i128);
            l.v603 = ((0_i64.wrapping_add(2_i64)) as i128);
            // field: Frame::fog_color ([f32; 4] @ +272)
            let _ = ((l.v306.wrapping_add(272_i64)), l.v1002);
            // field: Frame::fog ([f32; 4] @ +288)
            let _ = ((l.v306.wrapping_add(288_i64)), (l.v601 as i64));
            // field: Frame::ambient ([f32; 4] @ +304)
            let _ = ((l.v306.wrapping_add(304_i64)), (l.v602 as i64));
            // field: SceneNode::dirty_flags (u8 @ +320)
            let _ = ((l.v306.wrapping_add(320_i64)), (l.v603 as i64));
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = ((l.v306.wrapping_add(336_i64)), (l.v1005 as i64));
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = ((l.v306.wrapping_add(352_i64)), (l.v1006 as i64));
            // field: Frame::clip ([f32; 4] @ +368)
            let _ = ((l.v306.wrapping_add(368_i64)), _mm_load_si128(&[(l.v1007 as i64)]));
            l.v604 = _InterlockedIncrement64(&[l.v306]);
            return Some(if ((((if (l.v604 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v605 as i64)) | (if (l.v604 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(323);
        }
        323 => {
            let _ = BUG(&[]);
            return Some(324);
        }
        324 => {
            l.v606 = sub_c6d7b0(&[((l.v1053 as i64).wrapping_add(0_i64)), l.s1, l.v306]);
            return Some(if ((l.v606 != 0_i64) && (_InterlockedDecrement64(&[l.v606]) == 0_i64)) { 325 } else { 326 });
        }
        325 => {
            let _ = sub_98dec0(&[l.v606]);
            return Some(326);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v607 = (sub_bb7110(&[l.v58, l.v500, l.v499, 0_i64, l.v501, (l.v502 as i64)]) as u32);
            l.v609 = ((l.v608 as i64) as u32);
            l.v610 = (sub_bb7500(&[l.v58, l.v306]) as u32);
            // field: RenderSceneState::last_built_handle (u32 @ +11500)
            l.v139 = ((l.v58.wrapping_add(11500_i64)) as u64);
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 328 } else { 330 });
        }
        328 => {
            return Some(457);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v612 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v612.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 331 } else { 333 });
        }
        331 => {
            return Some(332);
        }
        332 => {
            let _ = sub_172730(&[0_i64, 5_i64, 0_i64, 0_i64, l.v137, l.v138]);
            return Some(333);
        }
        333 => {
            let _ = (((l.v1014 as i64).wrapping_add(4_i64)), __PAIR64__(&[(l.v611 as i64), (l.v610 as i64)]));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.v609 as i64), (l.v607 as i64)]));
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as i128);
            let _ = sub_bb7810(&[l.v1002, (0_i64.wrapping_add(l.v612)), (l.v1014 as i64)]);
            l.v613 = ((l.v1095 as i64) as i32);
            return Some(if ((l.v1099 as i64) != 0_i64) { 334 } else { 335 });
        }
        334 => {
            l.v614 = ((l.v1095 as i64) as i32);
            l.v613 = ((l.v1093 as i64) as i32);
            return Some(336);
        }
        335 => {
            l.v614 = ((l.v1093 as i64) as i32);
            return Some(336);
        }
        336 => {
            l.v79 = (l.v977 as u64);
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v58.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v58.wrapping_add(11376_i64)) == 0_i64) { 337 } else { 338 });
        }
        337 => {
            l.v139 = (0_i64 as u64);
            return Some(338);
        }
        338 => {
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 339 } else { 341 });
        }
        339 => {
            return Some(457);
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v615 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v615.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(332);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v616 = (0_i64.wrapping_add(l.v615));
            l.v11 = ((((l.v1002.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v617 = ((l.v616.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v617 as i64) <= (((l.v1002.wrapping_add(0_i64)) as u32) as i64)) { 345 } else { 347 });
        }
        345 => {
            return Some(1102);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v618 = ((l.v1094 as i64) as i32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v619 = (l.v616.wrapping_add(32_i64));
            l.v620 = (432_i64.wrapping_mul((((l.v1002.wrapping_add(0_i64)) as u32) as i64)));
            l.v621 = ((((l.v987 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((l.v1049 as i64).wrapping_add(0_i64)))) as f32);
            let _ = ((l.v619.wrapping_add((l.v620.wrapping_add(328_i64)))), ((l.v1050 as i64).wrapping_add(0_i64)));
            let _ = ((l.v619.wrapping_add((l.v620.wrapping_add(332_i64)))), (l.v621 as i64));
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = ((l.v619.wrapping_add((l.v620.wrapping_add(336_i64)))), ((l.v1013 as i64).wrapping_add(0_i64)));
            let _ = ((l.v619.wrapping_add((l.v620.wrapping_add(412_i64)))), 1_i64);
            l.v622 = ((l.v616.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v622 as i64) <= (l.v11 as i64)) { 348 } else { 349 });
        }
        348 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v622 as i64), 0_i64]);
            return Some(349);
        }
        349 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v623 = (l.v616.wrapping_add(32_i64));
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = ((l.v623.wrapping_add((l.v620.wrapping_add(352_i64)))), (l.v614 as i64));
            let _ = ((l.v623.wrapping_add((l.v620.wrapping_add(356_i64)))), (l.v618 as i64));
            let _ = ((l.v623.wrapping_add((l.v620.wrapping_add(360_i64)))), (l.v613 as i64));
            let _ = ((l.v623.wrapping_add((l.v620.wrapping_add(412_i64)))), 1_i64);
            l.v624 = ((l.v616.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v624 as i64) <= (l.v11 as i64)) { 350 } else { 351 });
        }
        350 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v624 as i64), 0_i64]);
            return Some(351);
        }
        351 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v625 = (l.v616.wrapping_add(32_i64));
            // field: Material::flags ([u32; 4] @ +176)
            l.v938 = ((l.v625.wrapping_add((l.v620.wrapping_add(176_i64)))) as i128);
            let _ = sincosf(&[((((3.1415927_f64).to_bits() as i64).wrapping_sub(((l.v1048 as i64).wrapping_add(0_i64)))).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v1035 as i64), (l.v1034 as i64)]);
            l.v626 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v1035 as i64), (l.v1035 as i64), 0_i64]), 0_i64]) as i128);
            l.v627 = (_mm_shuffle_ps(&[(l.v1034 as i64), (l.v626 as i64), 228_i64]) as i128);
            l.v628 = (_mm_shuffle_ps(&[(l.v626 as i64), (l.v627 as i64), 36_i64]) as i128);
            l.v629 = (_mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v626 as i64), (l.v627 as i64), 129_i64]), _mm_shuffle_ps(&[(l.v938 as i64), (l.v938 as i64), 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v628 as i64), (l.v628 as i64), 78_i64]), _mm_shuffle_ps(&[(l.v938 as i64), (l.v938 as i64), 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v627 as i64), (l.v626 as i64), 24_i64]), _mm_shuffle_ps(&[(l.v938 as i64), (l.v938 as i64), 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v938 as i64), (l.v938 as i64), 255_i64]), (l.v628 as i64)])])]) as i128);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = ((l.v625.wrapping_add((l.v620.wrapping_add(176_i64)))), (l.v629 as i64));
            l.v630 = (l.v625.wrapping_add((l.v620.wrapping_add(404_i64))));
            let _ = (((l.v628 as i64).wrapping_add(1_i64)), ((l.v629 as i64).wrapping_add(1_i64)));
            let _ = ((l.v628 as i64), 1065353216_i64);
            let _ = (((l.v631 as i64).wrapping_add(1_i64)), ((l.v629 as i64).wrapping_add(1_i64)));
            let _ = ((l.v631 as i64), 2147483648_i64);
            l.v632 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v629 as i64), (l.v631 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v629 as i64), (l.v628 as i64), 36_i64])]) as i128);
            l.v633 = (_mm_mul_ps(&[(l.v629 as i64), (l.v632 as i64)]) as i128);
            l.v634 = (_mm_unpackhi_pd(&[(l.v633 as i64), (l.v633 as i64)]) as f32);
            l.v635 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v629 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v629 as i64), 212_i64]), 47_i64]), (l.v632 as i64)]) as i128);
            l.v636 = ((_mm_unpackhi_pd(&[(l.v632 as i64), (l.v632 as i64)]).wrapping_mul((_mm_shuffle_ps(&[(l.v629 as i64), (l.v629 as i64), 255_i64]).wrapping_add(0_i64)))) as f32);
            l.v637 = ((_mm_shuffle_ps(&[(l.v633 as i64), (l.v633 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v638 = ((l.v633 as i64) as i128);
            let _ = (((l.v638 as i64).wrapping_add(0_i64)), (((l.v633 as i64).wrapping_add(0_i64)).wrapping_add((l.v637 as i64))));
            let _ = (((l.v633 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v634 as i64).wrapping_add(((l.v633 as i64).wrapping_add(0_i64)))))));
            let _ = ((l.v1014 as i64), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v637 as i64).wrapping_add((l.v634 as i64))))));
            l.v639 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v632 as i64), (l.v632 as i64), 233_i64]), _mm_shuffle_ps(&[(l.v629 as i64), (l.v629 as i64), 0_i64])]) as i128);
            let _ = (((l.v629 as i64).wrapping_add(0_i64)), (((l.v639 as i64).wrapping_add(0_i64)).wrapping_add((l.v636 as i64))));
            l.v640 = ((l.v635 as i64) as i128);
            let _ = (((l.v640 as i64).wrapping_add(0_i64)), (l.v636 as i64));
            l.v641 = (_mm_shuffle_ps(&[(l.v639 as i64), (l.v635 as i64), 33_i64]) as i128);
            l.v642 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v641 as i64), (l.v635 as i64), 194_i64]), (l.v635 as i64)]) as f64);
            let _ = (((l.v635 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v635 as i64), _mm_shuffle_ps(&[(l.v641 as i64), _mm_movelh_ps(&[(l.v638 as i64), (l.v635 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v635 as i64), (l.v642 as i64));
            let _ = (DWORD1(&[(l.v1014 as i64)]), ((l.v629 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[((l.v1014 as i64).wrapping_add(1_i64)), _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v639 as i64), (l.v639 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v640 as i64), (l.v640 as i64), 225_i64])])]);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v633 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v635 as i64));
            let _ = sub_c14380(&[l.dest, (l.v1014 as i64), l.v630]);
            let _ = ((l.v625.wrapping_add((l.v620.wrapping_add(348_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v625.wrapping_add((l.v620.wrapping_add(340_i64)))), (l.dest.wrapping_add(0_i64)));
            let _ = ((l.v625.wrapping_add((l.v620.wrapping_add(412_i64)))), 1_i64);
            return Some(if (_InterlockedDecrement64(&[l.v306]) != 0_i64) { 352 } else { 375 });
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(if ((l.v58.wrapping_add(6483_i64)) != 0_i64) { 354 } else { 362 });
        }
        354 => {
            l.v390 = malloc(&[7_i64]);
            return Some(if (l.v390 == 0_i64) { 355 } else { 359 });
        }
        355 => {
            return Some(356);
        }
        356 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(357);
        }
        357 => {
            let _ = sub_16c973(&[1_i64, (l.v79 as i64)]);
            return Some(358);
        }
        358 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v146 as i64), 0_i64]);
            return Some(359);
        }
        359 => {
            l.v391 = l.v390;
            let _ = ((l.v390.wrapping_add(3_i64)), 1953264993_i64);
            let _ = (l.v390, 1634100580_i64);
            return Some(if (l.v1069 > 0_i64) { 360 } else { 361 });
        }
        _ => None,
    }
}

// split-helper 10/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part9(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let asinf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincosf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb84e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c12780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c14380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = free(&[l.v1070]);
            return Some(361);
        }
        361 => {
            l.v1069 = 0_i64;
            l.v1070 = l.v391;
            l.size = (7_i64 as u64);
            return Some(366);
        }
        362 => {
            return Some(if (l.v1069 == -1_i64) { 363 } else { 365 });
        }
        363 => {
            return Some(373);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(if ((l.v1096 as i64) == 0_i64) { 367 } else { 372 });
        }
        367 => {
            let _ = sub_bb84e0(&[(l.v1014 as i64), l.v58, (l.v11 as i64), ((((l.v1002.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.src as i64)]);
            l.v439 = (l.v1014 as i64);
            return Some(if ((l.v1014 as i64) != -1_i64) { 368 } else { 371 });
        }
        368 => {
            let _ = ((((l.v991.wrapping_add(1_i64)) as u32) as i64), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.v991.wrapping_add(0_i64)), ((l.v1014 as i64).wrapping_add(1_i64)));
            let _ = (l.dest, (0_i64.wrapping_add(4_i64)));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), (0_i64.wrapping_add(2_i64)));
            return Some(369);
        }
        369 => {
            let _ = sub_bb8970(&[(l.src as i64)]);
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), l.v439);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v991.wrapping_add(1_i64)));
            let _ = (((l.v1000 as i64).wrapping_add(1_i64)), (l.v991.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), l.dest);
            l.v434 = (0_i64 as i32);
            l.v435 = (0_i64 as i8);
            l.v11 = ((l.v982 as i64) as u64);
            return Some(655);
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
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            let _ = sub_bb7bc0(&[l.v58, (l.v1014 as i64), l.v1002, (l.src as i64), l.v387, l.v388]);
            let _ = ((l.v991.wrapping_add(0_i64)), (l.v1002.wrapping_add(0_i64)));
            let _ = ((((l.v991.wrapping_add(1_i64)) as u32) as i64), (l.v1002.wrapping_add(1_i64)));
            l.v439 = -1_i64;
            return Some(369);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(404);
        }
        376 => {
            l.v305 = (l.v990 as i128);
            let _ = ((l.v305 as i64), ((l.v305 as i64).wrapping_add((l.v305 as i64))));
            let _ = (l.v990, (l.v305 as i64));
            l.v306 = sub_c12780(&[l.v984, (l.src as i64), (l.v305 as i64), (l.v919 as i64), ((0.0_f64).to_bits() as i64), ((0.0_f64).to_bits() as i64), ((0.0_f64).to_bits() as i64)]);
            l.v312 = (sub_bb7110(&[l.v58, l.v309, l.v307, l.v308, l.v310, (l.v311 as i64)]) as u32);
            l.v314 = ((l.v313 as i64) as u32);
            l.v315 = (sub_bb7500(&[l.v58, l.v306]) as u32);
            // field: RenderSceneState::last_built_handle (u32 @ +11500)
            l.v139 = ((l.v58.wrapping_add(11500_i64)) as u64);
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 377 } else { 379 });
        }
        377 => {
            return Some(457);
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v317 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v317.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 380 } else { 382 });
        }
        380 => {
            return Some(332);
        }
        381 => {
            return Some(382);
        }
        382 => {
            let _ = (((l.v1014 as i64).wrapping_add(4_i64)), __PAIR64__(&[(l.v316 as i64), (l.v315 as i64)]));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.v314 as i64), (l.v312 as i64)]));
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as i128);
            let _ = sub_bb7810(&[l.v1002, (0_i64.wrapping_add(l.v317)), (l.v1014 as i64)]);
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v58.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v58.wrapping_add(11376_i64)) == 0_i64) { 383 } else { 384 });
        }
        383 => {
            l.v139 = (0_i64 as u64);
            return Some(384);
        }
        384 => {
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 385 } else { 387 });
        }
        385 => {
            return Some(457);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v318 = (l.v58.wrapping_add(11256_i64));
            l.v319 = ((l.v987 as i64) as f32);
            l.v320 = (l.v990 as f32);
            return Some(if ((l.v318.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 388 } else { 390 });
        }
        388 => {
            return Some(332);
        }
        389 => {
            return Some(390);
        }
        390 => {
            l.v321 = ((296_i64.wrapping_mul((l.v139 as i64))).wrapping_add(l.v318));
            l.v11 = ((((l.v1002.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v322 = ((l.v321.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v322 as i64) <= (((l.v1002.wrapping_add(0_i64)) as u32) as i64)) { 391 } else { 392 });
        }
        391 => {
            let _ = sub_172658(&[(((l.v1002.wrapping_add(0_i64)) as u32) as i64), (l.v322 as i64), 0_i64]);
            return Some(392);
        }
        392 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v323 = (l.v321.wrapping_add(32_i64));
            l.v324 = (432_i64.wrapping_mul((((l.v1002.wrapping_add(0_i64)) as u32) as i64)));
            l.v325 = ((((l.v987 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((l.v1049 as i64).wrapping_add(0_i64)))) as f32);
            let _ = ((l.v323.wrapping_add((l.v324.wrapping_add(328_i64)))), ((l.v1050 as i64).wrapping_add(0_i64)));
            let _ = ((l.v323.wrapping_add((l.v324.wrapping_add(332_i64)))), (l.v325 as i64));
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = ((l.v323.wrapping_add((l.v324.wrapping_add(336_i64)))), ((l.v1013 as i64).wrapping_add(0_i64)));
            let _ = ((l.v323.wrapping_add((l.v324.wrapping_add(412_i64)))), 1_i64);
            l.v326 = ((l.v321.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v326 as i64) <= (l.v11 as i64)) { 393 } else { 394 });
        }
        393 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v326 as i64), 0_i64]);
            return Some(394);
        }
        394 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v327 = (l.v321.wrapping_add(32_i64));
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = ((l.v327.wrapping_add((l.v324.wrapping_add(352_i64)))), (l.v919 as i64));
            l.v922 = (fsqrt(&[(((l.v320 as i64).wrapping_mul((l.v320 as i64))).wrapping_add(((l.v319 as i64).wrapping_mul((l.v319 as i64)))))]) as f32);
            let _ = ((l.v327.wrapping_add((l.v324.wrapping_add(356_i64)))), (l.v922 as i64));
            let _ = ((l.v327.wrapping_add((l.v324.wrapping_add(360_i64)))), 1073741824_i64);
            let _ = ((l.v327.wrapping_add((l.v324.wrapping_add(412_i64)))), 1_i64);
            l.v328 = ((l.v321.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v328 as i64) <= (l.v11 as i64)) { 395 } else { 396 });
        }
        395 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v328 as i64), 0_i64]);
            return Some(396);
        }
        396 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v329 = (l.v321.wrapping_add(32_i64));
            // field: Material::flags ([u32; 4] @ +176)
            let _ = (l.v947, (l.v329.wrapping_add((l.v324.wrapping_add(176_i64)))));
            let _ = sincosf(&[((((-1.5707964_f64).to_bits() as i64).wrapping_sub(((l.v1048 as i64).wrapping_add(0_i64)))).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v1041 as i64), (l.v1040 as i64)]);
            l.v330 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v1041 as i64), (l.v1041 as i64), 0_i64]), 0_i64]) as i128);
            l.v331 = (_mm_shuffle_ps(&[(l.v1040 as i64), (l.v330 as i64), 228_i64]) as i128);
            l.v332 = (_mm_shuffle_ps(&[(l.v330 as i64), (l.v331 as i64), 36_i64]) as i128);
            l.v333 = (_mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v330 as i64), (l.v331 as i64), 129_i64]), _mm_shuffle_ps(&[l.v947, l.v947, 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v332 as i64), (l.v332 as i64), 78_i64]), _mm_shuffle_ps(&[l.v947, l.v947, 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v331 as i64), (l.v330 as i64), 24_i64]), _mm_shuffle_ps(&[l.v947, l.v947, 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[l.v947, l.v947, 255_i64]), (l.v332 as i64)])])]) as i128);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = ((l.v329.wrapping_add((l.v324.wrapping_add(176_i64)))), (l.v333 as i64));
            l.v334 = (l.v329.wrapping_add((l.v324.wrapping_add(404_i64))));
            let _ = (((l.v332 as i64).wrapping_add(1_i64)), ((l.v333 as i64).wrapping_add(1_i64)));
            let _ = ((l.v332 as i64), 1065353216_i64);
            let _ = (((l.v335 as i64).wrapping_add(1_i64)), ((l.v333 as i64).wrapping_add(1_i64)));
            let _ = ((l.v335 as i64), 2147483648_i64);
            l.v336 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v333 as i64), (l.v335 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v333 as i64), (l.v332 as i64), 36_i64])]) as i128);
            l.v337 = (_mm_mul_ps(&[(l.v333 as i64), (l.v336 as i64)]) as i128);
            l.v338 = (_mm_unpackhi_pd(&[(l.v337 as i64), (l.v337 as i64)]) as f32);
            l.v339 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v333 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v333 as i64), 212_i64]), 47_i64]), (l.v336 as i64)]) as i128);
            l.v340 = ((_mm_unpackhi_pd(&[(l.v336 as i64), (l.v336 as i64)]).wrapping_mul((_mm_shuffle_ps(&[(l.v333 as i64), (l.v333 as i64), 255_i64]).wrapping_add(0_i64)))) as f32);
            l.v341 = ((_mm_shuffle_ps(&[(l.v337 as i64), (l.v337 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v342 = ((l.v337 as i64) as i128);
            let _ = (((l.v342 as i64).wrapping_add(0_i64)), (((l.v337 as i64).wrapping_add(0_i64)).wrapping_add((l.v341 as i64))));
            let _ = (((l.v337 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v338 as i64).wrapping_add(((l.v337 as i64).wrapping_add(0_i64)))))));
            let _ = ((l.v1014 as i64), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v341 as i64).wrapping_add((l.v338 as i64))))));
            l.v343 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v336 as i64), (l.v336 as i64), 233_i64]), _mm_shuffle_ps(&[(l.v333 as i64), (l.v333 as i64), 0_i64])]) as i128);
            let _ = (((l.v333 as i64).wrapping_add(0_i64)), (((l.v343 as i64).wrapping_add(0_i64)).wrapping_add((l.v340 as i64))));
            l.v344 = ((l.v339 as i64) as i128);
            let _ = (((l.v344 as i64).wrapping_add(0_i64)), (l.v340 as i64));
            l.v345 = (_mm_shuffle_ps(&[(l.v343 as i64), (l.v339 as i64), 33_i64]) as i128);
            l.v346 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v345 as i64), (l.v339 as i64), 194_i64]), (l.v339 as i64)]) as f64);
            let _ = (((l.v339 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v339 as i64), _mm_shuffle_ps(&[(l.v345 as i64), _mm_movelh_ps(&[(l.v342 as i64), (l.v339 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v339 as i64), (l.v346 as i64));
            let _ = (DWORD1(&[(l.v1014 as i64)]), ((l.v333 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[((l.v1014 as i64).wrapping_add(1_i64)), _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v343 as i64), (l.v343 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v344 as i64), (l.v344 as i64), 225_i64])])]);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v337 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v339 as i64));
            let _ = sub_c14380(&[l.dest, (l.v1014 as i64), l.v334]);
            let _ = ((l.v329.wrapping_add((l.v324.wrapping_add(348_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v329.wrapping_add((l.v324.wrapping_add(340_i64)))), (l.dest.wrapping_add(0_i64)));
            let _ = ((l.v329.wrapping_add((l.v324.wrapping_add(412_i64)))), 1_i64);
            l.v347 = ((l.v321.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v347 as i64) <= (l.v11 as i64)) { 397 } else { 398 });
        }
        397 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v347 as i64), 0_i64]);
            return Some(398);
        }
        398 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v348 = (l.v321.wrapping_add(32_i64));
            l.v349 = (asinf(&[({ let _d = (l.v922 as i64); if _d == 0 { 0_i64 } else { (l.v987 as i64).wrapping_div(_d) } })]) as f32);
            // field: Material::flags ([u32; 4] @ +176)
            l.v923 = ((l.v348.wrapping_add((l.v324.wrapping_add(176_i64)))) as i128);
            let _ = sincosf(&[(((l.v349 as i64).wrapping_add(((-1.5707964_f64).to_bits() as i64))).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v1039 as i64), (l.v1038 as i64)]);
            l.v350 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v1039 as i64), (l.v1039 as i64), 0_i64]), 1065353216_i64]) as i128);
            l.v351 = (_mm_shuffle_ps(&[(l.v1038 as i64), (l.v350 as i64), 228_i64]) as i128);
            l.v352 = (_mm_shuffle_ps(&[(l.v350 as i64), (l.v351 as i64), 36_i64]) as i128);
            l.v353 = (_mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v350 as i64), (l.v351 as i64), 129_i64]), _mm_shuffle_ps(&[(l.v923 as i64), (l.v923 as i64), 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v352 as i64), (l.v352 as i64), 78_i64]), _mm_shuffle_ps(&[(l.v923 as i64), (l.v923 as i64), 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v351 as i64), (l.v350 as i64), 24_i64]), _mm_shuffle_ps(&[(l.v923 as i64), (l.v923 as i64), 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v923 as i64), (l.v923 as i64), 255_i64]), (l.v352 as i64)])])]) as i128);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = ((l.v348.wrapping_add((l.v324.wrapping_add(176_i64)))), (l.v353 as i64));
            l.v354 = (l.v348.wrapping_add((l.v324.wrapping_add(404_i64))));
            let _ = (((l.v352 as i64).wrapping_add(1_i64)), ((l.v353 as i64).wrapping_add(1_i64)));
            let _ = ((l.v352 as i64), 1065353216_i64);
            let _ = (((l.v355 as i64).wrapping_add(1_i64)), ((l.v353 as i64).wrapping_add(1_i64)));
            let _ = ((l.v355 as i64), 2147483648_i64);
            l.v356 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v353 as i64), (l.v355 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v353 as i64), (l.v352 as i64), 36_i64])]) as i128);
            l.v357 = (_mm_mul_ps(&[(l.v353 as i64), (l.v356 as i64)]) as i128);
            l.v358 = (_mm_unpackhi_pd(&[(l.v357 as i64), (l.v357 as i64)]) as f32);
            l.v359 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v353 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v353 as i64), 212_i64]), 47_i64]), (l.v356 as i64)]) as i128);
            l.v360 = ((_mm_unpackhi_pd(&[(l.v356 as i64), (l.v356 as i64)]).wrapping_mul((_mm_shuffle_ps(&[(l.v353 as i64), (l.v353 as i64), 255_i64]).wrapping_add(0_i64)))) as f32);
            l.v361 = ((_mm_shuffle_ps(&[(l.v357 as i64), (l.v357 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v362 = ((l.v357 as i64) as i128);
            let _ = (((l.v362 as i64).wrapping_add(0_i64)), (((l.v357 as i64).wrapping_add(0_i64)).wrapping_add((l.v361 as i64))));
            let _ = (((l.v357 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v358 as i64).wrapping_add(((l.v357 as i64).wrapping_add(0_i64)))))));
            let _ = ((l.v1014 as i64), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v361 as i64).wrapping_add((l.v358 as i64))))));
            l.v363 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v356 as i64), (l.v356 as i64), 233_i64]), _mm_shuffle_ps(&[(l.v353 as i64), (l.v353 as i64), 0_i64])]) as i128);
            let _ = (((l.v353 as i64).wrapping_add(0_i64)), (((l.v363 as i64).wrapping_add(0_i64)).wrapping_add((l.v360 as i64))));
            l.v364 = ((l.v359 as i64) as i128);
            let _ = (((l.v364 as i64).wrapping_add(0_i64)), (l.v360 as i64));
            l.v365 = (_mm_shuffle_ps(&[(l.v363 as i64), (l.v359 as i64), 33_i64]) as i128);
            l.v366 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v365 as i64), (l.v359 as i64), 194_i64]), (l.v359 as i64)]) as f64);
            let _ = (((l.v359 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v359 as i64), _mm_shuffle_ps(&[(l.v365 as i64), _mm_movelh_ps(&[(l.v362 as i64), (l.v359 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v359 as i64), (l.v366 as i64));
            let _ = (DWORD1(&[(l.v1014 as i64)]), ((l.v353 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[((l.v1014 as i64).wrapping_add(1_i64)), _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v363 as i64), (l.v363 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v364 as i64), (l.v364 as i64), 225_i64])])]);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v357 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v359 as i64));
            let _ = sub_c14380(&[l.dest, (l.v1014 as i64), l.v354]);
            let _ = ((l.v348.wrapping_add((l.v324.wrapping_add(348_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v348.wrapping_add((l.v324.wrapping_add(340_i64)))), (l.dest.wrapping_add(0_i64)));
            let _ = ((l.v348.wrapping_add((l.v324.wrapping_add(412_i64)))), 1_i64);
            l.v367 = ((l.v321.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v367 as i64) <= (l.v11 as i64)) { 399 } else { 400 });
        }
        399 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v367 as i64), 0_i64]);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part10(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincosf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_98dec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb40a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c12780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c14380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1a5a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v368 = (l.v969 as f32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v369 = (l.v321.wrapping_add(32_i64));
            // field: Material::flags ([u32; 4] @ +176)
            l.v924 = ((l.v369.wrapping_add((l.v324.wrapping_add(176_i64)))) as i128);
            let _ = sincosf(&[((l.v368 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v1037 as i64), (l.v1036 as i64)]);
            l.v370 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v1037 as i64), (l.v1037 as i64), 0_i64]), 0_i64]) as i128);
            l.v371 = (_mm_shuffle_ps(&[(l.v1036 as i64), (l.v370 as i64), 228_i64]) as i128);
            l.v372 = (_mm_shuffle_ps(&[(l.v370 as i64), (l.v371 as i64), 36_i64]) as i128);
            l.v373 = (_mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v370 as i64), (l.v371 as i64), 129_i64]), _mm_shuffle_ps(&[(l.v924 as i64), (l.v924 as i64), 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v372 as i64), (l.v372 as i64), 78_i64]), _mm_shuffle_ps(&[(l.v924 as i64), (l.v924 as i64), 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v371 as i64), (l.v370 as i64), 24_i64]), _mm_shuffle_ps(&[(l.v924 as i64), (l.v924 as i64), 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v924 as i64), (l.v924 as i64), 255_i64]), (l.v372 as i64)])])]) as i128);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = ((l.v369.wrapping_add((l.v324.wrapping_add(176_i64)))), (l.v373 as i64));
            l.v374 = (l.v369.wrapping_add((l.v324.wrapping_add(404_i64))));
            let _ = (((l.v372 as i64).wrapping_add(1_i64)), ((l.v373 as i64).wrapping_add(1_i64)));
            let _ = ((l.v372 as i64), 1065353216_i64);
            let _ = (((l.v375 as i64).wrapping_add(1_i64)), ((l.v373 as i64).wrapping_add(1_i64)));
            let _ = ((l.v375 as i64), 2147483648_i64);
            l.v376 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v373 as i64), (l.v375 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v373 as i64), (l.v372 as i64), 36_i64])]) as i128);
            l.v377 = (_mm_mul_ps(&[(l.v373 as i64), (l.v376 as i64)]) as i128);
            l.v378 = (_mm_unpackhi_pd(&[(l.v377 as i64), (l.v377 as i64)]) as f32);
            l.v379 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v373 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v373 as i64), 212_i64]), 47_i64]), (l.v376 as i64)]) as i128);
            l.v380 = ((_mm_unpackhi_pd(&[(l.v376 as i64), (l.v376 as i64)]).wrapping_mul((_mm_shuffle_ps(&[(l.v373 as i64), (l.v373 as i64), 255_i64]).wrapping_add(0_i64)))) as f32);
            l.v381 = ((_mm_shuffle_ps(&[(l.v377 as i64), (l.v377 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v382 = ((l.v377 as i64) as i128);
            let _ = (((l.v382 as i64).wrapping_add(0_i64)), (((l.v377 as i64).wrapping_add(0_i64)).wrapping_add((l.v381 as i64))));
            let _ = (((l.v377 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v378 as i64).wrapping_add(((l.v377 as i64).wrapping_add(0_i64)))))));
            let _ = ((l.v1014 as i64), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v381 as i64).wrapping_add((l.v378 as i64))))));
            l.v383 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v376 as i64), (l.v376 as i64), 233_i64]), _mm_shuffle_ps(&[(l.v373 as i64), (l.v373 as i64), 0_i64])]) as i128);
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), (((l.v383 as i64).wrapping_add(0_i64)).wrapping_add((l.v380 as i64))));
            l.v384 = ((l.v379 as i64) as i128);
            let _ = (((l.v384 as i64).wrapping_add(0_i64)), (l.v380 as i64));
            l.v385 = (_mm_shuffle_ps(&[(l.v383 as i64), (l.v379 as i64), 33_i64]) as i128);
            l.v386 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v385 as i64), (l.v379 as i64), 194_i64]), (l.v379 as i64)]) as f64);
            let _ = (((l.v379 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v379 as i64), _mm_shuffle_ps(&[(l.v385 as i64), _mm_movelh_ps(&[(l.v382 as i64), (l.v379 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v379 as i64), (l.v386 as i64));
            let _ = (DWORD1(&[(l.v1014 as i64)]), ((l.v373 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[((l.v1014 as i64).wrapping_add(1_i64)), _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v383 as i64), (l.v383 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v384 as i64), (l.v384 as i64), 225_i64])])]);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v377 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v379 as i64));
            let _ = sub_c14380(&[l.dest, (l.v1014 as i64), l.v374]);
            let _ = ((l.v369.wrapping_add((l.v324.wrapping_add(348_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v369.wrapping_add((l.v324.wrapping_add(340_i64)))), (l.dest.wrapping_add(0_i64)));
            let _ = ((l.v369.wrapping_add((l.v324.wrapping_add(412_i64)))), 1_i64);
            l.v389 = _InterlockedDecrement64(&[l.v306]);
            l.v79 = (l.v977 as u64);
            return Some(if (l.v389 != 0_i64) { 401 } else { 403 });
        }
        401 => {
            return Some(353);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(404);
        }
        404 => {
            let _ = sub_98dec0(&[l.v306]);
            return Some(353);
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v982 = ((l.v11 as i64) as u64);
            let _ = (l.v969, _mm_cvtpd_ps(&[((l.v79 as i64).wrapping_add(1200_i64))]));
            let _ = (l.v973, _mm_shuffle_ps(&[l.v969, l.v969, 85_i64]));
            l.v125 = (((l.v79 as i64).wrapping_add(1216_i64)) as f32);
            l.v944 = ((l.v125 as i64) as f32);
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), ((l.v79 as i64).wrapping_add(1240_i64)));
            l.v971 = ((l.v79 as i64).wrapping_add(1248_i64));
            l.v970 = (((l.v79 as i64).wrapping_add(1256_i64)) as f64);
            l.v977 = (l.v79 as i64);
            l.v915 = (_mm_cvtpd_ps(&[((l.v79 as i64).wrapping_add(1224_i64))]) as i128);
            let _ = sub_bb40a0(&[(l.src as i64), l.v1106]);
            l.v1100 = (1_i64 as i8);
            l.v916 = (_mm_add_ps(&[(l.v915 as i64), (l.v915 as i64)]) as i128);
            l.v126 = sub_c12780(&[l.v984, (l.src as i64), (_mm_shuffle_ps(&[(l.v916 as i64), (l.v916 as i64), 85_i64]).wrapping_add(0_i64)), ((l.v916 as i64).wrapping_add(0_i64)), l.v969, l.v973, (l.v944 as i64)]);
            l.v132 = (sub_bb7110(&[l.v58, l.v129, l.v127, l.v128, l.v130, (l.v131 as i64)]) as u32);
            l.v134 = ((l.v133 as i64) as u32);
            l.v135 = (sub_bb7500(&[l.v58, l.v126]) as u32);
            // field: RenderSceneState::last_built_handle (u32 @ +11500)
            l.v139 = ((l.v58.wrapping_add(11500_i64)) as u64);
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 407 } else { 409 });
        }
        407 => {
            return Some(457);
        }
        408 => {
            return Some(409);
        }
        409 => {
            l.v141 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v141.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 410 } else { 412 });
        }
        410 => {
            return Some(332);
        }
        411 => {
            return Some(412);
        }
        412 => {
            let _ = (((l.v1014 as i64).wrapping_add(4_i64)), __PAIR64__(&[(l.v136 as i64), (l.v135 as i64)]));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.v134 as i64), (l.v132 as i64)]));
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as i128);
            l.v143 = (sub_bb7810(&[l.v1002, (0_i64.wrapping_add(l.v141)), (l.v1014 as i64)]) as f64);
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v58.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v58.wrapping_add(11376_i64)) == 0_i64) { 413 } else { 414 });
        }
        413 => {
            l.v139 = (0_i64 as u64);
            return Some(414);
        }
        414 => {
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 415 } else { 417 });
        }
        415 => {
            return Some(457);
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.v144 = (l.v58.wrapping_add(11256_i64));
            return Some(if ((l.v144.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 418 } else { 420 });
        }
        418 => {
            return Some(332);
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v145 = ((296_i64.wrapping_mul((l.v139 as i64))).wrapping_add(l.v144));
            l.v11 = ((((l.v1002.wrapping_add(0_i64)) as u32) as i64) as u64);
            return Some(if ((l.v1101 as i64) != 255_i64) { 421 } else { 425 });
        }
        421 => {
            l.v146 = ((l.v145.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v146 as i64) <= (((l.v1002.wrapping_add(0_i64)) as u32) as i64)) { 422 } else { 424 });
        }
        422 => {
            return Some(358);
        }
        423 => {
            return Some(424);
        }
        424 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = sub_c1a5a0(&[((l.v145.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((((l.v1002.wrapping_add(0_i64)) as u32) as i64))))), (l.v1101 as i64), (l.v143 as i64), ((0.5_f64).to_bits() as i64)]);
            return Some(425);
        }
        425 => {
            let _ = ((l.v973.wrapping_add(0_i64)), l.v126);
            l.v147 = ((l.v145.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v147 as i64) <= (l.v11 as i64)) { 426 } else { 427 });
        }
        426 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v147 as i64), 0_i64]);
            return Some(427);
        }
        427 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v148 = (l.v145.wrapping_add(32_i64));
            l.v149 = (432_i64.wrapping_mul((l.v11 as i64)));
            // field: Frame::hemi_ground ([f32; 4] @ +432)
            let _ = _mm_storel_ps(&[(l.v148.wrapping_add(((432_i64.wrapping_mul((l.v11 as i64))).wrapping_add(328_i64)))), l.v969]);
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = ((l.v148.wrapping_add((l.v149.wrapping_add(336_i64)))), (l.v944 as i64));
            let _ = ((l.v148.wrapping_add((l.v149.wrapping_add(412_i64)))), 1_i64);
            l.v150 = ((l.v145.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v150 as i64) <= (l.v11 as i64)) { 428 } else { 429 });
        }
        428 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v150 as i64), 0_i64]);
            return Some(429);
        }
        429 => {
            l.v151 = ((l.v974 as i64) as f32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v152 = (l.v145.wrapping_add(32_i64));
            // field: Material::flags ([u32; 4] @ +176)
            let _ = (l.v969, (l.v152.wrapping_add((l.v149.wrapping_add(176_i64)))));
            let _ = sincosf(&[((l.v151 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.sinx as i64), (l.cosx as i64)]);
            l.v153 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.sinx as i64), (l.sinx as i64), 0_i64]), 0_i64]) as i128);
            l.v154 = (_mm_shuffle_ps(&[(l.cosx as i64), (l.v153 as i64), 228_i64]) as i128);
            l.v155 = (_mm_shuffle_ps(&[(l.v153 as i64), (l.v154 as i64), 36_i64]) as i128);
            l.v156 = (_mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v153 as i64), (l.v154 as i64), 129_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v155 as i64), (l.v155 as i64), 78_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v154 as i64), (l.v153 as i64), 24_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[l.v969, l.v969, 255_i64]), (l.v155 as i64)])])]) as i128);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = ((l.v152.wrapping_add((l.v149.wrapping_add(176_i64)))), (l.v156 as i64));
            l.v157 = (l.v152.wrapping_add((l.v149.wrapping_add(404_i64))));
            let _ = (((l.v155 as i64).wrapping_add(1_i64)), ((l.v156 as i64).wrapping_add(1_i64)));
            let _ = ((l.v155 as i64), 1065353216_i64);
            let _ = (((l.v158 as i64).wrapping_add(1_i64)), ((l.v156 as i64).wrapping_add(1_i64)));
            let _ = ((l.v158 as i64), 2147483648_i64);
            l.v159 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v156 as i64), (l.v158 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v156 as i64), (l.v155 as i64), 36_i64])]) as i128);
            l.v160 = (_mm_mul_ps(&[(l.v156 as i64), (l.v159 as i64)]) as i128);
            l.v161 = (_mm_unpackhi_pd(&[(l.v160 as i64), (l.v160 as i64)]) as f32);
            l.v162 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v156 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v156 as i64), 212_i64]), 47_i64]), (l.v159 as i64)]) as i128);
            l.v163 = ((_mm_unpackhi_pd(&[(l.v159 as i64), (l.v159 as i64)]).wrapping_mul((_mm_shuffle_ps(&[(l.v156 as i64), (l.v156 as i64), 255_i64]).wrapping_add(0_i64)))) as f32);
            l.v164 = ((_mm_shuffle_ps(&[(l.v160 as i64), (l.v160 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v165 = ((l.v160 as i64) as i128);
            let _ = (((l.v165 as i64).wrapping_add(0_i64)), (((l.v160 as i64).wrapping_add(0_i64)).wrapping_add((l.v164 as i64))));
            let _ = (((l.v160 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v161 as i64).wrapping_add(((l.v160 as i64).wrapping_add(0_i64)))))));
            let _ = ((l.v1014 as i64), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v164 as i64).wrapping_add((l.v161 as i64))))));
            l.v166 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v159 as i64), (l.v159 as i64), 233_i64]), _mm_shuffle_ps(&[(l.v156 as i64), (l.v156 as i64), 0_i64])]) as i128);
            let _ = (((l.v156 as i64).wrapping_add(0_i64)), (((l.v166 as i64).wrapping_add(0_i64)).wrapping_add((l.v163 as i64))));
            l.v167 = ((l.v162 as i64) as i128);
            let _ = (((l.v167 as i64).wrapping_add(0_i64)), (l.v163 as i64));
            l.v168 = (_mm_shuffle_ps(&[(l.v166 as i64), (l.v162 as i64), 33_i64]) as i128);
            l.v169 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v168 as i64), (l.v162 as i64), 194_i64]), (l.v162 as i64)]) as f64);
            let _ = (((l.v162 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v162 as i64), _mm_shuffle_ps(&[(l.v168 as i64), _mm_movelh_ps(&[(l.v165 as i64), (l.v162 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v162 as i64), (l.v169 as i64));
            let _ = (DWORD1(&[(l.v1014 as i64)]), ((l.v156 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[((l.v1014 as i64).wrapping_add(1_i64)), _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v166 as i64), (l.v166 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v167 as i64), (l.v167 as i64), 225_i64])])]);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v160 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v162 as i64));
            let _ = sub_c14380(&[l.dest, (l.v1014 as i64), l.v157]);
            let _ = ((l.v152.wrapping_add((l.v149.wrapping_add(348_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v152.wrapping_add((l.v149.wrapping_add(340_i64)))), (l.dest.wrapping_add(0_i64)));
            let _ = ((l.v152.wrapping_add((l.v149.wrapping_add(412_i64)))), 1_i64);
            l.v170 = ((l.v145.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v170 as i64) <= (l.v11 as i64)) { 430 } else { 431 });
        }
        430 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v170 as i64), 0_i64]);
            return Some(431);
        }
        431 => {
            l.v171 = (l.v971 as f32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v172 = (l.v145.wrapping_add(32_i64));
            // field: Material::flags ([u32; 4] @ +176)
            let _ = (l.v969, (l.v172.wrapping_add((l.v149.wrapping_add(176_i64)))));
            let _ = sincosf(&[(((l.v171 as i64).wrapping_add(((-1.5707964_f64).to_bits() as i64))).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v1045 as i64), (l.v1044 as i64)]);
            l.v173 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v1045 as i64), (l.v1045 as i64), 0_i64]), 1065353216_i64]) as i128);
            l.v174 = (_mm_shuffle_ps(&[(l.v1044 as i64), (l.v173 as i64), 228_i64]) as i128);
            l.v175 = (_mm_shuffle_ps(&[(l.v173 as i64), (l.v174 as i64), 36_i64]) as i128);
            l.v176 = (_mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v173 as i64), (l.v174 as i64), 129_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v175 as i64), (l.v175 as i64), 78_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v174 as i64), (l.v173 as i64), 24_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[l.v969, l.v969, 255_i64]), (l.v175 as i64)])])]) as i128);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = ((l.v172.wrapping_add((l.v149.wrapping_add(176_i64)))), (l.v176 as i64));
            l.v177 = (l.v172.wrapping_add((l.v149.wrapping_add(404_i64))));
            let _ = (((l.v175 as i64).wrapping_add(1_i64)), ((l.v176 as i64).wrapping_add(1_i64)));
            let _ = ((l.v175 as i64), 1065353216_i64);
            let _ = (((l.v178 as i64).wrapping_add(1_i64)), ((l.v176 as i64).wrapping_add(1_i64)));
            let _ = ((l.v178 as i64), 2147483648_i64);
            l.v179 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v176 as i64), (l.v178 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v176 as i64), (l.v175 as i64), 36_i64])]) as i128);
            l.v180 = (_mm_mul_ps(&[(l.v176 as i64), (l.v179 as i64)]) as i128);
            l.v181 = (_mm_unpackhi_pd(&[(l.v180 as i64), (l.v180 as i64)]) as f32);
            l.v182 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v176 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v176 as i64), 212_i64]), 47_i64]), (l.v179 as i64)]) as i128);
            l.v183 = ((_mm_unpackhi_pd(&[(l.v179 as i64), (l.v179 as i64)]).wrapping_mul((_mm_shuffle_ps(&[(l.v176 as i64), (l.v176 as i64), 255_i64]).wrapping_add(0_i64)))) as f32);
            l.v184 = ((_mm_shuffle_ps(&[(l.v180 as i64), (l.v180 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v185 = ((l.v180 as i64) as i128);
            let _ = (((l.v185 as i64).wrapping_add(0_i64)), (((l.v180 as i64).wrapping_add(0_i64)).wrapping_add((l.v184 as i64))));
            let _ = (((l.v180 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v181 as i64).wrapping_add(((l.v180 as i64).wrapping_add(0_i64)))))));
            let _ = ((l.v1014 as i64), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v184 as i64).wrapping_add((l.v181 as i64))))));
            l.v186 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v179 as i64), (l.v179 as i64), 233_i64]), _mm_shuffle_ps(&[(l.v176 as i64), (l.v176 as i64), 0_i64])]) as i128);
            let _ = (((l.v176 as i64).wrapping_add(0_i64)), (((l.v186 as i64).wrapping_add(0_i64)).wrapping_add((l.v183 as i64))));
            l.v187 = ((l.v182 as i64) as i128);
            let _ = (((l.v187 as i64).wrapping_add(0_i64)), (l.v183 as i64));
            l.v188 = (_mm_shuffle_ps(&[(l.v186 as i64), (l.v182 as i64), 33_i64]) as i128);
            l.v189 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v188 as i64), (l.v182 as i64), 194_i64]), (l.v182 as i64)]) as f64);
            let _ = (((l.v182 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v182 as i64), _mm_shuffle_ps(&[(l.v188 as i64), _mm_movelh_ps(&[(l.v185 as i64), (l.v182 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v182 as i64), (l.v189 as i64));
            let _ = (DWORD1(&[(l.v1014 as i64)]), ((l.v176 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[((l.v1014 as i64).wrapping_add(1_i64)), _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v186 as i64), (l.v186 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v187 as i64), (l.v187 as i64), 225_i64])])]);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v180 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v182 as i64));
            let _ = sub_c14380(&[l.dest, (l.v1014 as i64), l.v177]);
            let _ = ((l.v172.wrapping_add((l.v149.wrapping_add(348_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = ((l.v172.wrapping_add((l.v149.wrapping_add(340_i64)))), (l.dest.wrapping_add(0_i64)));
            let _ = ((l.v172.wrapping_add((l.v149.wrapping_add(412_i64)))), 1_i64);
            l.v190 = ((l.v145.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v190 as i64) <= (l.v11 as i64)) { 432 } else { 433 });
        }
        432 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v190 as i64), 0_i64]);
            return Some(433);
        }
        433 => {
            l.v191 = ((l.v970 as i64) as f32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v79 = ((l.v145.wrapping_add(32_i64)) as u64);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = (l.v969, ((l.v79 as i64).wrapping_add((l.v149.wrapping_add(176_i64)))));
            let _ = sincosf(&[((l.v191 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v1043 as i64), (l.v1042 as i64)]);
            l.v192 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v1043 as i64), (l.v1043 as i64), 0_i64]), 0_i64]) as i128);
            l.v193 = (_mm_shuffle_ps(&[(l.v1042 as i64), (l.v192 as i64), 228_i64]) as i128);
            l.v194 = (_mm_shuffle_ps(&[(l.v192 as i64), (l.v193 as i64), 36_i64]) as i128);
            l.v195 = (_mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v192 as i64), (l.v193 as i64), 129_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v194 as i64), (l.v194 as i64), 78_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v193 as i64), (l.v192 as i64), 24_i64]), _mm_shuffle_ps(&[l.v969, l.v969, 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[l.v969, l.v969, 255_i64]), (l.v194 as i64)])])]) as i128);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = (((l.v79 as i64).wrapping_add((l.v149.wrapping_add(176_i64)))), (l.v195 as i64));
            l.v196 = ((l.v79 as i64).wrapping_add((l.v149.wrapping_add(404_i64))));
            let _ = (((l.v194 as i64).wrapping_add(1_i64)), ((l.v195 as i64).wrapping_add(1_i64)));
            let _ = ((l.v194 as i64), 1065353216_i64);
            let _ = (((l.v197 as i64).wrapping_add(1_i64)), ((l.v195 as i64).wrapping_add(1_i64)));
            let _ = ((l.v197 as i64), 2147483648_i64);
            l.v198 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v195 as i64), (l.v197 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v195 as i64), (l.v194 as i64), 36_i64])]) as i128);
            l.v199 = (_mm_mul_ps(&[(l.v195 as i64), (l.v198 as i64)]) as i128);
            l.v200 = (_mm_unpackhi_pd(&[(l.v199 as i64), (l.v199 as i64)]) as f32);
            l.v201 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v195 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v195 as i64), 212_i64]), 47_i64]), (l.v198 as i64)]) as i128);
            l.v202 = ((_mm_unpackhi_pd(&[(l.v198 as i64), (l.v198 as i64)]).wrapping_mul((_mm_shuffle_ps(&[(l.v195 as i64), (l.v195 as i64), 255_i64]).wrapping_add(0_i64)))) as f32);
            l.v203 = ((_mm_shuffle_ps(&[(l.v199 as i64), (l.v199 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v204 = ((l.v199 as i64) as i128);
            let _ = (((l.v204 as i64).wrapping_add(0_i64)), (((l.v199 as i64).wrapping_add(0_i64)).wrapping_add((l.v203 as i64))));
            let _ = (((l.v199 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v200 as i64).wrapping_add(((l.v199 as i64).wrapping_add(0_i64)))))));
            let _ = ((l.v1014 as i64), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v203 as i64).wrapping_add((l.v200 as i64))))));
            l.v205 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v198 as i64), (l.v198 as i64), 233_i64]), _mm_shuffle_ps(&[(l.v195 as i64), (l.v195 as i64), 0_i64])]) as i128);
            let _ = (((l.v195 as i64).wrapping_add(0_i64)), (((l.v205 as i64).wrapping_add(0_i64)).wrapping_add((l.v202 as i64))));
            l.v206 = ((l.v201 as i64) as i128);
            let _ = (((l.v206 as i64).wrapping_add(0_i64)), (l.v202 as i64));
            l.v207 = (_mm_shuffle_ps(&[(l.v205 as i64), (l.v201 as i64), 33_i64]) as i128);
            l.v208 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v207 as i64), (l.v201 as i64), 194_i64]), (l.v201 as i64)]) as f64);
            let _ = (((l.v201 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v201 as i64), _mm_shuffle_ps(&[(l.v207 as i64), _mm_movelh_ps(&[(l.v204 as i64), (l.v201 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v201 as i64), (l.v208 as i64));
            let _ = (DWORD1(&[(l.v1014 as i64)]), ((l.v195 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[((l.v1014 as i64).wrapping_add(1_i64)), _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v205 as i64), (l.v205 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v206 as i64), (l.v206 as i64), 225_i64])])]);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v199 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v201 as i64));
            let _ = sub_c14380(&[l.dest, (l.v1014 as i64), l.v196]);
            let _ = (((l.v79 as i64).wrapping_add((l.v149.wrapping_add(348_i64)))), (l.dest.wrapping_add(1_i64)));
            let _ = (((l.v79 as i64).wrapping_add((l.v149.wrapping_add(340_i64)))), (l.dest.wrapping_add(0_i64)));
            let _ = (((l.v79 as i64).wrapping_add((l.v149.wrapping_add(412_i64)))), 1_i64);
            l.v14 = ((l.v145.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v14 as i64) <= (l.v11 as i64)) { 434 } else { 435 });
        }
        434 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v14 as i64), 0_i64]);
            return Some(435);
        }
        435 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v211 = (l.v145.wrapping_add(32_i64));
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = _mm_storel_ps(&[(l.v211.wrapping_add((l.v149.wrapping_add(352_i64)))), (l.v916 as i64)]);
            let _ = ((l.v211.wrapping_add((l.v149.wrapping_add(360_i64)))), 1065353216_i64);
            let _ = ((l.v211.wrapping_add((l.v149.wrapping_add(412_i64)))), 1_i64);
            return Some(if ((l.v58.wrapping_add(6483_i64)) != 0_i64) { 436 } else { 442 });
        }
        436 => {
            l.v212 = malloc(&[7_i64]);
            return Some(if (l.v212 == 0_i64) { 437 } else { 439 });
        }
        437 => {
            return Some(356);
        }
        438 => {
            return Some(439);
        }
        439 => {
            l.v213 = l.v212;
            let _ = ((l.v212.wrapping_add(3_i64)), 1953264993_i64);
            let _ = (l.v212, 1634100580_i64);
            return Some(if (l.v1069 > 0_i64) { 440 } else { 441 });
        }
        _ => None,
    }
}

// split-helper 12/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part11(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bbbfa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            let _ = free(&[l.v1070]);
            return Some(441);
        }
        441 => {
            l.v1069 = 0_i64;
            l.v1070 = l.v213;
            l.size = (7_i64 as u64);
            return Some(442);
        }
        442 => {
            return Some(if ((l.v1097 as i64) != 0_i64) { 443 } else { 481 });
        }
        443 => {
            return Some(if (l.v1069 != -1_i64) { 444 } else { 477 });
        }
        444 => {
            l.v79 = ((l.size as i64) as u64);
            return Some(if (((l.size as i64) & -9223372036854775808_i64) != 0_i64) { 445 } else { 447 });
        }
        445 => {
            return Some(897);
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(if ((l.size as i64) != 0_i64) { 448 } else { 452 });
        }
        448 => {
            l.v214 = l.v1070;
            l.v215 = malloc(&[(l.size as i64)]);
            return Some(if (l.v215 == 0_i64) { 449 } else { 451 });
        }
        449 => {
            return Some(357);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v216 = l.v215;
            let _ = memcpy(&[l.v215, l.v214, (l.v79 as i64)]);
            let _ = sub_bbbfa0(&[l.v58, l.v216, (l.v79 as i64), (l.src as i64)]);
            l.v218 = ((l.v217 as i64) as i32);
            l.v917 = ((l.v219 as i64) as i32);
            let _ = free(&[l.v216]);
            return Some(453);
        }
        452 => {
            let _ = sub_bbbfa0(&[l.v58, 1_i64, 0_i64, (l.src as i64)]);
            l.v218 = ((l.v562 as i64) as i32);
            l.v917 = ((l.v563 as i64) as i32);
            return Some(453);
        }
        453 => {
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v58.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v58.wrapping_add(11376_i64)) == 0_i64) { 454 } else { 455 });
        }
        454 => {
            l.v139 = (0_i64 as u64);
            return Some(455);
        }
        455 => {
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 456 } else { 458 });
        }
        456 => {
            return Some(457);
        }
        457 => {
            let _ = sub_172658(&[(l.v139 as i64), (l.v140 as i64), 0_i64]);
            return Some(458);
        }
        458 => {
            l.v564 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v564.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 459 } else { 461 });
        }
        459 => {
            return Some(332);
        }
        460 => {
            return Some(461);
        }
        461 => {
            l.v565 = (0_i64.wrapping_add(l.v564));
            l.v566 = ((l.v565.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v566 as i64) <= (l.v11 as i64)) { 462 } else { 464 });
        }
        462 => {
            return Some(187);
        }
        463 => {
            return Some(464);
        }
        464 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v567 = ((l.v565.wrapping_add(32_i64)).wrapping_add(l.v149));
            // field: CFrag::base ([f32; 3] @ +208)
            l.v568 = ((l.v567.wrapping_add(208_i64)) as i32);
            return Some(match (l.v568 as i64) {
                3_i64 => 466, /* unrecovered variant at 0x7a7780 */
                2_i64 => 468, /* unrecovered variant at 0x7a7780 */
                1_i64 => 470, /* unrecovered variant at 0x7a7780 */
                _ => 474, /* unrecovered default arm at 0x7a7780 */
            });
        }
        465 => {
            return Some(466);
        }
        466 => {
            l.v643 = (l.v567.wrapping_add(216_i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = ((l.v643.wrapping_add(32_i64)), (l.v218 as i64));
            // field: MeshOut::flags (u32 @ +36)
            let _ = ((l.v643.wrapping_add(36_i64)), (l.v917 as i64));
            return Some(476);
        }
        467 => {
            return Some(468);
        }
        468 => {
            let _ = ((l.v567.wrapping_add(212_i64)), (l.v218 as i64));
            let _ = ((l.v567.wrapping_add(216_i64)), (l.v917 as i64));
            return Some(476);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(if ((l.v567.wrapping_add(224_i64)) > 0_i64) { 471 } else { 472 });
        }
        471 => {
            let _ = free(&[(l.v567.wrapping_add(232_i64))]);
            return Some(472);
        }
        472 => {
            // field: CFrag::vcolor ([f32; 4] @ +224)
            let _ = ((l.v567.wrapping_add(224_i64)), -1_i64);
            let _ = ((l.v567.wrapping_add(232_i64)), (l.v218 as i64));
            let _ = ((l.v567.wrapping_add(236_i64)), (l.v917 as i64));
            return Some(476);
        }
        473 => {
            return Some(474);
        }
        474 => {
            return Some(476);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(477);
        }
        477 => {
            let _ = ((((l.v991.wrapping_add(1_i64)) as u32) as i64), (l.v1002.wrapping_add(1_i64)));
            let _ = ((l.v991.wrapping_add(0_i64)), (l.v1002.wrapping_add(0_i64)));
            l.v437 = -1_i64;
            l.v79 = (l.v977 as u64);
            l.v436 = (l.v973.wrapping_add(0_i64));
            l.v644 = _InterlockedDecrement64(&[(l.v973.wrapping_add(0_i64))]);
            l.v11 = ((l.v982 as i64) as u64);
            return Some(if (l.v644 != 0_i64) { 478 } else { 480 });
        }
        478 => {
            return Some(484);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part12(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_98dec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb40a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb84e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c12550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c15960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c19ce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(492);
        }
        481 => {
            l.v79 = (l.v977 as u64);
            l.v436 = (l.v973.wrapping_add(0_i64));
            return Some(if ((l.v1069 == -1_i64) || (((l.v1096 as i64) != 0_i64) || ({ let _ = sub_bb84e0(&[(l.v1014 as i64), l.v58, (l.v11 as i64), ((((l.v1002.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.src as i64)]); ({ let _ = ({ l.v437 = (l.v1014 as i64); (l.v437 as i64) }); ((l.v1014 as i64) == -1_i64) }) }))) { 482 } else { 487 });
        }
        482 => {
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            let _ = sub_bb7bc0(&[l.v58, (l.v1014 as i64), l.v1002, (l.src as i64), l.v209, l.v210]);
            let _ = ((l.v991.wrapping_add(0_i64)), (l.v1002.wrapping_add(0_i64)));
            let _ = ((((l.v991.wrapping_add(1_i64)) as u32) as i64), (l.v1002.wrapping_add(1_i64)));
            l.v437 = -1_i64;
            l.v440 = _InterlockedDecrement64(&[l.v436]);
            l.v11 = ((l.v982 as i64) as u64);
            return Some(if (l.v440 != 0_i64) { 483 } else { 486 });
        }
        483 => {
            return Some(484);
        }
        484 => {
            let _ = sub_bb8970(&[(l.src as i64)]);
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), l.v437);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v991.wrapping_add(1_i64)));
            let _ = (((l.v1000 as i64).wrapping_add(1_i64)), (l.v991.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), l.dest);
            return Some(608);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(491);
        }
        487 => {
            let _ = ((((l.v991.wrapping_add(1_i64)) as u32) as i64), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.v991.wrapping_add(0_i64)), ((l.v1014 as i64).wrapping_add(1_i64)));
            let _ = (l.dest, (0_i64.wrapping_add(4_i64)));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), (0_i64.wrapping_add(2_i64)));
            l.v438 = _InterlockedDecrement64(&[l.v436]);
            l.v11 = ((l.v982 as i64) as u64);
            return Some(if (l.v438 != 0_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(484);
        }
        489 => {
            return Some(490);
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(492);
        }
        492 => {
            let _ = sub_98dec0(&[l.v436]);
            return Some(484);
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v220 = (((l.v79 as i64).wrapping_add(1200_i64)) as f32);
            l.v221 = (((l.v79 as i64).wrapping_add(1208_i64)) as f32);
            l.v222 = (((l.v79 as i64).wrapping_add(1216_i64)) as f32);
            l.v223 = (((l.v79 as i64).wrapping_add(1224_i64)) as f32);
            l.v224 = (((l.v79 as i64).wrapping_add(1232_i64)) as f32);
            l.v225 = (((l.v79 as i64).wrapping_add(1240_i64)) as f32);
            l.v226 = (((l.v79 as i64).wrapping_add(1248_i64)) as f32);
            l.v227 = (((l.v79 as i64).wrapping_add(1256_i64)) as f32);
            let _ = sub_c19ce0(&[(l.v1000 as i64), l.v58, l.v1106, (l.v220 as i64), (l.v221 as i64), (l.v222 as i64), (l.v223 as i64), (l.v224 as i64), (l.v225 as i64), (l.v226 as i64), (l.v227 as i64)]);
            return Some(608);
        }
        495 => {
            return Some(496);
        }
        496 => {
            l.v104 = (((l.v79 as i64).wrapping_add(1200_i64)) as f32);
            l.v105 = (((l.v79 as i64).wrapping_add(1208_i64)) as f32);
            l.v106 = (((l.v79 as i64).wrapping_add(1216_i64)) as f32);
            l.v107 = (((l.v79 as i64).wrapping_add(1224_i64)) as f32);
            l.v108 = (((l.v79 as i64).wrapping_add(1232_i64)) as f32);
            let _ = sub_c12550(&[((l.v1000 as i64).wrapping_add(1_i64)), l.v58, l.v1106, (l.v104 as i64), (l.v105 as i64), (l.v106 as i64), (l.v107 as i64), (l.v108 as i64)]);
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), -1_i64);
            return Some(608);
        }
        497 => {
            return Some(498);
        }
        498 => {
            return Some(if ((l.v58.wrapping_add(6483_i64)) != 0_i64) { 499 } else { 501 });
        }
        499 => {
            return Some(607);
        }
        500 => {
            return Some(501);
        }
        501 => {
            l.v982 = ((l.v11 as i64) as u64);
            let _ = (l.v973, ((l.v79 as i64).wrapping_add(1200_i64)));
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), ((l.v79 as i64).wrapping_add(1216_i64)));
            l.v392 = (((l.v79 as i64).wrapping_add(1224_i64)) as i128);
            l.v393 = (((l.v79 as i64).wrapping_add(1232_i64)) as f32);
            l.v925 = ((l.v393 as i64) as f32);
            l.v977 = (l.v79 as i64);
            l.v394 = (((l.v79 as i64).wrapping_add(1240_i64)) as f32);
            l.v948 = ((l.v394 as i64) as f32);
            let _ = ((l.v392 as i64), (l.v392 as i64));
            let _ = (l.v969, (l.v392 as i64));
            let _ = sub_bb40a0(&[(l.src as i64), l.v1106]);
            l.v395 = (_mm_cmpunord_ss(&[(((l.v948 as i64) as u32) as i64), (((l.v948 as i64) as u32) as i64)]) as i128);
            l.v396 = (l.v969 as i128);
            let _ = (((l.v396 as i64).wrapping_add(0_i64)), fminf(&[l.v969, (l.v948 as i64)]));
            l.v397 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v395 as i64), (l.v396 as i64)]), _mm_and_ps(&[(l.v395 as i64), l.v969])]) as i128);
            let _ = (((l.v397 as i64).wrapping_add(0_i64)), (((l.v397 as i64).wrapping_add(0_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))));
            let _ = (l.v969, (l.v397 as i64));
            l.v398 = sub_c15960(&[l.v984, (l.src as i64), (((l.v925 as i64) as u32) as i64), (l.v397 as i64)]);
            l.v404 = (sub_bb7110(&[l.v58, l.v401, l.v399, l.v400, l.v402, (l.v403 as i64)]) as u32);
            l.v406 = ((l.v405 as i64) as u32);
            l.v407 = (sub_bb7500(&[l.v58, l.v398]) as u32);
            // field: RenderSceneState::last_built_handle (u32 @ +11500)
            l.v139 = ((l.v58.wrapping_add(11500_i64)) as u64);
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 502 } else { 504 });
        }
        502 => {
            return Some(457);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v409 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v409.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 505 } else { 507 });
        }
        505 => {
            return Some(332);
        }
        506 => {
            return Some(507);
        }
        507 => {
            let _ = (((l.v1014 as i64).wrapping_add(4_i64)), __PAIR64__(&[(l.v408 as i64), (l.v407 as i64)]));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.v406 as i64), (l.v404 as i64)]));
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as i128);
            let _ = sub_bb7810(&[l.v991, (0_i64.wrapping_add(l.v409)), (l.v1014 as i64)]);
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v58.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v58.wrapping_add(11376_i64)) == 0_i64) { 508 } else { 509 });
        }
        508 => {
            l.v139 = (0_i64 as u64);
            return Some(509);
        }
        509 => {
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 510 } else { 512 });
        }
        510 => {
            return Some(457);
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v410 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v410.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 513 } else { 515 });
        }
        513 => {
            return Some(332);
        }
        514 => {
            return Some(515);
        }
        515 => {
            l.v411 = (0_i64.wrapping_add(l.v410));
            l.v412 = ((((l.v991.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v413 = ((l.v411.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v413 as i64) <= (((l.v991.wrapping_add(0_i64)) as u32) as i64)) { 516 } else { 517 });
        }
        516 => {
            let _ = sub_172658(&[(((l.v991.wrapping_add(0_i64)) as u32) as i64), (l.v413 as i64), 0_i64]);
            return Some(517);
        }
        517 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v414 = (l.v411.wrapping_add(32_i64));
            l.v415 = (432_i64.wrapping_mul((((l.v991.wrapping_add(0_i64)) as u32) as i64)));
            l.v416 = ((l.v969.wrapping_add(0_i64)) as i32);
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = ((l.v414.wrapping_add((l.v415.wrapping_add(352_i64)))), (l.v969.wrapping_add(0_i64)));
            let _ = ((l.v414.wrapping_add((l.v415.wrapping_add(356_i64)))), (l.v925 as i64));
            let _ = ((l.v414.wrapping_add((l.v415.wrapping_add(360_i64)))), (l.v416 as i64));
            let _ = ((l.v414.wrapping_add((l.v415.wrapping_add(412_i64)))), 1_i64);
            l.v417 = ((l.v411.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v417 as i64) <= (l.v412 as i64)) { 518 } else { 519 });
        }
        518 => {
            let _ = sub_172658(&[(l.v412 as i64), (l.v417 as i64), 0_i64]);
            return Some(519);
        }
        519 => {
            l.v418 = ((l.v974 as i64) as f32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v419 = (l.v411.wrapping_add(32_i64));
            let _ = ((l.v419.wrapping_add((l.v415.wrapping_add(328_i64)))), (l.v973.wrapping_add(0_i64)));
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = ((l.v419.wrapping_add((l.v415.wrapping_add(336_i64)))), (l.v418 as i64));
            let _ = ((l.v419.wrapping_add((l.v415.wrapping_add(412_i64)))), 1_i64);
            l.v420 = ((l.v411.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v420 as i64) <= (l.v412 as i64)) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part13(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1ba4e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_98dec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb40a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb64e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb84e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = sub_172658(&[(l.v412 as i64), (l.v420 as i64), 0_i64]);
            return Some(521);
        }
        521 => {
            l.v421 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1088 as i64) != 0_i64) { 522 } else { 530 });
        }
        522 => {
            let _ = ((l.v422 as i64), (l.v1089 as i64));
            return Some(if ((l.v1086 as i64) != 0_i64) { 523 } else { 529 });
        }
        523 => {
            return Some(524);
        }
        524 => {
            let _ = ((l.v423 as i64), (l.v1087 as i64));
            return Some(if ((l.v1090 as i64) == 0_i64) { 525 } else { 527 });
        }
        525 => {
            return Some(538);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(536);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(534);
        }
        530 => {
            l.v422 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1086 as i64) != 0_i64) { 531 } else { 533 });
        }
        531 => {
            return Some(524);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(534);
        }
        534 => {
            l.v423 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1090 as i64) != 0_i64) { 535 } else { 537 });
        }
        535 => {
            return Some(536);
        }
        536 => {
            let _ = ((l.v421 as i64), (l.v1091 as i64));
            return Some(537);
        }
        537 => {
            return Some(538);
        }
        538 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = sub_bb7a10(&[((l.v411.wrapping_add(32_i64)).wrapping_add(l.v415)), (l.v422 as i64), (l.v423 as i64), (l.v421 as i64)]);
            return Some(if ((l.v1075 as i64) == 1_i64) { 539 } else { 548 });
        }
        539 => {
            l.v454 = ((l.v1076 as i64) as f32);
            return Some(if ((l.v1076 as i64) != ((0.0_f64).to_bits() as i64)) { 540 } else { 547 });
        }
        540 => {
            l.v455 = ((l.v1077 as i64) as i32);
            l.v456 = ((l.v1092 as i64) as i32);
            return Some(if ((l.v1092 as i64) == -1_i64) { 541 } else { 542 });
        }
        541 => {
            l.v456 = (121_i64 as i32);
            return Some(542);
        }
        542 => {
            l.v457 = (((l.v456 as i64) & 95_i64) as i32);
            return Some(if (((l.v456 as i64).wrapping_sub(97_i64)) >= 26_i64) { 543 } else { 544 });
        }
        543 => {
            l.v457 = ((l.v456 as i64) as i32);
            return Some(544);
        }
        544 => {
            l.v458 = ((l.v1078 as i64) as i32);
            l.v459 = (l.v58.wrapping_add(4272_i64));
            return Some(if (l.v459 == (l.v58.wrapping_add(4256_i64))) { 545 } else { 546 });
        }
        545 => {
            l.v939 = ((l.v1076 as i64) as f32);
            let _ = ((((l.v969.wrapping_add(0_i64)) as u32) as i64), (l.v1078 as i64));
            let _ = sub_1ba4e0(&[(l.v58.wrapping_add(4256_i64))]);
            l.v458 = ((l.v969.wrapping_add(0_i64)) as i32);
            l.v454 = ((l.v939 as i64) as f32);
            return Some(546);
        }
        546 => {
            l.v460 = (l.v58.wrapping_add(4264_i64));
            l.v461 = (5_i64.wrapping_mul(l.v459));
            let _ = ((l.v460.wrapping_add((8_i64.wrapping_mul(l.v461)))), (l.v455 as i64));
            let _ = ((l.v460.wrapping_add(((8_i64.wrapping_mul(l.v461)).wrapping_add(4_i64)))), (l.v458 as i64));
            let _ = ((l.v460.wrapping_add(((8_i64.wrapping_mul(l.v461)).wrapping_add(8_i64)))), (l.v457 as i64));
            let _ = ((l.v460.wrapping_add(((8_i64.wrapping_mul(l.v461)).wrapping_add(12_i64)))), (l.v991.wrapping_add(0_i64)));
            // field: MeshIn::flags (u32 @ +20)
            let _ = ((l.v460.wrapping_add(((8_i64.wrapping_mul(l.v461)).wrapping_add(20_i64)))), (l.v991.wrapping_add(1_i64)));
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = ((l.v460.wrapping_add(((8_i64.wrapping_mul(l.v461)).wrapping_add(24_i64)))), (l.v454 as i64));
            let _ = ((l.v460.wrapping_add(((8_i64.wrapping_mul(l.v461)).wrapping_add(28_i64)))), 0_i64);
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = ((l.v460.wrapping_add(((8_i64.wrapping_mul(l.v461)).wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v58.wrapping_add(4272_i64)), (l.v459.wrapping_add(1_i64)));
            return Some(547);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(if ((l.v1069 == -1_i64) || (((l.v1096 as i64) != 0_i64) || ({ let _ = sub_bb84e0(&[(l.v1014 as i64), l.v58, (l.v412 as i64), ((((l.v991.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.src as i64)]); ({ let _ = ({ l.v462 = (l.v1014 as i64); (l.v462 as i64) }); ((l.v1014 as i64) == -1_i64) }) }))) { 549 } else { 550 });
        }
        549 => {
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            let _ = sub_bb7bc0(&[l.v58, (l.v1014 as i64), l.v991, (l.src as i64), l.v452, l.v453]);
            let _ = ((l.v1002.wrapping_add(0_i64)), (l.v991.wrapping_add(0_i64)));
            let _ = ((((l.v1002.wrapping_add(1_i64)) as u32) as i64), (l.v991.wrapping_add(1_i64)));
            l.v462 = -1_i64;
            return Some(551);
        }
        550 => {
            let _ = ((((l.v1002.wrapping_add(1_i64)) as u32) as i64), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.v1002.wrapping_add(0_i64)), ((l.v1014 as i64).wrapping_add(1_i64)));
            let _ = (l.dest, (0_i64.wrapping_add(4_i64)));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), (0_i64.wrapping_add(2_i64)));
            return Some(551);
        }
        551 => {
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), l.v462);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v1002.wrapping_add(1_i64)));
            let _ = (((l.v1000 as i64).wrapping_add(1_i64)), (l.v1002.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), l.dest);
            l.v463 = _InterlockedDecrement64(&[l.v398]);
            l.v11 = ((l.v982 as i64) as u64);
            return Some(if (l.v463 == 0_i64) { 552 } else { 553 });
        }
        552 => {
            let _ = sub_98dec0(&[l.v398]);
            return Some(553);
        }
        553 => {
            let _ = sub_bb8970(&[(l.src as i64)]);
            l.v79 = (l.v977 as u64);
            return Some(608);
        }
        554 => {
            return Some(555);
        }
        555 => {
            l.v982 = ((l.v11 as i64) as u64);
            let _ = ((l.v973.wrapping_add(0_i64)), ((l.v79 as i64).wrapping_add(1200_i64)));
            l.v266 = (((l.v79 as i64).wrapping_add(1224_i64)) as f32);
            let _ = (l.v969, (l.v266 as i64));
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), ((l.v79 as i64).wrapping_add(1208_i64)));
            l.v267 = (((l.v79 as i64).wrapping_add(1232_i64)) as f32);
            l.v920 = ((l.v267 as i64) as f32);
            l.v971 = ((l.v79 as i64).wrapping_add(1216_i64));
            l.v977 = (l.v79 as i64);
            l.v268 = (((l.v79 as i64).wrapping_add(1240_i64)) as f32);
            l.v946 = ((l.v268 as i64) as f32);
            let _ = sub_bb40a0(&[(l.src as i64), l.v1106]);
            l.v269 = sub_bb64e0(&[l.v984, (l.src as i64), l.v969, (l.v920 as i64), (l.v946 as i64)]);
            l.v275 = (sub_bb7110(&[l.v58, l.v272, l.v270, l.v271, l.v273, (l.v274 as i64)]) as u32);
            l.v277 = ((l.v276 as i64) as u32);
            l.v278 = (sub_bb7500(&[l.v58, l.v269]) as u32);
            // field: RenderSceneState::last_built_handle (u32 @ +11500)
            l.v139 = ((l.v58.wrapping_add(11500_i64)) as u64);
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 556 } else { 558 });
        }
        556 => {
            return Some(457);
        }
        557 => {
            return Some(558);
        }
        558 => {
            l.v280 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v280.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 559 } else { 561 });
        }
        559 => {
            return Some(332);
        }
        _ => None,
    }
}

// split-helper 15/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part14(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb84e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            let _ = (((l.v1014 as i64).wrapping_add(4_i64)), __PAIR64__(&[(l.v279 as i64), (l.v278 as i64)]));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.v277 as i64), (l.v275 as i64)]));
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as i128);
            let _ = sub_bb7810(&[l.v1002, (0_i64.wrapping_add(l.v280)), (l.v1014 as i64)]);
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v58.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v58.wrapping_add(11376_i64)) == 0_i64) { 562 } else { 563 });
        }
        562 => {
            l.v139 = (0_i64 as u64);
            return Some(563);
        }
        563 => {
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 564 } else { 566 });
        }
        564 => {
            return Some(457);
        }
        565 => {
            return Some(566);
        }
        566 => {
            l.v281 = (l.v58.wrapping_add(11256_i64));
            return Some(if ((l.v281.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 567 } else { 569 });
        }
        567 => {
            return Some(332);
        }
        568 => {
            return Some(569);
        }
        569 => {
            l.v282 = ((296_i64.wrapping_mul((l.v139 as i64))).wrapping_add(l.v281));
            l.v11 = ((((l.v1002.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v283 = ((l.v282.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v283 as i64) <= (((l.v1002.wrapping_add(0_i64)) as u32) as i64)) { 570 } else { 572 });
        }
        570 => {
            return Some(134);
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v284 = (l.v973 as f32);
            l.v285 = ((l.v974 as i64) as f32);
            l.v286 = (l.v971 as f32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v287 = (l.v282.wrapping_add(32_i64));
            l.v288 = (432_i64.wrapping_mul((((l.v1002.wrapping_add(0_i64)) as u32) as i64)));
            let _ = ((l.v287.wrapping_add((l.v288.wrapping_add(328_i64)))), (l.v284 as i64));
            let _ = ((l.v287.wrapping_add((l.v288.wrapping_add(332_i64)))), ((l.v285 as i64).wrapping_add(((l.v920 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))));
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = ((l.v287.wrapping_add((l.v288.wrapping_add(336_i64)))), (l.v286 as i64));
            let _ = ((l.v287.wrapping_add((l.v288.wrapping_add(412_i64)))), 1_i64);
            l.v289 = ((l.v282.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v289 as i64) <= (l.v11 as i64)) { 573 } else { 574 });
        }
        573 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v289 as i64), 0_i64]);
            return Some(574);
        }
        574 => {
            l.v290 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1088 as i64) != 0_i64) { 575 } else { 583 });
        }
        575 => {
            let _ = ((l.v291 as i64), (l.v1089 as i64));
            return Some(if ((l.v1086 as i64) != 0_i64) { 576 } else { 582 });
        }
        576 => {
            return Some(577);
        }
        577 => {
            let _ = ((l.v292 as i64), (l.v1087 as i64));
            l.v921 = (((l.v920 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f32);
            return Some(if ((l.v1090 as i64) == 0_i64) { 578 } else { 580 });
        }
        578 => {
            return Some(591);
        }
        579 => {
            return Some(580);
        }
        580 => {
            return Some(589);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(587);
        }
        583 => {
            l.v291 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1086 as i64) != 0_i64) { 584 } else { 586 });
        }
        584 => {
            return Some(577);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(587);
        }
        587 => {
            l.v292 = (((0.0_f64).to_bits() as i64) as f64);
            l.v921 = (((l.v920 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f32);
            return Some(if ((l.v1090 as i64) != 0_i64) { 588 } else { 590 });
        }
        588 => {
            return Some(589);
        }
        589 => {
            let _ = ((l.v290 as i64), (l.v1091 as i64));
            return Some(590);
        }
        590 => {
            return Some(591);
        }
        591 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = sub_bb7a10(&[(l.v288.wrapping_add((l.v282.wrapping_add(32_i64)))), (l.v291 as i64), (l.v292 as i64), (l.v290 as i64)]);
            l.v429 = ((l.v282.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v429 as i64) <= (l.v11 as i64)) { 592 } else { 593 });
        }
        592 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v429 as i64), 0_i64]);
            return Some(593);
        }
        593 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v430 = (l.v282.wrapping_add(32_i64));
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = ((l.v430.wrapping_add((l.v288.wrapping_add(352_i64)))), (l.v969.wrapping_mul(((0.5_f64).to_bits() as i64))));
            let _ = ((l.v430.wrapping_add((l.v288.wrapping_add(356_i64)))), (l.v921 as i64));
            let _ = ((l.v430.wrapping_add((l.v288.wrapping_add(360_i64)))), ((l.v946 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))));
            let _ = ((l.v430.wrapping_add((l.v288.wrapping_add(412_i64)))), 1_i64);
            return Some(if ((l.v1069 == -1_i64) || (((l.v1096 as i64) != 0_i64) || ({ let _ = sub_bb84e0(&[(l.v1014 as i64), l.v58, (l.v11 as i64), ((((l.v1002.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.src as i64)]); ({ let _ = ({ l.v431 = (l.v1014 as i64); (l.v431 as i64) }); ((l.v1014 as i64) == -1_i64) }) }))) { 594 } else { 598 });
        }
        594 => {
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            let _ = sub_bb7bc0(&[l.v58, (l.v1014 as i64), l.v1002, (l.src as i64), l.v427, l.v428]);
            let _ = ((l.v991.wrapping_add(0_i64)), (l.v1002.wrapping_add(0_i64)));
            let _ = ((((l.v991.wrapping_add(1_i64)) as u32) as i64), (l.v1002.wrapping_add(1_i64)));
            l.v431 = -1_i64;
            l.v433 = _InterlockedDecrement64(&[l.v269]);
            l.v11 = ((l.v982 as i64) as u64);
            return Some(if (l.v433 != 0_i64) { 595 } else { 597 });
        }
        595 => {
            return Some(603);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(602);
        }
        598 => {
            let _ = ((((l.v991.wrapping_add(1_i64)) as u32) as i64), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.v991.wrapping_add(0_i64)), ((l.v1014 as i64).wrapping_add(1_i64)));
            let _ = (l.dest, (0_i64.wrapping_add(4_i64)));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), (0_i64.wrapping_add(2_i64)));
            l.v432 = _InterlockedDecrement64(&[l.v269]);
            l.v11 = ((l.v982 as i64) as u64);
            return Some(if (l.v432 != 0_i64) { 599 } else { 601 });
        }
        599 => {
            return Some(603);
        }
        _ => None,
    }
}

// split-helper 16/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part15(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_98dec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb40a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1b190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(602);
        }
        602 => {
            let _ = sub_98dec0(&[l.v269]);
            return Some(603);
        }
        603 => {
            let _ = sub_bb8970(&[(l.src as i64)]);
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), l.v431);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v991.wrapping_add(1_i64)));
            let _ = (((l.v1000 as i64).wrapping_add(1_i64)), (l.v991.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), l.dest);
            l.v434 = (0_i64 as i32);
            l.v435 = (0_i64 as i8);
            l.v79 = (l.v977 as u64);
            return Some(655);
        }
        604 => {
            return Some(605);
        }
        605 => {
            return Some(if ((l.v58.wrapping_add(6483_i64)) != 0_i64) { 606 } else { 610 });
        }
        606 => {
            return Some(607);
        }
        607 => {
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), -2_i64);
            return Some(608);
        }
        608 => {
            l.v434 = (0_i64 as i32);
            l.v435 = (0_i64 as i8);
            return Some(655);
        }
        609 => {
            return Some(610);
        }
        610 => {
            l.v228 = ((l.v11 as i64) as u64);
            let _ = (l.v945, ((l.v79 as i64).wrapping_add(1200_i64)));
            let _ = ((l.v973.wrapping_add(0_i64)), ((l.v79 as i64).wrapping_add(1216_i64)));
            l.v918 = (((l.v79 as i64).wrapping_add(1224_i64)) as i128);
            l.v229 = ((l.v79 as i64) as u64);
            let _ = ((l.v969.wrapping_add(0_i64)), ((l.v79 as i64).wrapping_add(1240_i64)));
            let _ = sub_bb40a0(&[(l.src as i64), l.v1106]);
            l.v230 = sub_c1b190(&[l.v984, (l.src as i64)]);
            l.v236 = (sub_bb7110(&[l.v58, l.v233, l.v231, l.v232, l.v234, (l.v235 as i64)]) as u32);
            l.v238 = ((l.v237 as i64) as u32);
            l.v239 = (sub_bb7500(&[l.v58, l.v230]) as u32);
            // field: RenderSceneState::last_built_handle (u32 @ +11500)
            l.v139 = ((l.v58.wrapping_add(11500_i64)) as u64);
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 611 } else { 613 });
        }
        611 => {
            return Some(457);
        }
        612 => {
            return Some(613);
        }
        613 => {
            l.v241 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v241.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 614 } else { 616 });
        }
        614 => {
            return Some(332);
        }
        615 => {
            return Some(616);
        }
        616 => {
            let _ = (((l.v1014 as i64).wrapping_add(4_i64)), __PAIR64__(&[(l.v240 as i64), (l.v239 as i64)]));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR64__(&[(l.v238 as i64), (l.v236 as i64)]));
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as i128);
            let _ = sub_bb7810(&[l.v991, (0_i64.wrapping_add(l.v241)), (l.v1014 as i64)]);
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v58.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v58.wrapping_add(11376_i64)) == 0_i64) { 617 } else { 618 });
        }
        617 => {
            l.v139 = (0_i64 as u64);
            return Some(618);
        }
        618 => {
            l.v140 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 619 } else { 621 });
        }
        619 => {
            return Some(457);
        }
        620 => {
            return Some(621);
        }
        621 => {
            l.v242 = (l.v58.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v242.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 622 } else { 624 });
        }
        622 => {
            return Some(332);
        }
        623 => {
            return Some(624);
        }
        624 => {
            l.v243 = (0_i64.wrapping_add(l.v242));
            l.v11 = ((((l.v991.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v244 = ((l.v243.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v244 as i64) <= (((l.v991.wrapping_add(0_i64)) as u32) as i64)) { 625 } else { 627 });
        }
        625 => {
            return Some(794);
        }
        626 => {
            return Some(627);
        }
        627 => {
            l.v245 = (l.v969 as f32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v246 = (l.v243.wrapping_add(32_i64));
            l.v247 = (432_i64.wrapping_mul((((l.v991.wrapping_add(0_i64)) as u32) as i64)));
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = _mm_storel_ps(&[(l.v246.wrapping_add((l.v247.wrapping_add(352_i64)))), _mm_mul_ps(&[_mm_cvtpd_ps(&[(l.v918 as i64)]), 0_i64])]);
            let _ = ((l.v246.wrapping_add((l.v247.wrapping_add(360_i64)))), ((l.v245 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))));
            let _ = ((l.v246.wrapping_add((l.v247.wrapping_add(412_i64)))), 1_i64);
            l.v248 = ((l.v243.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v248 as i64) <= (l.v11 as i64)) { 628 } else { 629 });
        }
        628 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v248 as i64), 0_i64]);
            return Some(629);
        }
        629 => {
            l.v249 = (l.v973 as f32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v250 = (l.v243.wrapping_add(32_i64));
            let _ = ((l.v250.wrapping_add((l.v247.wrapping_add(328_i64)))), (l.v945.wrapping_add(0_i64)));
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = ((l.v250.wrapping_add((l.v247.wrapping_add(336_i64)))), (l.v249 as i64));
            let _ = ((l.v250.wrapping_add((l.v247.wrapping_add(412_i64)))), 1_i64);
            l.v251 = ((l.v243.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v251 as i64) <= (l.v11 as i64)) { 630 } else { 631 });
        }
        630 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v251 as i64), 0_i64]);
            return Some(631);
        }
        631 => {
            l.v252 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1088 as i64) != 0_i64) { 632 } else { 641 });
        }
        632 => {
            let _ = ((l.v253 as i64), (l.v1089 as i64));
            return Some(if ((l.v1086 as i64) == 0_i64) { 633 } else { 640 });
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v254 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1090 as i64) == 0_i64) { 635 } else { 637 });
        }
        635 => {
            return Some(649);
        }
        636 => {
            return Some(637);
        }
        637 => {
            return Some(638);
        }
        638 => {
            let _ = ((l.v252 as i64), (l.v1091 as i64));
            return Some(649);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part16(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_98dec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb84e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1a740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2a464 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(645);
        }
        641 => {
            l.v253 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1086 as i64) == 0_i64) { 642 } else { 644 });
        }
        642 => {
            return Some(634);
        }
        643 => {
            return Some(644);
        }
        644 => {
            return Some(645);
        }
        645 => {
            let _ = ((l.v254 as i64), (l.v1087 as i64));
            return Some(if ((l.v1090 as i64) != 0_i64) { 646 } else { 648 });
        }
        646 => {
            return Some(638);
        }
        647 => {
            return Some(648);
        }
        648 => {
            return Some(649);
        }
        649 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = sub_bb7a10(&[((l.v243.wrapping_add(32_i64)).wrapping_add(l.v247)), (l.v253 as i64), (l.v254 as i64), (l.v252 as i64)]);
            return Some(if ((l.v1069 == -1_i64) || (((l.v1096 as i64) != 0_i64) || ({ let _ = sub_bb84e0(&[(l.v1014 as i64), l.v58, (l.v11 as i64), ((((l.v991.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.src as i64)]); ({ let _ = ({ l.v451 = (l.v1014 as i64); (l.v451 as i64) }); ((l.v1014 as i64) == -1_i64) }) }))) { 650 } else { 651 });
        }
        650 => {
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            let _ = sub_bb7bc0(&[l.v58, (l.v1014 as i64), l.v991, (l.src as i64), l.v449, l.v450]);
            let _ = ((l.v1002.wrapping_add(0_i64)), (l.v991.wrapping_add(0_i64)));
            let _ = ((((l.v1002.wrapping_add(1_i64)) as u32) as i64), (l.v991.wrapping_add(1_i64)));
            l.v451 = -1_i64;
            return Some(652);
        }
        651 => {
            let _ = ((((l.v1002.wrapping_add(1_i64)) as u32) as i64), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.v1002.wrapping_add(0_i64)), ((l.v1014 as i64).wrapping_add(1_i64)));
            let _ = (l.dest, (0_i64.wrapping_add(4_i64)));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), (0_i64.wrapping_add(2_i64)));
            return Some(652);
        }
        652 => {
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), l.v451);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v1002.wrapping_add(1_i64)));
            let _ = (((l.v1000 as i64).wrapping_add(1_i64)), (l.v1002.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), l.dest);
            l.v11 = ((l.v228 as i64) as u64);
            return Some(if (_InterlockedDecrement64(&[l.v230]) == 0_i64) { 653 } else { 654 });
        }
        653 => {
            let _ = sub_98dec0(&[l.v230]);
            return Some(654);
        }
        654 => {
            let _ = sub_bb8970(&[(l.src as i64)]);
            l.v434 = (0_i64 as i32);
            l.v435 = (0_i64 as i8);
            l.v79 = ((l.v229 as i64) as u64);
            return Some(655);
        }
        655 => {
            l.v464 = (0_i64 as f64);
            l.v465 = ((0_i64.wrapping_add(2_i64)) as f64);
            let _ = (0_i64, 0_i64);
            l.v1062 = ((l.v1000 as i64) as i128);
            l.v466 = ((l.v1000 as i64).wrapping_add(0_i64));
            return Some(if (((l.v79 as i64).wrapping_add(1288_i64)) == 0_i64) { 656 } else { 667 });
        }
        656 => {
            return Some(if (((l.v1000 as i64).wrapping_add(0_i64)) == -1_i64) { 657 } else { 663 });
        }
        657 => {
            let _ = ({ let _ = l.v58; ((l.v1000 as i64).wrapping_add(1_i64)) });
            return Some(if ((l.v435 as i64) == 0_i64) { 658 } else { 660 });
        }
        658 => {
            return Some(668);
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(661);
        }
        661 => {
            let _ = ({ let _ = l.v58; l.v1051 });
            return Some(668);
        }
        662 => {
            return Some(663);
        }
        663 => {
            return Some(if ((l.v435 as i64) != 0_i64) { 664 } else { 666 });
        }
        664 => {
            return Some(661);
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(667);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(if ((((l.v79 as i64).wrapping_add(1312_i64)) | (if (l.v466 == -2_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 669 } else { 670 });
        }
        669 => {
            let _ = sub_c1a740(&[l.v58, (l.v1062 as i64), 0_i64]);
            return Some(670);
        }
        670 => {
            l.v467 = l.v986;
            return Some(if (l.v986 == (l.v999.wrapping_add(0_i64))) { 671 } else { 672 });
        }
        671 => {
            let _ = sub_18d620(&[l.v999, (l.v464 as i64), (l.v465 as i64), (l.v90 as i64)]);
            l.v11 = ((l.v999.wrapping_add(1_i64)) as u64);
            return Some(672);
        }
        672 => {
            l.v468 = (48_i64.wrapping_mul(l.v467));
            l.v469 = (_mm_load_si128(&[(l.v1062 as i64)]) as i128);
            l.v470 = (0_i64 as i128);
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = (((l.v11 as i64).wrapping_add((l.v468.wrapping_add(32_i64)))), (0_i64.wrapping_add(2_i64)));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = (((l.v11 as i64).wrapping_add((l.v468.wrapping_add(16_i64)))), (l.v470 as i64));
            let _ = (((l.v11 as i64).wrapping_add(l.v468)), (l.v469 as i64));
            l.v81 = (l.v467.wrapping_add(1_i64));
            let _ = ((l.v999.wrapping_add(2_i64)), l.v81);
            l.v471 = l.v1010;
            return Some(if (l.v1010 == (l.v1009 as i64)) { 673 } else { 674 });
        }
        673 => {
            let _ = sub_d2a464(&[(l.v1009 as i64)]);
            return Some(674);
        }
        674 => {
            l.v472 = ((l.v1009 as i64).wrapping_add(1_i64));
            l.v473 = (16_i64.wrapping_mul(l.v471));
            let _ = ((((l.v1009 as i64).wrapping_add(1_i64)).wrapping_add(l.v473)), (l.v434 as i64));
            let _ = ((l.v472.wrapping_add((l.v473.wrapping_add(4_i64)))), l.v1051);
            l.v474 = (l.v1052 as i64);
            let _ = ((l.v472.wrapping_add((l.v473.wrapping_add(12_i64)))), (l.v1052 as i64));
            l.v1010 = (l.v471.wrapping_add(1_i64));
            let _ = ((l.v73 as i64), sub_612930(&[l.v1106, (l.v87 as i64), l.v474, (16_i64.wrapping_mul(l.v471)), l.v88]));
            l.v80 = ((l.v976 as i64) as f64);
            l.v79 = ((l.v79 as i64).wrapping_add(1320_i64) as u64);
            let _ = (0_i64.wrapping_add(0_i64));
            return Some(if ((l.v79 as i64) == (l.v976 as i64)) { 675 } else { 677 });
        }
        675 => {
            return Some(751);
        }
        676 => {
            return Some(677);
        }
        677 => {
            return Some(748);
        }
        678 => {
            return Some(679);
        }
        679 => {
            l.v300 = (((l.v79 as i64).wrapping_add(1264_i64)) as f32);
            let _ = (((l.v1014 as i64).wrapping_add(4_i64)), ((l.v79 as i64).wrapping_add(1248_i64)));
            let _ = (((l.v1014 as i64).wrapping_add(3_i64)), (l.v300 as i64));
            l.v1014 = ((((((l.v1014 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as i128);
            l.v301 = (((l.v79 as i64).wrapping_add(1224_i64)) as i128);
            l.v302 = (((l.v79 as i64).wrapping_add(1232_i64)) as i128);
            let _ = ((l.v301 as i64), (l.v301 as i64));
            let _ = ((l.v302 as i64), (l.v302 as i64));
            l.v303 = (((l.v79 as i64).wrapping_add(1240_i64)) as i128);
            let _ = ((l.v303 as i64), (l.v303 as i64));
            l.v304 = (((l.v79 as i64).wrapping_add(1272_i64)) as i128);
            let _ = (((l.v304 as i64).wrapping_add(0_i64)), (l.v304 as i64));
            return Some(if (((l.v79 as i64).wrapping_add(1280_i64)) != 0_i64) { 680 } else { 684 });
        }
        _ => None,
    }
}

// split-helper 18/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part17(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_c1f780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c6c560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            let _ = (((l.src as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_c6c560(&[l.v997, l.v58, l.v1106, (l.v1014 as i64), (l.src as i64), 0_i64, (l.v301 as i64), (l.v302 as i64), (l.v303 as i64), (l.v304 as i64)]);
            return Some(if (((l.v79 as i64).wrapping_add(1192_i64)) != 1_i64) { 681 } else { 683 });
        }
        681 => {
            return Some(722);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(688);
        }
        684 => {
            let _ = (((l.src as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_c1f780(&[l.v997, l.v58, l.v1106, (l.v1014 as i64), (l.src as i64), ((l.v79 as i64).wrapping_add(1281_i64)), 0_i64]);
            return Some(if (((l.v79 as i64).wrapping_add(1192_i64)) != 1_i64) { 685 } else { 687 });
        }
        685 => {
            return Some(722);
        }
        686 => {
            return Some(687);
        }
        687 => {
            return Some(688);
        }
        688 => {
            l.v424 = (l.v997.wrapping_add(0_i64));
            l.v425 = ((l.v998 as i64) as u64);
            l.v426 = (l.v58.wrapping_add(11256_i64));
            l.v87 = ((l.v58.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v87 as i64) <= (l.v998 as i64)) { 689 } else { 693 });
        }
        689 => {
            return Some(if ((l.v87 as i64) == 0_i64) { 690 } else { 692 });
        }
        690 => {
            return Some(722);
        }
        691 => {
            return Some(692);
        }
        692 => {
            return Some(712);
        }
        693 => {
            return Some(if ((l.v426.wrapping_add((296_i64.wrapping_mul((l.v998 as i64))))) != -1_i64) { 694 } else { 711 });
        }
        694 => {
            l.v88 = (l.v426.wrapping_add((296_i64.wrapping_mul((l.v998 as i64)))));
            return Some(if ((l.v88.wrapping_add(288_i64)) == (l.v998 as i64)) { 695 } else { 710 });
        }
        695 => {
            return Some(if ((l.v998 as i64) >= (l.v87 as i64)) { 696 } else { 698 });
        }
        696 => {
            return Some(722);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(699);
        }
        699 => {
            l.v443 = (296_i64.wrapping_mul((l.v425 as i64)));
            return Some(if ((l.v426.wrapping_add(l.v443)) != -1_i64) { 700 } else { 708 });
        }
        700 => {
            l.v444 = (l.v443.wrapping_add(l.v426));
            return Some(if (((l.v444.wrapping_add(8_i64)) > (l.v997.wrapping_add(0_i64))) && (((l.v444.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v997.wrapping_add(0_i64)))))) == (l.v997.wrapping_add(1_i64)))) { 701 } else { 707 });
        }
        701 => {
            l.v87 = ((l.v444.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v87 as i64) <= (l.v997.wrapping_add(0_i64))) { 702 } else { 704 });
        }
        702 => {
            return Some(944);
        }
        703 => {
            return Some(704);
        }
        704 => {
            l.v445 = (l.v444.wrapping_add(4_i64));
            return Some(if ((l.v445.wrapping_add(((432_i64.wrapping_mul((l.v997.wrapping_add(0_i64)))).wrapping_add(416_i64)))) == 1_i64) { 705 } else { 706 });
        }
        705 => {
            l.v446 = (((l.v79 as i64).wrapping_add(1216_i64)) as f32);
            l.v447 = ((432_i64.wrapping_mul((l.v997.wrapping_add(0_i64)))).wrapping_add(l.v445));
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = ((l.v447.wrapping_add(352_i64)), ((l.v79 as i64).wrapping_add(1200_i64)));
            let _ = ((l.v447.wrapping_add(360_i64)), (l.v446 as i64));
            let _ = ((l.v447.wrapping_add(412_i64)), 1_i64);
            return Some(706);
        }
        706 => {
            return Some(707);
        }
        707 => {
            return Some(708);
        }
        708 => {
            return Some(722);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(711);
        }
        711 => {
            return Some(712);
        }
        712 => {
            l.v88 = (296_i64.wrapping_mul((l.v87 as i64)));
            l.v441 = 0_i64;
            l.v442 = (0_i64 as u64);
            return Some(713);
        }
        713 => {
            return Some(if (((l.v426.wrapping_add(l.v441)) == -1_i64) || ((l.v426.wrapping_add((l.v441.wrapping_add(288_i64)))) != (l.v998 as i64))) { 714 } else { 718 });
        }
        714 => {
            l.v442 = (l.v442 as i64).wrapping_add(1_i64) as u64;
            l.v441 = (l.v441 as i64).wrapping_add(296_i64);
            return Some(if (l.v88 == l.v441) { 715 } else { 717 });
        }
        715 => {
            return Some(722);
        }
        716 => {
            return Some(717);
        }
        717 => {
            return Some(713);
        }
        718 => {
            l.v425 = ((l.v442 as i64) as u64);
            return Some(if ((l.v442 as i64) < (l.v87 as i64)) { 719 } else { 721 });
        }
        719 => {
            return Some(699);
        }
        _ => None,
    }
}

// split-helper 19/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part18(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c50ca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c51d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c59c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c5a4d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            return Some(722);
        }
        722 => {
            l.v1052 = ((l.v998 as i64) as u32);
            l.v1051 = l.v997;
            l.v448 = -2_i64;
            return Some(if (((l.v79 as i64).wrapping_add(1281_i64)) == 0_i64) { 723 } else { 724 });
        }
        723 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v998 as i64));
            let _ = (((l.v1000 as i64).wrapping_add(1_i64)), l.v997);
            l.v448 = -1_i64;
            return Some(724);
        }
        724 => {
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), l.v448);
            l.v435 = (1_i64 as i8);
            l.v434 = (1_i64 as i32);
            return Some(655);
        }
        725 => {
            return Some(726);
        }
        726 => {
            l.v119 = (((l.v79 as i64).wrapping_add(1200_i64)) as f32);
            l.v120 = (((l.v79 as i64).wrapping_add(1208_i64)) as f32);
            l.v121 = (((l.v79 as i64).wrapping_add(1216_i64)) as f32);
            l.v122 = (((l.v79 as i64).wrapping_add(1224_i64)) as f64);
            let _ = ((l.v122 as i64), (l.v122 as i64));
            l.v123 = (((l.v79 as i64).wrapping_add(1232_i64)) as f64);
            let _ = ((l.v123 as i64), (l.v123 as i64));
            l.v124 = (((l.v79 as i64).wrapping_add(1240_i64)) as f32);
            let _ = sub_c51d30(&[(l.src as i64), l.v58, l.v1136, (l.v119 as i64), (l.v120 as i64), (l.v121 as i64), (l.v122 as i64), (l.v123 as i64), (l.v124 as i64)]);
            l.v118 = -2_i64;
            return Some(if (((l.src as i64).wrapping_add(0_i64)) != 0_i64) { 727 } else { 729 });
        }
        727 => {
            return Some(744);
        }
        728 => {
            return Some(729);
        }
        729 => {
            return Some(746);
        }
        730 => {
            return Some(731);
        }
        731 => {
            l.v293 = (((l.v79 as i64).wrapping_add(1200_i64)) as f32);
            l.v294 = (((l.v79 as i64).wrapping_add(1208_i64)) as f32);
            l.v295 = (((l.v79 as i64).wrapping_add(1216_i64)) as f32);
            l.v296 = (((l.v79 as i64).wrapping_add(1224_i64)) as f64);
            let _ = ((l.v296 as i64), (l.v296 as i64));
            l.v297 = (((l.v79 as i64).wrapping_add(1232_i64)) as f32);
            l.v298 = (((l.v79 as i64).wrapping_add(1240_i64)) as f32);
            l.v299 = (((l.v79 as i64).wrapping_add(1248_i64)) as f32);
            let _ = sub_c5a4d0(&[(l.src as i64), l.v58, l.v1136, (l.v293 as i64), (l.v294 as i64), (l.v295 as i64), (l.v296 as i64), (l.v297 as i64), (l.v298 as i64), (l.v299 as i64)]);
            l.v118 = -2_i64;
            return Some(if (((l.src as i64).wrapping_add(0_i64)) == 0_i64) { 732 } else { 734 });
        }
        732 => {
            return Some(746);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(744);
        }
        735 => {
            return Some(736);
        }
        736 => {
            l.v100 = -2_i64;
            return Some(if ((l.v58.wrapping_add(6356_i64)) >= 2_i64) { 737 } else { 740 });
        }
        737 => {
            l.v101 = (((l.v79 as i64).wrapping_add(1264_i64)) as f32);
            l.v102 = (((l.v79 as i64).wrapping_add(1280_i64)) as f32);
            l.v103 = (((l.v79 as i64).wrapping_add(1272_i64)) as f32);
            let _ = sub_c50ca0(&[(l.src as i64), l.v58, l.v1136, 8_i64, l.v88, l.v89, (((l.v103 as i64) as u32) as i64), (((l.v102 as i64) as u32) as i64), (((l.v101 as i64) as u32) as i64)]);
            return Some(if (((l.src as i64).wrapping_add(0_i64)) != 0_i64) { 738 } else { 739 });
        }
        738 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.src as i64).wrapping_add(3_i64)));
            let _ = (((l.v1000 as i64).wrapping_add(1_i64)), ((l.src as i64).wrapping_add(4_i64)));
            l.v100 = -1_i64;
            return Some(739);
        }
        739 => {
            return Some(740);
        }
        740 => {
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), l.v100);
            return Some(608);
        }
        741 => {
            return Some(742);
        }
        742 => {
            l.v109 = (((l.v79 as i64).wrapping_add(1200_i64)) as f32);
            l.v110 = (((l.v79 as i64).wrapping_add(1208_i64)) as f32);
            l.v111 = (((l.v79 as i64).wrapping_add(1216_i64)) as f32);
            l.v112 = (((l.v79 as i64).wrapping_add(1224_i64)) as i128);
            let _ = (((l.v112 as i64).wrapping_add(0_i64)), (l.v112 as i64));
            l.v113 = (((l.v79 as i64).wrapping_add(1232_i64)) as i128);
            let _ = (((l.v113 as i64).wrapping_add(0_i64)), (l.v113 as i64));
            l.v114 = (((l.v79 as i64).wrapping_add(1264_i64)) as i128);
            let _ = (((l.v114 as i64).wrapping_add(0_i64)), (l.v114 as i64));
            l.v115 = (((l.v79 as i64).wrapping_add(1240_i64)) as f32);
            l.v116 = (((l.v79 as i64).wrapping_add(1248_i64)) as f32);
            l.v117 = (((l.v79 as i64).wrapping_add(1256_i64)) as f32);
            let _ = sub_c59c40(&[(l.src as i64), l.v58, l.v1136, (l.v109 as i64), (l.v110 as i64), (l.v111 as i64), (l.v112 as i64), (l.v113 as i64), (l.v114 as i64), (l.v115 as i64), (l.v116 as i64), 8_i64, l.v88, l.v89, (l.v117 as i64)]);
            l.v118 = -2_i64;
            return Some(if (((l.src as i64).wrapping_add(0_i64)) != 0_i64) { 743 } else { 745 });
        }
        743 => {
            return Some(744);
        }
        744 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.src as i64).wrapping_add(3_i64)));
            let _ = (((l.v1000 as i64).wrapping_add(1_i64)), ((l.src as i64).wrapping_add(4_i64)));
            l.v118 = -1_i64;
            return Some(745);
        }
        745 => {
            return Some(746);
        }
        746 => {
            let _ = (((l.v1000 as i64).wrapping_add(0_i64)), l.v118);
            return Some(608);
        }
        747 => {
            return Some(748);
        }
        748 => {
            return Some(140);
        }
        749 => {
            return Some(750);
        }
        750 => {
            l.v81 = 0_i64;
            return Some(751);
        }
        751 => {
            l.v982 = ((l.v11 as i64) as u64);
            let _ = ((l.v973.wrapping_add(0_i64)), (l.v58.wrapping_add(4472_i64)));
            l.v645 = (l.v58.wrapping_add(4480_i64));
            l.v646 = (l.v58.wrapping_add(4488_i64));
            let _ = ((l.v58.wrapping_add(4472_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(4480_i64)), 8_i64);
            let _ = ((l.v58.wrapping_add(4488_i64)), 0_i64);
            l.v647 = (l.v645.wrapping_add((24_i64.wrapping_mul(l.v646))));
            l.v11 = (l.v645 as u64);
            l.v986 = l.v81;
            l.v971 = l.v645;
            return Some(if (l.v646 != 0_i64) { 752 } else { 962 });
        }
        752 => {
            let _ = ((l.v970 as i64), (l.v58.wrapping_add(6528_i64)));
            let _ = ((l.v975 as i64), (l.v58.wrapping_add(576_i64)));
            let _ = (((l.v988 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add(3552_i64)));
            l.v11 = (l.v645 as u64);
            let _ = ((l.v976 as i64), (l.v645.wrapping_add((24_i64.wrapping_mul(l.v646)))));
            return Some(753);
        }
        753 => {
            return Some(if true { 754 } else { 961 });
        }
        754 => {
            l.v648 = ((l.v11 as i64) as u64);
            l.v11 = ((l.v11 as i64).wrapping_add(24_i64) as u64);
            let _ = (0_i64, (l.v648 as i64));
            return Some(if ((l.v648 as i64) == -1_i64) { 755 } else { 757 });
        }
        755 => {
            return Some(961);
        }
        756 => {
            return Some(757);
        }
        757 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v650 = (((l.v648 as i64).wrapping_add(16_i64)) as u64);
            l.v651 = (l.v58.wrapping_add(3440_i64));
            l.v652 = (l.v58.wrapping_add(3448_i64));
            let _ = ((l.s.wrapping_add(0_i64)), ((l.v648 as i64).wrapping_add(8_i64)));
            let _ = ((l.v978.wrapping_add(0_i64)), (l.v650 as i64));
            let _ = (0_i64, sub_a15f70(&[l.v651, l.v652, (l.s.wrapping_add(0_i64)), (l.v650 as i64)]));
            l.v653 = (l.v58.wrapping_add(3408_i64));
            l.v654 = (l.v58.wrapping_add(3416_i64));
            l.v655 = (_mm_cvtsi32_si128(&[(0_i64.wrapping_shr((57_i64 as u32)))]) as i128);
            l.v656 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v655 as i64), (l.v655 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            return Some(758);
        }
        758 => {
            return Some(if true { 759 } else { 768 });
        }
        759 => {
            let _ = (0_i64, (l.v654 & 0_i64));
            l.v658 = (_mm_loadu_si128(&[(l.v653.wrapping_add(0_i64))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v658 as i64), (l.v656 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 761 } else { 763 });
        }
        _ => None,
    }
}

// split-helper 20/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part19(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_add_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        760 => {
            let _ = ((0_i64.wrapping_add(1_i64)), 16_i64);
            return Some(758);
        }
        761 => {
            return Some(768);
        }
        762 => {
            return Some(763);
        }
        763 => {
            return Some(764);
        }
        764 => {
            l.v81 = l.v986;
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v658 as i64), -1_i64])]) != 0_i64) { 765 } else { 767 });
        }
        765 => {
            return Some(783);
        }
        766 => {
            return Some(767);
        }
        767 => {
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = (0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((0_i64.wrapping_add(16_i64)))));
            return Some(758);
        }
        768 => {
            l.v940 = 0_i64;
            let _ = (((l.v985 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (l.v969, (l.v656 as i64));
            l.v960 = (0_i64.wrapping_add(1_i64));
            l.v974 = ((l.v658 as i64) as i128);
            return Some(769);
        }
        769 => {
            return Some(if true { 770 } else { 779 });
        }
        770 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v660 = ((l.v654 & (0_i64.wrapping_add(0_i64))) as u64);
            return Some(if ((l.v978.wrapping_add(0_i64)) == (l.v653.wrapping_sub(((1304_i64.wrapping_mul((l.v660 as i64))).wrapping_sub(1288_i64))))) { 771 } else { 775 });
        }
        771 => {
            l.v661 = (l.v653.wrapping_sub((1304_i64.wrapping_mul((l.v660 as i64)))));
            return Some(if (bcmp(&[(l.s.wrapping_add(0_i64)), (l.v661.wrapping_sub(1296_i64)), (l.v978.wrapping_add(0_i64))]) == 0_i64) { 772 } else { 774 });
        }
        772 => {
            return Some(779);
        }
        773 => {
            return Some(774);
        }
        774 => {
            return Some(775);
        }
        775 => {
            l.v662 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v662 = ((((((l.v662 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v752 = ((if ((l.v662 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v662 as i64));
            let _ = (0_i64, l.v940);
            let _ = (0_i64, ((l.v985 as i64).wrapping_add(0_i64)));
            l.v656 = (_mm_load_si128(&[l.v969]) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v960);
            l.v658 = (_mm_load_si128(&[(l.v974 as i64)]) as i128);
            return Some(if ((l.v752 as i64) != 0_i64) { 776 } else { 778 });
        }
        776 => {
            return Some(764);
        }
        777 => {
            return Some(778);
        }
        778 => {
            return Some(769);
        }
        779 => {
            let _ = (0_i64, (2263404180823257867_i64.wrapping_mul(((1304_i64.wrapping_mul((l.v660 as i64))).wrapping_shr((3_i64 as u32))))));
            l.v663 = (l.v654 & (0_i64.wrapping_sub(16_i64)));
            let _ = _BitScanReverse(&[(l.v664 as i64), _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v653.wrapping_add(l.v663))]), -1_i64])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v653.wrapping_add(0_i64))]), -1_i64])]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (BYTE8(&[0_i64]), 128_i64);
            l.v667 = ((if ((((l.v664 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v668 = l.v972;
            return Some(if ((l.v667 as i64) != 0_i64) { 780 } else { 781 });
        }
        780 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v972.wrapping_add(3424_i64))]); 0_i64 });
            let _ = (BYTE8(&[0_i64]), -1_i64);
            return Some(781);
        }
        781 => {
            let _ = ((l.v653.wrapping_add(0_i64)), BYTE8(&[0_i64]));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v653.wrapping_add((l.v663.wrapping_add(16_i64)))), BYTE8(&[0_i64]));
            let _ = (((l.v668.wrapping_add(3432_i64)).wrapping_neg()).wrapping_neg());
            l.v669 = (l.v661.wrapping_sub(1280_i64));
            l.v81 = l.v986;
            let _ = (0_i64, ((l.v985 as i64).wrapping_add(0_i64)));
            return Some(if (l.v669 == 2_i64) { 782 } else { 789 });
        }
        782 => {
            return Some(783);
        }
        783 => {
            l.v58 = l.v972;
            return Some(if (0_i64 == 0_i64) { 784 } else { 786 });
        }
        784 => {
            return Some(957);
        }
        785 => {
            return Some(786);
        }
        786 => {
            return Some(787);
        }
        787 => {
            let _ = free(&[(l.s.wrapping_add(0_i64))]);
            return Some(957);
        }
        788 => {
            return Some(789);
        }
        789 => {
            l.v670 = (l.v661.wrapping_sub(1296_i64));
            l.v671 = (l.v661.wrapping_sub(1304_i64));
            let _ = memcpy(&[l.v1106, (l.v661.wrapping_sub(1272_i64)), 1272_i64]);
            return Some(if (l.v671 != 0_i64) { 790 } else { 791 });
        }
        790 => {
            let _ = free(&[l.v670]);
            return Some(791);
        }
        791 => {
            let _ = (((l.src as i64).wrapping_add(0_i64)), l.v669);
            let _ = memcpy(&[((l.src as i64).wrapping_add(1_i64)), l.v1106, 1272_i64]);
            l.v672 = ((l.v1103 as i64) as u64);
            return Some(if ((l.v1103 as i64) != 0_i64) { 792 } else { 805 });
        }
        792 => {
            l.v673 = l.v1102;
            l.v674 = malloc(&[(8_i64.wrapping_mul((l.v1103 as i64)))]);
            l.v675 = l.v972;
            return Some(if (l.v674 == 0_i64) { 793 } else { 795 });
        }
        793 => {
            let _ = sub_16c973(&[8_i64, (8_i64.wrapping_mul((l.v672 as i64)))]);
            return Some(794);
        }
        794 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v244 as i64), 0_i64]);
            return Some(795);
        }
        795 => {
            l.v676 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if ((l.v672 as i64) < 4_i64) { 796 } else { 798 });
        }
        796 => {
            l.v677 = (0_i64 as u64);
            return Some(803);
        }
        797 => {
            return Some(798);
        }
        798 => {
            l.v677 = (((l.v672 as i64) & -4_i64) as u64);
            l.v678 = 0_i64;
            return Some(799);
        }
        799 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v679 = (_mm_add_epi64(&[_mm_loadu_si128(&[(l.v673.wrapping_add(((8_i64.wrapping_mul(l.v678)).wrapping_add(16_i64))))]), (l.v676 as i64)]) as i128);
            let _ = ((l.v674.wrapping_add(l.v678)), _mm_add_epi64(&[_mm_loadu_si128(&[(l.v673.wrapping_add((8_i64.wrapping_mul(l.v678))))]), (l.v676 as i64)]));
            let _ = ((l.v674.wrapping_add((l.v678.wrapping_add(2_i64)))), (l.v679 as i64));
            l.v678 = (l.v678 as i64).wrapping_add(4_i64);
            return Some(if ((l.v677 as i64) != l.v678) { 799 } else { 800 });
        }
        _ => None,
    }
}

// split-helper 21/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part20(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c0f5d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c0f990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1f090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            return Some(if ((l.v672 as i64) != (l.v677 as i64)) { 802 } else { 804 });
        }
        802 => {
            return Some(803);
        }
        803 => {
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v674.wrapping_add((l.v677 as i64))), ((l.v673.wrapping_add((8_i64.wrapping_mul((l.v677 as i64))))).wrapping_add(16_i64)));
            l.v677 = (l.v677 as i64).wrapping_add(1_i64) as u64;
            return Some(801);
        }
        804 => {
            let _ = ((l.v990.wrapping_add(0_i64)), l.v674);
            let _ = sub_c1f090(&[l.v1106, l.v674, (l.v672 as i64)]);
            return Some(806);
        }
        805 => {
            let _ = (((l.v1124 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (l.v1125, 4_i64);
            let _ = ((l.v1125.wrapping_add(8_i64)), 0_i64);
            l.v1126 = 4_i64;
            l.v1127 = (0_i64 as i128);
            l.v1128 = 4_i64;
            l.v1129 = (0_i64 as i128);
            let _ = ((l.v1120 as i64), -1_i64);
            l.v1130 = 1_i64;
            l.v1131 = (0_i64 as i128);
            l.v1134 = (0_i64 as i32);
            l.v1122 = -1_i64;
            l.v1132 = 8_i64;
            l.v1133 = 0_i64;
            l.v1135 = (0_i64 as i8);
            let _ = ((l.v990.wrapping_add(0_i64)), 0_i64);
            l.v675 = l.v972;
            return Some(806);
        }
        806 => {
            l.v680 = malloc(&[384_i64]);
            return Some(if (l.v680 == 0_i64) { 807 } else { 809 });
        }
        807 => {
            return Some(320);
        }
        808 => {
            return Some(809);
        }
        809 => {
            l.v681 = l.v680;
            let _ = (l.v680, 1_i64);
            let _ = ((l.v680.wrapping_add(1_i64)), 1_i64);
            let _ = memcpy(&[(l.v680.wrapping_add(2_i64)), l.v1106, 368_i64]);
            l.v682 = ((l.v970 as i64) as f64);
            l.v941 = (sub_c0f5d0(&[(l.v970 as i64)]) as u32);
            let _ = ((((l.v978.wrapping_add(0_i64)) as u32) as i64), (l.v683 as i64));
            let _ = sub_c0f990(&[(l.v682 as i64), (l.v975 as i64), (l.v941 as i64), (l.v683 as i64), l.v681]);
            l.v689 = (sub_bb7110(&[l.v675, l.v686, l.v684, l.v685, l.v687, (l.v688 as i64)]) as u32);
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v675.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v675.wrapping_add(11376_i64)) == 0_i64) { 810 } else { 811 });
        }
        810 => {
            l.v139 = (0_i64 as u64);
            return Some(811);
        }
        811 => {
            l.v140 = ((l.v675.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 812 } else { 814 });
        }
        812 => {
            return Some(457);
        }
        813 => {
            return Some(814);
        }
        814 => {
            l.v691 = (l.v675.wrapping_add(11256_i64));
            let _ = (0_i64, (296_i64.wrapping_mul((l.v139 as i64))));
            return Some(if ((l.v691.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 815 } else { 817 });
        }
        815 => {
            return Some(332);
        }
        816 => {
            return Some(817);
        }
        817 => {
            let _ = (((((l.v1106.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v941 as i64));
            let _ = ((((l.v1106.wrapping_add(1_i64)) as u32) as i64), (l.v978.wrapping_add(0_i64)));
            let _ = ((l.v1106.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.v1107 as i64), __PAIR64__(&[(l.v690 as i64), (l.v689 as i64)]));
            let _ = ((((l.v1106.wrapping_add(0_i64)) as u32) as i64), 1_i64);
            let _ = sub_bb7810(&[l.v1011, (0_i64.wrapping_add(l.v691)), l.v1106]);
            l.v692 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v1069 == -1_i64) || ({ let _ = ({ l.v693 = (l.size as i64); (l.v693 as i64) }); ((l.size as i64) == 0_i64) })) { 818 } else { 819 });
        }
        818 => {
            l.v693 = 0_i64;
            return Some(823);
        }
        819 => {
            l.v694 = l.v1070;
            l.v695 = malloc(&[(l.size as i64)]);
            return Some(if (l.v695 == 0_i64) { 820 } else { 822 });
        }
        820 => {
            return Some(922);
        }
        821 => {
            return Some(822);
        }
        822 => {
            l.v696 = l.v694;
            l.v697 = l.v695;
            let _ = memcpy(&[l.v695, l.v696, l.v693]);
            l.v692 = l.v697;
            return Some(823);
        }
        823 => {
            l.v698 = (1_i64 as i8);
            l.v752 = ((if ((l.v675.wrapping_add(3528_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v969.wrapping_add(0_i64)), l.v693);
            l.v984 = (l.v672 as i64);
            l.v977 = l.v692;
            return Some(if (!((l.v752 as i64) != 0_i64)) { 824 } else { 846 });
        }
        824 => {
            l.v699 = (sub_a15f70(&[(l.v675.wrapping_add(3536_i64)), (l.v675.wrapping_add(3544_i64)), l.v692, l.v693]) as u64);
            let _ = (0_i64, ((l.v699 as i64).wrapping_shr((57_i64 as u32))));
            l.v700 = (l.v675.wrapping_add(3504_i64));
            l.v701 = (l.v675.wrapping_add(3512_i64));
            l.v702 = (_mm_cvtsi32_si128(&[((l.v699 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v703 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v702 as i64), (l.v702 as i64)]), 0_i64]), 68_i64]) as i128);
            l.k = (0_i64 as u64);
            return Some(825);
        }
        825 => {
            return Some(if true { 826 } else { 835 });
        }
        826 => {
            l.v705 = ((l.v701 & (l.v699 as i64)) as u64);
            l.v706 = (_mm_loadu_si128(&[(l.v700.wrapping_add((l.v705 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v706 as i64), (l.v703 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 828 } else { 830 });
        }
        827 => {
            l.k = ((l.k as i64).wrapping_add(16_i64) as u64);
            return Some(825);
        }
        828 => {
            return Some(835);
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(831);
        }
        831 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v706 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 832 } else { 834 });
        }
        832 => {
            return Some(845);
        }
        833 => {
            return Some(834);
        }
        834 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v699 = (((l.k as i64).wrapping_add(((l.v705 as i64).wrapping_add(16_i64)))) as u64);
            return Some(825);
        }
        835 => {
            l.v961 = ((l.v705 as i64) as u64);
            l.v974 = ((l.v703 as i64) as i128);
            l.v987 = ((l.k as i64) as u64);
            l.v1013 = ((l.v706 as i64) as i128);
            return Some(836);
        }
        836 => {
            return Some(if true { 837 } else { 844 });
        }
        837 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v701 & ((l.v705 as i64).wrapping_add(0_i64))))));
            l.v708 = (l.v700.wrapping_sub(0_i64));
            return Some(if (((l.v969.wrapping_add(0_i64)) == (l.v700.wrapping_sub((0_i64.wrapping_sub(16_i64))))) && (bcmp(&[l.v977, (l.v708.wrapping_sub(24_i64)), (l.v969.wrapping_add(0_i64))]) == 0_i64)) { 838 } else { 840 });
        }
        838 => {
            return Some(844);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part21(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1b0870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30dba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            l.v709 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v709 = ((((((l.v709 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v752 = ((if ((l.v709 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v709 as i64));
            l.v705 = ((l.v961 as i64) as u64);
            l.v703 = (_mm_load_si128(&[(l.v974 as i64)]) as i128);
            l.k = ((l.v987 as i64) as u64);
            l.v706 = (_mm_load_si128(&[(l.v1013 as i64)]) as i128);
            return Some(if ((l.v752 as i64) != 0_i64) { 841 } else { 843 });
        }
        841 => {
            return Some(831);
        }
        842 => {
            return Some(843);
        }
        843 => {
            return Some(836);
        }
        844 => {
            l.v698 = (((l.v708.wrapping_sub(8_i64)) ^ 1_i64) as i8);
            return Some(845);
        }
        845 => {
            l.v675 = l.v972;
            return Some(846);
        }
        846 => {
            // field: RenderSceneState::active_scene_id (u32 @ +11380)
            l.v139 = ((l.v675.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v675.wrapping_add(11376_i64)) == 0_i64) { 847 } else { 848 });
        }
        847 => {
            l.v139 = (0_i64 as u64);
            return Some(848);
        }
        848 => {
            l.v140 = ((l.v675.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v140 as i64) <= (l.v139 as i64)) { 849 } else { 851 });
        }
        849 => {
            return Some(457);
        }
        850 => {
            return Some(851);
        }
        851 => {
            l.v710 = (l.v675.wrapping_add(11256_i64));
            return Some(if ((l.v710.wrapping_add((296_i64.wrapping_mul((l.v139 as i64))))) == -1_i64) { 852 } else { 854 });
        }
        852 => {
            return Some(332);
        }
        853 => {
            return Some(854);
        }
        854 => {
            l.v711 = ((296_i64.wrapping_mul((l.v139 as i64))).wrapping_add(l.v710));
            l.v712 = (l.v1011 as u64);
            l.v713 = ((l.v711.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v713 as i64) <= l.v1011) { 855 } else { 856 });
        }
        855 => {
            let _ = sub_172658(&[l.v1011, (l.v713 as i64), 0_i64]);
            return Some(856);
        }
        856 => {
            l.v962 = (432_i64.wrapping_mul(l.v1011));
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = (((l.v711.wrapping_add(32_i64)).wrapping_add((l.v962.wrapping_add(405_i64)))), (l.v698 as i64));
            l.v79 = ((l.v1105 as i64) as u64);
            return Some(if ((l.v1105 as i64) != 0_i64) { 857 } else { 861 });
        }
        857 => {
            l.v714 = l.v1104;
            l.v715 = malloc(&[(l.v1105 as i64)]);
            return Some(if (l.v715 == 0_i64) { 858 } else { 860 });
        }
        858 => {
            return Some(357);
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v716 = l.v715;
            let _ = memcpy(&[l.v715, l.v714, (l.v79 as i64)]);
            return Some(862);
        }
        861 => {
            l.v716 = (0_i64.wrapping_add(1_i64));
            return Some(862);
        }
        862 => {
            let _ = ((l.v1106.wrapping_add(0_i64)), (l.v79 as i64));
            let _ = ((l.v1106.wrapping_add(1_i64)), l.v716);
            let _ = ((l.v1106.wrapping_add(2_i64)), (l.v79 as i64));
            l.v717 = sub_30dba0(&[l.v1106]);
            l.v719 = ((l.v711.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v719 as i64) <= (l.v712 as i64)) { 863 } else { 864 });
        }
        863 => {
            let _ = sub_172658(&[(l.v712 as i64), (l.v719 as i64), 0_i64]);
            return Some(864);
        }
        864 => {
            l.v720 = l.v717;
            l.v721 = l.v718;
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v722 = (l.v711.wrapping_add(32_i64));
            l.v723 = l.v962;
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v724 = (l.v722.wrapping_add((l.v962.wrapping_add(128_i64))));
            return Some(if ((l.v724 != 0_i64) && ((l.v722.wrapping_add((l.v962.wrapping_add(136_i64)))) != 0_i64)) { 865 } else { 866 });
        }
        865 => {
            let _ = free(&[l.v724]);
            l.v723 = l.v962;
            return Some(866);
        }
        866 => {
            l.v725 = (l.v723.wrapping_add(l.v722));
            // field: Material::grad0 ([f32; 4] @ +128)
            let _ = ((l.v725.wrapping_add(128_i64)), l.v720);
            let _ = ((l.v725.wrapping_add(136_i64)), l.v721);
            l.v726 = ((l.v711.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v726 as i64) <= (l.v712 as i64)) { 867 } else { 868 });
        }
        867 => {
            let _ = sub_172658(&[(l.v712 as i64), (l.v726 as i64), 0_i64]);
            return Some(868);
        }
        868 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = (((l.v711.wrapping_add(32_i64)).wrapping_add((l.v723.wrapping_add(192_i64)))), 1_i64);
            l.v727 = ((l.v711.wrapping_add(40_i64)) as u64);
            l.v728 = l.v972;
            return Some(if ((l.v727 as i64) <= (l.v712 as i64)) { 869 } else { 870 });
        }
        869 => {
            let _ = sub_172658(&[(l.v712 as i64), (l.v727 as i64), 0_i64]);
            return Some(870);
        }
        870 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = (((l.v711.wrapping_add(32_i64)).wrapping_add((l.v723.wrapping_add(410_i64)))), 1_i64);
            l.v693 = (l.v1105 as i64);
            return Some(if ((l.v1105 as i64) != 0_i64) { 871 } else { 875 });
        }
        871 => {
            l.v729 = l.v1104;
            l.v730 = malloc(&[(l.v1105 as i64)]);
            return Some(if (l.v730 == 0_i64) { 872 } else { 874 });
        }
        872 => {
            return Some(922);
        }
        873 => {
            return Some(874);
        }
        874 => {
            l.v731 = l.v730;
            let _ = memcpy(&[l.v730, l.v729, l.v693]);
            return Some(876);
        }
        875 => {
            l.v731 = 1_i64;
            return Some(876);
        }
        876 => {
            l.v732 = (l.v728.wrapping_add(436_i64));
            l.v733 = (l.v728.wrapping_add(437_i64));
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), l.v693);
            let _ = (0_i64, sub_a15f70(&[l.v732, l.v733, l.v731, l.v693]));
            l.v740 = (0_i64 as u64);
            return Some(if ((l.v728.wrapping_add(434_i64)) == 0_i64) { 877 } else { 878 });
        }
        877 => {
            // field: Frame::hemi_ground ([f32; 4] @ +432)
            let _ = ((((0_i64 as u64) >> 32) as i64), (sub_1b0870(&[(l.v728.wrapping_add(432_i64)), (l.v728.wrapping_add(436_i64)), l.v735, l.v736, l.v737, (l.v738 as i64), (l.v739 as i64)]).wrapping_shr((32_i64 as u32))));
            return Some(878);
        }
        878 => {
            l.v963 = l.v731;
            l.v741 = (l.v728.wrapping_add(432_i64));
            l.a1 = (l.v728.wrapping_add(433_i64));
            l.v14 = (((l.v740 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v742 = (_mm_cvtsi32_si128(&[((l.v740 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v743 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v742 as i64), (l.v742 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v744 = 0_i64;
            l.m = (0_i64 as u64);
            return Some(879);
        }
        879 => {
            return Some(if true { 880 } else { 900 });
        }
        _ => None,
    }
}

// split-helper 23/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part22(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    match pc {
        880 => {
            l.v746 = ((l.a1 & (l.v740 as i64)) as u64);
            l.v747 = (_mm_loadu_si128(&[(l.v741.wrapping_add((l.v746 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v747 as i64), (l.v743 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 882 } else { 884 });
        }
        881 => {
            l.m = ((l.m as i64).wrapping_add(16_i64) as u64);
            return Some(879);
        }
        882 => {
            return Some(900);
        }
        883 => {
            return Some(884);
        }
        884 => {
            return Some(885);
        }
        885 => {
            let _ = (0_i64, ((l.v1029 as i64).wrapping_add(0_i64)));
            return Some(if (l.v744 != 1_i64) { 886 } else { 890 });
        }
        886 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v747 as i64)]));
            return Some(if (0_i64 == 0_i64) { 887 } else { 889 });
        }
        887 => {
            l.v744 = 0_i64;
            return Some(899);
        }
        888 => {
            return Some(889);
        }
        889 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.a1 & ((l.v746 as i64).wrapping_add(0_i64))));
            return Some(890);
        }
        890 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v747 as i64), -1_i64])]));
            l.v13 = (l.v963 as u64);
            return Some(if (0_i64 != 0_i64) { 891 } else { 898 });
        }
        891 => {
            l.v753 = ((l.v741.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v753 as i64) >= 0_i64) { 892 } else { 893 });
        }
        892 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v741])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v753 = ((l.v741.wrapping_add(0_i64)) as i8);
            return Some(893);
        }
        893 => {
            let _ = ((l.v741.wrapping_add(0_i64)), (l.v14 as i64));
            let _ = (((l.v741.wrapping_add(1_i64)).wrapping_add((l.a1 & (0_i64.wrapping_sub(16_i64))))), (l.v14 as i64));
            l.v58 = l.v972;
            let _ = ((l.v972.wrapping_add(3472_i64)), _mm_sub_epi64(&[_mm_load_si128(&[(l.v972.wrapping_add(3472_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v753 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v754 = (-3_i64.wrapping_mul(0_i64));
            l.v755 = (((l.v974 as i64).wrapping_add(0_i64)) as u64);
            let _ = (((l.v741.wrapping_add((l.v754.wrapping_sub(3_i64)))).wrapping_add(0_i64)), ((l.v974 as i64).wrapping_add(0_i64)));
            let _ = (((l.v741.wrapping_add((l.v754.wrapping_sub(2_i64)))).wrapping_sub(1_i64)), l.v963);
            let _ = (((l.v741.wrapping_add((l.v754.wrapping_sub(2_i64)))).wrapping_add(0_i64)), (l.v755 as i64));
            let _ = (((l.v741.wrapping_add((l.v754.wrapping_sub(1_i64)))).wrapping_sub(1_i64)), l.v1011);
            let _ = (((l.v741.wrapping_add((l.v754.wrapping_sub(1_i64)))).wrapping_add(0_i64)), (l.v1012 as i64));
            let _ = (((l.v741.wrapping_add((l.v754.wrapping_sub(1_i64)))).wrapping_add(1_i64)), (l.v941 as i64));
            let _ = (((l.v741.wrapping_add((l.v754.wrapping_sub(1_i64)))).wrapping_add(2_i64)), (l.v978.wrapping_add(0_i64)));
            l.v693 = (l.v969.wrapping_add(0_i64));
            l.v752 = ((if ((l.v969.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.v969.wrapping_add(0_i64)) & -9223372036854775808_i64) == 0_i64) { 894 } else { 896 });
        }
        894 => {
            return Some(917);
        }
        895 => {
            return Some(896);
        }
        896 => {
            return Some(897);
        }
        897 => {
            let _ = sub_16c9a0(&[l.a1, (l.v14 as i64), (l.v13 as i64)]);
            return Some(898);
        }
        898 => {
            let _ = (((l.v1029 as i64).wrapping_add(0_i64)), 0_i64);
            l.v744 = 1_i64;
            return Some(899);
        }
        899 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v740 = (((l.m as i64).wrapping_add(((l.v746 as i64).wrapping_add(16_i64)))) as u64);
            return Some(879);
        }
        900 => {
            l.v987 = ((l.v14 as i64) as u64);
            let _ = (((l.v1013 as i64).wrapping_add(0_i64)), l.a1);
            l.v1050 = ((l.v743 as i64) as i128);
            let _ = (((l.v1049 as i64).wrapping_add(0_i64)), (l.m as i64));
            let _ = (((l.v1048 as i64).wrapping_add(0_i64)), l.v744);
            l.v1053 = ((l.v747 as i64) as i128);
            return Some(901);
        }
        901 => {
            return Some(if true { 902 } else { 911 });
        }
        902 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v749 = (((l.v974 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v974 as i64).wrapping_add(0_i64)) == ((l.v741.wrapping_add(((-3_i64.wrapping_mul((l.a1 & ((l.v746 as i64).wrapping_add(0_i64))))).wrapping_sub(2_i64)))).wrapping_add(0_i64))) { 903 } else { 907 });
        }
        903 => {
            l.v750 = (l.v741.wrapping_add((-3_i64.wrapping_mul((l.a1 & ((l.v746 as i64).wrapping_add(0_i64)))))));
            return Some(if (bcmp(&[l.v963, ((l.v750.wrapping_add(-3_i64)).wrapping_add(1_i64)), ((l.v974 as i64).wrapping_add(0_i64))]) == 0_i64) { 904 } else { 906 });
        }
        904 => {
            return Some(911);
        }
        905 => {
            return Some(906);
        }
        906 => {
            return Some(907);
        }
        907 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v14 = ((l.v987 as i64) as u64);
            l.a1 = ((l.v1013 as i64).wrapping_add(0_i64));
            l.v743 = (_mm_load_si128(&[(l.v1050 as i64)]) as i128);
            l.m = (((l.v1049 as i64).wrapping_add(0_i64)) as u64);
            l.v744 = ((l.v1048 as i64).wrapping_add(0_i64));
            l.v747 = (_mm_load_si128(&[(l.v1053 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 908 } else { 910 });
        }
        908 => {
            return Some(885);
        }
        909 => {
            return Some(910);
        }
        910 => {
            return Some(901);
        }
        911 => {
            let _ = (((l.v750.wrapping_add(-1_i64)).wrapping_add(0_i64)), (l.v1012 as i64));
            let _ = (((l.v750.wrapping_add(-2_i64)).wrapping_add(1_i64)), l.v1011);
            let _ = (((l.v750.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v941 as i64));
            let _ = (((l.v750.wrapping_add(-1_i64)).wrapping_add(2_i64)), (l.v978.wrapping_add(0_i64)));
            l.v752 = ((if ((l.v749 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v58 = l.v972;
            return Some(if (!((l.v752 as i64) != 0_i64)) { 912 } else { 913 });
        }
        912 => {
            let _ = free(&[l.v963]);
            return Some(913);
        }
        913 => {
            l.v693 = (l.v969.wrapping_add(0_i64));
            l.v752 = ((if ((l.v969.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.v969.wrapping_add(0_i64)) & -9223372036854775808_i64) != 0_i64) { 914 } else { 916 });
        }
        914 => {
            return Some(897);
        }
        915 => {
            return Some(916);
        }
        916 => {
            return Some(917);
        }
        917 => {
            l.v756 = l.v1104;
            l.v757 = (l.v1105 as i64);
            return Some(if (!((l.v752 as i64) != 0_i64)) { 918 } else { 924 });
        }
        918 => {
            l.v758 = malloc(&[l.v693]);
            return Some(if (l.v758 != 0_i64) { 919 } else { 921 });
        }
        919 => {
            l.v759 = l.v758;
            let _ = memcpy(&[l.v758, l.v977, l.v693]);
            return Some(925);
        }
        _ => None,
    }
}

// split-helper 24/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part23(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bbbb70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c23270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            return Some(922);
        }
        922 => {
            let _ = sub_16c973(&[1_i64, l.v693]);
            return Some(923);
        }
        923 => {
            let _ = sub_172658(&[(l.v56 as i64), (l.v57 as i64), 0_i64]);
            return Some(924);
        }
        924 => {
            l.v759 = 1_i64;
            return Some(925);
        }
        925 => {
            let _ = ((l.v1014 as i64), l.v693);
            let _ = (((l.v1014 as i64).wrapping_add(1_i64)), l.v759);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v693);
            let _ = sub_c23270(&[l.v1106, ((l.v988 as i64).wrapping_add(0_i64)), (l.v1014 as i64)]);
            l.v762 = (l.v1106.wrapping_add(0_i64));
            l.v763 = (l.v1106.wrapping_add(1_i64));
            return Some(if ((l.v1106.wrapping_add(0_i64)) != -1_i64) { 926 } else { 933 });
        }
        926 => {
            l.v764 = (l.v1107 as i64);
            l.v13 = ((l.v1107 as i64) as u64);
            l.a1 = ((l.v1107 as i64).wrapping_add(8_i64));
            l.v765 = (((l.v1107 as i64).wrapping_add(1_i64)) & l.a1);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((l.v1107 as i64).wrapping_add((((l.v1107 as i64).wrapping_add(1_i64)) & l.a1)))])]));
            return Some(if (0_i64 == 0_i64) { 927 } else { 930 });
        }
        927 => {
            l.v777 = 16_i64;
            return Some(928);
        }
        928 => {
            l.v765 = (l.a1 & (l.v777.wrapping_add(l.v765)));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((l.v13 as i64).wrapping_add(l.v765))])]));
            l.v777 = (l.v777 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 928 } else { 929 });
        }
        929 => {
            return Some(930);
        }
        930 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.a1 & (l.v765.wrapping_add(0_i64))));
            l.v760 = ((l.v13 as i64).wrapping_add(0_i64));
            return Some(if ((l.v760 & 128_i64) == 0_i64) { 931 } else { 932 });
        }
        931 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[(l.v13 as i64)])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v760 = ((l.v13 as i64).wrapping_add(0_i64));
            return Some(932);
        }
        932 => {
            l.v768 = (l.v1106.wrapping_add(2_i64));
            l.v769 = (((l.v1107 as i64).wrapping_add(1_i64)).wrapping_shr((57_i64 as u32)));
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), (((l.v1107 as i64).wrapping_add(1_i64)).wrapping_shr((57_i64 as u32))));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = (((l.v13 as i64).wrapping_add(((l.a1 & (0_i64.wrapping_sub(16_i64))).wrapping_add(16_i64)))), l.v769);
            l.v761 = (0_i64.wrapping_neg());
            l.v14 = ((48_i64.wrapping_mul(l.v761)) as u64);
            let _ = (((l.v13 as i64).wrapping_add(((l.v14 as i64).wrapping_sub(48_i64)))), l.v762);
            let _ = (((l.v13 as i64).wrapping_add(((l.v14 as i64).wrapping_sub(40_i64)))), l.v763);
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v763 = ((l.v13 as i64).wrapping_add((48_i64.wrapping_mul(l.v761))));
            l.v760 = (((((l.v760 as i64) >> 8) << 8) | (((l.v760 & 1_i64) as u8) as i64)));
            let _ = (((l.v13 as i64).wrapping_add(((l.v14 as i64).wrapping_sub(32_i64)))), l.v768);
            let _ = (((l.v13 as i64).wrapping_add(((l.v14 as i64).wrapping_sub(24_i64)))), 0_i64);
            let _ = (((l.v13 as i64).wrapping_add(((l.v14 as i64).wrapping_sub(16_i64)))), 8_i64);
            let _ = (((l.v13 as i64).wrapping_add(((l.v14 as i64).wrapping_sub(8_i64)))), 0_i64);
            let _ = ((l.v764.wrapping_add(1_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v764.wrapping_add(1_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[l.v760]), 0_i64, 2_i64])]));
            return Some(933);
        }
        933 => {
            return Some(if (l.v757 < 0_i64) { 934 } else { 936 });
        }
        934 => {
            return Some(897);
        }
        935 => {
            return Some(936);
        }
        936 => {
            return Some(if (l.v757 == 0_i64) { 937 } else { 942 });
        }
        937 => {
            l.v771 = 1_i64;
            l.v772 = ((l.v763.wrapping_add(-1_i64)).wrapping_add(1_i64));
            return Some(if (l.v772 == ((l.v763.wrapping_add(-2_i64)).wrapping_add(1_i64))) { 938 } else { 940 });
        }
        938 => {
            return Some(947);
        }
        939 => {
            return Some(940);
        }
        940 => {
            return Some(949);
        }
        941 => {
            return Some(942);
        }
        942 => {
            l.v770 = malloc(&[l.v757]);
            return Some(if (l.v770 == 0_i64) { 943 } else { 945 });
        }
        943 => {
            let _ = sub_16c973(&[1_i64, l.v757]);
            return Some(944);
        }
        944 => {
            let _ = sub_172658(&[l.v424, (l.v87 as i64), 0_i64]);
            return Some(945);
        }
        945 => {
            l.v771 = l.v770;
            let _ = memcpy(&[l.v770, l.v756, l.v757]);
            l.v772 = ((l.v763.wrapping_add(-1_i64)).wrapping_add(1_i64));
            return Some(if (l.v772 == ((l.v763.wrapping_add(-2_i64)).wrapping_add(1_i64))) { 946 } else { 948 });
        }
        946 => {
            return Some(947);
        }
        947 => {
            let _ = sub_224400(&[((l.v763.wrapping_add(-2_i64)).wrapping_add(1_i64))]);
            return Some(948);
        }
        948 => {
            return Some(949);
        }
        949 => {
            l.v773 = ((l.v763.wrapping_add(-1_i64)).wrapping_add(0_i64));
            l.v774 = (3_i64.wrapping_mul(l.v772));
            let _ = ((l.v773.wrapping_add((8_i64.wrapping_mul(l.v774)))), l.v757);
            let _ = ((l.v773.wrapping_add(((8_i64.wrapping_mul(l.v774)).wrapping_add(8_i64)))), l.v771);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v773.wrapping_add(((8_i64.wrapping_mul(l.v774)).wrapping_add(16_i64)))), l.v757);
            let _ = (((l.v763.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v772.wrapping_add(1_i64)));
            let _ = ((((l.v1106.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            let _ = sub_bb7bc0(&[l.v58, l.v1106, l.v1011, (l.src as i64), l.v760, l.v761]);
            return Some(if ((l.v969.wrapping_add(0_i64)) != 0_i64) { 950 } else { 951 });
        }
        950 => {
            let _ = free(&[l.v977]);
            return Some(951);
        }
        951 => {
            l.v81 = l.v986;
            l.v775 = (((l.v985 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (l.v984 != 0_i64) { 952 } else { 953 });
        }
        952 => {
            let _ = free(&[(l.v990.wrapping_add(0_i64))]);
            return Some(953);
        }
        953 => {
            let _ = (DWORD1(&[0_i64]), (sub_bbbb70(&[(l.src as i64)]).wrapping_shr((32_i64 as u32))));
            return Some(if ((l.v775 as i64) != 0_i64) { 954 } else { 956 });
        }
        954 => {
            return Some(787);
        }
        955 => {
            return Some(956);
        }
        956 => {
            return Some(957);
        }
        957 => {
            l.v647 = (l.v976 as i64);
            return Some(if ((l.v11 as i64) == (l.v976 as i64)) { 958 } else { 960 });
        }
        958 => {
            return Some(969);
        }
        959 => {
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part24(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bbbb70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c53fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(753);
        }
        961 => {
            return Some(962);
        }
        962 => {
            let _ = (0_i64, (-6148914691236517205_i64.wrapping_mul((l.v647.wrapping_add(((l.v11 as i64).wrapping_neg()))))));
            return Some(if (l.v647 != (l.v11 as i64)) { 963 } else { 968 });
        }
        963 => {
            l.v779 = (({ let _d = 24_i64; if _d == 0 { 0_i64 } else { (l.v647.wrapping_add(((l.v11 as i64).wrapping_neg()))).wrapping_div(_d) } }) as u64);
            l.v11 = ((l.v11 as i64).wrapping_add(8_i64) as u64);
            return Some(964);
        }
        964 => {
            return Some(if (((l.v11 as i64).wrapping_sub(8_i64)) != 0_i64) { 965 } else { 966 });
        }
        965 => {
            let _ = free(&[(l.v11 as i64)]);
            return Some(966);
        }
        966 => {
            l.v11 = ((l.v11 as i64).wrapping_add(24_i64) as u64);
            l.v779 = (l.v779 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v779 as i64) != 0_i64) { 964 } else { 967 });
        }
        967 => {
            return Some(968);
        }
        968 => {
            return Some(969);
        }
        969 => {
            return Some(if ((l.v973.wrapping_add(0_i64)) != 0_i64) { 970 } else { 971 });
        }
        970 => {
            let _ = free(&[l.v971]);
            return Some(971);
        }
        971 => {
            l.v780 = (l.v58.wrapping_add(3432_i64));
            return Some(if (l.v780 != 0_i64) { 972 } else { 986 });
        }
        972 => {
            l.v781 = (l.v58.wrapping_add(3408_i64));
            l.v11 = ((l.v781.wrapping_add(1_i64)) as u64);
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v781])])));
            let _ = ((l.s.wrapping_add(0_i64)), l.v781);
            return Some(973);
        }
        973 => {
            return Some(974);
        }
        974 => {
            return Some(if (0_i64 == 0_i64) { 975 } else { 977 });
        }
        975 => {
            l.v783 = (_mm_load_si128(&[(l.v11 as i64)]) as i128);
            l.v781 = (l.v781 as i64).wrapping_sub(1304_i64);
            l.v11 = ((l.v11 as i64).wrapping_add(16_i64) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v783 as i64)]));
            return Some(974);
        }
        976 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(974);
        }
        977 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v784 = (l.v781.wrapping_sub((163_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v784.wrapping_sub(163_i64)) != 0_i64) { 978 } else { 979 });
        }
        978 => {
            let _ = free(&[(l.v784.wrapping_sub(162_i64))]);
            return Some(979);
        }
        979 => {
            l.v780 = (l.v780 as i64).wrapping_sub(1_i64) as i64;
            let _ = (DWORD1(&[0_i64]), (sub_bbbb70(&[(l.v784.wrapping_sub(160_i64))]).wrapping_shr((32_i64 as u32))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v58 = l.v972;
            return Some(if (l.v780 != 0_i64) { 973 } else { 980 });
        }
        980 => {
            l.v785 = ((l.v972.wrapping_add(3416_i64)) as u64);
            return Some(if ((l.v785 as i64) != 0_i64) { 981 } else { 984 });
        }
        981 => {
            let _ = memset(&[(l.s.wrapping_add(0_i64)), 255_i64, ((l.v785 as i64).wrapping_add(17_i64))]);
            l.v786 = (((((l.v785 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v785 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v785 as i64) < 8_i64) { 982 } else { 983 });
        }
        982 => {
            l.v786 = ((l.v785 as i64) as u64);
            return Some(983);
        }
        983 => {
            return Some(985);
        }
        984 => {
            l.v786 = (0_i64 as u64);
            return Some(985);
        }
        985 => {
            l.v81 = l.v986;
            let _ = ((l.v58.wrapping_add(3432_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(3424_i64)), (l.v786 as i64));
            return Some(986);
        }
        986 => {
            l.v790 = l.x;
            l.v792 = ((l.x.wrapping_add(72_i64)) as f64);
            // field: Material::pbr ([f32; 4] @ +80)
            l.v791 = ((l.x.wrapping_add(80_i64)) as f64);
            let _ = ((l.v791 as i64), (l.v791 as i64));
            let _ = ((l.v792 as i64), (l.v792 as i64));
            return Some(if ((l.v58.wrapping_add(5720_i64)) != -2_i64) { 987 } else { 988 });
        }
        987 => {
            let _ = ((l.v58.wrapping_add(6056_i64)), 1_i64);
            let _ = ((l.v58.wrapping_add(6060_i64)), (((l.v791 as i64) as u32) as i64));
            let _ = ((l.v58.wrapping_add(6064_i64)), 1_i64);
            let _ = ((l.v58.wrapping_add(6068_i64)), (((l.v792 as i64) as u32) as i64));
            return Some(988);
        }
        988 => {
            let _ = sub_c53fc0(&[l.v58, 1_i64, 1_i64, (l.v791 as i64), (l.v792 as i64)]);
            return Some(if ((l.v58.wrapping_add(6477_i64)) == 1_i64) { 989 } else { 990 });
        }
        989 => {
            let _ = ((l.v58.wrapping_add(6474_i64)), 1_i64);
            return Some(990);
        }
        990 => {
            l.v796 = (l.v790.wrapping_add(40_i64));
            return Some(if (l.v796 != 0_i64) { 991 } else { 1056 });
        }
        991 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v58 = (l.v790.wrapping_add(32_i64));
            let _ = (((l.v1060 as i64).wrapping_add(0_i64)), (l.v58.wrapping_add((l.v796.wrapping_shl((7_i64 as u32))))));
            l.v1030 = (l.v972.wrapping_add(9320_i64));
            return Some(992);
        }
        992 => {
            return Some(if true { 993 } else { 1030 });
        }
        993 => {
            l.v797 = (fmax(&[(l.v58.wrapping_add(56_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v798 = (l.v797 as i64);
            l.v799 = (0_i64 as u64);
            return Some(if ((l.v797 as i64) >= ((0.0_f64).to_bits() as i64)) { 994 } else { 995 });
        }
        994 => {
            l.v799 = ((l.v797 as i64) as u64);
            return Some(995);
        }
        995 => {
            return Some(if ((l.v797 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 996 } else { 997 });
        }
        996 => {
            l.v799 = (-1_i64 as u64);
            return Some(997);
        }
        997 => {
            l.v942 = (0_i64 as i32);
            return Some(if (l.v58 == 1_i64) { 998 } else { 999 });
        }
        998 => {
            l.v800 = ((l.v58.wrapping_add(4_i64)) as u32);
            l.v798 = (((((l.v800 as i64) as u64) >> 16) as u16) as i64);
            l.v801 = (0_i64 as i128);
            let _ = (((l.v801 as i64).wrapping_add(0_i64)), (((((l.v800 as i64) as u64) >> 8) as u8) as i64));
            l.v802 = (0_i64 as i128);
            let _ = (((l.v802 as i64).wrapping_add(0_i64)), (((((l.v800 as i64) as u64) >> 16) as u8) as i64));
            l.v1048 = (_mm_div_ps(&[_mm_unpacklo_ps(&[(l.v802 as i64), (l.v801 as i64)]), 0_i64]) as i128);
            let _ = ((l.v1053 as i64), ({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v800 as i64).wrapping_div(_d) } }));
            l.v942 = (1_i64 as i32);
            return Some(999);
        }
        999 => {
            // field: Material::specular ([f32; 4] @ +64)
            l.v803 = ((l.v58.wrapping_add(64_i64)) as f64);
            // field: Material::wave ([f32; 4] @ +112)
            l.v804 = ((l.v58.wrapping_add(112_i64)) as f64);
            // field: Material::pbr ([f32; 4] @ +80)
            let _ = ((l.s.wrapping_add(0_i64)), (l.v58.wrapping_add(80_i64)));
            l.v971 = (l.v58.wrapping_add(88_i64));
            l.v970 = ((l.v58.wrapping_add(72_i64)) as f64);
            // field: Material::extra ([f32; 4] @ +96)
            l.v975 = ((l.v58.wrapping_add(96_i64)) as f64);
            l.v805 = (fmin(&[fmax(&[(l.v58.wrapping_add(120_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v977 = (l.v58.wrapping_add(104_i64));
            let _ = ((((l.v969.wrapping_add(0_i64)) as u32) as i64), (l.v805 as i64));
            l.v806 = ((l.v58.wrapping_add(8_i64)) as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v807 = ((l.v58.wrapping_add(24_i64)) as i128);
            l.v808 = ((l.v58.wrapping_add(40_i64)) as i128);
            return Some(if (0_i64 != 0_i64) { 1000 } else { 1001 });
        }
        _ => None,
    }
}

// split-helper 26/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part25(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincosf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1841da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b97a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ba900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1baa23 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            l.v976 = ((l.v803 as i64) as f64);
            let _ = ((l.v973.wrapping_add(0_i64)), (l.v804 as i64));
            let _ = (l.v978, (l.v808 as i64));
            l.v985 = ((l.v806 as i64) as i128);
            let _ = (l.v968, (l.v807 as i64));
            let _ = sub_1baa23(&[l.v794, (l.v795 as i64), l.v798]);
            l.v807 = (l.v968 as i128);
            l.v806 = ((l.v985 as i64) as i128);
            l.v808 = (l.v978 as i128);
            l.v804 = (l.v973 as f64);
            l.v803 = ((l.v976 as i64) as f64);
            return Some(1001);
        }
        1001 => {
            l.v809 = (_mm_cvtpd_ps(&[(l.v807 as i64)]) as i128);
            l.v985 = (_mm_unpacklo_pd(&[_mm_cvtpd_ps(&[(l.v806 as i64)]), (l.v809 as i64)]) as i128);
            l.v810 = (_mm_cvtpd_ps(&[(l.v808 as i64)]) as i128);
            let _ = (((l.v1029 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (l.v978, (l.v810 as i64));
            return Some(if (0_i64 == 1_i64) { 1002 } else { 1007 });
        }
        1002 => {
            l.v811 = (__readfsdword(&[4294965296_i64]) as u32);
            return Some(if ((l.v811 as i64) == 0_i64) { 1003 } else { 1006 });
        }
        1003 => {
            let _ = ((l.v973.wrapping_add(0_i64)), (l.v804 as i64));
            l.v976 = ((l.v803 as i64) as f64);
            l.v988 = (_mm_mul_pd(&[_mm_cvtps_pd(&[((l.v985 as i64).wrapping_add(0_i64))]), 0_i64]) as i128);
            let _ = (0_i64, ((l.v809 as i64).wrapping_add(0_i64)));
            let _ = ((l.v812 as i64), sub_1fa1e30(&[(l.v988 as i64)]));
            l.v974 = ((l.v812 as i64) as i128);
            let _ = (((l.v813 as i64).wrapping_add(0_i64)), sub_1fa1e30(&[(_mm_unpackhi_pd(&[(l.v988 as i64), (l.v988 as i64)]).wrapping_add(0_i64))]));
            l.v814 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(l.v974 as i64), (l.v813 as i64)]), 0_i64]) as i128);
            let _ = ((l.v979.wrapping_add(0_i64)), ((l.v814 as i64).wrapping_add(1_i64)));
            let _ = ((l.v980.wrapping_add(0_i64)), ((l.v814 as i64).wrapping_add(0_i64)));
            l.v974 = (_mm_mul_pd(&[_mm_cvtps_pd(&[0_i64]), 0_i64]) as i128);
            let _ = ((l.v815 as i64), sub_1fa1e30(&[(l.v974 as i64)]));
            let _ = (l.v965, (l.v815 as i64));
            let _ = (((l.v816 as i64).wrapping_add(0_i64)), sub_1fa1e30(&[(_mm_unpackhi_pd(&[(l.v974 as i64), (l.v974 as i64)]).wrapping_add(0_i64))]));
            l.v817 = (_mm_div_pd(&[_mm_unpacklo_pd(&[l.v965, (l.v816 as i64)]), 0_i64]) as i128);
            let _ = ((l.v1002.wrapping_add(0_i64)), ((l.v817 as i64).wrapping_add(1_i64)));
            let _ = ((l.v991.wrapping_add(0_i64)), ((l.v817 as i64).wrapping_add(0_i64)));
            l.v974 = (_mm_mul_pd(&[_mm_cvtps_pd(&[(0_i64.wrapping_add(0_i64))]), 0_i64]) as i128);
            let _ = ((l.v818 as i64), sub_1fa1e30(&[(l.v974 as i64)]));
            let _ = (l.v966, (l.v818 as i64));
            let _ = (((l.v819 as i64).wrapping_add(0_i64)), sub_1fa1e30(&[(_mm_unpackhi_pd(&[(l.v974 as i64), (l.v974 as i64)]).wrapping_add(0_i64))]));
            l.v820 = (_mm_div_pd(&[_mm_unpacklo_pd(&[l.v966, (l.v819 as i64)]), 0_i64]) as i128);
            let _ = ((l.v1014 as i64), ((l.v820 as i64).wrapping_add(1_i64)));
            let _ = ((l.dest.wrapping_add(0_i64)), ((l.v820 as i64).wrapping_add(0_i64)));
            let _ = (((l.src as i64).wrapping_add(0_i64)), l.v980);
            let _ = (((l.src as i64).wrapping_add(1_i64)), 0_i64);
            l.v1065 = (l.v979 as u64);
            let _ = (0_i64, 0_i64);
            l.v1067 = l.v991;
            l.v1068 = (0_i64 as u64);
            l.v1069 = l.v1002;
            l.v1070 = 0_i64;
            l.size = (l.dest as u64);
            let _ = (0_i64, 0_i64);
            l.v1073 = (l.v1014 as i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v1106, 0_i64, (l.src as i64)]);
            let _ = (((l.src as i64).wrapping_add(0_i64)), l.v1106);
            let _ = (((l.src as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_1841da0(&[0_i64, (l.src as i64), (l.v821 as i64)]);
            return Some(if ((l.v1106.wrapping_add(0_i64)) != 0_i64) { 1004 } else { 1005 });
        }
        1004 => {
            let _ = free(&[(l.v1106.wrapping_add(1_i64))]);
            return Some(1005);
        }
        1005 => {
            l.v811 = (__readfsdword(&[4294965296_i64]) as u32);
            l.v810 = (l.v978 as i128);
            l.v803 = ((l.v976 as i64) as f64);
            l.v804 = (l.v973 as f64);
            return Some(1006);
        }
        1006 => {
            let _ = __writefsdword(&[4294965296_i64, ((l.v811 as i64).wrapping_add(1_i64))]);
            return Some(1007);
        }
        1007 => {
            l.v822 = (_mm_mul_ps(&[(l.v985 as i64), 0_i64]) as i128);
            l.v823 = (_mm_mul_ps(&[(l.v810 as i64), 0_i64]) as i128);
            l.v824 = l.v972;
            l.v11 = ((l.v972.wrapping_add(9336_i64)) as u64);
            l.v752 = ((if ((l.v11 as i64) == (l.v972.wrapping_add(9320_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (l.v990, (l.v823 as i64));
            l.v988 = ((l.v822 as i64) as i128);
            return Some(if ((l.v752 as i64) != 0_i64) { 1008 } else { 1009 });
        }
        1008 => {
            l.v976 = ((l.v803 as i64) as f64);
            let _ = ((l.v973.wrapping_add(0_i64)), (l.v804 as i64));
            let _ = sub_1ba900(&[l.v1030]);
            l.v822 = ((l.v988 as i64) as i128);
            l.v804 = (l.v973 as f64);
            l.v803 = ((l.v976 as i64) as f64);
            l.v823 = (l.v990 as i128);
            return Some(1009);
        }
        1009 => {
            l.v825 = ((l.v803 as i64) as f32);
            l.v826 = ((l.v804 as i64) as f32);
            l.v827 = (l.v824.wrapping_add(9328_i64));
            l.v828 = (28_i64.wrapping_mul((l.v11 as i64)));
            let _ = ((l.v827.wrapping_add(l.v828)), (l.v822 as i64));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = _mm_storel_ps(&[(l.v827.wrapping_add(((28_i64.wrapping_mul((l.v11 as i64))).wrapping_add(16_i64)))), (l.v823 as i64)]);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = ((l.v827.wrapping_add((l.v828.wrapping_add(24_i64)))), 0_i64);
            let _ = ((l.v824.wrapping_add(9336_i64)), ((l.v11 as i64).wrapping_add(1_i64)));
            let _ = ((l.v976 as i64), ((l.v825 as i64).wrapping_mul(((0.0049999999_f64).to_bits() as i64))));
            let _ = (l.x, (((((l.v826 as i64).wrapping_add(((1.0_f64).to_bits() as i64))).wrapping_mul(((3.1415927_f64).to_bits() as i64))).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((-1.5707964_f64).to_bits() as i64))));
            l.v829 = 0_i64;
            l.v830 = 0_i64;
            return Some(if ((l.v799 as i64) <= 3_i64) { 1010 } else { 1011 });
        }
        1010 => {
            l.v831 = (16_i64.wrapping_mul((l.v799 as i64)));
            l.v830 = (0_i64.wrapping_add(l.v831));
            l.v829 = (0_i64.wrapping_add(l.v831));
            return Some(1011);
        }
        1011 => {
            l.v832 = malloc(&[l.v829]);
            l.v693 = l.v829;
            return Some(if (l.v832 == 0_i64) { 1012 } else { 1014 });
        }
        1012 => {
            return Some(922);
        }
        1013 => {
            return Some(1014);
        }
        1014 => {
            l.v833 = l.v832;
            l.v1008 = l.v58;
            let _ = memcpy(&[l.v832, l.v830, l.v829]);
            let _ = ((l.v1106.wrapping_add(0_i64)), l.v829);
            let _ = ((l.v1106.wrapping_add(1_i64)), l.v833);
            let _ = ((l.v1106.wrapping_add(2_i64)), l.v829);
            return Some(if ((l.v829 != 0_i64) || ({ let _ = ({ l.v693 = 0_i64; (l.v693 as i64) }); (bcmp(&[l.v833, 0_i64, 7_i64]) != 0_i64) })) { 1015 } else { 1016 });
        }
        1015 => {
            let _ = sub_1b97a0(&[l.v1106, l.v693, 2_i64, 1_i64, 1_i64]);
            l.v833 = (l.v1106.wrapping_add(1_i64));
            l.v874 = (l.v1106.wrapping_add(2_i64));
            let _ = (((l.v1106.wrapping_add(1_i64)).wrapping_add((l.v1106.wrapping_add(2_i64)))), 12383_i64);
            l.v693 = (l.v874.wrapping_add(2_i64));
            let _ = ((l.v1106.wrapping_add(2_i64)), l.v693);
            return Some(1016);
        }
        1016 => {
            let _ = ((l.s.wrapping_add(0_i64)), fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), fmax(&[l.s, ((0.0_f64).to_bits() as i64)])])]));
            return Some(if ((((l.s.wrapping_add(0_i64)) as u32) as i64) != 0_i64) { 1017 } else { 1019 });
        }
        1017 => {
            return Some(1030);
        }
        1018 => {
            return Some(1019);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            return Some(if ((l.v1106.wrapping_add(0_i64)) != 0_i64) { 1021 } else { 1022 });
        }
        1021 => {
            let _ = free(&[l.v833]);
            return Some(1022);
        }
        1022 => {
            l.v81 = l.v986;
            return Some(if (((l.v1029 as i64).wrapping_add(0_i64)) != 0_i64) { 1023 } else { 1026 });
        }
        1023 => {
            l.v872 = (__readfsdword(&[4294965296_i64]) as u32);
            l.v92 = ((if ((l.v872 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v873 = (((l.v872 as i64).wrapping_sub(1_i64)) as u32);
            return Some(if ((l.v92 as i64) != 0_i64) { 1024 } else { 1025 });
        }
        1024 => {
            l.v873 = (0_i64 as u32);
            return Some(1025);
        }
        1025 => {
            let _ = __writefsdword(&[4294965296_i64, (l.v873 as i64)]);
            return Some(1026);
        }
        1026 => {
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v58 = (l.v1008.wrapping_add(128_i64));
            return Some(if ((l.v1008.wrapping_add(128_i64)) == ((l.v1060 as i64).wrapping_add(0_i64))) { 1027 } else { 1029 });
        }
        1027 => {
            return Some(1057);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            return Some(992);
        }
        1030 => {
            l.v834 = (l.v971 as f32);
            let _ = (l.v971, (l.v834 as i64));
            l.v835 = ((l.v970 as i64) as f32);
            let _ = ((l.v970 as i64), (l.v835 as i64));
            l.v836 = ((l.v975 as i64) as f32);
            let _ = ((l.v975 as i64), (l.v836 as i64));
            l.v837 = (l.v977 as f32);
            let _ = (l.v977, (l.v837 as i64));
            let _ = sincosf(&[l.x, (l.v1033 as i64), (l.v1032 as i64)]);
            l.v838 = ((_mm_shuffle_ps(&[(l.v988 as i64), (l.v988 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v839 = (((l.v838 as i64).wrapping_neg()) as i32);
            return Some(if (((l.v838 as i64).wrapping_neg()) > ((2147483500.0_f64).to_bits() as i64)) { 1031 } else { 1032 });
        }
        1031 => {
            l.v839 = (2147483647_i64 as i32);
            return Some(1032);
        }
        1032 => {
            l.v840 = (0_i64 as i32);
            l.v841 = ((l.v838 as i64) as i32);
            return Some(if ((l.v838 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 1033 } else { 1034 });
        }
        1033 => {
            l.v841 = (2147483647_i64 as i32);
            return Some(1034);
        }
        1034 => {
            let _ = (((l.v988 as i64).wrapping_add(0_i64)), (l.v839 as i64));
            let _ = (l.x, (((l.v841 as i64).wrapping_sub((l.v839 as i64))).wrapping_add(1_i64)));
            l.v842 = (l.v978 as i32);
            return Some(if (l.v978 > ((2147483500.0_f64).to_bits() as i64)) { 1035 } else { 1036 });
        }
        1035 => {
            l.v842 = (2147483647_i64 as i32);
            return Some(1036);
        }
        1036 => {
            let _ = (l.v984, ((l.v842 as i64).wrapping_add(1_i64)));
            l.v843 = ((_mm_shuffle_ps(&[l.v990, l.v990, 85_i64]).wrapping_add(0_i64)) as f32);
            l.v844 = (((l.v843 as i64).wrapping_neg()) as i32);
            return Some(if (((l.v843 as i64).wrapping_neg()) > ((2147483500.0_f64).to_bits() as i64)) { 1037 } else { 1038 });
        }
        1037 => {
            l.v844 = (2147483647_i64 as i32);
            return Some(1038);
        }
        1038 => {
            l.v845 = ((l.v843 as i64) as i32);
            let _ = ((l.v987 as i64), ((l.v1032 as i64).wrapping_mul((l.v976 as i64))));
            return Some(if ((l.v843 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 1039 } else { 1040 });
        }
        1039 => {
            l.v845 = (2147483647_i64 as i32);
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part26(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movehl_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1fa2410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c64a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            let _ = ((l.v976 as i64), ((l.v976 as i64).wrapping_mul((l.v1033 as i64))));
            let _ = ((((l.v990.wrapping_add(0_i64)) as u32) as i64), (l.v844 as i64));
            let _ = ((l.v1013 as i64), (((l.v845 as i64).wrapping_sub((l.v844 as i64))).wrapping_add(1_i64)));
            l.v1050 = (_mm_shuffle_ps(&[(l.v985 as i64), (l.v985 as i64), 85_i64]) as i128);
            l.v1049 = (_mm_movehl_ps(&[(l.v985 as i64), (l.v985 as i64)]) as i128);
            l.v967 = (l.v11 as i64);
            let _ = ((l.v973.wrapping_add(0_i64)), l.v693);
            let _ = (((l.v974 as i64).wrapping_add(0_i64)), l.v833);
            return Some(1041);
        }
        1041 => {
            return Some(if true { 1042 } else { 1055 });
        }
        1042 => {
            l.v847 = malloc(&[l.v693]);
            return Some(if (l.v847 == 0_i64) { 1043 } else { 1045 });
        }
        1043 => {
            return Some(922);
        }
        1044 => {
            return Some(1045);
        }
        1045 => {
            l.v848 = l.v847;
            let _ = memcpy(&[l.v847, l.v833, l.v693]);
            l.v849 = (__readfsqword(&[4294963912_i64]) as u64);
            l.v850 = (((l.v849 as i64) ^ (((l.v849 as i64).wrapping_shl((13_i64 as u32))) ^ ((((l.v849 as i64) ^ ((l.v849 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ (((l.v849 as i64) ^ (((l.v849 as i64).wrapping_shl((13_i64 as u32))) ^ (((l.v849 as i64) ^ ((l.v849 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))) as u64);
            l.v851 = (((l.v850 as i64) ^ (((l.v850 as i64).wrapping_shl((13_i64 as u32))) ^ ((((l.v850 as i64) ^ ((l.v850 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ (((l.v850 as i64) ^ (((l.v850 as i64).wrapping_shl((13_i64 as u32))) ^ (((l.v850 as i64) ^ ((l.v850 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))) as u64);
            let _ = (((l.src as i64).wrapping_add(0_i64)), l.v693);
            let _ = (((l.src as i64).wrapping_add(1_i64)), l.v848);
            l.v1065 = (l.v693 as u64);
            l.v1068 = ((l.v987 as i64) as u64);
            l.v1069 = __PAIR64__(&[l.v977, (((l.v976 as i64) as u32) as i64)]);
            let _ = (l.v1070, ((((((l.v851 as i64).wrapping_shr((40_i64 as u32))).wrapping_mul(((0.000000059604645_f64).to_bits() as i64))).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((0.75_f64).to_bits() as i64))).wrapping_mul((l.v975 as i64))));
            l.v1070 = (((l.v1070 as u32) as i64) | (0_i64.wrapping_shl(32)));
            let _ = ((l.v852 as i64), (((l.v970 as i64) as u32) as i64));
            l.size = ((((((l.size as i64) >> 32) << 32) | (((((l.v970 as i64) as u32) as i64) as u32) as i64))) as u64);
            let _ = (((l.size as i64).wrapping_add(1_i64)), (((((((l.v850 as i64).wrapping_shr((40_i64 as u32))).wrapping_mul(((0.000000059604645_f64).to_bits() as i64))).wrapping_mul(((0.59999996_f64).to_bits() as i64))).wrapping_add(((0.69999999_f64).to_bits() as i64))).wrapping_mul(((0.0000099999997_f64).to_bits() as i64))).wrapping_mul(l.v971)));
            let _ = (((0_i64 as u8) as i64), 1_i64);
            let _ = (((0_i64 as u32) as i64), 0_i64);
            let _ = (((0_i64 as u32) as i64), (l.v942 as i64));
            let _ = _mm_storel_ps(&[(0_i64.wrapping_add(4_i64)), (l.v1048 as i64)]);
            l.v1067 = (((l.v1067 as u32) as i64) | (((l.v1053 as i64).wrapping_add(0_i64)).wrapping_shl(32)));
            let _ = ((((0_i64 as u64) >> 32) as i64), (l.v969.wrapping_add(0_i64)));
            l.v853 = (((l.v851 as i64) ^ (((l.v851 as i64).wrapping_shl((13_i64 as u32))) ^ ((((l.v851 as i64) ^ ((l.v851 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ (((l.v851 as i64) ^ (((l.v851 as i64).wrapping_shl((13_i64 as u32))) ^ (((l.v851 as i64) ^ ((l.v851 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))) as u64);
            l.v1073 = (((((l.v1073 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v1073 = (((l.v1073 as u32) as i64) | ((l.s.wrapping_add(0_i64)).wrapping_shl(32)));
            l.v855 = (sub_1fa2410(&[({ let _ = ((((l.v853 as i64).wrapping_shr((40_i64 as u32))).wrapping_mul(((0.000000059604645_f64).to_bits() as i64))).wrapping_mul(l.x)); ({ let _ = 864026624_i64; ({ let _ = (l.v852 as i64); (l.v854 as i64) }) }) })]) as f32);
            let _ = ((((l.v978.wrapping_add(0_i64)) as u32) as i64), 2147483647_i64);
            l.v859 = (2147483647_i64 as i32);
            return Some(if ((l.v855 as i64) <= ((2147483500.0_f64).to_bits() as i64)) { 1046 } else { 1047 });
        }
        1046 => {
            l.v859 = ((l.v855 as i64) as i32);
            return Some(1047);
        }
        1047 => {
            l.v860 = ((l.v859 as i64) as i32);
            l.v861 = (((l.v853 as i64) ^ (((l.v853 as i64).wrapping_shl((13_i64 as u32))) ^ ((((l.v853 as i64) ^ ((l.v853 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ (((l.v853 as i64) ^ (((l.v853 as i64).wrapping_shl((13_i64 as u32))) ^ (((l.v853 as i64) ^ ((l.v853 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))) as u64);
            l.v862 = (sub_1fa2410(&[({ let _ = ((((l.v861 as i64).wrapping_shr((40_i64 as u32))).wrapping_mul(((0.000000059604645_f64).to_bits() as i64))).wrapping_mul(l.v984)); ({ let _ = (l.v856 as i64); ({ let _ = (l.v857 as i64); (l.v858 as i64) }) }) })]) as f32);
            l.v866 = (2147483647_i64 as u32);
            return Some(if ((l.v862 as i64) <= ((2147483500.0_f64).to_bits() as i64)) { 1048 } else { 1049 });
        }
        1048 => {
            l.v866 = ((l.v862 as i64) as u32);
            return Some(1049);
        }
        1049 => {
            l.v11 = ((l.v866 as i64) as u64);
            l.v867 = (((l.v861 as i64) ^ (((l.v861 as i64).wrapping_shl((13_i64 as u32))) ^ ((((l.v861 as i64) ^ ((l.v861 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ (((l.v861 as i64) ^ (((l.v861 as i64).wrapping_shl((13_i64 as u32))) ^ (((l.v861 as i64) ^ ((l.v861 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))) as u64);
            let _ = __writefsqword(&[4294963912_i64, (l.v867 as i64)]);
            l.v870 = (sub_1fa2410(&[({ let _ = ((((l.v867 as i64).wrapping_shr((40_i64 as u32))).wrapping_mul(((0.000000059604645_f64).to_bits() as i64))).wrapping_mul((l.v1013 as i64))); ({ let _ = (l.v863 as i64); ({ let _ = (l.v864 as i64); (l.v865 as i64) }) }) })]) as f32);
            return Some(if ((l.v870 as i64) <= ((2147483500.0_f64).to_bits() as i64)) { 1050 } else { 1051 });
        }
        1050 => {
            let _ = ((((l.v978.wrapping_add(0_i64)) as u32) as i64), (l.v870 as i64));
            return Some(1051);
        }
        1051 => {
            l.v833 = ((l.v974 as i64).wrapping_add(0_i64));
            l.v846 = (0_i64 as i128);
            l.v840 = (l.v840 as i64).wrapping_add(1_i64) as i32;
            let _ = (((l.v846 as i64).wrapping_add(0_i64)), ((((l.v988 as i64).wrapping_add(0_i64)).wrapping_add((l.v860 as i64))).wrapping_add((l.v985 as i64))));
            let _ = (((l.v871 as i64).wrapping_add(0_i64)), ((l.v11 as i64).wrapping_add(((l.v1050 as i64).wrapping_add(0_i64)))));
            let _ = sub_c64a40(&[l.v972, (l.src as i64), 1_i64, l.v967, (l.v846 as i64), (l.v871 as i64), (((((l.v990.wrapping_add(0_i64)) as u32) as i64).wrapping_add((((l.v978.wrapping_add(0_i64)) as u32) as i64))).wrapping_add(((l.v1049 as i64).wrapping_add(0_i64)))), ((0.0_f64).to_bits() as i64), 0_i64, l.v868, l.v869, l.v912]);
            let _ = free(&[l.v848]);
            l.v693 = (l.v973.wrapping_add(0_i64));
            return Some(if ((((l.s.wrapping_add(0_i64)) as u32) as i64) == (l.v840 as i64)) { 1052 } else { 1054 });
        }
        1052 => {
            return Some(1020);
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            return Some(1041);
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            return Some(1057);
        }
        1057 => {
            return Some(if (l.v81 != 0_i64) { 1058 } else { 1082 });
        }
        1058 => {
            let _ = ((l.v978.wrapping_add(0_i64)), (48_i64.wrapping_mul(l.v81)));
            l.v875 = malloc(&[(48_i64.wrapping_mul(l.v81))]);
            return Some(if (l.v875 != 0_i64) { 1059 } else { 1080 });
        }
        1059 => {
            l.v877 = l.v875;
            l.v878 = 0_i64;
            l.v76 = l.v81;
            l.v795 = ((l.v978.wrapping_add(0_i64)) as u64);
            return Some(1060);
        }
        1060 => {
            return Some(if true { 1061 } else { 1079 });
        }
        1061 => {
            return Some(if ((l.v795 as i64) == l.v878) { 1062 } else { 1064 });
        }
        1062 => {
            return Some(1083);
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            l.v793 = (((l.v982 as i64).wrapping_add(l.v878)) as u64);
            l.v879 = -2_i64;
            return Some(if ((l.v793 as i64) != -2_i64) { 1065 } else { 1075 });
        }
        1065 => {
            return Some(if ((l.v793 as i64) == -1_i64) { 1066 } else { 1067 });
        }
        1066 => {
            l.v58 = ((l.v982 as i64).wrapping_add((l.v878.wrapping_add(8_i64))));
            l.v793 = (-4294967296_i64 as u64);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v11 = ((((l.v982 as i64).wrapping_add((l.v878.wrapping_add(16_i64)))) | ((l.v11 as i64) & -4294967296_i64)) as u64);
            l.v879 = -1_i64;
            return Some(1074);
        }
        1067 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v876 = (((l.v982 as i64).wrapping_add((l.v878.wrapping_add(24_i64)))) as i128);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v11 = (((l.v982 as i64).wrapping_add((l.v878.wrapping_add(16_i64)))) as u64);
            return Some(if ((l.v11 as i64) == ((0.0_f64).to_bits() as i64)) { 1068 } else { 1069 });
        }
        1068 => {
            l.v58 = 1_i64;
            return Some(1073);
        }
        1069 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = (l.s, ((l.v982 as i64).wrapping_add((l.v878.wrapping_add(24_i64)))));
            l.v880 = ((l.v982 as i64).wrapping_add((l.v878.wrapping_add(8_i64))));
            l.v881 = malloc(&[(l.v11 as i64)]);
            return Some(if (l.v881 == 0_i64) { 1070 } else { 1072 });
        }
        1070 => {
            let _ = sub_16c973(&[1_i64, (l.v11 as i64)]);
            return Some(133);
        }
        1071 => {
            return Some(1072);
        }
        1072 => {
            l.v58 = l.v881;
            let _ = memcpy(&[l.v881, l.v880, (l.v11 as i64)]);
            l.v81 = l.v986;
            l.v795 = ((l.v978.wrapping_add(0_i64)) as u64);
            l.v876 = (l.s as i128);
            return Some(1073);
        }
        1073 => {
            l.v875 = (((((l.v875 as i64) >> 8) << 8) | ((((l.v982 as i64).wrapping_add((l.v878.wrapping_add(40_i64)))) as u8) as i64)));
            l.v879 = (l.v11 as i64);
            return Some(1074);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            l.v76 = (l.v76 as i64).wrapping_sub(1_i64) as i64;
            let _ = ((l.v877.wrapping_add(l.v878)), l.v879);
            let _ = ((l.v877.wrapping_add((l.v878.wrapping_add(8_i64)))), l.v58);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v877.wrapping_add((l.v878.wrapping_add(16_i64)))), (l.v11 as i64));
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = ((l.v877.wrapping_add((l.v878.wrapping_add(24_i64)))), (l.v876 as i64));
            let _ = ((l.v877.wrapping_add((l.v878.wrapping_add(40_i64)))), l.v875);
            l.v878 = (l.v878 as i64).wrapping_add(48_i64);
            return Some(if (l.v76 == 0_i64) { 1076 } else { 1078 });
        }
        1076 => {
            return Some(1083);
        }
        1077 => {
            return Some(1078);
        }
        1078 => {
            return Some(1060);
        }
        1079 => {
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part27(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612b40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7a1020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            let _ = sub_16c973(&[8_i64, (l.v978.wrapping_add(0_i64))]);
            return Some(1101);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            l.v877 = 8_i64;
            return Some(1083);
        }
        1083 => {
            l.v882 = (l.v972.wrapping_add(5464_i64));
            l.v883 = (l.v972.wrapping_add(5472_i64));
            return Some(if (l.v883 != 0_i64) { 1084 } else { 1089 });
        }
        1084 => {
            l.v884 = (l.v882.wrapping_add(1_i64));
            return Some(1085);
        }
        1085 => {
            return Some(if ((l.v884.wrapping_sub(1_i64)) > 0_i64) { 1086 } else { 1087 });
        }
        1086 => {
            return Some(1087);
        }
        1087 => {
            l.v884 = (l.v884 as i64).wrapping_add(6_i64);
            l.v883 = (l.v883 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v883 != 0_i64) { 1085 } else { 1088 });
        }
        1088 => {
            return Some(1089);
        }
        1089 => {
            l.v885 = l.v972;
            return Some(if ((l.v972.wrapping_add(5456_i64)) != 0_i64) { 1090 } else { 1091 });
        }
        1090 => {
            let _ = free(&[l.v882]);
            return Some(1091);
        }
        1091 => {
            let _ = ((l.v885.wrapping_add(682_i64)), l.v81);
            let _ = ((l.v885.wrapping_add(683_i64)), l.v877);
            let _ = ((l.v885.wrapping_add(684_i64)), l.v81);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1092 } else { 1093 });
        }
        1092 => {
            l.v886 = __readfsqword(&[4294967272_i64]);
            l.v887 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1094);
        }
        1093 => {
            l.v886 = sub_1846ab0(&[l.v794, (l.v795 as i64), (l.v793 as i64)]);
            l.v887 = ((l.v910 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v910 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1094);
        }
        1094 => {
            l.v888 = (l.v886.wrapping_add(3_i64));
            let _ = __writefsqword(&[4294967272_i64, (l.v886.wrapping_add(3_i64))]);
            l.v889 = malloc(&[48_i64]);
            return Some(if (l.v889 == 0_i64) { 1095 } else { 1096 });
        }
        1095 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(1096);
        }
        1096 => {
            l.v11 = ((l.v886.wrapping_add(2_i64)) as u64);
            let _ = (l.v889, 1_i64);
            let _ = ((l.v889.wrapping_add(1_i64)), 1_i64);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v889.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v889.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v889.wrapping_add(4_i64)), 8_i64);
            let _ = ((l.v889.wrapping_add(5_i64)), 0_i64);
            l.v892 = ((l.v887 as i64) as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 0_i64) { 1097 } else { 1098 });
        }
        1097 => {
            l.v911 = l.v889;
            l.v888 = sub_1846ab0(&[l.v890, l.v891, (l.v887 as i64)]);
            l.v889 = l.v911;
            let _ = __writefsqword(&[4294967280_i64, (l.v892 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1098);
        }
        1098 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v888.wrapping_add(1_i64))]);
            let _ = qmemcpy(&[l.v1106, l.v999, 0_i64]);
            l.v1107 = ((l.v1009 as i64) as i128);
            l.v1108 = l.v1010;
            l.v1111 = (0_i64 as i128);
            l.v1112 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v1113 = l.v886;
            l.v1114 = ((l.v887 as i64) as u64);
            l.v1115 = (0_i64 as i128);
            l.v1116 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v1117 = (l.v886.wrapping_add(1_i64));
            l.v1118 = ((l.v887 as i64) as u64);
            l.v1120 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v1119 = (0_i64 as i128);
            l.v1121 = (l.v886.wrapping_add(2_i64));
            l.v1122 = (l.v887 as i64);
            l.v1109 = ((l.v1054 as i64) as i128);
            l.v893 = ((l.v1055 as i64) as u64);
            l.v1110 = ((l.v1055 as i64) as u64);
            l.v1123 = l.v889;
            l.v1124 = (0_i64 as i128);
            let _ = (l.v1125, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v1125.wrapping_add(16_i64)), l.v888);
            l.v1126 = (l.v892 as i64);
            return Some(if ((l.v1055 as i64) != 0_i64) { 1099 } else { 1132 });
        }
        1099 => {
            l.v894 = ((l.v1109 as i64).wrapping_add(1_i64));
            let _ = ((l.s.wrapping_add(0_i64)), (1328_i64.wrapping_mul((l.v1055 as i64))));
            let _ = ((l.v978.wrapping_add(0_i64)), malloc(&[(1328_i64.wrapping_mul((l.v1055 as i64)))]));
            return Some(if ((l.v978.wrapping_add(0_i64)) == 0_i64) { 1100 } else { 1103 });
        }
        1100 => {
            return Some(1101);
        }
        1101 => {
            let _ = sub_16c973(&[8_i64, (l.s.wrapping_add(0_i64))]);
            return Some(1102);
        }
        1102 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v617 as i64), 0_i64]);
            return Some(1103);
        }
        1103 => {
            l.v895 = 0_i64;
            l.v896 = ((l.v893 as i64) as u64);
            l.v897 = l.v894;
            return Some(1104);
        }
        1104 => {
            return Some(if ((l.s.wrapping_add(0_i64)) == l.v895) { 1105 } else { 1107 });
        }
        1105 => {
            return Some(1108);
        }
        1106 => {
            return Some(1107);
        }
        1107 => {
            l.v898 = (l.v897.wrapping_add(166_i64));
            l.v899 = (l.v895.wrapping_add((l.v978.wrapping_add(0_i64))));
            let _ = (((l.src as i64).wrapping_add(0_i64)), l.v897);
            let _ = sub_7a1020(&[((l.src as i64).wrapping_add(1_i64)), (l.v897.wrapping_add(1_i64))]);
            let _ = memcpy(&[l.v899, (l.src as i64), 1328_i64]);
            l.v895 = (l.v895 as i64).wrapping_add(1328_i64);
            l.v897 = l.v898;
            l.v896 = (l.v896 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v896 as i64) != 0_i64) { 1104 } else { 1108 });
        }
        1108 => {
            l.v900 = 0_i64;
            l.v901 = (l.v978.wrapping_add(0_i64));
            return Some(1109);
        }
        1109 => {
            return Some(if ((l.v900.wrapping_add((l.v901.wrapping_add(536_i64)))) == 0_i64) { 1110 } else { 1117 });
        }
        1110 => {
            return Some(1111);
        }
        1111 => {
            l.v900 = (l.v900 as i64).wrapping_add(1328_i64);
            return Some(if ((l.s.wrapping_add(0_i64)) == l.v900) { 1112 } else { 1116 });
        }
        1112 => {
            l.v908 = (l.v901.wrapping_add(8_i64));
            return Some(1113);
        }
        1113 => {
            let _ = sub_612b40(&[l.v908]);
            l.v908 = (l.v908 as i64).wrapping_add(1328_i64);
            l.v893 = (l.v893 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v893 as i64) != 0_i64) { 1113 } else { 1114 });
        }
        1114 => {
            let _ = free(&[l.v901]);
            l._ret = memcpy(&[l.v1031, l.v1106, 272_i64]);
            return None;
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            return Some(1109);
        }
        1117 => {
            l.v902 = ((l.v900.wrapping_add((l.v901.wrapping_add(544_i64)))) as f64);
            let _ = (((l.src as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.src as i64).wrapping_add(1_i64)), 1_i64);
            l.v1065 = (0_i64 as u64);
            let _ = sub_a07480(&[(l.src as i64), (l.v902 as i64)]);
            l.v903 = ((l.src as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 1118 } else { 1124 });
        }
        1118 => {
            let _ = ((l.v1014 as i64), 0_i64);
            let _ = (((l.src as i64).wrapping_add(0_i64)), (l.v1014 as i64));
            l.v906 = ((l.v1065 as i64) as u64);
            let _ = sub_225270(&[0_i64, 1_i64, (l.src as i64), 0_i64, 0_i64]);
            l.v907 = ((l.v906 as i64) as u64);
            l.v901 = (l.v978.wrapping_add(0_i64));
            l.v904 = sub_a343d0(&[((l.v903 as i64).wrapping_add(1_i64)), (l.v907 as i64)]);
            return Some(if (l.v904 != 0_i64) { 1119 } else { 1123 });
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/29 | addr=0x7a7780 | source=crates/kr-render/src/primitives.rs:345 | blocks=1120..1134
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7a7780_part28(l: &mut Locals7A7780, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7a7510 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a37490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            l.v905 = l.v904;
            let _ = sub_7a7510(&[(l.v972.wrapping_add(0_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v905]) == 0_i64) { 1121 } else { 1122 });
        }
        1121 => {
            let _ = sub_a37490(&[l.v905]);
            return Some(1122);
        }
        1122 => {
            return Some(1123);
        }
        1123 => {
            return Some(1128);
        }
        1124 => {
            l.v904 = sub_a343d0(&[((l.src as i64).wrapping_add(1_i64)), (l.v1065 as i64)]);
            return Some(if (l.v904 != 0_i64) { 1125 } else { 1127 });
        }
        1125 => {
            return Some(1120);
        }
        1126 => {
            return Some(1127);
        }
        1127 => {
            return Some(1128);
        }
        1128 => {
            return Some(if (((l.v903 as i64).wrapping_add(0_i64)) != 0_i64) { 1129 } else { 1130 });
        }
        1129 => {
            let _ = free(&[((l.v903 as i64).wrapping_add(1_i64))]);
            return Some(1130);
        }
        1130 => {
            return Some(1111);
        }
        1131 => {
            return Some(1132);
        }
        1132 => {
            l._ret = memcpy(&[l.v1031, l.v1106, 272_i64]);
            return None;
        }
        1133 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x7a7780 | size=31255B | source=crates/kr-render/src/primitives.rs:345
// attributed_module=kr_render::krunker | attr_crate=kr-render | attr_source=crates/kr-render/src/krunker.rs:2366 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_7a7780(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = Locals7A7780 {
        a1,
        a2,
        a3,
        cosx: 0_u32,
        dest: 0_i64,
        i: 0_i64,
        j: 0_i64,
        k: 0_u64,
        m: 0_u64,
        n: 0_u64,
        s: 0_i64,
        s1: 0_i64,
        si128: 0_i128,
        sinx: 0_u32,
        size: 0_u64,
        src: 0_i128,
        v10: 0_u64,
        v100: 0_i64,
        v1000: 0_i128,
        v1002: 0_i64,
        v1003: 0_i128,
        v1005: 0_i128,
        v1006: 0_i128,
        v1007: 0_i128,
        v1008: 0_i64,
        v1009: 0_i128,
        v101: 0.0_f32,
        v1010: 0_i64,
        v1011: 0_i64,
        v1012: 0_i32,
        v1013: 0_i128,
        v1014: 0_i128,
        v1016: 0_i64,
        v1018: 0_i64,
        v1019: 0_i64,
        v102: 0.0_f32,
        v1020: 0_u64,
        v1021: 0_i64,
        v1022: 0_u64,
        v1023: 0_i128,
        v1024: 0_i128,
        v1026: 0_i128,
        v1027: 0_i128,
        v1028: 0_i128,
        v1029: 0_i128,
        v103: 0.0_f32,
        v1030: 0_i64,
        v1031: 0_i64,
        v1032: 0.0_f32,
        v1033: 0.0_f32,
        v1034: 0_u32,
        v1035: 0_u32,
        v1036: 0_u32,
        v1037: 0_u32,
        v1038: 0_u32,
        v1039: 0_u32,
        v104: 0.0_f32,
        v1040: 0_u32,
        v1041: 0_u32,
        v1042: 0_u32,
        v1043: 0_u32,
        v1044: 0_u32,
        v1045: 0_u32,
        v1048: 0_i128,
        v1049: 0_i128,
        v105: 0.0_f32,
        v1050: 0_i128,
        v1051: 0_i64,
        v1052: 0_u32,
        v1053: 0_i128,
        v1054: 0_i128,
        v1055: 0_u64,
        v1058: 0_i64,
        v1059: 0_i32,
        v106: 0.0_f32,
        v1060: 0_i128,
        v1062: 0_i128,
        v1065: 0_u64,
        v1067: 0_i64,
        v1068: 0_u64,
        v1069: 0_i64,
        v107: 0.0_f32,
        v1070: 0_i64,
        v1073: 0_i64,
        v1075: 0_i32,
        v1076: 0.0_f32,
        v1077: 0_i32,
        v1078: 0_i32,
        v1079: 0_i32,
        v108: 0.0_f32,
        v1080: 0_i64,
        v1081: 0_i32,
        v1082: 0_i32,
        v1083: 0.0_f32,
        v1084: 0_i32,
        v1085: 0.0_f32,
        v1086: 0_i8,
        v1087: 0_u32,
        v1088: 0_i8,
        v1089: 0_u32,
        v109: 0.0_f32,
        v1090: 0_i8,
        v1091: 0_u32,
        v1092: 0_i32,
        v1093: 0_i32,
        v1094: 0_i32,
        v1095: 0_i32,
        v1096: 0_i8,
        v1097: 0_i8,
        v1098: 0_i8,
        v1099: 0_i8,
        v11: 0_u64,
        v110: 0.0_f32,
        v1100: 0_i8,
        v1101: 0_u8,
        v1102: 0_i64,
        v1103: 0_u64,
        v1104: 0_i64,
        v1105: 0_u64,
        v1106: 0_i64,
        v1107: 0_i128,
        v1108: 0_i64,
        v1109: 0_i128,
        v111: 0.0_f32,
        v1110: 0_u64,
        v1111: 0_i128,
        v1112: 0_i128,
        v1113: 0_i64,
        v1114: 0_u64,
        v1115: 0_i128,
        v1116: 0_i128,
        v1117: 0_i64,
        v1118: 0_u64,
        v1119: 0_i128,
        v112: 0_i128,
        v1120: 0_i128,
        v1121: 0_i64,
        v1122: 0_i64,
        v1123: 0_i64,
        v1124: 0_i128,
        v1125: 0_i64,
        v1126: 0_i64,
        v1127: 0_i128,
        v1128: 0_i64,
        v1129: 0_i128,
        v113: 0_i128,
        v1130: 0_i64,
        v1131: 0_i128,
        v1132: 0_i64,
        v1133: 0_i64,
        v1134: 0_i32,
        v1135: 0_i8,
        v1136: 0_i64,
        v114: 0_i128,
        v115: 0.0_f32,
        v116: 0.0_f32,
        v117: 0.0_f32,
        v118: 0_i64,
        v119: 0.0_f32,
        v12: 0_i64,
        v120: 0.0_f32,
        v121: 0.0_f32,
        v122: 0.0_f64,
        v123: 0.0_f64,
        v124: 0.0_f32,
        v125: 0.0_f32,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0.0_f64,
        v132: 0_u32,
        v133: 0_u32,
        v134: 0_u32,
        v135: 0_u32,
        v136: 0_u32,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_u64,
        v14: 0_u64,
        v140: 0_u64,
        v141: 0_i64,
        v143: 0.0_f64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_u64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_u64,
        v150: 0_u64,
        v151: 0.0_f32,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i64,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_u64,
        v160: 0_i128,
        v161: 0.0_f32,
        v162: 0_i128,
        v163: 0.0_f32,
        v164: 0.0_f32,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i128,
        v169: 0.0_f64,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0.0_f32,
        v172: 0_i64,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i64,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_u64,
        v180: 0_i128,
        v181: 0.0_f32,
        v182: 0_i128,
        v183: 0.0_f32,
        v184: 0.0_f32,
        v185: 0_i128,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0.0_f64,
        v19: 0_i64,
        v190: 0_u64,
        v191: 0.0_f32,
        v192: 0_i128,
        v193: 0_i128,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i64,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i128,
        v20: 0_i64,
        v200: 0.0_f32,
        v201: 0_i128,
        v202: 0.0_f32,
        v203: 0.0_f32,
        v204: 0_i128,
        v205: 0_i128,
        v206: 0_i128,
        v207: 0_i128,
        v208: 0.0_f64,
        v209: 0_i64,
        v21: 0_u64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i32,
        v218: 0_i32,
        v219: 0_i32,
        v22: 0_u64,
        v220: 0.0_f32,
        v221: 0.0_f32,
        v222: 0.0_f32,
        v223: 0.0_f32,
        v224: 0.0_f32,
        v225: 0.0_f32,
        v226: 0.0_f32,
        v227: 0.0_f32,
        v228: 0_u64,
        v229: 0_u64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0.0_f64,
        v236: 0_u32,
        v237: 0_u32,
        v238: 0_u32,
        v239: 0_u32,
        v24: 0.0_f64,
        v240: 0_u32,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_u64,
        v245: 0.0_f32,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_u64,
        v249: 0.0_f32,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_u64,
        v252: 0.0_f64,
        v253: 0.0_f64,
        v254: 0.0_f64,
        v255: 0.0_f64,
        v256: 0.0_f32,
        v257: 0.0_f32,
        v258: 0.0_f32,
        v259: 0.0_f32,
        v26: 0_i64,
        v260: 0_i128,
        v261: 0_u8,
        v262: 0.0_f32,
        v263: 0.0_f32,
        v264: 0_i64,
        v266: 0.0_f32,
        v267: 0.0_f32,
        v268: 0.0_f32,
        v269: 0_i64,
        v27: 0_u64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0.0_f64,
        v275: 0_u32,
        v276: 0_u32,
        v277: 0_u32,
        v278: 0_u32,
        v279: 0_u32,
        v28: 0_u64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_u64,
        v284: 0.0_f32,
        v285: 0.0_f32,
        v286: 0.0_f32,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_u64,
        v29: 0_u64,
        v290: 0.0_f64,
        v291: 0.0_f64,
        v292: 0.0_f64,
        v293: 0.0_f32,
        v294: 0.0_f32,
        v295: 0.0_f32,
        v296: 0.0_f64,
        v297: 0.0_f32,
        v298: 0.0_f32,
        v299: 0.0_f32,
        v30: 0_i64,
        v300: 0.0_f32,
        v301: 0_i128,
        v302: 0_i128,
        v303: 0_i128,
        v304: 0_i128,
        v305: 0_i128,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_u64,
        v310: 0_i64,
        v311: 0.0_f64,
        v312: 0_u32,
        v313: 0_u32,
        v314: 0_u32,
        v315: 0_u32,
        v316: 0_u32,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0.0_f32,
        v32: 0_i64,
        v320: 0.0_f32,
        v321: 0_i64,
        v322: 0_u64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0.0_f32,
        v326: 0_u64,
        v327: 0_i64,
        v328: 0_u64,
        v329: 0_i64,
        v330: 0_i128,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i128,
        v334: 0_i64,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i128,
        v338: 0.0_f32,
        v339: 0_i128,
        v34: 0_i64,
        v340: 0.0_f32,
        v341: 0.0_f32,
        v342: 0_i128,
        v343: 0_i128,
        v344: 0_i128,
        v345: 0_i128,
        v346: 0.0_f64,
        v347: 0_u64,
        v348: 0_i64,
        v349: 0.0_f32,
        v35: 0_u64,
        v350: 0_i128,
        v351: 0_i128,
        v352: 0_i128,
        v353: 0_i128,
        v354: 0_i64,
        v355: 0_i128,
        v356: 0_i128,
        v357: 0_i128,
        v358: 0.0_f32,
        v359: 0_i128,
        v36: 0_u64,
        v360: 0.0_f32,
        v361: 0.0_f32,
        v362: 0_i128,
        v363: 0_i128,
        v364: 0_i128,
        v365: 0_i128,
        v366: 0.0_f64,
        v367: 0_u64,
        v368: 0.0_f32,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i128,
        v371: 0_i128,
        v372: 0_i128,
        v373: 0_i128,
        v374: 0_i64,
        v375: 0_i128,
        v376: 0_i128,
        v377: 0_i128,
        v378: 0.0_f32,
        v379: 0_i128,
        v38: 0_u64,
        v380: 0.0_f32,
        v381: 0.0_f32,
        v382: 0_i128,
        v383: 0_i128,
        v384: 0_i128,
        v385: 0_i128,
        v386: 0.0_f64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i128,
        v393: 0.0_f32,
        v394: 0.0_f32,
        v395: 0_i128,
        v396: 0_i128,
        v397: 0_i128,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_u64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0.0_f64,
        v404: 0_u32,
        v405: 0_u32,
        v406: 0_u32,
        v407: 0_u32,
        v408: 0_u32,
        v409: 0_i64,
        v41: 0_u64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_u64,
        v413: 0_u64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i32,
        v417: 0_u64,
        v418: 0.0_f32,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_u64,
        v421: 0.0_f64,
        v422: 0.0_f64,
        v423: 0.0_f64,
        v424: 0_i64,
        v425: 0_u64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_u64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i32,
        v435: 0_i8,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_u64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_u64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0.0_f32,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0.0_f32,
        v455: 0_i32,
        v456: 0_i32,
        v457: 0_i32,
        v458: 0_i32,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0.0_f64,
        v465: 0.0_f64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i128,
        v47: 0_i64,
        v470: 0_i128,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0.0_f32,
        v476: 0_i64,
        v477: 0.0_f32,
        v478: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0.0_f32,
        v482: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_u64,
        v488: 0_u64,
        v49: 0_u64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i128,
        v493: 0_i128,
        v495: 0_u64,
        v496: 0_i128,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0.0_f64,
        v503: 0_i32,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i128,
        v509: 0_i64,
        v51: 0_i128,
        v510: 0_i64,
        v511: 0_i128,
        v512: 0.0_f32,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i128,
        v518: 0.0_f32,
        v519: 0_u64,
        v520: 0.0_f32,
        v521: 0.0_f32,
        v522: 0.0_f32,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i32,
        v53: 0_i64,
        v530: 0_i32,
        v531: 0.0_f32,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i128,
        v536: 0_i128,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i128,
        v541: 0.0_f32,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i32,
        v545: 0_i32,
        v546: 0_i32,
        v547: 0_i32,
        v548: 0_i32,
        v549: 0_i32,
        v55: 0_i64,
        v550: 0_i32,
        v551: 0_i32,
        v552: 0_i32,
        v553: 0_i32,
        v554: 0_i32,
        v555: 0_i32,
        v556: 0_u64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_u64,
        v560: 0_u64,
        v561: 0_i128,
        v562: 0_i32,
        v563: 0_i32,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_u64,
        v567: 0_i64,
        v568: 0_i32,
        v569: 0_i64,
        v57: 0_u64,
        v570: 0_i64,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_u64,
        v574: 0_u64,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i128,
        v578: 0_i128,
        v579: 0_i32,
        v58: 0_i64,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i128,
        v583: 0_i128,
        v584: 0_i128,
        v585: 0_i32,
        v586: 0_i128,
        v587: 0_i128,
        v588: 0_i128,
        v589: 0_i128,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_u64,
        v592: 0_i128,
        v593: 0_i128,
        v594: 0_i128,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0_i128,
        v598: 0_i128,
        v599: 0.0_f32,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i64,
        v601: 0_i128,
        v602: 0_i128,
        v603: 0_i128,
        v604: 0_i64,
        v605: 0_i8,
        v606: 0_i64,
        v607: 0_u32,
        v608: 0_u32,
        v609: 0_u32,
        v61: 0_i64,
        v610: 0_u32,
        v611: 0_u32,
        v612: 0_i64,
        v613: 0_i32,
        v614: 0_i32,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_u64,
        v618: 0_i32,
        v619: 0_i64,
        v62: 0_i64,
        v620: 0_i64,
        v621: 0.0_f32,
        v622: 0_u64,
        v623: 0_i64,
        v624: 0_u64,
        v625: 0_i64,
        v626: 0_i128,
        v627: 0_i128,
        v628: 0_i128,
        v629: 0_i128,
        v630: 0_i64,
        v631: 0_i128,
        v632: 0_i128,
        v633: 0_i128,
        v634: 0.0_f32,
        v635: 0_i128,
        v636: 0.0_f32,
        v637: 0.0_f32,
        v638: 0_i128,
        v639: 0_i128,
        v64: 0_i64,
        v640: 0_i128,
        v641: 0_i128,
        v642: 0.0_f64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_u64,
        v650: 0_u64,
        v651: 0_i64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_i128,
        v656: 0_i128,
        v658: 0_i128,
        v66: 0_i64,
        v660: 0_u64,
        v661: 0_i64,
        v662: 0_i32,
        v663: 0_i64,
        v664: 0_u16,
        v667: false,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_u64,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_u64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i128,
        v677: 0_u64,
        v678: 0_i64,
        v679: 0_i128,
        v68: 0_u64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0.0_f64,
        v683: 0_u32,
        v684: 0_i64,
        v685: 0_i64,
        v686: 0_i64,
        v687: 0_i64,
        v688: 0.0_f64,
        v689: 0_u32,
        v69: 0_u64,
        v690: 0_u32,
        v691: 0_i64,
        v692: 0_i64,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0_i64,
        v696: 0_i64,
        v697: 0_i64,
        v698: 0_i8,
        v699: 0_u64,
        v7: 0_u64,
        v70: 0_u64,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i128,
        v703: 0_i128,
        v705: 0_u64,
        v706: 0_i128,
        v708: 0_i64,
        v709: 0_i32,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_u64,
        v713: 0_u64,
        v714: 0_i64,
        v715: 0_i64,
        v716: 0_i64,
        v717: 0_i64,
        v718: 0_i64,
        v719: 0_u64,
        v72: 0_i64,
        v720: 0_i64,
        v721: 0_i64,
        v722: 0_i64,
        v723: 0_i64,
        v724: 0_i64,
        v725: 0_i64,
        v726: 0_u64,
        v727: 0_u64,
        v728: 0_i64,
        v729: 0_i64,
        v73: 0_i128,
        v730: 0_i64,
        v731: 0_i64,
        v732: 0_i64,
        v733: 0_i64,
        v735: 0_i64,
        v736: 0_i64,
        v737: 0_i64,
        v738: 0.0_f64,
        v739: 0.0_f64,
        v74: 0_i128,
        v740: 0_u64,
        v741: 0_i64,
        v742: 0_i128,
        v743: 0_i128,
        v744: 0_i64,
        v746: 0_u64,
        v747: 0_i128,
        v749: 0_u64,
        v75: 0_i64,
        v750: 0_i64,
        v752: false,
        v753: 0_i8,
        v754: 0_i64,
        v755: 0_u64,
        v756: 0_i64,
        v757: 0_i64,
        v758: 0_i64,
        v759: 0_i64,
        v76: 0_i64,
        v760: 0_i64,
        v761: 0_i64,
        v762: 0_i64,
        v763: 0_i64,
        v764: 0_i64,
        v765: 0_i64,
        v768: 0_i64,
        v769: 0_i64,
        v77: 0.0_f64,
        v770: 0_i64,
        v771: 0_i64,
        v772: 0_i64,
        v773: 0_i64,
        v774: 0_i64,
        v775: 0_u64,
        v777: 0_i64,
        v779: 0_u64,
        v78: 0_i64,
        v780: 0_i64,
        v781: 0_i64,
        v783: 0_i128,
        v784: 0_i64,
        v785: 0_u64,
        v786: 0_u64,
        v787: 0_i64,
        v788: 0_i64,
        v789: 0_i64,
        v79: 0_u64,
        v790: 0_i64,
        v791: 0.0_f64,
        v792: 0.0_f64,
        v793: 0_u64,
        v794: 0_i64,
        v795: 0_u64,
        v796: 0_i64,
        v797: 0.0_f64,
        v798: 0_i64,
        v799: 0_u64,
        v8: 0_i64,
        v80: 0.0_f64,
        v800: 0_u32,
        v801: 0_i128,
        v802: 0_i128,
        v803: 0.0_f64,
        v804: 0.0_f64,
        v805: 0_i32,
        v806: 0_i128,
        v807: 0_i128,
        v808: 0_i128,
        v809: 0_i128,
        v81: 0_i64,
        v810: 0_i128,
        v811: 0_u32,
        v812: 0_i128,
        v813: 0_i128,
        v814: 0_i128,
        v815: 0_i128,
        v816: 0_i128,
        v817: 0_i128,
        v818: 0_i128,
        v819: 0_i128,
        v82: 0_u64,
        v820: 0_i128,
        v821: 0.0_f64,
        v822: 0_i128,
        v823: 0_i128,
        v824: 0_i64,
        v825: 0.0_f32,
        v826: 0.0_f32,
        v827: 0_i64,
        v828: 0_i64,
        v829: 0_i64,
        v83: 0_u64,
        v830: 0_i64,
        v831: 0_i64,
        v832: 0_i64,
        v833: 0_i64,
        v834: 0.0_f32,
        v835: 0.0_f32,
        v836: 0.0_f32,
        v837: 0.0_f32,
        v838: 0.0_f32,
        v839: 0_i32,
        v84: 0.0_f64,
        v840: 0_i32,
        v841: 0_i32,
        v842: 0_i32,
        v843: 0.0_f32,
        v844: 0_i32,
        v845: 0_i32,
        v846: 0_i128,
        v847: 0_i64,
        v848: 0_i64,
        v849: 0_u64,
        v85: 0_i64,
        v850: 0_u64,
        v851: 0_u64,
        v852: 0.0_f64,
        v853: 0_u64,
        v854: 0.0_f64,
        v855: 0.0_f32,
        v856: 0.0_f64,
        v857: 0.0_f64,
        v858: 0.0_f64,
        v859: 0_i32,
        v86: 0_i64,
        v860: 0_i32,
        v861: 0_u64,
        v862: 0.0_f32,
        v863: 0.0_f64,
        v864: 0.0_f64,
        v865: 0.0_f64,
        v866: 0_u32,
        v867: 0_u64,
        v868: 0_i64,
        v869: 0_i64,
        v87: 0_u64,
        v870: 0.0_f32,
        v871: 0_i128,
        v872: 0_u32,
        v873: 0_u32,
        v874: 0_i64,
        v875: 0_i64,
        v876: 0_i128,
        v877: 0_i64,
        v878: 0_i64,
        v879: 0_i64,
        v88: 0_i64,
        v880: 0_i64,
        v881: 0_i64,
        v882: 0_i64,
        v883: 0_i64,
        v884: 0_i64,
        v885: 0_i64,
        v886: 0_i64,
        v887: 0_u64,
        v888: 0_i64,
        v889: 0_i64,
        v89: 0_i64,
        v890: 0_i64,
        v891: 0_i64,
        v892: 0_u64,
        v893: 0_u64,
        v894: 0_i64,
        v895: 0_i64,
        v896: 0_u64,
        v897: 0_i64,
        v898: 0_i64,
        v899: 0_i64,
        v9: 0_i64,
        v90: 0.0_f64,
        v900: 0_i64,
        v901: 0_i64,
        v902: 0.0_f64,
        v903: 0_i128,
        v904: 0_i64,
        v905: 0_i64,
        v906: 0_u64,
        v907: 0_u64,
        v908: 0_i64,
        v91: 0_u64,
        v910: 0_u64,
        v911: 0_i64,
        v912: 0_i64,
        v913: 0_i64,
        v914: 0_i64,
        v915: 0_i128,
        v916: 0_i128,
        v917: 0_i32,
        v918: 0_i128,
        v919: 0.0_f32,
        v92: false,
        v920: 0.0_f32,
        v921: 0.0_f32,
        v922: 0.0_f32,
        v923: 0_i128,
        v924: 0_i128,
        v925: 0.0_f32,
        v926: 0_u64,
        v927: 0.0_f32,
        v928: 0.0_f32,
        v929: 0.0_f32,
        v93: 0_i64,
        v930: 0.0_f32,
        v931: 0.0_f32,
        v932: 0.0_f32,
        v933: 0.0_f32,
        v934: 0.0_f32,
        v935: 0.0_f32,
        v936: 0.0_f32,
        v937: 0_i64,
        v938: 0_i128,
        v939: 0.0_f32,
        v94: 0.0_f64,
        v940: 0_i64,
        v941: 0_u32,
        v942: 0_i32,
        v943: 0_i64,
        v944: 0.0_f32,
        v945: 0_i64,
        v946: 0.0_f32,
        v947: 0_i64,
        v948: 0.0_f32,
        v949: 0_i64,
        v95: 0.0_f32,
        v950: 0.0_f32,
        v951: 0.0_f32,
        v952: 0.0_f32,
        v953: 0.0_f32,
        v954: 0.0_f32,
        v955: 0.0_f32,
        v956: 0.0_f32,
        v957: 0.0_f32,
        v958: 0.0_f32,
        v959: 0.0_f32,
        v96: 0.0_f64,
        v960: 0_i64,
        v961: 0_u64,
        v962: 0_i64,
        v963: 0_i64,
        v965: 0_i64,
        v966: 0_i64,
        v967: 0_i64,
        v968: 0_i64,
        v969: 0_i64,
        v97: 0.0_f64,
        v970: 0.0_f64,
        v971: 0_i64,
        v972: 0_i64,
        v973: 0_i64,
        v974: 0_i128,
        v975: 0.0_f64,
        v976: 0.0_f64,
        v977: 0_i64,
        v978: 0_i64,
        v979: 0_i64,
        v98: 0.0_f64,
        v980: 0_i64,
        v981: 0_u64,
        v982: 0_u64,
        v984: 0_i64,
        v985: 0_i128,
        v986: 0_i64,
        v987: 0_u64,
        v988: 0_i128,
        v99: 0.0_f64,
        v990: 0_i64,
        v991: 0_i64,
        v992: 0_i32,
        v993: 0_i128,
        v994: 0_i128,
        v995: 0_i64,
        v996: 0_i32,
        v997: 0_i64,
        v998: 0_i32,
        v999: 0_i64,
        x: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_7a7780_part0(&mut l, _pc),
            1 => sub_7a7780_part1(&mut l, _pc),
            2 => sub_7a7780_part2(&mut l, _pc),
            3 => sub_7a7780_part3(&mut l, _pc),
            4 => sub_7a7780_part4(&mut l, _pc),
            5 => sub_7a7780_part5(&mut l, _pc),
            6 => sub_7a7780_part6(&mut l, _pc),
            7 => sub_7a7780_part7(&mut l, _pc),
            8 => sub_7a7780_part8(&mut l, _pc),
            9 => sub_7a7780_part9(&mut l, _pc),
            10 => sub_7a7780_part10(&mut l, _pc),
            11 => sub_7a7780_part11(&mut l, _pc),
            12 => sub_7a7780_part12(&mut l, _pc),
            13 => sub_7a7780_part13(&mut l, _pc),
            14 => sub_7a7780_part14(&mut l, _pc),
            15 => sub_7a7780_part15(&mut l, _pc),
            16 => sub_7a7780_part16(&mut l, _pc),
            17 => sub_7a7780_part17(&mut l, _pc),
            18 => sub_7a7780_part18(&mut l, _pc),
            19 => sub_7a7780_part19(&mut l, _pc),
            20 => sub_7a7780_part20(&mut l, _pc),
            21 => sub_7a7780_part21(&mut l, _pc),
            22 => sub_7a7780_part22(&mut l, _pc),
            23 => sub_7a7780_part23(&mut l, _pc),
            24 => sub_7a7780_part24(&mut l, _pc),
            25 => sub_7a7780_part25(&mut l, _pc),
            26 => sub_7a7780_part26(&mut l, _pc),
            27 => sub_7a7780_part27(&mut l, _pc),
            28 => sub_7a7780_part28(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xc19ce0 | source=crates/kr-render/src/primitives.rs:349 | blocks=116 | chunks=3
#[allow(dead_code)]
struct LocalsC19CE0 {
    a1: i64,
    a2: i64,
    a3: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    result: i64,
    size: i32,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: u64,
    v106: i128,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: i64,
    v118: i128,
    v119: i128,
    v12: i128,
    v120: i128,
    v121: i128,
    v122: i64,
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i128,
    v129: i128,
    v13: i128,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i128,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: i128,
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
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i128,
    v159: i128,
    v16: i64,
    v160: i128,
    v161: i128,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: i128,
    v178: i128,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i128,
    v183: i128,
    v184: i128,
    v185: i128,
    v186: i128,
    v187: i128,
    v188: i128,
    v189: i128,
    v19: i64,
    v190: i128,
    v191: i128,
    v192: i128,
    v193: i128,
    v194: i128,
    v195: i128,
    v196: i128,
    v197: i128,
    v198: i128,
    v199: i128,
    v2: i64,
    v20: i64,
    v200: i128,
    v201: i128,
    v202: i64,
    v203: i64,
    v204: u64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i8,
    v212: i64,
    v213: u64,
    v214: i64,
    v22: i128,
    v23: i128,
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
    v33: i8,
    v34: u32,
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
    v45: i8,
    v46: i32,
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
    v58: u32,
    v59: i64,
    v6: i64,
    v60: i8,
    v61: i64,
    v62: i64,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i32,
    v70: u64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i32,
    v76: i64,
    v77: i64,
    v78: u64,
    v79: i64,
    v8: i32,
    v80: i64,
    v81: i8,
    v82: i32,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i128,
    v88: i128,
    v89: i128,
    v9: i32,
    v90: i128,
    v91: i128,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i128,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i128,
    _ret: i64,
}

// split-helper 1/3 | addr=0xc19ce0 | source=crates/kr-render/src/primitives.rs:349 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c19ce0_part0(l: &mut LocalsC19CE0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = 0_i64;
            l.v3 = 0_i64;
            l.v4 = 0_i64;
            l.v5 = 0_i64;
            l.v6 = 0_i64;
            l.v7 = (0_i64 as i32);
            l.v8 = (0_i64 as i32);
            l.v9 = (0_i64 as i32);
            // function_bb40a0(&v10, a3, a3, v11, v11);
            l.v12 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v14 = (0_i64 as i128);
            // __asm_movss_96(__asm_addss(v14, v14));
            // __asm_movss_96(v13);
            // __asm_movss(v9);
            // __asm_movss(v8);
            // __asm_movss(v7);
            l.v15 = 0_i64;
            // function_bb7110(a2);
            l.v16 = 0_i64;
            // function_bb7500(a2, v15);
            l.v17 = 0_i64;
            l.v18 = l.v17;
            l.v19 = 0_i64;
            l.v20 = l.v17;
            l.v21 = l.v16;
            return Some(if (l.v19 > l.v17) { 1 } else { 10 });
        }
        1 => {
            l.v26 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(15);
        }
        3 => {
            return Some(9);
        }
        4 => {
            l.v22 = (1_i64 as i128);
            l.v24 = 0_i64;
            // function_bb7810(v24, v26, (int32_t *)&v22, (int128_t)v11);
            // sincosf(&v27, &v28, __asm_mulss(__asm_movss((int32_t)v4), 0x3f000000));
            // sincosf(&v29, &v30, __asm_mulss(__asm_movss((int32_t)v3), 0x3f000000));
            // __asm_movaps(__asm_movss((int32_t)v30));
            // __asm_movaps(__asm_movss((int32_t)v29));
            // __asm_movaps(__asm_movss((int32_t)v27));
            // __asm_movaps(__asm_movss((int32_t)v28));
            // sincosf(&v31, &v32, __asm_mulss(__asm_movss((int32_t)v2), 0x3f000000));
            l.v33 = (0_i64 as i8);
            l.v34 = (0_i64 as u32);
            l.v35 = 0_i64;
            l.v18 = l.v35;
            l.v20 = l.v35;
            l.v21 = l.v16;
            return Some(if (l.v19 > l.v35) { 5 } else { 6 });
        }
        5 => {
            l.v25 = 0_i64;
            return Some(8);
        }
        6 => {
            return Some(13);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(12);
        }
        10 => {
            return Some(13);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            panic!("index out of bounds");
            l.v38 = l.v37;
            l.v39 = l.v19;
            l.v40 = l.v19;
            l.v41 = l.v21;
            return Some(17);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v18 = 0_i64;
            panic!("runtime panic");
            l.v20 = 0_i64;
            l.v37 = l.v69;
            l.v21 = l.v16;
            return Some(13);
        }
        16 => {
            return Some(17);
        }
        17 => {
            panic!("index out of bounds");
            return Some(19);
        }
        18 => {
            return Some(19);
        }
        19 => {
            panic!("index out of bounds");
            return Some(21);
        }
        20 => {
            return Some(21);
        }
        21 => {
            panic!("index out of bounds");
            return Some(23);
        }
        22 => {
            return Some(23);
        }
        23 => {
            panic!("index out of bounds");
            return Some(48);
        }
        24 => {
            l.v104 = l.v103;
            l.v105 = (0_i64 as u64);
            l.v39 = (l.v105 as i64);
            l.v40 = l.v71;
            l.v41 = l.v16;
            return Some(if ((l.v105 as i64) > l.v71) { 25 } else { 45 });
        }
        25 => {
            l.v107 = ((l.v106 as i64) as i128);
            l.v109 = ((l.v108 as i64) as i128);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v110 = (l.v25.wrapping_add(32_i64));
            l.v111 = 0_i64;
            l.v74 = 0_i64;
            l.v112 = 0_i64;
            l.v113 = (l.v111.wrapping_add(l.v74));
            // *(int32_t *)(v113 + 328) = (int32_t)v112;
            l.v114 = 0_i64;
            // *(int32_t *)(v113 + 332) = (int32_t)v114;
            l.v115 = 0_i64;
            // field: Frame::sun_color ([f32; 4] @ +336) | *(int32_t *)(v113 + 336) = (int32_t)v115;
            // *(char *)(v113 + 412) = 1;
            l.v116 = (0_i64 as u64);
            return Some(if ((l.v116 as i64) > l.v71) { 26 } else { 42 });
        }
        26 => {
            l.v118 = (0_i64 as i128);
            l.v119 = (0_i64 as i128);
            l.v120 = (0_i64 as i128);
            l.v121 = (0_i64 as i128);
            l.v123 = (0_i64 as i128);
            l.v124 = (0_i64 as i128);
            l.v125 = (0_i64 as i128);
            l.v126 = (0_i64 as i128);
            l.v127 = (0_i64 as i128);
            l.v128 = (0_i64 as i128);
            l.v129 = (0_i64 as i128);
            l.v130 = (0_i64 as i128);
            l.v131 = (0_i64 as i128);
            l.v132 = (0_i64 as i128);
            l.v133 = (0_i64 as i128);
            l.v134 = (0_i64 as i128);
            l.v135 = (0_i64 as i128);
            l.v136 = (0_i64 as i128);
            l.v137 = (0_i64 as i128);
            l.v138 = (0_i64 as i128);
            l.v139 = (0_i64 as i128);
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
            l.v154 = (0_i64 as i128);
            l.v155 = (0_i64 as i128);
            l.v156 = (0_i64 as i128);
            l.v157 = (0_i64 as i128);
            l.v158 = (0_i64 as i128);
            l.v159 = (0_i64 as i128);
            l.v160 = (0_i64 as i128);
            l.v161 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            l.v163 = (0_i64 as i128);
            l.v164 = (0_i64 as i128);
            l.v165 = (0_i64 as i128);
            l.v166 = (0_i64 as i128);
            l.v167 = (0_i64 as i128);
            l.v168 = 0_i64;
            l.v169 = 0_i64;
            l.v170 = (l.v168.wrapping_add(l.v74));
            // field: Material::flags ([u32; 4] @ +176) | *(int128_t *)(v170 + 176) = (int128_t)v169;
            l.v171 = (0_i64 as i128);
            l.v172 = (0_i64 as i128);
            l.v173 = (0_i64 as i128);
            l.v174 = (0_i64 as i128);
            l.v175 = (0_i64 as i128);
            l.v176 = (0_i64 as i128);
            l.v177 = (0_i64 as i128);
            l.v178 = (0_i64 as i128);
            l.v179 = (0_i64 as i128);
            l.v180 = (0_i64 as i128);
            l.v181 = (0_i64 as i128);
            l.v182 = (0_i64 as i128);
            l.v183 = (0_i64 as i128);
            l.v184 = (0_i64 as i128);
            l.v185 = (0_i64 as i128);
            l.v186 = (0_i64 as i128);
            l.v187 = (0_i64 as i128);
            l.v188 = (0_i64 as i128);
            l.v189 = (0_i64 as i128);
            l.v22 = (0_i64 as i128);
            l.v190 = (0_i64 as i128);
            l.v191 = (0_i64 as i128);
            l.v192 = (0_i64 as i128);
            l.v193 = (0_i64 as i128);
            l.v194 = (0_i64 as i128);
            l.v195 = (0_i64 as i128);
            l.v196 = (0_i64 as i128);
            l.v197 = (0_i64 as i128);
            l.v198 = (0_i64 as i128);
            // __asm_movss_96(v192);
            l.v199 = (0_i64 as i128);
            l.v200 = (0_i64 as i128);
            // __asm_movlps(0x100000000 * a3 >> 32, __asm_subps(v200, v199));
            l.v86 = 0_i64;
            // __asm_movupd_100(v201, v198);
            // function_c14380(&v202, (int32_t *)&v22);
            l.v203 = l.v202;
            // *(int64_t *)(v170 + 340) = v203;
            // *(char *)(v170 + 412) = 1;
            l.v204 = (0_i64 as u64);
            return Some(if ((l.v204 as i64) > l.v71) { 27 } else { 39 });
        }
        27 => {
            l.v205 = 0_i64;
            l.v207 = 0_i64;
            l.v208 = (l.v205.wrapping_add(l.v74));
            // field: Frame::shadow ([f32; 4] @ +352) | *(int32_t *)(v208 + 352) = (int32_t)v207;
            l.v210 = 0_i64;
            // *(int32_t *)(v208 + 356) = (int32_t)v210;
            // *(int32_t *)(v208 + 360) = 0x3f800000;
            // *(char *)(v208 + 412) = 1;
            l.v211 = (0_i64 as i8);
            return Some(if ((l.v211 as i64) == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(54);
        }
        29 => {
            return Some(38);
        }
        30 => {
            l.mem2 = vec![0u8; (7_i64 as usize).min(65536)];
            return Some(if l.mem2.is_empty() { 31 } else { 33 });
        }
        31 => {
            return Some(48);
        }
        32 => {
            return Some(37);
        }
        33 => {
            l.v212 = (l.mem2.len() as i64);
            // *(int32_t *)(v212 + 3) = 0x746c7561;
            // *(int32_t *)mem2 = 0x61666564;
            l.v44 = 7_i64;
            l.v53 = l.v212;
            l.v46 = (7_i64 as i32);
            return Some(if ((l.v213 as i64) >= 1_i64) { 34 } else { 35 });
        }
        34 => {
            // free((int64_t *)v214);
            l.v44 = 7_i64;
            l.v53 = l.v212;
            l.v46 = (7_i64 as i32);
            return Some(35);
        }
        35 => {
            return Some(54);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(41);
        }
        39 => {
            return Some(21);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xc19ce0 | source=crates/kr-render/src/primitives.rs:349 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c19ce0_part1(l: &mut LocalsC19CE0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(44);
        }
        42 => {
            return Some(19);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(47);
        }
        45 => {
            return Some(17);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v18 = 1_i64;
            panic!("allocation failed");
            return Some(50);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v42 = 7_i64;
            panic!("index out of bounds");
            return Some(52);
        }
        51 => {
            return Some(52);
        }
        52 => {
            panic!("index out of bounds");
            panic!("allocation failed");
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v43 = l.v44;
            return Some(if ((l.v45 as i64) == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(98);
        }
        56 => {
            return Some(97);
        }
        57 => {
            return Some(if (l.v43 == -1_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(111);
        }
        59 => {
            return Some(96);
        }
        60 => {
            l.size = ((l.v46 as i64) as i32);
            return Some(if ((l.size as i64) >= 0_i64) { 61 } else { 93 });
        }
        61 => {
            return Some(if ((l.size as i64) == 0_i64) { 62 } else { 63 });
        }
        62 => {
            l.v18 = l.a2;
            l.v48 = 0_i64;
            l.v47 = l.v48;
            return Some(67);
        }
        63 => {
            l.v49 = (l.size as i64);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v50 = l.v49;
            return Some(if l.mem.is_empty() { 64 } else { 66 });
        }
        64 => {
            l.v51 = l.v50;
            panic!("allocation failed");
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v52 = l.v53;
            l.v54 = (l.mem.len() as i64);
            // memcpy: memcpy(mem, (int64_t *)v52, size);
            l.v55 = 0_i64;
            l.v18 = l.v54;
            l.mem.clear();
            l.v47 = l.v55;
            return Some(67);
        }
        67 => {
            l.v56 = l.v47;
            l.v58 = (0_i64 as u32);
            l.v60 = (0_i64 as i8);
            l.v61 = 0_i64;
            l.v18 = l.v61;
            l.v63 = (0_i64 as u64);
            return Some(if ((l.v63 as i64) > l.v61) { 68 } else { 90 });
        }
        68 => {
            l.v65 = 0_i64;
            l.v66 = 0_i64;
            l.v67 = (l.v65.wrapping_add(l.v66));
            l.v68 = 0_i64;
            l.v69 = l.v66;
            return Some(if (l.v68 == -1_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(15);
        }
        70 => {
            return Some(89);
        }
        71 => {
            l.v70 = (0_i64 as u64);
            return Some(if ((l.v70 as i64) > l.v71) { 72 } else { 86 });
        }
        72 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v72 = 0_i64;
            l.v73 = (l.v72.wrapping_add(l.v74));
            // field: CFrag::base ([f32; 3] @ +208)
            l.v75 = (0_i64 as i32);
            return Some(match (l.v75 as i64) {
                _ => 84, /* unrecovered default arm at 0xc19ce0 */
            });
        }
        73 => {
            l.v76 = 0_i64;
            // field: Material::uv0 ([f32; 4] @ +32) | *(int32_t *)(v76 + 32) = (int32_t)v56;
            // field: MeshOut::flags (u32 @ +36) | *(int32_t *)(v76 + 36) = size;
            return Some(84);
        }
        74 => {
            return Some(75);
        }
        75 => {
            // *(int32_t *)(v73 + 212) = (int32_t)v56;
            // *(int32_t *)(v73 + 216) = size;
            return Some(84);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if ((l.v75 as i64) == 1_i64) { 78 } else { 81 });
        }
        78 => {
            // field: CFrag::vcolor ([f32; 4] @ +224)
            l.v77 = (l.v73.wrapping_add(224_i64));
            l.v78 = (0_i64 as u64);
            l.v79 = (l.v73.wrapping_add(232_i64));
            return Some(if ((l.v78 as i64) >= 1_i64) { 79 } else { 80 });
        }
        79 => {
            l.v80 = 0_i64;
            // free((int64_t *)v80);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xc19ce0 | source=crates/kr-render/src/primitives.rs:349 | blocks=80..116
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c19ce0_part2(l: &mut LocalsC19CE0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            // *v77 = -1;
            // *(int32_t *)v79 = (int32_t)v56;
            // *(int32_t *)(v73 + 236) = size;
            return Some(81);
        }
        81 => {
            return Some(84);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(111);
        }
        85 => {
            return Some(88);
        }
        86 => {
            return Some(52);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(92);
        }
        90 => {
            return Some(50);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(95);
        }
        93 => {
            panic!("capacity overflow");
            return Some(98);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if ((l.v81 as i64) == 0_i64) { 99 } else { 106 });
        }
        99 => {
            // function_bb84e0((int32_t *)&v22, a2, v71, v82, &v10);
            l.v83 = ((l.v22 as i64) as i128);
            return Some(if (0_i64 != 4294967295_i64) { 100 } else { 105 });
        }
        100 => {
            l.v84 = (0_i64 as i128);
            l.v85 = (0_i64 as i128);
            l.v88 = (0_i64 as i128);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v89 = (0_i64 as i128);
            // __asm_movups(v89, v88);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v90 = (0_i64 as i128);
            // __asm_movups(v90, v85);
            l.v91 = (0_i64 as i128);
            // __asm_movups(v91, v84);
            l.v92 = l.v15;
            l.v93 = 0_i64;
            l.v94 = (l.v93.wrapping_sub(1_i64));
            // *v92 = v94;
            return Some(if (l.v94 != 0_i64) { 101 } else { 103 });
        }
        101 => {
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        102 => {
            return Some(103);
        }
        103 => {
            // function_98dec0(v15);
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v22 = (0_i64 as i128);
            // function_bb7bc0(a2, (int32_t *)&v22, v24, &v10);
            l.v95 = ((l.v23 as i64) as i128);
            // *(int64_t *)(a1 + 8) = (int64_t)v95;
            // *(int64_t *)a1 = -1;
            l.v96 = l.v15;
            l.v97 = 0_i64;
            l.v98 = (l.v97.wrapping_sub(1_i64));
            // *v96 = v98;
            return Some(if (l.v98 != 0_i64) { 107 } else { 109 });
        }
        107 => {
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        108 => {
            return Some(109);
        }
        109 => {
            // function_98dec0(v15);
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v99 = ((l.v23 as i64) as i128);
            // *(int64_t *)(a1 + 8) = (int64_t)v99;
            // *(int64_t *)a1 = -1;
            l.v100 = l.v15;
            l.v101 = 0_i64;
            l.v102 = (l.v101.wrapping_sub(1_i64));
            // *v100 = v102;
            return Some(if (l.v102 != 0_i64) { 112 } else { 114 });
        }
        112 => {
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        113 => {
            return Some(114);
        }
        114 => {
            // function_98dec0(v15);
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        115 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc19ce0 | size=2233B | source=crates/kr-render/src/primitives.rs:349
// attributed_module=kr_render::primitives | attr_crate=kr-render | attr_source=crates/kr-render/src/primitives.rs:165 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c19ce0(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = LocalsC19CE0 {
        a1,
        a2,
        a3,
        mem: Vec::new(),
        mem2: Vec::new(),
        result: 0_i64,
        size: 0_i32,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_i64,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0_i128,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i128,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i128,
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
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_i128,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i128,
        v192: 0_i128,
        v193: 0_i128,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i128,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i128,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i128,
        v201: 0_i128,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_u64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i8,
        v212: 0_i64,
        v213: 0_u64,
        v214: 0_i64,
        v22: 0_i128,
        v23: 0_i128,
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
        v33: 0_i8,
        v34: 0_u32,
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
        v45: 0_i8,
        v46: 0_i32,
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
        v58: 0_u32,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i8,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i32,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i32,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i32,
        v80: 0_i64,
        v81: 0_i8,
        v82: 0_i32,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i32,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i128,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c19ce0_part0(&mut l, _pc),
            1 => sub_c19ce0_part1(&mut l, _pc),
            2 => sub_c19ce0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xc1bdd0 | size=1005B | source=crates/kr-render/src/primitives.rs:349
// attributed_module=kr_render::primitives | attr_crate=kr-render | attr_source=crates/kr-render/src/primitives.rs:32 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c1bdd0(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i8 = 0_i8;
    let mut v16: u32 = 0_u32;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i32 = 0_i32;
    let mut v3: i32 = 0_i32;
    let mut v4: i32 = 0_i32;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc1c172,
        Labc1c15a,
        Labc1c181,
        Labc1c190,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = (0_i64 as i32);
                v3 = (0_i64 as i32);
                v4 = (0_i64 as i32);
                // __asm_movss_96(v1);
                // __asm_movss_96(v1);
                // __asm_movss_96(v1);
                // function_bb40a0(&v5, a4, a3, a4, v6);
                // __asm_movss(v4);
                // __asm_movss(v3);
                // __asm_movss(v2);
                v7 = 0_i64;
                // function_bb7110(a2);
                // function_bb7500(a2, v7);
                v8 = 0_i64;
                v9 = (0_i64 as u64);
                v10 = v8;
                if ((v9 as i64) > v8) {
                    v11 = 0_i64;
                    if (0_i64 == -1_i64) {
                        { _block = CfgBlock::Labc1c15a; continue; }
                    } else {
                        v12 = (1_i64 as i128);
                        v14 = 0_i64;
                        // function_bb7810(v14, v11, (int32_t *)&v12, (int128_t)a4);
                        v15 = (0_i64 as i8);
                        v16 = (0_i64 as u32);
                        v17 = 0_i64;
                        v10 = v17;
                        if ((v9 as i64) > v17) {
                        } else {
                            { _block = CfgBlock::Labc1c172; continue; }
                        }
                    }
                } else {
                    { _block = CfgBlock::Labc1c172; continue; }
                }
                _block = CfgBlock::Labc1c172;
                continue;
            }
            CfgBlock::Labc1c172 => {
                panic!("index out of bounds");
                v18 = (v9 as i64);
                v19 = (v9 as i64);
                { _block = CfgBlock::Labc1c181; continue; }
                _block = CfgBlock::Labc1c15a;
                continue;
            }
            CfgBlock::Labc1c15a => {
                panic!("runtime panic");
                v10 = 0_i64;
                { _block = CfgBlock::Labc1c172; continue; }
                _block = CfgBlock::Labc1c181;
                continue;
            }
            CfgBlock::Labc1c181 => {
                panic!("index out of bounds");
                { _block = CfgBlock::Labc1c190; continue; }
                _block = CfgBlock::Labc1c190;
                continue;
            }
            CfgBlock::Labc1c190 => {
                panic!("index out of bounds");
                panic!("index out of bounds");
                panic!("allocation failed");
                break;
            }
        }
    }
    0_i64
}
