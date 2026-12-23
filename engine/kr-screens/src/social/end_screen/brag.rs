// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/social/end_screen/brag.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=517 | chunks=13
#[allow(dead_code)]
struct Locals890F50 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    mem4: Vec<u8>,
    memcmp_rc: i32,
    memcmp_rc2: i32,
    memcmp_rc3: i32,
    memcmp_rc4: i32,
    memcmp_rc5: i32,
    n: i32,
    n2: i32,
    n3: i32,
    n4: i32,
    result: i64,
    result2: u32,
    size: i32,
    size2: i32,
    str: i64,
    str2: i64,
    str3: i64,
    str4: i64,
    str5: i64,
    str6: i64,
    v1: i64,
    v10: i64,
    v100: i128,
    v101: i64,
    v102: i128,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: i128,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i32,
    v111: i128,
    v112: i64,
    v113: i128,
    v114: i64,
    v115: i64,
    v116: i32,
    v117: i64,
    v118: i128,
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
    v13: i32,
    v130: i64,
    v131: u64,
    v132: i64,
    v133: i128,
    v134: i64,
    v135: i128,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i128,
    v14: i32,
    v140: i128,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i128,
    v147: i32,
    v148: i64,
    v149: i64,
    v15: i32,
    v150: i64,
    v151: i64,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i32,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i128,
    v167: i32,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: i128,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i32,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: u32,
    v188: i128,
    v189: i32,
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
    v199: u64,
    v2: u64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: u64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i32,
    v207: i64,
    v208: i64,
    v209: i128,
    v21: i64,
    v210: i128,
    v211: i128,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i32,
    v22: i64,
    v220: i128,
    v221: i128,
    v222: i32,
    v223: i32,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i128,
    v228: i128,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i128,
    v24: i64,
    v240: i128,
    v241: i128,
    v242: i128,
    v243: i128,
    v244: i128,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i8,
    v252: i8,
    v253: i8,
    v254: i8,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i32,
    v259: i32,
    v26: u64,
    v260: i32,
    v261: i128,
    v262: i128,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i128,
    v268: bool,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: u64,
    v272: i64,
    v273: u64,
    v274: i32,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i128,
    v279: i128,
    v28: u64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i128,
    v284: i128,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i128,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i32,
    v295: i64,
    v296: i128,
    v297: i32,
    v298: i64,
    v299: i64,
    v3: i64,
    v30: i64,
    v300: i64,
    v301: i128,
    v302: i128,
    v303: i128,
    v304: i128,
    v305: i128,
    v306: i128,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i8,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i128,
    v319: i128,
    v32: i64,
    v320: i128,
    v321: i128,
    v322: i128,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i32,
    v327: i128,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i128,
    v334: i128,
    v335: i128,
    v336: i128,
    v337: i128,
    v338: i128,
    v339: i64,
    v34: i128,
    v340: i64,
    v341: i64,
    v342: i32,
    v343: i128,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i128,
    v350: i64,
    v351: i64,
    v352: i128,
    v353: i128,
    v354: i128,
    v355: i128,
    v356: i128,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i32,
    v361: i128,
    v362: i64,
    v363: bool,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i128,
    v369: i32,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i128,
    v374: i128,
    v375: i128,
    v376: i128,
    v377: i128,
    v378: bool,
    v379: i64,
    v38: i128,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i128,
    v385: i32,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i128,
    v39: i128,
    v390: i128,
    v391: i128,
    v392: i128,
    v393: i128,
    v394: bool,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i128,
    v4: i64,
    v40: i32,
    v400: i32,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i128,
    v406: i128,
    v407: i128,
    v408: i128,
    v409: i128,
    v41: i32,
    v410: i128,
    v411: i128,
    v412: i128,
    v413: i128,
    v414: i128,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i32,
    v42: i64,
    v420: i128,
    v421: i64,
    v422: i64,
    v423: i32,
    v424: i64,
    v425: i32,
    v426: i128,
    v427: i128,
    v428: i128,
    v429: i128,
    v43: i64,
    v430: i128,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i32,
    v436: i128,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i64,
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
    v459: i128,
    v46: i64,
    v460: i128,
    v461: i128,
    v462: i128,
    v463: i128,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i32,
    v468: i128,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i128,
    v475: i64,
    v476: i64,
    v477: i128,
    v478: i32,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i128,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i128,
    v491: i32,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i128,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: i128,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: i128,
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
    v52: i128,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i32,
    v524: u32,
    v525: i32,
    v526: u32,
    v527: i64,
    v528: i128,
    v529: i64,
    v53: i128,
    v530: i64,
    v531: i128,
    v532: i128,
    v533: i128,
    v534: i128,
    v535: i64,
    v536: i128,
    v537: i128,
    v538: i128,
    v539: i128,
    v54: i128,
    v540: i128,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i32,
    v546: i64,
    v548: i8,
    v55: i128,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i128,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: i128,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i128,
    v566: i128,
    v567: i64,
    v568: i64,
    v569: i128,
    v57: i128,
    v570: i64,
    v571: i64,
    v572: i64,
    v573: i64,
    v574: i128,
    v575: i128,
    v576: i64,
    v577: i32,
    v578: i64,
    v579: i64,
    v58: i128,
    v580: i128,
    v581: i128,
    v582: i128,
    v583: i128,
    v584: i128,
    v585: i128,
    v586: i128,
    v587: i128,
    v588: i128,
    v589: i128,
    v59: i128,
    v590: i128,
    v591: i128,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: i64,
    v596: i64,
    v597: i64,
    v598: i64,
    v599: i64,
    v6: i64,
    v60: i64,
    v600: i32,
    v601: i32,
    v602: i128,
    v603: i128,
    v604: i128,
    v605: i32,
    v606: i64,
    v607: i64,
    v608: i128,
    v609: i128,
    v61: i64,
    v610: i128,
    v611: i128,
    v612: i128,
    v613: i128,
    v614: i64,
    v615: i64,
    v616: i64,
    v617: i64,
    v618: i32,
    v619: i128,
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
    v634: u64,
    v635: i64,
    v636: u64,
    v637: i64,
    v638: i64,
    v639: i8,
    v64: i32,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: u16,
    v645: i64,
    v646: i64,
    v647: i64,
    v648: i64,
    v649: i64,
    v65: i32,
    v650: i64,
    v651: i64,
    v652: i64,
    v653: i64,
    v654: i64,
    v655: u64,
    v656: i64,
    v657: u64,
    v658: u64,
    v659: i64,
    v66: i128,
    v660: i64,
    v661: i64,
    v662: i64,
    v663: i8,
    v664: i64,
    v665: i64,
    v666: i64,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: i64,
    v670: i64,
    v671: i64,
    v672: u64,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: i64,
    v677: i64,
    v678: i64,
    v679: i64,
    v68: i128,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: i64,
    v684: i64,
    v685: i64,
    v686: i128,
    v687: i128,
    v688: i128,
    v689: i128,
    v69: i32,
    v690: i64,
    v692: i128,
    v693: i64,
    v694: i128,
    v695: i128,
    v696: u64,
    v697: i64,
    v698: i64,
    v699: i64,
    v7: i64,
    v70: i64,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: i64,
    v704: i64,
    v705: i64,
    v706: i64,
    v707: i64,
    v708: i64,
    v71: i64,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i32,
    v83: i128,
    v84: i8,
    v85: i128,
    v86: i32,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i128,
    v96: i128,
    v97: i64,
    v98: i64,
    v99: i32,
    _ret: i64,
}

// split-helper 1/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part0(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a2;
            l.v2 = (l.str4 as u64);
            return Some(if (0_i64 != -2_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = 0_i64;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v3 = l.v1;
            return Some(if (0_i64 != 5_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(56);
        }
        5 => {
            return Some(38);
        }
        6 => {
            l.v21 = 0_i64;
            return Some(if (l.v21 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(56);
        }
        8 => {
            return Some(37);
        }
        9 => {
            l.v16 = 0_i64;
            l.v19 = l.v21;
            return Some(10);
        }
        10 => {
            return Some(if true { 11 } else { 36 });
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v20 = l.v19;
            l.v17 = l.v16;
            l.v15 = (l.v17 as i32);
            l.v22 = 0_i64;
            l.v23 = (l.v20.wrapping_add(360_i64));
            l.v24 = -1_i64;
            l.v25 = 0_i64;
            l.v6 = l.v22;
            return Some(13);
        }
        13 => {
            return Some(if (l.v25 != 0_i64) { 14 } else { 34 });
        }
        14 => {
            l.str = 0_i64;
            l.v26 = (0_i64 as u64);
            l.n = (0_i64 as i32);
            l.memcmp_rc = (0_i64 as i32);
            l.v27 = 0_i64;
            l.v28 = (0_i64 as u64);
            l.v29 = (l.v24.wrapping_add(1_i64));
            // v23 += 24;
            // v25 -= 24;
            l.v24 = l.v29;
            return Some(if ((l.v28 as i64) != 1_i64) { 15 } else { 33 });
        }
        15 => {
            l.v6 = l.v29;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v28 as i64).wrapping_rem(_d) } }) == 0_i64) { 16 } else { 30 });
        }
        16 => {
            l.v30 = 0_i64;
            l.v31 = (0_i64 as i8);
            return Some(if ((l.v31 as i64) != 3_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(121);
        }
        18 => {
            return Some(29);
        }
        19 => {
            l.v32 = 0_i64;
            l.v12 = l.v20;
            l.v10 = l.v21;
            l.v13 = (0_i64 as i32);
            l.v18 = l.v17;
            l.v7 = 10_i64;
            return Some(if (l.v32 >= 0_i64) { 20 } else { 26 });
        }
        20 => {
            l.v11 = l.v21;
            l.v14 = (0_i64 as i32);
            l.v5 = 1_i64;
            l.v4 = l.v32;
            l.v8 = l.v30;
            l.v9 = l.v21;
            return Some(if (l.v32 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(79);
        }
        22 => {
            return Some(25);
        }
        23 => {
            return Some(274);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(28);
        }
        26 => {
            return Some(437);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(32);
        }
        30 => {
            return Some(46);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v6 = l.v22;
            return Some(13);
        }
        34 => {
            return Some(46);
        }
        35 => {
            return Some(10);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v33 = 0_i64;
            l.v35 = (0_i64 as i128);
            l.v36 = 0_i64;
            // *(int64_t *)&v37 = (int64_t)v33;
            l.v39 = ((l.v38 as i64) as i128);
            l.v41 = ((l.v40 as i64) as i32);
            l.v43 = l.v42;
            l.v45 = l.v44;
            l.v47 = l.v46;
            l.v49 = l.v48;
            l.v50 = (l.v36 as i128);
            l.v51 = ((l.v34 as i64) as i128);
            l.v53 = ((l.v52 as i64) as i128);
            l.v55 = ((l.v54 as i64) as i128);
            l.v57 = ((l.v56 as i64) as i128);
            l.v59 = ((l.v58 as i64) as i128);
            l.v61 = l.v60;
            l.v63 = l.v62;
            l.v65 = ((l.v64 as i64) as i32);
            l.v66 = ((l.v35 as i64) as i128);
            l.v67 = l.a1;
            return Some(58);
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part1(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v38 = ((l.v436 as i64) as i128);
            l.v40 = ((l.v435 as i64) as i32);
            l.v42 = l.v434;
            l.v44 = l.v433;
            l.v46 = l.v432;
            l.v48 = l.v431;
            l.v34 = ((l.v430 as i64) as i128);
            l.v52 = ((l.v429 as i64) as i128);
            l.v54 = ((l.v428 as i64) as i128);
            l.v56 = ((l.v427 as i64) as i128);
            l.v58 = ((l.v426 as i64) as i128);
            l.v60 = l.v424;
            l.v62 = l.v195;
            l.v64 = ((l.v425 as i64) as i32);
            return Some(if (l.v196 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(39);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            return Some(124);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v11 = l.v21;
            l.v14 = (0_i64 as i32);
            l.v5 = 1_i64;
            return Some(if ((l.v15 as i64) == 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(79);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v16 = 0_i64;
            l.v19 = 0_i64;
            return Some(12);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v85 = ((l.v83 as i64) as i128);
            l.v86 = ((l.v82 as i64) as i32);
            l.v87 = l.v81;
            l.v88 = l.v80;
            l.v89 = l.v79;
            l.v90 = l.v78;
            l.v91 = ((l.v77 as i64) as i128);
            l.v92 = ((l.v76 as i64) as i128);
            l.v93 = ((l.v75 as i64) as i128);
            l.v94 = ((l.v74 as i64) as i128);
            l.v95 = ((l.v73 as i64) as i128);
            l.v96 = ((l.v72 as i64) as i128);
            l.v97 = l.v71;
            l.v98 = l.v124;
            l.v99 = ((l.v69 as i64) as i32);
            l.v100 = ((l.v68 as i64) as i128);
            return Some(if (l.v123 == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(85);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v120 = (l.v123.wrapping_sub(1_i64));
            l.v121 = 0_i64;
            return Some(63);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v60 = 1_i64;
            l.v62 = (l.v284 as i64);
            l.v64 = (0_i64 as i32);
            return Some(39);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v68 = ((l.v66 as i64) as i128);
            l.v69 = ((l.v65 as i64) as i32);
            l.v70 = l.v63;
            l.v71 = l.v61;
            l.v72 = ((l.v59 as i64) as i128);
            l.v73 = ((l.v57 as i64) as i128);
            l.v74 = ((l.v55 as i64) as i128);
            l.v75 = ((l.v53 as i64) as i128);
            l.v76 = ((l.v51 as i64) as i128);
            l.v77 = ((l.v50 as i64) as i128);
            l.v78 = l.v49;
            l.v79 = l.v47;
            l.v80 = l.v45;
            l.v81 = l.v43;
            l.v82 = ((l.v41 as i64) as i32);
            l.v83 = ((l.v39 as i64) as i128);
            l.v84 = (0_i64 as i8);
            l.v85 = ((l.v83 as i64) as i128);
            l.v86 = ((l.v82 as i64) as i32);
            l.v87 = l.v81;
            l.v88 = l.v80;
            l.v89 = l.v79;
            l.v90 = l.v78;
            l.v91 = ((l.v77 as i64) as i128);
            l.v92 = ((l.v76 as i64) as i128);
            l.v93 = ((l.v75 as i64) as i128);
            l.v94 = ((l.v74 as i64) as i128);
            l.v95 = ((l.v73 as i64) as i128);
            l.v96 = ((l.v72 as i64) as i128);
            l.v97 = l.v71;
            l.v98 = l.v70;
            l.v99 = ((l.v69 as i64) as i32);
            l.v100 = ((l.v68 as i64) as i128);
            return Some(if (0_i64 == 5_i64) { 59 } else { 77 });
        }
        59 => {
            l.v119 = 0_i64;
            l.v85 = ((l.v83 as i64) as i128);
            l.v86 = ((l.v82 as i64) as i32);
            l.v87 = l.v81;
            l.v88 = l.v80;
            l.v89 = l.v79;
            l.v90 = l.v78;
            l.v91 = ((l.v77 as i64) as i128);
            l.v92 = ((l.v76 as i64) as i128);
            l.v93 = ((l.v75 as i64) as i128);
            l.v94 = ((l.v74 as i64) as i128);
            l.v95 = ((l.v73 as i64) as i128);
            l.v96 = ((l.v72 as i64) as i128);
            l.v97 = l.v71;
            l.v98 = l.v70;
            l.v99 = ((l.v69 as i64) as i32);
            l.v100 = ((l.v68 as i64) as i128);
            return Some(if (l.v119 != 0_i64) { 60 } else { 76 });
        }
        60 => {
            l.v120 = 0_i64;
            l.v121 = l.v119;
            return Some(61);
        }
        61 => {
            return Some(if true { 62 } else { 75 });
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v122 = l.v121;
            l.v123 = l.v120;
            l.v124 = 0_i64;
            l.v125 = (l.v122.wrapping_add(360_i64));
            l.v126 = -1_i64;
            l.v127 = 0_i64;
            l.v128 = l.v124;
            return Some(64);
        }
        64 => {
            return Some(if (l.v127 != 0_i64) { 65 } else { 73 });
        }
        65 => {
            l.str2 = 0_i64;
            l.v129 = (0_i64 as u64);
            l.n2 = (0_i64 as i32);
            l.memcmp_rc2 = (0_i64 as i32);
            l.v130 = 0_i64;
            l.v131 = (0_i64 as u64);
            l.v132 = (l.v126.wrapping_add(1_i64));
            // v125 += 24;
            l.v126 = l.v132;
            // v127 -= 24;
            return Some(if ((l.v131 as i64) != 1_i64) { 66 } else { 72 });
        }
        66 => {
            l.v128 = l.v132;
            l.v102 = ((l.v83 as i64) as i128);
            l.v110 = ((l.v82 as i64) as i32);
            l.v107 = l.v81;
            l.v108 = l.v80;
            l.v109 = l.v79;
            l.v112 = l.v78;
            l.v113 = ((l.v77 as i64) as i128);
            l.v111 = ((l.v76 as i64) as i128);
            l.v106 = ((l.v75 as i64) as i128);
            l.v104 = ((l.v74 as i64) as i128);
            l.v105 = ((l.v73 as i64) as i128);
            l.v103 = ((l.v72 as i64) as i128);
            l.v115 = l.v71;
            l.v114 = l.v124;
            l.v116 = ((l.v69 as i64) as i32);
            l.v117 = l.v122;
            l.v118 = ((l.v68 as i64) as i128);
            l.v101 = l.v132;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v131 as i64).wrapping_rem(_d) } }) == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(439);
        }
        68 => {
            return Some(71);
        }
        69 => {
            return Some(51);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v128 = l.v124;
            return Some(64);
        }
        73 => {
            return Some(51);
        }
        74 => {
            return Some(61);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(85);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v424 = l.v5;
            l.v425 = ((l.v14 as i64) as i32);
            l.v193 = l.v11;
            l.v426 = ((l.v409 as i64) as i128);
            l.v427 = ((l.v408 as i64) as i128);
            l.v428 = ((l.v407 as i64) as i128);
            l.v429 = ((l.v406 as i64) as i128);
            l.v430 = ((l.v405 as i64) as i128);
            l.v431 = l.v404;
            l.v432 = l.v403;
            l.v433 = l.v402;
            l.v434 = l.v401;
            l.v435 = ((l.v400 as i64) as i32);
            l.v436 = ((l.v399 as i64) as i128);
            l.v38 = ((l.v436 as i64) as i128);
            l.v40 = ((l.v435 as i64) as i32);
            l.v42 = l.v434;
            l.v44 = l.v433;
            l.v46 = l.v432;
            l.v48 = l.v431;
            l.v34 = ((l.v430 as i64) as i128);
            l.v52 = ((l.v429 as i64) as i128);
            l.v54 = ((l.v428 as i64) as i128);
            l.v56 = ((l.v427 as i64) as i128);
            l.v58 = ((l.v426 as i64) as i128);
            l.v60 = l.v424;
            l.v62 = l.v193;
            l.v64 = ((l.v425 as i64) as i32);
            return Some(if (l.v193 != 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part2(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(121);
        }
        81 => {
            return Some(84);
        }
        82 => {
            return Some(39);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v133 = ((l.v100 as i64) as i128);
            l.v134 = 0_i64;
            l.v135 = (0_i64 as i128);
            l.result = l.v134;
            return Some(if (0_i64 != 4_i64) { 86 } else { 88 });
        }
        86 => {
            l._ret = l.result;
            return None;
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v136 = l.v134;
            l.v137 = 0_i64;
            return Some(89);
        }
        89 => {
            return Some(if (l.v137 == 1_i64) { 90 } else { 94 });
        }
        90 => {
            l.v138 = 0_i64;
            l.result = l.v138;
            return Some(if (0_i64 != 4_i64) { 91 } else { 93 });
        }
        91 => {
            l._ret = l.result;
            return None;
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v136 = l.v138;
            l.v137 = 0_i64;
            return Some(89);
        }
        94 => {
            l.v139 = ((l.v135 as i64) as i128);
            return Some(if (l.v137 != 0_i64) { 95 } else { 96 });
        }
        95 => {
            l.v139 = (0_i64 as i128);
            return Some(96);
        }
        96 => {
            l.v140 = ((l.v139 as i64) as i128);
            // __asm_cvttsd2si(v140);
            // __asm_ucomisd_93(v140, 0x43dfffffffffffff);
            // __asm_ucomisd(v140, v140);
            l.v141 = 0_i64;
            l.v142 = 0_i64;
            l.v143 = 3513280_i64;
            // function_30d440((int64_t)&v33, &g170, (int64_t)&v142);
            l.v144 = 0_i64;
            l.v145 = (l.v92 as i64);
            l.v146 = ((l.v85 as i64) as i128);
            l.v147 = ((l.v86 as i64) as i32);
            l.v148 = l.v87;
            l.v149 = l.v88;
            l.v150 = l.v89;
            l.v151 = l.v90;
            l.v152 = ((l.v91 as i64) as i128);
            l.v153 = ((l.v92 as i64) as i128);
            l.v154 = ((l.v93 as i64) as i128);
            l.v155 = ((l.v94 as i64) as i128);
            l.v156 = ((l.v95 as i64) as i128);
            l.v157 = ((l.v96 as i64) as i128);
            l.v158 = l.v97;
            l.v159 = l.v98;
            l.v160 = ((l.v99 as i64) as i32);
            l.v162 = l.v161;
            l.v163 = l.a1;
            l.v164 = l.v144;
            l.v165 = l.v145;
            l.v166 = ((l.v85 as i64) as i128);
            l.v167 = ((l.v86 as i64) as i32);
            l.v168 = l.v87;
            l.v169 = l.v88;
            l.v170 = l.v89;
            l.v171 = l.v90;
            l.v172 = ((l.v91 as i64) as i128);
            l.v173 = ((l.v92 as i64) as i128);
            l.v174 = ((l.v93 as i64) as i128);
            l.v175 = ((l.v94 as i64) as i128);
            l.v176 = ((l.v95 as i64) as i128);
            l.v177 = ((l.v96 as i64) as i128);
            l.v178 = l.v97;
            l.v179 = l.v98;
            l.v180 = ((l.v99 as i64) as i32);
            l.v181 = l.v161;
            l.v182 = l.a1;
            l.v183 = l.v144;
            l.v184 = l.v145;
            return Some(if (0_i64 != 2_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(102);
        }
        98 => {
            return Some(101);
        }
        99 => {
            return Some(104);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            // function_1946e0();
            l.v146 = ((l.v166 as i64) as i128);
            l.v147 = ((l.v167 as i64) as i32);
            l.v148 = l.v168;
            l.v149 = l.v169;
            l.v150 = l.v170;
            l.v151 = l.v171;
            l.v152 = ((l.v172 as i64) as i128);
            l.v153 = ((l.v173 as i64) as i128);
            l.v154 = ((l.v174 as i64) as i128);
            l.v155 = ((l.v175 as i64) as i128);
            l.v156 = ((l.v176 as i64) as i128);
            l.v157 = ((l.v177 as i64) as i128);
            l.v158 = l.v178;
            l.v159 = l.v179;
            l.v160 = ((l.v180 as i64) as i32);
            l.v162 = l.v181;
            l.v163 = l.v182;
            l.v164 = l.v183;
            l.v165 = l.v184;
            return Some(104);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v185 = l.v164;
            l.v186 = l.v162;
            l.v187 = (0_i64 as u32);
            return Some(if (0_i64 == 0_i64) { 105 } else { 106 });
        }
        105 => {
            // g365 = v187 + 16;
            return Some(107);
        }
        106 => {
            // function_1949a0();
            return Some(107);
        }
        107 => {
            l.v1 = 0_i64;
            // function_9001a0((int64_t)&v188, &g366, v186, v165, 0);
            l.v189 = (0_i64 as i32);
            // g365 = v189 - 16;
            return Some(if (0_i64 == 18_i64) { 108 } else { 114 });
        }
        108 => {
            // function_194730();
            l.v190 = l.v185;
            return Some(if (l.v185 != 0_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(139);
        }
        110 => {
            return Some(113);
        }
        111 => {
            return Some(141);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(120);
        }
        114 => {
            l.v190 = 0_i64;
            return Some(if (l.v185 == 0_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(141);
        }
        116 => {
            return Some(119);
        }
        117 => {
            return Some(139);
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

// split-helper 4/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part3(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v191 = 0_i64;
            l.v192 = l.v193;
            return Some(122);
        }
        122 => {
            return Some(if true { 123 } else { 136 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v195 = l.v192;
            l.v196 = l.v191;
            l.v197 = (l.v195.wrapping_add(360_i64));
            l.v198 = 0_i64;
            l.v194 = -1_i64;
            return Some(125);
        }
        125 => {
            return Some(if (l.v198 != 0_i64) { 126 } else { 134 });
        }
        126 => {
            l.str3 = 0_i64;
            l.v199 = (0_i64 as u64);
            l.n3 = (0_i64 as i32);
            l.memcmp_rc3 = (0_i64 as i32);
            l.v200 = 0_i64;
            // v194++;
            // v197 += 24;
            // v198 -= 24;
            return Some(if (0_i64 != 1_i64) { 127 } else { 133 });
        }
        127 => {
            l.v201 = l.v194;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v202 as i64).wrapping_rem(_d) } }) == 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(137);
        }
        129 => {
            return Some(132);
        }
        130 => {
            return Some(41);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(125);
        }
        134 => {
            return Some(41);
        }
        135 => {
            return Some(122);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l._ret = 0_i64;
            return None;
        }
        138 => {
            return Some(139);
        }
        139 => {
            // free((int64_t *)v186);
            l.v190 = l.v185;
            return Some(141);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v203 = l.v190;
            l.v204 = l.v163;
            l.v205 = l.v186;
            l.v206 = ((l.v160 as i64) as i32);
            l.v207 = l.v159;
            l.v208 = l.v158;
            l.v209 = ((l.v157 as i64) as i128);
            l.v210 = ((l.v156 as i64) as i128);
            l.v211 = ((l.v155 as i64) as i128);
            l.v212 = ((l.v154 as i64) as i128);
            l.v213 = ((l.v153 as i64) as i128);
            l.v214 = ((l.v152 as i64) as i128);
            l.v215 = l.v151;
            l.v216 = l.v150;
            l.v217 = l.v149;
            l.v218 = l.v148;
            l.v219 = ((l.v147 as i64) as i32);
            l.v220 = ((l.v146 as i64) as i128);
            l.v221 = (0_i64 as i128);
            l.v222 = (0_i64 as i32);
            l.v223 = ((l.v219 as i64) as i32);
            l.v224 = l.v218;
            l.v225 = l.v217;
            l.v226 = l.v216;
            l.v227 = ((l.v213 as i64) as i128);
            l.v228 = ((l.v221 as i64) as i128);
            l.v229 = l.v165;
            l.v230 = l.v205;
            l.v231 = l.v205;
            l.v232 = l.v204;
            l.v233 = l.v203;
            l.v234 = l.v165;
            return Some(if ((l.v222 as i64) == 0_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(165);
        }
        143 => {
            return Some(164);
        }
        144 => {
            l.v264 = 0_i64;
            l.v269 = 0_i64;
            l.v270 = (l.v269.wrapping_add(16_i64));
            l.v271 = (0_i64 as u64);
            l.v239 = ((l.v220 as i64) as i128);
            l.v259 = ((l.v219 as i64) as i32);
            l.v246 = l.v218;
            l.v249 = l.v217;
            l.v255 = l.v216;
            l.v261 = ((l.v213 as i64) as i128);
            l.v244 = ((l.v212 as i64) as i128);
            l.v242 = ((l.v211 as i64) as i128);
            l.v243 = ((l.v210 as i64) as i128);
            l.v241 = ((l.v209 as i64) as i128);
            l.v268 = (0_i64 != 0_i64);
            l.v238 = 9223372036854775807_i64;
            l.v237 = l.v205;
            l.v235 = l.v203;
            l.v236 = l.v269;
            return Some(if ((l.v271 as i64) >= 9223372036854775807_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(193);
        }
        146 => {
            return Some(163);
        }
        147 => {
            // *v270 = v271 + 1;
            // function_ddcdc9((int64_t *)&v240, v204 + (int64_t)&g419);
            l.v272 = 0_i64;
            l.v1 = l.v272;
            l.v265 = 0_i64;
            // function_ddd0be((char *)&v33, v272, (int64_t *)&v240);
            l.v273 = (l.v33 as u64);
            l.v274 = ((l.v219 as i64) as i32);
            l.v275 = l.v218;
            l.v276 = l.v217;
            l.v277 = l.v216;
            l.v278 = ((l.v213 as i64) as i128);
            l.v279 = ((l.v221 as i64) as i128);
            l.v280 = l.v265;
            l.v281 = -1_i64;
            return Some(if ((l.v273 as i64) != -1_i64) { 148 } else { 149 });
        }
        148 => {
            // memcpy: memcpy(&v245, &v282, 543);
            l.v257 = 2_i64;
            l.v254 = (1_i64 as i8);
            l.v253 = (1_i64 as i8);
            l.v252 = (1_i64 as i8);
            l.v251 = (1_i64 as i8);
            l.v248 = -1_i64;
            l.v283 = (0_i64 as i128);
            // __asm_movdqu_114(v283);
            l.v33 = 0_i64;
            l.v161 = 8_i64;
            l.v279 = (0_i64 as i128);
            // __asm_movups(v284, v279);
            l.v258 = (0_i64 as i32);
            // function_d1efe9((int64_t)&v257);
            l.v257 = 0_i64;
            // memcpy: memcpy(&v285, &v245, 543);
            l.v1 = 0_i64;
            // memcpy: memcpy(&v142, &v161, (int32_t)&g381);
            l.v274 = (0_i64 as i32);
            l.v275 = 2_i64;
            l.v276 = 1_i64;
            l.v277 = 1_i64;
            l.v278 = (0_i64 as i128);
            l.v280 = 0_i64;
            l.v281 = 0_i64;
            return Some(149);
        }
        149 => {
            l.v266 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v273 as i64).wrapping_rem(_d) } });
            l.v263 = l.v281;
            l.v286 = l.v280;
            l.v267 = ((l.v279 as i64) as i128);
            l.v262 = ((l.v278 as i64) as i128);
            l.v256 = l.v277;
            l.v250 = l.v276;
            l.v247 = l.v275;
            l.v260 = ((l.v274 as i64) as i32);
            // function_d1efe9(v265);
            // *v270 = *v270 - 1;
            l.v287 = l.v269;
            l.v288 = 0_i64;
            // *v287 = v288;
            return Some(if (l.v288 == 0_i64) { 150 } else { 156 });
        }
        150 => {
            // function_d1eb08(v269);
            l.v223 = ((l.v260 as i64) as i32);
            l.v224 = l.v247;
            l.v225 = l.v250;
            l.v226 = l.v256;
            l.v227 = ((l.v262 as i64) as i128);
            l.v228 = ((l.v267 as i64) as i128);
            l.v229 = 9223372036854775807_i64;
            l.v230 = l.v286;
            l.v231 = l.v263;
            l.v232 = l.a1;
            l.v233 = l.v266;
            l.v234 = l.v269;
            return Some(if ((l.v273 as i64) != -1_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(201);
        }
        152 => {
            return Some(155);
        }
        153 => {
            return Some(165);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(162);
        }
        156 => {
            l.v223 = ((l.v260 as i64) as i32);
            l.v224 = l.v247;
            l.v225 = l.v250;
            l.v226 = l.v256;
            l.v227 = ((l.v262 as i64) as i128);
            l.v228 = ((l.v267 as i64) as i128);
            l.v229 = 9223372036854775807_i64;
            l.v230 = l.v286;
            l.v231 = l.v263;
            l.v232 = l.a1;
            l.v233 = l.v266;
            l.v234 = l.v269;
            return Some(if ((l.v273 as i64) == -1_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(165);
        }
        158 => {
            return Some(161);
        }
        159 => {
            return Some(201);
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part4(l: &mut Locals890F50, pc: usize) -> Option<usize> {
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
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v289 = l.v231;
            l.v290 = ((l.v228 as i64) as i128);
            l.v291 = l.v226;
            l.v292 = l.v225;
            l.v293 = l.v224;
            l.v294 = ((l.v223 as i64) as i32);
            l.v295 = 2_i64;
            l.mem = vec![0u8; (72_i64 as usize).min(65536)];
            l.v296 = ((l.v220 as i64) as i128);
            l.v297 = ((l.v294 as i64) as i32);
            l.v298 = l.v293;
            l.v299 = l.v292;
            l.v300 = l.v291;
            l.v301 = ((l.v227 as i64) as i128);
            l.v302 = ((l.v212 as i64) as i128);
            l.v303 = ((l.v211 as i64) as i128);
            l.v304 = ((l.v210 as i64) as i128);
            l.v305 = ((l.v209 as i64) as i128);
            l.v306 = ((l.v290 as i64) as i128);
            l.v307 = (l.mem.len() as i64);
            l.v308 = l.v229;
            l.v309 = l.v289;
            l.v310 = -1_i64;
            l.v311 = l.v232;
            l.v312 = l.v233;
            l.v313 = l.v234;
            return Some(if l.mem.is_empty() { 166 } else { 168 });
        }
        166 => {
            l.v314 = 0_i64;
            l.v318 = ((l.v220 as i64) as i128);
            l.v326 = ((l.v294 as i64) as i32);
            l.v323 = l.v293;
            l.v324 = l.v292;
            l.v325 = l.v291;
            l.v322 = ((l.v212 as i64) as i128);
            l.v320 = ((l.v211 as i64) as i128);
            l.v321 = ((l.v210 as i64) as i128);
            l.v319 = ((l.v209 as i64) as i128);
            l.v327 = ((l.v290 as i64) as i128);
            l.v317 = l.v230;
            l.v316 = l.v289;
            l.v315 = -1_i64;
            return Some(195);
        }
        167 => {
            return Some(170);
        }
        168 => {
            return Some(171);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v328 = l.v312;
            l.v329 = l.v311;
            l.v330 = l.v310;
            l.v331 = l.v309;
            l.v332 = l.v308;
            l.v333 = ((l.v306 as i64) as i128);
            l.v334 = ((l.v305 as i64) as i128);
            l.v335 = ((l.v304 as i64) as i128);
            l.v336 = ((l.v303 as i64) as i128);
            l.v337 = ((l.v302 as i64) as i128);
            l.v338 = ((l.v301 as i64) as i128);
            l.v339 = l.v300;
            l.v340 = l.v299;
            l.v341 = l.v298;
            l.v342 = ((l.v297 as i64) as i32);
            l.v343 = ((l.v296 as i64) as i128);
            l.v344 = l.v307;
            // *v307 = 1;
            // *(int64_t *)(v344 + 8) = 1;
            // *(char *)(v344 + 16) = 0;
            // *(int64_t *)(v344 + 24) = -2;
            l.v345 = 0_i64;
            // *v307 = v345;
            l.v239 = ((l.v343 as i64) as i128);
            l.v259 = ((l.v342 as i64) as i32);
            l.v246 = l.v341;
            l.v249 = l.v340;
            l.v255 = l.v339;
            l.v261 = ((l.v338 as i64) as i128);
            l.v244 = ((l.v337 as i64) as i128);
            l.v242 = ((l.v336 as i64) as i128);
            l.v243 = ((l.v335 as i64) as i128);
            l.v241 = ((l.v334 as i64) as i128);
            l.v268 = (0_i64 != 0_i64);
            l.v238 = l.v332;
            l.v237 = l.v331;
            l.v235 = l.v328;
            l.v236 = l.v313;
            return Some(if (l.v345 < 1_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(193);
        }
        173 => {
            return Some(192);
        }
        174 => {
            l.v362 = 0_i64;
            return Some(if (l.v362 == 0_i64) { 175 } else { 181 });
        }
        175 => {
            l.v364 = 0_i64;
            l.v349 = 1_i64;
            l.v350 = 1_i64;
            return Some(if (l.v364 == 2_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(233);
        }
        177 => {
            return Some(180);
        }
        178 => {
            return Some(266);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(191);
        }
        181 => {
            l.v365 = 0_i64;
            l.size = (l.v362 as i32);
            l.mem2 = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v352 = ((l.v343 as i64) as i128);
            l.v360 = ((l.v342 as i64) as i32);
            l.v357 = l.v341;
            l.v358 = l.v340;
            l.v359 = l.v339;
            l.v361 = ((l.v338 as i64) as i128);
            l.v356 = ((l.v337 as i64) as i128);
            l.v354 = ((l.v336 as i64) as i128);
            l.v355 = ((l.v335 as i64) as i128);
            l.v353 = ((l.v334 as i64) as i128);
            l.v363 = (1_i64 != 0_i64);
            l.v351 = l.v332;
            l.v348 = l.v331;
            l.v346 = l.v328;
            l.v347 = l.v362;
            return Some(if l.mem2.is_empty() { 182 } else { 184 });
        }
        182 => {
            return Some(268);
        }
        183 => {
            return Some(190);
        }
        184 => {
            l.v366 = (l.mem2.len() as i64);
            l.v1 = l.v365;
            // memcpy: memcpy(mem2, (int64_t *)v365, size);
            l.v349 = l.v366;
            l.v350 = l.v366;
            return Some(if (0_i64 != 2_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(266);
        }
        186 => {
            return Some(189);
        }
        187 => {
            return Some(233);
        }
        188 => {
            return Some(189);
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
            // function_172700((char (**)[41])&g349);
            l.v367 = l.v1;
            l.v368 = ((l.v239 as i64) as i128);
            l.v369 = ((l.v259 as i64) as i32);
            l.v370 = l.v246;
            l.v371 = l.v249;
            l.v372 = l.v255;
            l.v373 = ((l.v261 as i64) as i128);
            l.v374 = ((l.v244 as i64) as i128);
            l.v375 = ((l.v242 as i64) as i128);
            l.v376 = ((l.v243 as i64) as i128);
            l.v377 = ((l.v241 as i64) as i128);
            l.v378 = ((l.v268 as i64) != 0_i64);
            l.v379 = l.v238;
            l.v380 = l.v237;
            l.v381 = l.v235;
            l.v382 = l.v236;
            return Some(197);
        }
        194 => {
            return Some(195);
        }
        195 => {
            panic!("allocation failed");
            l.v161 = l.v316;
            l.v37 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v315.wrapping_rem(_d) } });
            l.v33 = 0_i64;
            // function_5946b0(v314);
            l.v39 = ((l.v318 as i64) as i128);
            l.v41 = ((l.v326 as i64) as i32);
            l.v43 = l.v323;
            l.v45 = l.v324;
            l.v47 = l.v325;
            l.v49 = l.v215;
            l.v50 = (1_i64 as i128);
            l.v51 = (1_i64 as i128);
            l.v53 = ((l.v322 as i64) as i128);
            l.v55 = ((l.v320 as i64) as i128);
            l.v57 = ((l.v321 as i64) as i128);
            l.v59 = ((l.v319 as i64) as i128);
            l.v61 = l.v208;
            l.v63 = l.v207;
            l.v65 = ((l.v206 as i64) as i32);
            l.v66 = ((l.v327 as i64) as i128);
            l.v67 = 8_i64;
            return Some(58);
        }
        196 => {
            return Some(197);
        }
        197 => {
            // function_172700((char (**)[41])&g317);
            l.v383 = l.v367;
            l.v384 = ((l.v368 as i64) as i128);
            l.v385 = ((l.v369 as i64) as i32);
            l.v386 = l.v370;
            l.v387 = l.v371;
            l.v388 = l.v372;
            l.v389 = ((l.v373 as i64) as i128);
            l.v390 = ((l.v374 as i64) as i128);
            l.v391 = ((l.v375 as i64) as i128);
            l.v392 = ((l.v376 as i64) as i128);
            l.v393 = ((l.v377 as i64) as i128);
            l.v394 = ((l.v378 as i64) != 0_i64);
            l.v395 = l.v379;
            l.v396 = l.v380;
            l.v397 = l.v381;
            l.v398 = l.v382;
            return Some(199);
        }
        198 => {
            return Some(199);
        }
        199 => {
            // function_172700((char (**)[41])&g336);
            panic!("runtime panic");
            l.v352 = ((l.v384 as i64) as i128);
            l.v360 = ((l.v385 as i64) as i32);
            l.v357 = l.v386;
            l.v358 = l.v387;
            l.v359 = l.v388;
            l.v361 = ((l.v389 as i64) as i128);
            l.v356 = ((l.v390 as i64) as i128);
            l.v354 = ((l.v391 as i64) as i128);
            l.v355 = ((l.v392 as i64) as i128);
            l.v353 = ((l.v393 as i64) as i128);
            l.v363 = ((l.v394 as i64) != 0_i64);
            l.v351 = l.v395;
            l.v348 = l.v396;
            l.v346 = l.v397;
            l.v347 = l.v398;
            return Some(268);
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part5(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v473 = 0_i64;
            l.v472 = 0_i64;
            l.v1 = l.v472;
            // memcpy: memcpy(&v669, &v142, (int32_t)&g381);
            l.v141 = l.v263;
            l.v670 = 0_i64;
            l.v671 = (l.v670.wrapping_add(16_i64));
            l.v672 = (0_i64 as u64);
            l.v367 = l.v472;
            l.v368 = ((l.v220 as i64) as i128);
            l.v369 = ((l.v260 as i64) as i32);
            l.v370 = l.v247;
            l.v371 = l.v250;
            l.v372 = l.v256;
            l.v373 = ((l.v262 as i64) as i128);
            l.v374 = ((l.v212 as i64) as i128);
            l.v375 = ((l.v211 as i64) as i128);
            l.v376 = ((l.v210 as i64) as i128);
            l.v377 = ((l.v209 as i64) as i128);
            l.v378 = (0_i64 != 0_i64);
            l.v379 = (l.v672 as i64);
            l.v380 = l.v263;
            l.v381 = l.v266;
            l.v382 = l.v473;
            return Some(if ((l.v672 as i64) >= 9223372036854775807_i64) { 202 } else { 204 });
        }
        202 => {
            return Some(197);
        }
        203 => {
            return Some(232);
        }
        204 => {
            l.v673 = ((l.v672 as i64).wrapping_add(1_i64));
            // *v671 = v673;
            l.v554 = 0_i64;
            l.v553 = l.v554;
            l.v674 = 0_i64;
            // *v553 = v674;
            l.v239 = ((l.v220 as i64) as i128);
            l.v259 = ((l.v260 as i64) as i32);
            l.v246 = l.v247;
            l.v249 = l.v250;
            l.v255 = l.v256;
            l.v261 = ((l.v262 as i64) as i128);
            l.v244 = ((l.v212 as i64) as i128);
            l.v242 = ((l.v211 as i64) as i128);
            l.v243 = ((l.v210 as i64) as i128);
            l.v241 = ((l.v209 as i64) as i128);
            l.v268 = (1_i64 != 0_i64);
            l.v238 = l.v673;
            l.v237 = l.v263;
            l.v235 = l.v266;
            l.v236 = l.v473;
            return Some(if (l.v674 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(193);
        }
        206 => {
            return Some(231);
        }
        207 => {
            // *v671 = *v671 - 1;
            l.v675 = l.v670;
            l.v676 = 0_i64;
            // *v675 = v676;
            return Some(if (l.v676 == 0_i64) { 208 } else { 209 });
        }
        208 => {
            // function_d1eb08(v670);
            return Some(209);
        }
        209 => {
            l.v546 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 210 } else { 211 });
        }
        210 => {
            l.v677 = 0_i64;
            l.v678 = 0_i64;
            l.v679 = 0_i64;
            l.v680 = 0_i64;
            l.v681 = 0_i64;
            // *(int32_t *)(a1 + (int64_t)&g99) = *v677;
            // *v546 = *(char *)(a1 + (int64_t)&g109);
            // *(char *)(a1 + (int64_t)&g101) = *(char *)v678;
            // *(char *)(a1 + (int64_t)&g102) = *v679;
            // *(char *)(a1 + (int64_t)&g103) = *v680;
            // *(char *)(a1 + (int64_t)&g104) = *v681;
            // *v677 = 1;
            // *(int16_t *)v678 = 0;
            // *v679 = 1;
            // *v680 = 0;
            // *v681 = 0;
            return Some(211);
        }
        211 => {
            l.v443 = (l.a1.wrapping_add(48_i64));
            l.v1 = l.v443;
            // function_e22144((char *)&v33, v443, &v141);
            l.v682 = l.v141;
            l.v683 = (l.v682.wrapping_sub(9223372036854775807_i64));
            l.v684 = (l.v682.wrapping_shr((63_i64 as u32)));
            l.v685 = 0_i64;
            return Some(if (l.v685 == 0_i64) { 212 } else { 213 });
        }
        212 => {
            l.v688 = (0_i64 as i128);
            l.v689 = (0_i64 as i128);
            l.v690 = 0_i64;
            // float32_t v691 = atan2f((float32_t)(int32_t)v688, (float32_t)(int32_t)__asm_xorps(v689, v689));
            l.v692 = (0_i64 as i128);
            l.v693 = 0_i64;
            // __asm_movss(v692);
            l.v694 = (0_i64 as i128);
            // __asm_movups(v284, v694);
            l.v686 = (l.v693 as i128);
            l.v687 = (0_i64 as i128);
            return Some(217);
        }
        213 => {
            return Some(if (l.v685 != 1_i64) { 214 } else { 215 });
        }
        214 => {
            // __asm_movups(v220, __asm_xorps(v267, v267));
            l.v686 = ((l.v220 as i64) as i128);
            l.v687 = (0_i64 as i128);
            return Some(216);
        }
        215 => {
            // __asm_movups(v220, __asm_movaps_96(g137));
            l.v695 = (0_i64 as i128);
            // __asm_movsd_95(v695);
            l.v686 = ((l.v220 as i64) as i128);
            l.v687 = (0_i64 as i128);
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v474 = ((l.v686 as i64) as i128);
            // __asm_movss(v687);
            l.v240 = (0_i64 as i128);
            // __asm_movlpd(str4, __asm_movss_94(0x3fc90fdb));
            l.v440 = (l.v554.wrapping_add(16_i64));
            l.v696 = (0_i64 as u64);
            l.v383 = l.v443;
            l.v384 = ((l.v474 as i64) as i128);
            l.v385 = ((l.v260 as i64) as i32);
            l.v386 = l.v247;
            l.v387 = l.v250;
            l.v388 = l.v256;
            l.v389 = ((l.v262 as i64) as i128);
            l.v390 = ((l.v212 as i64) as i128);
            l.v391 = ((l.v211 as i64) as i128);
            l.v392 = ((l.v210 as i64) as i128);
            l.v393 = ((l.v209 as i64) as i128);
            l.v394 = (0_i64 != 0_i64);
            l.v395 = 9223372036854775807_i64;
            l.v396 = l.v443;
            l.v397 = l.v682;
            l.v398 = l.v473;
            return Some(if ((l.v696 as i64) >= 9223372036854775807_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(199);
        }
        219 => {
            return Some(230);
        }
        220 => {
            // *v440 = v696 + 1;
            l.v439 = 0_i64;
            l.v447 = l.v684;
            l.v441 = (l.v696 as i64);
            l.v446 = l.v683;
            l.v444 = 0_i64;
            return Some(if (l.v439 == 0_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(279);
        }
        222 => {
            return Some(229);
        }
        223 => {
            l.v697 = l.v439;
            l.v698 = 0_i64;
            // *v697 = v698;
            l.v239 = ((l.v474 as i64) as i128);
            l.v259 = ((l.v260 as i64) as i32);
            l.v246 = l.v247;
            l.v249 = l.v250;
            l.v255 = l.v256;
            l.v261 = ((l.v262 as i64) as i128);
            l.v244 = ((l.v212 as i64) as i128);
            l.v242 = ((l.v211 as i64) as i128);
            l.v243 = ((l.v210 as i64) as i128);
            l.v241 = ((l.v209 as i64) as i128);
            l.v268 = (1_i64 != 0_i64);
            l.v238 = l.v439;
            l.v237 = l.v443;
            l.v235 = l.v682;
            l.v236 = l.v473;
            return Some(if (l.v698 == 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(193);
        }
        225 => {
            return Some(228);
        }
        226 => {
            l.v447 = (l.v141.wrapping_shr((63_i64 as u32)));
            l.v441 = 0_i64;
            l.v446 = (l.v141.wrapping_sub(9223372036854775807_i64));
            l.v444 = 0_i64;
            return Some(279);
        }
        227 => {
            return Some(228);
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
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v485 = l.v349;
            l.v484 = 0_i64;
            return Some(234);
        }
        234 => {
            return Some(if (l.v484 == 0_i64) { 235 } else { 236 });
        }
        235 => {
            l.v484 = 1_i64;
            return Some(234);
        }
        236 => {
            l.v560 = 0_i64;
            // g379 = v484 + 1;
            l.v699 = 0_i64;
            l.v700 = 0_i64;
            // *v699 = v700;
            return Some(if (0_i64 != 1_i64) { 237 } else { 251 });
        }
        237 => {
            l.v239 = ((l.v343 as i64) as i128);
            l.v259 = ((l.v342 as i64) as i32);
            l.v246 = l.v341;
            l.v249 = l.v340;
            l.v255 = l.v339;
            l.v261 = ((l.v338 as i64) as i128);
            l.v244 = ((l.v337 as i64) as i128);
            l.v242 = ((l.v336 as i64) as i128);
            l.v243 = ((l.v335 as i64) as i128);
            l.v241 = ((l.v334 as i64) as i128);
            l.v268 = (0_i64 != 0_i64);
            l.v238 = l.v560;
            l.v237 = l.v485;
            l.v235 = l.v484;
            l.v236 = l.v362;
            return Some(if (l.v700 < 1_i64) { 238 } else { 240 });
        }
        238 => {
            return Some(193);
        }
        239 => {
            return Some(250);
        }
        _ => None,
    }
}

// split-helper 7/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part6(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            l.v701 = (0_i64.wrapping_add(528_i64));
            l.v702 = 0_i64;
            return Some(if (l.v702 == 0_i64) { 241 } else { 243 });
        }
        241 => {
            l.v477 = (0_i64 as i128);
            return Some(305);
        }
        242 => {
            return Some(249);
        }
        243 => {
            l.v703 = l.v702;
            l.v704 = 0_i64;
            // *v703 = v704;
            l.v239 = ((l.v343 as i64) as i128);
            l.v259 = ((l.v342 as i64) as i32);
            l.v246 = l.v341;
            l.v249 = l.v340;
            l.v255 = l.v339;
            l.v261 = ((l.v338 as i64) as i128);
            l.v244 = ((l.v337 as i64) as i128);
            l.v242 = ((l.v336 as i64) as i128);
            l.v243 = ((l.v335 as i64) as i128);
            l.v241 = ((l.v334 as i64) as i128);
            l.v268 = (0_i64 != 0_i64);
            l.v238 = l.v560;
            l.v237 = l.v485;
            l.v235 = l.v484;
            l.v236 = l.v362;
            return Some(if (l.v704 < 1_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(193);
        }
        245 => {
            return Some(248);
        }
        246 => {
            l.v477 = (0_i64 as i128);
            return Some(305);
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
            return Some(265);
        }
        251 => {
            l.v239 = ((l.v343 as i64) as i128);
            l.v259 = ((l.v342 as i64) as i32);
            l.v246 = l.v341;
            l.v249 = l.v340;
            l.v255 = l.v339;
            l.v261 = ((l.v338 as i64) as i128);
            l.v244 = ((l.v337 as i64) as i128);
            l.v242 = ((l.v336 as i64) as i128);
            l.v243 = ((l.v335 as i64) as i128);
            l.v241 = ((l.v334 as i64) as i128);
            l.v268 = (0_i64 != 0_i64);
            l.v238 = l.v560;
            l.v237 = l.v485;
            l.v235 = l.v484;
            l.v236 = l.v362;
            return Some(if (l.v700 < 1_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(193);
        }
        253 => {
            return Some(264);
        }
        254 => {
            l.v705 = (0_i64.wrapping_add(784_i64));
            l.v706 = 0_i64;
            return Some(if (l.v706 == 0_i64) { 255 } else { 257 });
        }
        255 => {
            l.v490 = (0_i64 as i128);
            return Some(313);
        }
        256 => {
            return Some(263);
        }
        257 => {
            l.v707 = l.v706;
            l.v708 = 0_i64;
            // *v707 = v708;
            l.v239 = ((l.v343 as i64) as i128);
            l.v259 = ((l.v342 as i64) as i32);
            l.v246 = l.v341;
            l.v249 = l.v340;
            l.v255 = l.v339;
            l.v261 = ((l.v338 as i64) as i128);
            l.v244 = ((l.v337 as i64) as i128);
            l.v242 = ((l.v336 as i64) as i128);
            l.v243 = ((l.v335 as i64) as i128);
            l.v241 = ((l.v334 as i64) as i128);
            l.v268 = (0_i64 != 0_i64);
            l.v238 = l.v560;
            l.v237 = l.v485;
            l.v235 = l.v484;
            l.v236 = l.v362;
            return Some(if (l.v708 < 1_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(193);
        }
        259 => {
            return Some(262);
        }
        260 => {
            l.v490 = (0_i64 as i128);
            return Some(313);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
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
            // function_1aa8c0();
            l.v349 = l.v350;
            return Some(233);
        }
        267 => {
            return Some(268);
        }
        268 => {
            panic!("allocation failed");
            l.v399 = ((l.v352 as i64) as i128);
            l.v400 = ((l.v360 as i64) as i32);
            l.v401 = l.v357;
            l.v402 = l.v358;
            l.v403 = l.v359;
            l.v404 = l.v215;
            l.v405 = ((l.v361 as i64) as i128);
            l.v406 = ((l.v356 as i64) as i128);
            l.v407 = ((l.v354 as i64) as i128);
            l.v408 = ((l.v355 as i64) as i128);
            l.v409 = ((l.v353 as i64) as i128);
            l.v11 = l.v207;
            l.v14 = (0_i64 as i32);
            l.v5 = l.v346;
            panic!("allocation failed");
            l.v8 = l.v351;
            l.v9 = l.v207;
            l.v410 = ((l.v353 as i64) as i128);
            l.v411 = ((l.v355 as i64) as i128);
            l.v412 = ((l.v354 as i64) as i128);
            l.v413 = ((l.v356 as i64) as i128);
            l.v414 = ((l.v361 as i64) as i128);
            l.v415 = l.v215;
            l.v416 = l.v359;
            l.v417 = l.v358;
            l.v418 = l.v357;
            l.v419 = ((l.v360 as i64) as i32);
            l.v420 = ((l.v352 as i64) as i128);
            return Some(if ((l.v363 as i64) != 0_i64) { 269 } else { 271 });
        }
        269 => {
            return Some(79);
        }
        270 => {
            return Some(273);
        }
        271 => {
            return Some(274);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v421 = 0_i64;
            l.v422 = 0_i64;
            return Some(if (l.v422 == 0_i64) { 275 } else { 277 });
        }
        275 => {
            panic!("allocation failed");
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v423 = (l.v4 as i32);
            // memcpy: memcpy((int64_t *)v422, (int64_t *)*(int64_t *)(v8 + 16), v423);
            l.v399 = ((l.v420 as i64) as i128);
            l.v400 = ((l.v419 as i64) as i32);
            l.v401 = l.v418;
            l.v402 = l.v417;
            l.v403 = l.v416;
            l.v404 = l.v415;
            l.v405 = ((l.v414 as i64) as i128);
            l.v406 = ((l.v413 as i64) as i128);
            l.v407 = ((l.v412 as i64) as i128);
            l.v408 = ((l.v411 as i64) as i128);
            l.v409 = ((l.v410 as i64) as i128);
            l.v11 = l.v9;
            l.v14 = ((l.v423 as i64) as i32);
            l.v5 = l.v422;
            return Some(79);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v437 = 0_i64;
            l.v438 = l.v439;
            // *v440 = v441;
            l.v442 = 0_i64;
            l.v1 = l.v442;
            // function_e22e8d(v443, (char *)&v33, (int64_t *)&v240, &v141, (int32_t)v444);
            l.v445 = 0_i64;
            return Some(if (l.v445 == 0_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part7(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            // function_dd50f1(&v142, v437);
            l.v458 = l.v265;
            l.v455 = l.v472;
            l.v451 = l.v473;
            return Some(323);
        }
        281 => {
            return Some(304);
        }
        282 => {
            return Some(if (l.v445 != 1_i64) { 283 } else { 301 });
        }
        283 => {
            l.v471 = (l.size2 as i64);
            return Some(if ((l.size2 as i64) == 0_i64) { 284 } else { 290 });
        }
        284 => {
            l.v456 = l.v265;
            l.v453 = l.v443;
            l.v449 = 1_i64;
            l.v457 = l.v265;
            l.v454 = l.v443;
            l.v450 = 1_i64;
            return Some(if (l.str4 == 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(412);
        }
        286 => {
            return Some(289);
        }
        287 => {
            return Some(417);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(300);
        }
        290 => {
            l.mem3 = vec![0u8; ((l.size2 as i64) as usize).min(65536)];
            l.v459 = ((l.v474 as i64) as i128);
            l.v467 = ((l.v260 as i64) as i32);
            l.v464 = l.v247;
            l.v465 = l.v250;
            l.v466 = l.v256;
            l.v469 = l.v215;
            l.v468 = ((l.v262 as i64) as i128);
            l.v463 = ((l.v212 as i64) as i128);
            l.v461 = ((l.v211 as i64) as i128);
            l.v462 = ((l.v210 as i64) as i128);
            l.v460 = ((l.v209 as i64) as i128);
            l.v470 = l.v207;
            l.v452 = l.v471;
            l.v448 = l.v445;
            return Some(if l.mem3.is_empty() { 291 } else { 293 });
        }
        291 => {
            return Some(423);
        }
        292 => {
            return Some(299);
        }
        293 => {
            l.v475 = (l.mem3.len() as i64);
            // memcpy: memcpy(mem3, (int64_t *)str4, size2);
            l.v456 = l.v471;
            l.v453 = l.v475;
            l.v449 = l.v475;
            l.v457 = l.v471;
            l.v454 = l.v475;
            l.v450 = l.v475;
            return Some(if (l.str4 != 0_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(417);
        }
        295 => {
            return Some(298);
        }
        296 => {
            return Some(412);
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
            return Some(303);
        }
        301 => {
            // function_dd537c(&v143, v473);
            l.v142 = -9223372036854775808_i64;
            l.v458 = l.v265;
            l.v455 = 0_i64;
            l.v451 = l.v473;
            return Some(323);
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
            l.v476 = 0_i64;
            l.v33 = 0_i64;
            l.v478 = (0_i64 as i32);
            l.v479 = 0_i64;
            l.v480 = 0_i64;
            l.v481 = l.v476;
            l.v482 = l.v479;
            return Some(if (l.v480 == 0_i64) { 306 } else { 308 });
        }
        306 => {
            return Some(321);
        }
        307 => {
            return Some(312);
        }
        308 => {
            // *(int64_t *)v479 = 204;
            // *(int64_t *)(v479 + 8) = 0;
            // *(int64_t *)(v479 + 16) = (int64_t)&g273;
            // *(int64_t *)(v479 + 24) = 0;
            // *(int64_t *)(v479 + 32) = g376;
            // *(int64_t *)(v479 + 40) = v484;
            // *(int32_t *)(v479 + 48) = 0;
            // *(int64_t *)(v479 + 56) = v362;
            // *(int64_t *)(v479 + 64) = v485;
            // *(int64_t *)(v479 + 72) = v362;
            l.v486 = (l.v206 as i64);
            // *(int64_t *)(v479 + 80) = v486;
            // *(int64_t *)(v479 + 88) = v208;
            // *(int64_t *)(v479 + 96) = v486;
            l.v487 = (0_i64 as i128);
            // __asm_movups(*(int128_t *)(v479 + 104), v487);
            // *(int64_t *)(v479 + 120) = v215;
            // *(int64_t *)(v479 + 128) = v344;
            // *(char *)(v479 + 160) = 0;
            // *(int128_t *)&g451 = (int128_t)__asm_movaps(__asm_xorps(v487, v487));
            // g453 = NULL;
            // *(int128_t *)&g455 = (int128_t)__asm_movaps(__asm_movaps_96((int128_t)v476));
            l.v488 = 0_i64;
            l.v33 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v484.wrapping_rem(_d) } });
            l.v483 = l.v480;
            return Some(if (l.v488 != 0_i64) { 309 } else { 310 });
        }
        309 => {
            // function_19d4920(g376, v488);
            l.v483 = l.v480;
            return Some(310);
        }
        310 => {
            return Some(386);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v489 = 0_i64;
            l.v33 = 0_i64;
            l.v491 = (0_i64 as i32);
            l.v492 = 0_i64;
            l.v493 = 0_i64;
            l.v481 = l.v489;
            l.v482 = l.v492;
            return Some(if (l.v493 == 0_i64) { 314 } else { 316 });
        }
        314 => {
            return Some(321);
        }
        315 => {
            return Some(320);
        }
        316 => {
            // *(int64_t *)v492 = 204;
            // *(int64_t *)(v492 + 8) = 0;
            // *(int64_t *)(v492 + 16) = (int64_t)&g274;
            // *(int64_t *)(v492 + 24) = 0;
            // *(int64_t *)(v492 + 32) = g376;
            // *(int64_t *)(v492 + 40) = v484;
            // *(int32_t *)(v492 + 48) = 0;
            // *(int64_t *)(v492 + 56) = v362;
            // *(int64_t *)(v492 + 64) = v485;
            // *(int64_t *)(v492 + 72) = v362;
            l.v494 = (l.v206 as i64);
            // *(int64_t *)(v492 + 80) = v494;
            // *(int64_t *)(v492 + 88) = v208;
            // *(int64_t *)(v492 + 96) = v494;
            l.v495 = (0_i64 as i128);
            // __asm_movups(*(int128_t *)(v492 + 104), v495);
            // *(int64_t *)(v492 + 120) = v215;
            // *(int64_t *)(v492 + 128) = v344;
            // *(char *)(v492 + 160) = 0;
            // *(int128_t *)&g451 = (int128_t)__asm_movaps(__asm_xorps(v495, v495));
            // g453 = NULL;
            // *(int128_t *)&g455 = (int128_t)__asm_movaps(__asm_movaps_96((int128_t)v489));
            l.v496 = 0_i64;
            l.v33 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v484.wrapping_rem(_d) } });
            l.v483 = l.v493;
            return Some(if (l.v496 != 0_i64) { 317 } else { 318 });
        }
        317 => {
            // function_19d2530(g376 + 128, v496, 0);
            l.v483 = l.v493;
            return Some(318);
        }
        318 => {
            return Some(386);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part8(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            panic!("allocation failed");
            l.v166 = ((l.v343 as i64) as i128);
            l.v167 = ((l.v342 as i64) as i32);
            l.v168 = l.v341;
            l.v169 = l.v340;
            l.v170 = l.v339;
            l.v171 = l.v215;
            l.v172 = ((l.v214 as i64) as i128);
            l.v173 = ((l.v338 as i64) as i128);
            l.v174 = ((l.v337 as i64) as i128);
            l.v175 = ((l.v336 as i64) as i128);
            l.v176 = ((l.v335 as i64) as i128);
            l.v177 = ((l.v334 as i64) as i128);
            l.v178 = l.v208;
            l.v179 = l.v481;
            l.v180 = ((l.v206 as i64) as i32);
            l.v181 = l.v485;
            l.v182 = 0_i64;
            l.v183 = l.v484;
            l.v184 = l.v362;
            return Some(102);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v498 = l.v497;
            return Some(if (l.v498 != -1_i64) { 324 } else { 369 });
        }
        324 => {
            l.v500 = l.v458;
            l.v501 = 0_i64;
            return Some(if (l.v501 == 0_i64) { 325 } else { 334 });
        }
        325 => {
            return Some(if ((l.v260 as i64) != -1_i64) { 326 } else { 327 });
        }
        326 => {
            // function_3f795d((int64_t)v260, (int64_t)v258, v500, v437);
            return Some(327);
        }
        327 => {
            l.v502 = 0_i64;
            // function_d1efe9(v502);
            l.v503 = 0_i64;
            l.v504 = l.v502;
            l.v505 = 0_i64;
            return Some(if (l.v498 != 0_i64) { 328 } else { 329 });
        }
        328 => {
            l.v245 = 8_i64;
            l.v503 = 0_i64;
            l.v505 = 0_i64;
            return Some(329);
        }
        329 => {
            // *v503 = v505;
            return Some(if (l.v245 != 0_i64) { 330 } else { 331 });
        }
        330 => {
            // free((int64_t *)v504);
            return Some(331);
        }
        331 => {
            // function_eab653(&v506);
            return Some(if (l.v507 != -1_i64) { 332 } else { 333 });
        }
        332 => {
            // function_d1f0ad((int64_t)&v507);
            return Some(333);
        }
        333 => {
            return Some(368);
        }
        334 => {
            l.v508 = l.v455;
            return Some(if (l.v501 != 1_i64) { 335 } else { 346 });
        }
        335 => {
            l.v509 = l.v508;
            return Some(if (l.str4 != 0_i64) { 336 } else { 337 });
        }
        336 => {
            l.v245 = 1_i64;
            return Some(337);
        }
        337 => {
            return Some(if (l.v245 != 0_i64) { 338 } else { 339 });
        }
        338 => {
            // free((int64_t *)v509);
            return Some(339);
        }
        339 => {
            return Some(if (l.str4 != 0_i64) { 340 } else { 343 });
        }
        340 => {
            l.v510 = l.str4;
            l.v511 = 0_i64;
            // *v510 = v511;
            return Some(if (l.v511 == 0_i64) { 341 } else { 342 });
        }
        341 => {
            // function_a37490(str4);
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(if ((l.v258 as i64) != -1_i64) { 344 } else { 345 });
        }
        344 => {
            // function_cd6a26((int64_t)&v258);
            return Some(345);
        }
        345 => {
            return Some(367);
        }
        346 => {
            l.v512 = 0_i64;
            l.v513 = 0_i64;
            l.v514 = l.v508;
            return Some(if ((l.size2 as i64) != 0_i64) { 347 } else { 348 });
        }
        347 => {
            l.v245 = 1_i64;
            l.v512 = (l.size2 as i64);
            l.v513 = 0_i64;
            return Some(348);
        }
        348 => {
            l.v515 = l.v513;
            // *v515 = v512;
            return Some(if (l.v245 != 0_i64) { 349 } else { 350 });
        }
        349 => {
            // free((int64_t *)v514);
            return Some(350);
        }
        350 => {
            l.v516 = l.v250;
            l.v517 = 0_i64;
            // *v516 = v517;
            return Some(if (l.v517 == 0_i64) { 351 } else { 352 });
        }
        351 => {
            // function_a37490(v250);
            return Some(352);
        }
        352 => {
            l.v518 = l.v257;
            return Some(if (l.v518 != -1_i64) { 353 } else { 354 });
        }
        353 => {
            // function_3f795d(v518, v256, v500, (int64_t)v515);
            return Some(354);
        }
        354 => {
            return Some(if ((l.v254 as i64) != -1_i64) { 355 } else { 356 });
        }
        355 => {
            // function_cd6a26((int64_t)&v254);
            return Some(356);
        }
        356 => {
            return Some(if ((l.v253 as i64) != -1_i64) { 357 } else { 358 });
        }
        357 => {
            // function_cd6a26((int64_t)&v253);
            return Some(358);
        }
        358 => {
            return Some(if ((l.v252 as i64) != -1_i64) { 359 } else { 360 });
        }
        359 => {
            // function_cd6a26((int64_t)&v252);
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part9(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(if ((l.v251 as i64) != -1_i64) { 361 } else { 362 });
        }
        361 => {
            // function_cd6a26((int64_t)&v251);
            return Some(362);
        }
        362 => {
            l.v519 = 0_i64;
            return Some(if (l.v519 != 0_i64) { 363 } else { 366 });
        }
        363 => {
            l.v520 = (l.v519.wrapping_shr((56_i64 as u32)));
            l.v521 = l.v520;
            l.v522 = 0_i64;
            // *v521 = v522;
            return Some(if (l.v522 == 0_i64) { 364 } else { 365 });
        }
        364 => {
            // function_a37490(v520);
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
            // memcpy: memcpy(&v497, &v142, (int32_t)&g382);
            l.v523 = (0_i64 as i32);
            l.v524 = (((l.v523 as i64).wrapping_sub(22_i64)) as u32);
            return Some(if ((l.v524 as i64) < 55_i64) { 370 } else { 372 });
        }
        370 => {
            l.v525 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        371 => {
            return Some(372);
        }
        372 => {
            l.v526 = (0_i64 as u32);
            l.v499 = (l.v523 as i64);
            l.v1 = (l.v526 as i64);
            l.v245 = 0_i64;
            // __asm_movups(0, __asm_movaps_96(g139));
            l.v527 = 0_i64;
            l.v142 = 0_i64;
            l.v143 = 0_i64;
            l.v528 = ((l.v523 as i64) as i128);
            l.v245 = 0_i64;
            // function_1aa30d0(&v529, &v142, &v245, (int128_t)v526);
            // memcpy: memcpy(&v530, (int64_t *)&v33, (int32_t)&g434);
            l.v531 = (0_i64 as i128);
            l.v532 = (0_i64 as i128);
            l.v533 = (0_i64 as i128);
            l.v534 = (0_i64 as i128);
            l.v295 = 0_i64;
            // __asm_movaps(v532);
            // __asm_movaps(v533);
            // __asm_movaps(v534);
            // __asm_movaps(__asm_movups_97(v474));
            // __asm_movaps(__asm_movups_97(0));
            // memcpy: memcpy(&v535, &v141, (int32_t)&g382);
            l.v536 = (0_i64 as i128);
            l.v537 = (0_i64 as i128);
            l.v538 = (0_i64 as i128);
            l.v539 = (0_i64 as i128);
            // __asm_movaps(v536);
            // __asm_movapd(v537);
            // __asm_movaps(v538);
            // __asm_movaps(v539);
            l.v540 = (0_i64 as i128);
            // __asm_movdqa(v540);
            l.v541 = l.v438;
            return Some(if (l.v541 != 0_i64) { 373 } else { 376 });
        }
        373 => {
            l.v542 = l.v541;
            l.v543 = 0_i64;
            // *v542 = v543;
            return Some(if (l.v543 == 0_i64) { 374 } else { 375 });
        }
        374 => {
            // function_dee97a((int64_t)&v438);
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v544 = (0_i64 as i32);
            // unsigned char v545 = *v546;
            // unsigned char v547 = *(char *)(a1 + (int64_t)&g101);
            l.v1 = 0_i64;
            l.v548 = (0_i64 as i8);
            // unsigned char v549 = *(char *)(a1 + (int64_t)&g104);
            // *v546 = 2;
            return Some(if (0_i64 != 2_i64) { 377 } else { 378 });
        }
        377 => {
            // *(int32_t *)(a1 + (int64_t)&g105) = v544;
            // *(char *)(a1 + (int64_t)&g109) = v545;
            // *(char *)(a1 + (int64_t)&g108) = v547;
            // *(char *)(a1 + (int64_t)&g110) = (char)v1;
            // *(char *)(a1 + (int64_t)&g107) = v548;
            // *(char *)(a1 + (int64_t)&g106) = v549;
            return Some(378);
        }
        378 => {
            l.v550 = 0_i64;
            l.v551 = 0_i64;
            l.v552 = 0_i64;
            // *v553 = v552;
            return Some(if (l.v552 == 0_i64) { 379 } else { 380 });
        }
        379 => {
            // function_d1ed53(v554, v1, v551, v550, (int64_t)v549);
            return Some(380);
        }
        380 => {
            l.v555 = ((l.v526 as i64) as i128);
            l.v556 = 0_i64;
            l.mem4 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v296 = ((l.v474 as i64) as i128);
            l.v297 = ((l.v260 as i64) as i32);
            l.v298 = l.v247;
            l.v299 = l.v250;
            l.v300 = l.v256;
            l.v301 = ((l.v262 as i64) as i128);
            l.v302 = (4294967297_i64 as i128);
            l.v303 = (1_i64 as i128);
            l.v304 = ((l.v528 as i64) as i128);
            l.v305 = ((l.v555 as i64) as i128);
            l.v306 = ((l.v540 as i64) as i128);
            l.v307 = (l.mem4.len() as i64);
            l.v308 = l.v550;
            l.v309 = 0_i64;
            l.v310 = l.v556;
            l.v311 = l.a1;
            l.v312 = (l.v523 as i64);
            l.v313 = l.v451;
            l.v314 = l.v442;
            l.v318 = ((l.v474 as i64) as i128);
            l.v326 = ((l.v260 as i64) as i32);
            l.v323 = l.v247;
            l.v324 = l.v250;
            l.v325 = l.v256;
            l.v322 = (4294967297_i64 as i128);
            l.v320 = (1_i64 as i128);
            l.v321 = ((l.v528 as i64) as i128);
            l.v319 = ((l.v555 as i64) as i128);
            l.v327 = ((l.v540 as i64) as i128);
            l.v317 = l.v551;
            l.v316 = 0_i64;
            l.v315 = l.v556;
            return Some(if !l.mem4.is_empty() { 381 } else { 383 });
        }
        381 => {
            return Some(171);
        }
        382 => {
            return Some(385);
        }
        383 => {
            return Some(195);
        }
        384 => {
            return Some(385);
        }
        385 => {
            return Some(386);
        }
        386 => {
            l.v557 = l.v483;
            l.v558 = 0_i64;
            // *v557 = v558 == 204 ? 132 : v558;
            l.v559 = l.v560;
            l.v561 = 0_i64;
            return Some(if (l.v561 == -2_i64) { 387 } else { 389 });
        }
        387 => {
            return Some(408);
        }
        388 => {
            return Some(407);
        }
        389 => {
            return Some(if (l.v561 == -1_i64) { 390 } else { 392 });
        }
        390 => {
            // function_5946b0(a1 + (int64_t)&g28);
            return Some(408);
        }
        391 => {
            return Some(406);
        }
        392 => {
            // function_5946b0(a1 + (int64_t)&g78);
            l.v562 = 0_i64;
            l.v563 = 0_i64;
            l.v564 = 0_i64;
            // *v563 = v564;
            return Some(if (l.v564 == 0_i64) { 393 } else { 399 });
        }
        393 => {
            // function_75edc0(*v562);
            return Some(if (0_i64 == 2_i64) { 394 } else { 396 });
        }
        394 => {
            return Some(425);
        }
        395 => {
            return Some(398);
        }
        396 => {
            return Some(431);
        }
        397 => {
            return Some(398);
        }
        398 => {
            return Some(405);
        }
        399 => {
            return Some(if (0_i64 != 2_i64) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part10(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(431);
        }
        401 => {
            return Some(404);
        }
        402 => {
            return Some(425);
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
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            // memcpy: memcpy(v559, &v295, (int32_t)&g543);
            // *(int64_t *)(a1 + (int64_t)&g71) = v330;
            l.v565 = (0_i64 as i128);
            l.v566 = (0_i64 as i128);
            l.v567 = 0_i64;
            // *(int128_t *)(a1 + (int64_t)&g78) = (int128_t)v567;
            l.v568 = 0_i64;
            // *(int128_t *)(a1 + (int64_t)&g79) = (int128_t)v568;
            // *(int64_t *)(a1 + (int64_t)&g80) = v344;
            return Some(if (l.str4 != 0_i64) { 409 } else { 410 });
        }
        409 => {
            // free((int64_t *)str4);
            return Some(410);
        }
        410 => {
            l._ret = 0_i64;
            return None;
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v569 = (0_i64 as i128);
            l.result2 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.size2 as i64).wrapping_rem(_d) } }) as u32);
            return Some(if ((l.result2 as i64) != 255_i64) { 413 } else { 415 });
        }
        413 => {
            l._ret = (l.result2 as i64);
            return None;
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v245 = l.v471;
            // __asm_movss(v569);
            // __asm_movups(v211, __asm_movups_97(v212));
            l.v143 = l.v245;
            // __asm_movupd_98(v209, __asm_movupd(v210));
            l.v142 = -9223372036854775807_i64;
            l.v458 = l.v457;
            l.v455 = l.v454;
            l.v451 = l.v450;
            return Some(323);
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.v570 = l.str4;
            l.v571 = 0_i64;
            // *v570 = v571;
            l.v457 = l.v456;
            l.v454 = l.v453;
            l.v450 = l.v449;
            l.v239 = ((l.v474 as i64) as i128);
            l.v259 = ((l.v260 as i64) as i32);
            l.v246 = l.v247;
            l.v249 = l.v250;
            l.v255 = l.v256;
            l.v261 = ((l.v262 as i64) as i128);
            l.v244 = ((l.v212 as i64) as i128);
            l.v242 = ((l.v211 as i64) as i128);
            l.v243 = ((l.v210 as i64) as i128);
            l.v241 = ((l.v209 as i64) as i128);
            l.v268 = (0_i64 != 0_i64);
            l.v238 = l.v437;
            l.v237 = l.v471;
            l.v236 = l.v449;
            return Some(if (l.v571 < 1_i64) { 418 } else { 420 });
        }
        418 => {
            return Some(193);
        }
        419 => {
            return Some(422);
        }
        420 => {
            return Some(412);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(423);
        }
        423 => {
            panic!("allocation failed");
            l.v399 = ((l.v459 as i64) as i128);
            l.v400 = ((l.v467 as i64) as i32);
            l.v401 = l.v464;
            l.v402 = l.v465;
            l.v403 = l.v466;
            l.v404 = l.v469;
            l.v405 = ((l.v468 as i64) as i128);
            l.v406 = ((l.v463 as i64) as i128);
            l.v407 = ((l.v461 as i64) as i128);
            l.v408 = ((l.v462 as i64) as i128);
            l.v409 = ((l.v460 as i64) as i128);
            l.v11 = l.v470;
            l.v14 = (0_i64 as i32);
            l.v5 = l.v448;
            return Some(79);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v572 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 426 } else { 428 });
        }
        426 => {
            // free((int64_t *)*(int64_t *)(a1 + (int64_t)&g72));
            return Some(408);
        }
        427 => {
            return Some(430);
        }
        428 => {
            return Some(408);
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            // function_892f50(v560);
            return Some(if (0_i64 < 1_i64) { 432 } else { 434 });
        }
        432 => {
            return Some(408);
        }
        433 => {
            return Some(436);
        }
        434 => {
            // free((int64_t *)*(int64_t *)(a1 + (int64_t)&g72));
            return Some(408);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(437);
        }
        437 => {
            l.v573 = l.v7;
            l.v575 = ((l.v574 as i64) as i128);
            l.v576 = l.v18;
            l.v577 = ((l.v13 as i64) as i32);
            l.v578 = l.v10;
            l.v579 = l.v12;
            l.v581 = ((l.v580 as i64) as i128);
            l.v583 = ((l.v582 as i64) as i128);
            l.v585 = ((l.v584 as i64) as i128);
            l.v587 = ((l.v586 as i64) as i128);
            l.v589 = ((l.v588 as i64) as i128);
            l.v591 = ((l.v590 as i64) as i128);
            l.v593 = l.v592;
            l.v595 = l.v594;
            l.v597 = l.v596;
            l.v599 = l.v598;
            l.v601 = ((l.v600 as i64) as i32);
            l.v603 = ((l.v602 as i64) as i128);
            panic!("capacity overflow");
            l.v102 = ((l.v603 as i64) as i128);
            l.v110 = ((l.v601 as i64) as i32);
            l.v107 = l.v599;
            l.v108 = l.v597;
            l.v109 = l.v595;
            l.v112 = l.v593;
            l.v113 = ((l.v591 as i64) as i128);
            l.v111 = ((l.v589 as i64) as i128);
            l.v106 = ((l.v587 as i64) as i128);
            l.v104 = ((l.v585 as i64) as i128);
            l.v105 = ((l.v583 as i64) as i128);
            l.v103 = ((l.v581 as i64) as i128);
            l.v115 = l.v579;
            l.v114 = l.v578;
            l.v116 = ((l.v577 as i64) as i32);
            l.v117 = l.v576;
            l.v118 = ((l.v575 as i64) as i128);
            l.v101 = l.v573;
            return Some(439);
        }
        438 => {
            return Some(439);
        }
        439 => {
            l.v604 = ((l.v118 as i64) as i128);
            l.v605 = ((l.v116 as i64) as i32);
            l.v606 = l.v114;
            l.v607 = l.v115;
            l.v608 = ((l.v103 as i64) as i128);
            l.v609 = ((l.v105 as i64) as i128);
            l.v610 = ((l.v104 as i64) as i128);
            l.v611 = ((l.v106 as i64) as i128);
            l.v612 = ((l.v111 as i64) as i128);
            l.v613 = ((l.v113 as i64) as i128);
            l.v614 = l.v112;
            l.v615 = l.v109;
            l.v616 = l.v108;
            l.v617 = l.v107;
            l.v618 = ((l.v110 as i64) as i32);
            l.v619 = ((l.v102 as i64) as i128);
            l.v620 = 0_i64;
            l.v85 = ((l.v619 as i64) as i128);
            l.v86 = ((l.v618 as i64) as i32);
            l.v87 = l.v617;
            l.v88 = l.v616;
            l.v89 = l.v615;
            l.v90 = l.v614;
            l.v91 = ((l.v613 as i64) as i128);
            l.v92 = ((l.v612 as i64) as i128);
            l.v93 = ((l.v611 as i64) as i128);
            l.v94 = ((l.v610 as i64) as i128);
            l.v95 = ((l.v609 as i64) as i128);
            l.v96 = ((l.v608 as i64) as i128);
            l.v97 = l.v607;
            l.v98 = l.v606;
            l.v99 = ((l.v605 as i64) as i32);
            l.v100 = ((l.v604 as i64) as i128);
            return Some(if (0_i64 != 5_i64) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part11(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(85);
        }
        441 => {
            return Some(448);
        }
        442 => {
            l.v623 = 0_i64;
            l.v85 = ((l.v619 as i64) as i128);
            l.v86 = ((l.v618 as i64) as i32);
            l.v87 = l.v617;
            l.v88 = l.v616;
            l.v89 = l.v615;
            l.v90 = l.v614;
            l.v91 = ((l.v613 as i64) as i128);
            l.v92 = ((l.v612 as i64) as i128);
            l.v93 = ((l.v611 as i64) as i128);
            l.v94 = ((l.v610 as i64) as i128);
            l.v95 = ((l.v609 as i64) as i128);
            l.v96 = ((l.v608 as i64) as i128);
            l.v97 = l.v607;
            l.v98 = l.v606;
            l.v99 = ((l.v605 as i64) as i32);
            l.v100 = ((l.v604 as i64) as i128);
            return Some(if (l.v623 == 0_i64) { 443 } else { 445 });
        }
        443 => {
            return Some(85);
        }
        444 => {
            return Some(447);
        }
        445 => {
            l.v622 = 0_i64;
            l.v621 = l.v623;
            return Some(449);
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(449);
        }
        449 => {
            l.v624 = l.v621;
            l.v625 = l.v622;
            l.v626 = 0_i64;
            l.v627 = (l.v624.wrapping_add(360_i64));
            l.v628 = -1_i64;
            l.v629 = 0_i64;
            return Some(451);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v630 = l.v629;
            l.v631 = l.v626;
            return Some(if (l.v630 == 0_i64) { 452 } else { 454 });
        }
        452 => {
            return Some(473);
        }
        453 => {
            return Some(472);
        }
        454 => {
            l.str5 = 0_i64;
            l.v634 = (0_i64 as u64);
            l.memcmp_rc4 = (0_i64 as i32);
            l.v635 = 0_i64;
            l.v636 = (0_i64 as u64);
            l.v637 = (l.v628.wrapping_add(1_i64));
            // v627 += 24;
            l.v628 = l.v637;
            l.v629 = (l.v630.wrapping_sub(24_i64));
            return Some(if ((l.v636 as i64) == 1_i64) { 455 } else { 457 });
        }
        455 => {
            return Some(451);
        }
        456 => {
            return Some(471);
        }
        457 => {
            l.v631 = l.v637;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v636 as i64).wrapping_rem(_d) } }) == 0_i64) { 458 } else { 468 });
        }
        458 => {
            l.v638 = 0_i64;
            l.v639 = (0_i64 as i8);
            l.v85 = ((l.v619 as i64) as i128);
            l.v86 = ((l.v618 as i64) as i32);
            l.v87 = l.v617;
            l.v88 = l.v616;
            l.v89 = l.v615;
            l.v90 = l.v614;
            l.v91 = ((l.v613 as i64) as i128);
            l.v92 = ((l.v612 as i64) as i128);
            l.v93 = ((l.v611 as i64) as i128);
            l.v94 = ((l.v610 as i64) as i128);
            l.v95 = ((l.v609 as i64) as i128);
            l.v96 = ((l.v608 as i64) as i128);
            l.v97 = l.v607;
            l.v98 = l.v626;
            l.v99 = ((l.v605 as i64) as i32);
            l.v100 = ((l.v604 as i64) as i128);
            return Some(if ((l.v639 as i64) != 5_i64) { 459 } else { 461 });
        }
        459 => {
            return Some(85);
        }
        460 => {
            return Some(467);
        }
        461 => {
            l.v640 = 0_i64;
            l.v85 = ((l.v619 as i64) as i128);
            l.v86 = ((l.v618 as i64) as i32);
            l.v87 = l.v617;
            l.v88 = l.v616;
            l.v89 = l.v615;
            l.v90 = l.v614;
            l.v91 = ((l.v613 as i64) as i128);
            l.v92 = ((l.v612 as i64) as i128);
            l.v93 = ((l.v611 as i64) as i128);
            l.v94 = ((l.v610 as i64) as i128);
            l.v95 = ((l.v609 as i64) as i128);
            l.v96 = ((l.v608 as i64) as i128);
            l.v97 = l.v607;
            l.v98 = l.v626;
            l.v99 = ((l.v605 as i64) as i32);
            l.v100 = ((l.v604 as i64) as i128);
            return Some(if (l.v640 == 0_i64) { 462 } else { 464 });
        }
        462 => {
            return Some(85);
        }
        463 => {
            return Some(466);
        }
        464 => {
            l.v641 = 0_i64;
            l.v633 = l.v641;
            l.v632 = l.v640;
            return Some(479);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(470);
        }
        468 => {
            return Some(473);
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
            return Some(473);
        }
        473 => {
            l.v85 = ((l.v619 as i64) as i128);
            l.v86 = ((l.v618 as i64) as i32);
            l.v87 = l.v617;
            l.v88 = l.v616;
            l.v89 = l.v615;
            l.v90 = l.v614;
            l.v91 = ((l.v613 as i64) as i128);
            l.v92 = ((l.v612 as i64) as i128);
            l.v93 = ((l.v611 as i64) as i128);
            l.v94 = ((l.v610 as i64) as i128);
            l.v95 = ((l.v609 as i64) as i128);
            l.v96 = ((l.v608 as i64) as i128);
            l.v97 = l.v607;
            l.v98 = l.v626;
            l.v99 = ((l.v605 as i64) as i32);
            l.v100 = ((l.v604 as i64) as i128);
            return Some(if (l.v625 == 0_i64) { 474 } else { 476 });
        }
        474 => {
            return Some(85);
        }
        475 => {
            return Some(478);
        }
        476 => {
            l.v622 = (l.v625.wrapping_sub(1_i64));
            l.v621 = 0_i64;
            return Some(449);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            l.v642 = l.v632;
            l.v643 = l.v633;
            l.v644 = (0_i64 as u16);
            l.v645 = (l.v644 as i64);
            l.v646 = (l.v642.wrapping_add(360_i64));
            l.v647 = 0_i64;
            l.v648 = -1_i64;
            l.v649 = 0_i64;
            return Some(481);
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0x890f50 | source=crates/kr-screens/src/social/end_screen/brag.rs:14 | blocks=480..517
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_890f50_part12(l: &mut Locals890F50, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            l.v650 = l.v649;
            l.v651 = l.v645;
            return Some(if (l.v650 == 0_i64) { 482 } else { 484 });
        }
        482 => {
            return Some(511);
        }
        483 => {
            return Some(510);
        }
        484 => {
            l.v652 = l.v648;
            l.v653 = l.v647;
            l.v654 = l.v646;
            l.str6 = 0_i64;
            l.v655 = (0_i64 as u64);
            l.n4 = (0_i64 as i32);
            l.memcmp_rc5 = (0_i64 as i32);
            l.v656 = 0_i64;
            l.v657 = (0_i64 as u64);
            l.v658 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v657 as i64).wrapping_rem(_d) } }) as u64);
            l.v659 = 0_i64;
            l.v660 = (l.v652.wrapping_add(1_i64));
            l.v646 = (l.v654.wrapping_add(24_i64));
            l.v647 = l.v659;
            l.v648 = l.v660;
            l.v649 = (l.v650.wrapping_sub(24_i64));
            return Some(if ((l.v657 as i64) == 1_i64) { 485 } else { 487 });
        }
        485 => {
            return Some(481);
        }
        486 => {
            return Some(509);
        }
        487 => {
            l.v651 = l.v660;
            return Some(if ((l.v658 as i64) == 0_i64) { 488 } else { 506 });
        }
        488 => {
            l.v661 = 0_i64;
            l.v662 = 0_i64;
            l.v663 = (0_i64 as i8);
            l.v85 = ((l.v619 as i64) as i128);
            l.v86 = ((l.v618 as i64) as i32);
            l.v87 = l.v617;
            l.v88 = l.v616;
            l.v89 = l.v615;
            l.v90 = l.v614;
            l.v91 = ((l.v613 as i64) as i128);
            l.v92 = ((l.v612 as i64) as i128);
            l.v93 = ((l.v611 as i64) as i128);
            l.v94 = ((l.v610 as i64) as i128);
            l.v95 = ((l.v609 as i64) as i128);
            l.v96 = ((l.v608 as i64) as i128);
            l.v97 = l.v607;
            l.v98 = l.v645;
            l.v99 = ((l.v605 as i64) as i32);
            l.v100 = ((l.v604 as i64) as i128);
            return Some(if ((l.v663 as i64) != 3_i64) { 489 } else { 491 });
        }
        489 => {
            return Some(85);
        }
        490 => {
            return Some(505);
        }
        491 => {
            l.v664 = 0_i64;
            l.v85 = ((l.v619 as i64) as i128);
            l.v86 = ((l.v618 as i64) as i32);
            l.v87 = l.v617;
            l.v88 = l.v616;
            l.v89 = l.v615;
            l.v90 = l.v614;
            l.v91 = ((l.v613 as i64) as i128);
            l.v92 = ((l.v612 as i64) as i128);
            l.v93 = ((l.v611 as i64) as i128);
            l.v94 = ((l.v610 as i64) as i128);
            l.v95 = ((l.v609 as i64) as i128);
            l.v96 = ((l.v608 as i64) as i128);
            l.v97 = l.v607;
            l.v98 = l.v645;
            l.v99 = ((l.v605 as i64) as i32);
            l.v100 = ((l.v604 as i64) as i128);
            return Some(if (l.v664 == 0_i64) { 492 } else { 494 });
        }
        492 => {
            return Some(85);
        }
        493 => {
            return Some(504);
        }
        494 => {
            l.v602 = ((l.v619 as i64) as i128);
            l.v600 = ((l.v618 as i64) as i32);
            l.v598 = l.v617;
            l.v596 = l.v616;
            l.v594 = l.v615;
            l.v592 = l.v614;
            l.v590 = ((l.v613 as i64) as i128);
            l.v588 = ((l.v612 as i64) as i128);
            l.v586 = ((l.v611 as i64) as i128);
            l.v584 = ((l.v610 as i64) as i128);
            l.v582 = ((l.v609 as i64) as i128);
            l.v580 = ((l.v608 as i64) as i128);
            l.v12 = l.v607;
            l.v10 = l.v645;
            l.v13 = ((l.v605 as i64) as i32);
            l.v18 = l.v642;
            l.v574 = ((l.v604 as i64) as i128);
            l.v7 = l.v661;
            return Some(if (l.v664 < 0_i64) { 495 } else { 497 });
        }
        495 => {
            return Some(437);
        }
        496 => {
            return Some(503);
        }
        497 => {
            l.v665 = 0_i64;
            l.v666 = 0_i64;
            l.v459 = ((l.v619 as i64) as i128);
            l.v467 = ((l.v618 as i64) as i32);
            l.v464 = l.v617;
            l.v465 = l.v616;
            l.v466 = l.v615;
            l.v469 = l.v614;
            l.v468 = ((l.v612 as i64) as i128);
            l.v463 = ((l.v611 as i64) as i128);
            l.v461 = ((l.v610 as i64) as i128);
            l.v462 = ((l.v609 as i64) as i128);
            l.v460 = ((l.v608 as i64) as i128);
            l.v470 = l.v645;
            l.v452 = l.v664;
            l.v448 = l.v656;
            return Some(if (l.v666 == 0_i64) { 498 } else { 500 });
        }
        498 => {
            return Some(423);
        }
        499 => {
            return Some(502);
        }
        500 => {
            l.v1 = l.v665;
            // memcpy: memcpy((int64_t *)v666, (int64_t *)v665, (int32_t)v664);
            // function_a32770(a1 + (int64_t)&g442);
            l.v188 = (l.v664 as i128);
            l.v190 = l.v656;
            return Some(141);
        }
        501 => {
            return Some(502);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(508);
        }
        506 => {
            return Some(511);
        }
        507 => {
            return Some(508);
        }
        508 => {
            return Some(509);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(511);
        }
        511 => {
            l.v85 = ((l.v619 as i64) as i128);
            l.v86 = ((l.v618 as i64) as i32);
            l.v87 = l.v617;
            l.v88 = l.v616;
            l.v89 = l.v615;
            l.v90 = l.v614;
            l.v91 = ((l.v613 as i64) as i128);
            l.v92 = ((l.v612 as i64) as i128);
            l.v93 = ((l.v611 as i64) as i128);
            l.v94 = ((l.v610 as i64) as i128);
            l.v95 = ((l.v609 as i64) as i128);
            l.v96 = ((l.v608 as i64) as i128);
            l.v97 = l.v607;
            l.v98 = l.v645;
            l.v99 = ((l.v605 as i64) as i32);
            l.v100 = ((l.v604 as i64) as i128);
            return Some(if (l.v643 == 0_i64) { 512 } else { 514 });
        }
        512 => {
            return Some(85);
        }
        513 => {
            return Some(516);
        }
        514 => {
            l.v667 = l.v651;
            l.v668 = 0_i64;
            l.v633 = (l.v643.wrapping_sub(1_i64));
            l.v632 = l.v668;
            return Some(479);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x890f50 | size=8186B | source=crates/kr-screens/src/social/end_screen/brag.rs:14
// attributed_module=kr_screens::social::end_screen::brag | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/end_screen/brag.rs:14 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_890f50(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) -> i64 {
    let mut l = Locals890F50 {
        a1,
        a2,
        a3,
        a4,
        a5,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        mem4: Vec::new(),
        memcmp_rc: 0_i32,
        memcmp_rc2: 0_i32,
        memcmp_rc3: 0_i32,
        memcmp_rc4: 0_i32,
        memcmp_rc5: 0_i32,
        n: 0_i32,
        n2: 0_i32,
        n3: 0_i32,
        n4: 0_i32,
        result: 0_i64,
        result2: 0_u32,
        size: 0_i32,
        size2: 0_i32,
        str: 0_i64,
        str2: 0_i64,
        str3: 0_i64,
        str4: 0_i64,
        str5: 0_i64,
        str6: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i32,
        v111: 0_i128,
        v112: 0_i64,
        v113: 0_i128,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i32,
        v117: 0_i64,
        v118: 0_i128,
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
        v13: 0_i32,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_i128,
        v134: 0_i64,
        v135: 0_i128,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i128,
        v14: 0_i32,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i128,
        v147: 0_i32,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i32,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i32,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i128,
        v167: 0_i32,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i32,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_u32,
        v188: 0_i128,
        v189: 0_i32,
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
        v199: 0_u64,
        v2: 0_u64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_u64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i32,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i128,
        v21: 0_i64,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i32,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0_i32,
        v223: 0_i32,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i128,
        v228: 0_i128,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i128,
        v24: 0_i64,
        v240: 0_i128,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0_i128,
        v244: 0_i128,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i8,
        v252: 0_i8,
        v253: 0_i8,
        v254: 0_i8,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i32,
        v259: 0_i32,
        v26: 0_u64,
        v260: 0_i32,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i128,
        v268: false,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_u64,
        v272: 0_i64,
        v273: 0_u64,
        v274: 0_i32,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i128,
        v279: 0_i128,
        v28: 0_u64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i128,
        v284: 0_i128,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i128,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i32,
        v295: 0_i64,
        v296: 0_i128,
        v297: 0_i32,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i128,
        v302: 0_i128,
        v303: 0_i128,
        v304: 0_i128,
        v305: 0_i128,
        v306: 0_i128,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i8,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i128,
        v319: 0_i128,
        v32: 0_i64,
        v320: 0_i128,
        v321: 0_i128,
        v322: 0_i128,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i32,
        v327: 0_i128,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i128,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i128,
        v338: 0_i128,
        v339: 0_i64,
        v34: 0_i128,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i32,
        v343: 0_i128,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i128,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i128,
        v353: 0_i128,
        v354: 0_i128,
        v355: 0_i128,
        v356: 0_i128,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i32,
        v361: 0_i128,
        v362: 0_i64,
        v363: false,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i128,
        v369: 0_i32,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i128,
        v374: 0_i128,
        v375: 0_i128,
        v376: 0_i128,
        v377: 0_i128,
        v378: false,
        v379: 0_i64,
        v38: 0_i128,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i128,
        v385: 0_i32,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i128,
        v39: 0_i128,
        v390: 0_i128,
        v391: 0_i128,
        v392: 0_i128,
        v393: 0_i128,
        v394: false,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i128,
        v4: 0_i64,
        v40: 0_i32,
        v400: 0_i32,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i128,
        v406: 0_i128,
        v407: 0_i128,
        v408: 0_i128,
        v409: 0_i128,
        v41: 0_i32,
        v410: 0_i128,
        v411: 0_i128,
        v412: 0_i128,
        v413: 0_i128,
        v414: 0_i128,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i32,
        v42: 0_i64,
        v420: 0_i128,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i32,
        v424: 0_i64,
        v425: 0_i32,
        v426: 0_i128,
        v427: 0_i128,
        v428: 0_i128,
        v429: 0_i128,
        v43: 0_i64,
        v430: 0_i128,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i32,
        v436: 0_i128,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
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
        v459: 0_i128,
        v46: 0_i64,
        v460: 0_i128,
        v461: 0_i128,
        v462: 0_i128,
        v463: 0_i128,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i32,
        v468: 0_i128,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i128,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i128,
        v478: 0_i32,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i128,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i128,
        v491: 0_i32,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i128,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i128,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i128,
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
        v52: 0_i128,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i32,
        v524: 0_u32,
        v525: 0_i32,
        v526: 0_u32,
        v527: 0_i64,
        v528: 0_i128,
        v529: 0_i64,
        v53: 0_i128,
        v530: 0_i64,
        v531: 0_i128,
        v532: 0_i128,
        v533: 0_i128,
        v534: 0_i128,
        v535: 0_i64,
        v536: 0_i128,
        v537: 0_i128,
        v538: 0_i128,
        v539: 0_i128,
        v54: 0_i128,
        v540: 0_i128,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i32,
        v546: 0_i64,
        v548: 0_i8,
        v55: 0_i128,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i128,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i128,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i128,
        v566: 0_i128,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i128,
        v57: 0_i128,
        v570: 0_i64,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i64,
        v574: 0_i128,
        v575: 0_i128,
        v576: 0_i64,
        v577: 0_i32,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i128,
        v580: 0_i128,
        v581: 0_i128,
        v582: 0_i128,
        v583: 0_i128,
        v584: 0_i128,
        v585: 0_i128,
        v586: 0_i128,
        v587: 0_i128,
        v588: 0_i128,
        v589: 0_i128,
        v59: 0_i128,
        v590: 0_i128,
        v591: 0_i128,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0_i64,
        v598: 0_i64,
        v599: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i32,
        v601: 0_i32,
        v602: 0_i128,
        v603: 0_i128,
        v604: 0_i128,
        v605: 0_i32,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i128,
        v609: 0_i128,
        v61: 0_i64,
        v610: 0_i128,
        v611: 0_i128,
        v612: 0_i128,
        v613: 0_i128,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_i64,
        v618: 0_i32,
        v619: 0_i128,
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
        v634: 0_u64,
        v635: 0_i64,
        v636: 0_u64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i8,
        v64: 0_i32,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_u16,
        v645: 0_i64,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_i64,
        v649: 0_i64,
        v65: 0_i32,
        v650: 0_i64,
        v651: 0_i64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_u64,
        v656: 0_i64,
        v657: 0_u64,
        v658: 0_u64,
        v659: 0_i64,
        v66: 0_i128,
        v660: 0_i64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i8,
        v664: 0_i64,
        v665: 0_i64,
        v666: 0_i64,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i64,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_u64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i128,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i64,
        v684: 0_i64,
        v685: 0_i64,
        v686: 0_i128,
        v687: 0_i128,
        v688: 0_i128,
        v689: 0_i128,
        v69: 0_i32,
        v690: 0_i64,
        v692: 0_i128,
        v693: 0_i64,
        v694: 0_i128,
        v695: 0_i128,
        v696: 0_u64,
        v697: 0_i64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: 0_i64,
        v704: 0_i64,
        v705: 0_i64,
        v706: 0_i64,
        v707: 0_i64,
        v708: 0_i64,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i32,
        v83: 0_i128,
        v84: 0_i8,
        v85: 0_i128,
        v86: 0_i32,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_890f50_part0(&mut l, _pc),
            1 => sub_890f50_part1(&mut l, _pc),
            2 => sub_890f50_part2(&mut l, _pc),
            3 => sub_890f50_part3(&mut l, _pc),
            4 => sub_890f50_part4(&mut l, _pc),
            5 => sub_890f50_part5(&mut l, _pc),
            6 => sub_890f50_part6(&mut l, _pc),
            7 => sub_890f50_part7(&mut l, _pc),
            8 => sub_890f50_part8(&mut l, _pc),
            9 => sub_890f50_part9(&mut l, _pc),
            10 => sub_890f50_part10(&mut l, _pc),
            11 => sub_890f50_part11(&mut l, _pc),
            12 => sub_890f50_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
